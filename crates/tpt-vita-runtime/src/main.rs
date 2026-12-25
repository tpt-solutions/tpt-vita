//! `tpt-vita` command-line interface.
//!
//! ```text
//! tpt-vita ontology load --file go.ttl [--file reactome.ttl] [--format text|json]
//! tpt-vita twin compile --vcf patient.vcf --fasta reference.fa \
//!     --ontology go.ttl [--ontology reactome.ttl] [--patient-id ID] [--format text|json]
//! tpt-vita hypothesis check --smiles SMILES --dosage "0.9, 1.1" \
//!     --vcf patient.vcf --fasta reference.fa --ontology go.ttl \
//!     [--sequence AA...] [--exposure X --outcome Y] [--pharmacology params.json] [--signing-key seed.bin] [--format text|json]
//! tpt-vita serve [--addr 127.0.0.1:8080] [--signing-key seed.bin]
//! ```
//!
//! Research use only. Results are for synthetic test models, not clinical evidence.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use clap::{Parser, Subcommand, ValueEnum};
use tpt_vita_bridge::Hypothesis;
use tpt_vita_ontology::OntologyStore;
use tpt_vita_runtime::pipeline::{
    run_hypothesis, HypothesisRequest, HypothesisResult, Outcome, PatientInput,
};
use tpt_vita_runtime::server::{serve, AppState};
use tpt_vita_twin::{compile, parse_vcf, PatientProfile, ReferenceGenome};

#[derive(Parser)]
#[command(
    name = "tpt-vita",
    version,
    about = "Formal verification for personalized medicine (research use only)"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Work with biological ontologies.
    Ontology {
        #[command(subcommand)]
        action: OntologyAction,
    },
    /// Work with patient digital twins.
    Twin {
        #[command(subcommand)]
        action: TwinAction,
    },
    /// Check an AI hypothesis against a patient.
    Hypothesis {
        #[command(subcommand)]
        action: HypothesisAction,
    },
    /// Run the HTTP API.
    Serve {
        #[arg(long, default_value = "127.0.0.1:8080")]
        addr: String,
        /// File holding a 32-byte Ed25519 seed, used to sign proof certificates.
        #[arg(long)]
        signing_key: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum OntologyAction {
    /// Load Turtle ontologies and print the axioms they assert.
    Load {
        /// Turtle file to load. Repeat for several files.
        #[arg(long = "file", required = true)]
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
}

#[derive(Subcommand)]
enum TwinAction {
    /// Compile a patient's VCF into a state machine using ontology axioms.
    Compile {
        /// Patient variants (VCF).
        #[arg(long)]
        vcf: PathBuf,
        /// Reference sequence (FASTA) used to check REF alleles.
        #[arg(long)]
        fasta: PathBuf,
        /// Turtle ontology to draw axioms from. Repeat for several files.
        #[arg(long = "ontology", required = true)]
        ontologies: Vec<PathBuf>,
        /// Patient identifier written into the output.
        #[arg(long, default_value = "patient")]
        patient_id: String,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
}

#[derive(Subcommand)]
enum HypothesisAction {
    /// Run the full pipeline: validate, compile the twin, check the causal gate, prove or refute.
    Check {
        /// Candidate drug as SMILES.
        #[arg(long)]
        smiles: String,
        /// Dosage text, e.g. "0.9, 1.1". Its range is the dose interval.
        #[arg(long)]
        dosage: String,
        /// Optional target protein sequence (one-letter code).
        #[arg(long)]
        sequence: Option<String>,
        #[arg(long)]
        vcf: PathBuf,
        #[arg(long)]
        fasta: PathBuf,
        #[arg(long = "ontology", required = true)]
        ontologies: Vec<PathBuf>,
        #[arg(long, default_value = "patient")]
        patient_id: String,
        #[arg(long)]
        exposure: Option<String>,
        #[arg(long)]
        outcome: Option<String>,
        /// JSON file with pharmacology overrides (see PharmacologyProfile). Omitted fields use defaults.
        #[arg(long)]
        pharmacology: Option<PathBuf>,
        #[arg(long)]
        signing_key: Option<PathBuf>,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Ontology {
            action: OntologyAction::Load { files, format },
        } => ontology_load(&files, format),
        Command::Twin {
            action:
                TwinAction::Compile {
                    vcf,
                    fasta,
                    ontologies,
                    patient_id,
                    format,
                },
        } => twin_compile(&vcf, &fasta, &ontologies, patient_id, format),
        Command::Hypothesis {
            action:
                HypothesisAction::Check {
                    smiles,
                    dosage,
                    sequence,
                    vcf,
                    fasta,
                    ontologies,
                    patient_id,
                    exposure,
                    outcome,
                    pharmacology,
                    signing_key,
                    format,
                },
        } => hypothesis_check(
            HypothesisInputs {
                pharmacology,
                smiles,
                dosage,
                sequence,
                vcf,
                fasta,
                ontologies,
                patient_id,
                exposure,
                outcome,
            },
            signing_key.as_deref(),
            format,
        ),
        Command::Serve { addr, signing_key } => {
            let seed = match signing_key {
                Some(path) => match read_seed(&path) {
                    Ok(seed) => Some(Arc::new(seed)),
                    Err(message) => return fail(&message),
                },
                None => None,
            };
            eprintln!("tpt-vita listening on http://{addr} (research use only)");
            return match serve(&addr, AppState { signing_seed: seed }).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => fail(&format!("{addr}: {e}")),
            };
        }
    };

    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => fail(&message),
    }
}

fn fail(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::FAILURE
}

/// Load one or more ontologies into a single store and render its axioms.
fn ontology_load(files: &[PathBuf], format: Format) -> Result<String, String> {
    let store = load_ontologies(files)?;
    let axioms = store.axioms().map_err(|e| e.to_string())?;
    match format {
        Format::Text => {
            let triples = store.len().map_err(|e| e.to_string())?;
            let mut out = format!("Loaded {triples} triples, {} axioms\n", axioms.len());
            for axiom in &axioms {
                out.push_str(&format!("  {axiom}\n"));
            }
            Ok(out)
        }
        Format::Json => to_json(&axioms),
    }
}

/// Compile a patient VCF into a state machine, after checking it against the
/// reference FASTA.
fn twin_compile(
    vcf: &Path,
    fasta: &Path,
    ontologies: &[PathBuf],
    patient_id: String,
    format: Format,
) -> Result<String, String> {
    let variants = parse_vcf(open(vcf)?).map_err(|e| e.to_string())?;
    let genome = ReferenceGenome::from_fasta(open(fasta)?).map_err(|e| e.to_string())?;
    genome.validate(&variants).map_err(|e| e.to_string())?;

    let store = load_ontologies(ontologies)?;
    let axioms = store.axioms().map_err(|e| e.to_string())?;
    let machine = compile(
        &PatientProfile {
            id: patient_id,
            variants,
        },
        &axioms,
    );

    match format {
        Format::Text => Ok(machine.to_string()),
        Format::Json => to_json(&machine),
    }
}

struct HypothesisInputs {
    pharmacology: Option<PathBuf>,
    smiles: String,
    dosage: String,
    sequence: Option<String>,
    vcf: PathBuf,
    fasta: PathBuf,
    ontologies: Vec<PathBuf>,
    patient_id: String,
    exposure: Option<String>,
    outcome: Option<String>,
}

fn hypothesis_check(
    inputs: HypothesisInputs,
    signing_key: Option<&Path>,
    format: Format,
) -> Result<String, String> {
    let request = HypothesisRequest {
        hypothesis: Hypothesis {
            smiles: inputs.smiles,
            sequence: inputs.sequence,
            dosage: inputs.dosage,
        },
        patient: PatientInput {
            id: inputs.patient_id,
            vcf: read_text(&inputs.vcf)?,
            fasta: read_text(&inputs.fasta)?,
        },
        ontology: inputs
            .ontologies
            .iter()
            .map(|p| read_text(p))
            .collect::<Result<_, _>>()?,
        exposure: inputs.exposure,
        outcome: inputs.outcome,
        pharmacology: match &inputs.pharmacology {
            Some(path) => serde_json::from_str(&read_text(path)?)
                .map_err(|e| format!("{}: {e}", path.display()))?,
            None => Default::default(),
        },
    };
    let seed = signing_key.map(read_seed).transpose()?;
    let result = run_hypothesis(&request, seed.as_ref().map(|s| s.as_slice()))?;

    match format {
        Format::Text => Ok(render_text(&result)),
        Format::Json => to_json(&result),
    }
}

fn render_text(result: &HypothesisResult) -> String {
    let mut out = String::new();
    out.push_str(&format!("Theorem: {}\n", result.theorem));
    out.push_str(&format!(
        "Candidate: {} heavy atoms, {} rings, dose interval [{}, {}]\n",
        result.candidate.heavy_atoms,
        result.candidate.ring_count,
        result.candidate.dose_interval.lo,
        result.candidate.dose_interval.hi
    ));
    out.push_str(&format!(
        "Metabolite {} clearance activity {:.2}\n",
        result.metabolite, result.activity
    ));
    if let Some(causal) = &result.causal {
        out.push_str(&format!(
            "Causal path {} -> {} present; confounders: {}\n",
            causal.exposure,
            causal.outcome,
            if causal.confounders.is_empty() {
                "none".to_string()
            } else {
                causal.confounders.join(", ")
            }
        ));
    }
    match &result.outcome {
        Outcome::Proven { certificate } => {
            out.push_str("Result: PROVEN\n");
            out.push_str(&format!("  model digest: {}\n", certificate.model_digest));
            out.push_str(&format!(
                "  states checked: {}\n",
                certificate.states_checked
            ));
            match &certificate.signature {
                Some(sig) => out.push_str(&format!("  signature: {sig}\n")),
                None => out.push_str("  signature: none (no signing key given)\n"),
            }
        }
        Outcome::Refuted { counterexample } => {
            out.push_str("Result: REFUTED (counterexample)\n");
            for step in &counterexample.steps {
                out.push_str(&format!("  t={}h: {}\n", step.time_hours, step.description));
            }
        }
    }
    out
}

fn read_seed(path: &Path) -> Result<[u8; 32], String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    bytes.try_into().map_err(|b: Vec<u8>| {
        format!(
            "{}: signing key must be exactly 32 bytes, found {}",
            path.display(),
            b.len()
        )
    })
}

fn read_text(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn load_ontologies(files: &[PathBuf]) -> Result<OntologyStore, String> {
    let store = OntologyStore::new().map_err(|e| e.to_string())?;
    for path in files {
        store
            .load_turtle(open(path)?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(store)
}

fn open(path: &Path) -> Result<BufReader<File>, String> {
    File::open(path)
        .map(BufReader::new)
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, String> {
    let json = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    Ok(format!("{json}\n"))
}
