//! The hypothesis pipeline: one AI hypothesis, one patient, zero or more
//! ontologies in, a proof or counterexample out.

use std::collections::BTreeMap;
use std::io::Cursor;

use serde::{Deserialize, Serialize};
use tpt_vita_bridge::{map_hypothesis, Hypothesis};
use tpt_vita_causal::CausalGraph;
use tpt_vita_core::{CounterexampleTrace, ProofCertificate, Relation};
use tpt_vita_ontology::OntologyStore;
use tpt_vita_prover::{prove_linear, Interval, LinearModel, Theorem, Verdict};
use tpt_vita_twin::{compile, parse_vcf, PatientProfile, ReferenceGenome, TwinStateMachine};

/// Pharmacology inputs for the metabolism model, supplied per hypothesis.
///
/// The defaults are synthetic placeholders for research test models. They are
/// not measured values and must not be used for clinical decisions. A caller
/// with a validated model for a candidate should supply its own values in the
/// request's `pharmacology` field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PharmacologyProfile {
    pub horizon: usize,
    /// Fraction of the parent drug removed per hourly step.
    pub elimination: f64,
    /// Base fraction of the metabolite cleared per step, before enzyme activity.
    pub clearance: f64,
    /// Fraction of eliminated drug converted to metabolite Y.
    pub conversion: f64,
    /// Efficacy per unit of drug at the final step.
    pub efficacy_gain: f64,
    /// hERG blockade per unit of metabolite Y at the final step (toxicity).
    pub herg_gain: f64,
}

impl Default for PharmacologyProfile {
    fn default() -> Self {
        PharmacologyProfile {
            horizon: 24,
            elimination: 0.5,
            clearance: 0.1,
            conversion: 0.5,
            efficacy_gain: 0.5,
            herg_gain: 0.001,
        }
    }
}

/// A patient's genomic inputs as text.
#[derive(Debug, Clone, Deserialize)]
pub struct PatientInput {
    pub id: String,
    /// VCF text. Variants must carry `GENE`, and may carry `FUNC` and `COPIES`.
    pub vcf: String,
    /// FASTA text for the reference sequence used to check REF alleles.
    pub fasta: String,
}

/// Everything the pipeline needs for one hypothesis.
#[derive(Debug, Clone, Deserialize)]
pub struct HypothesisRequest {
    pub hypothesis: Hypothesis,
    pub patient: PatientInput,
    /// Turtle ontology documents. Their axioms are the biological rules used.
    pub ontology: Vec<String>,
    /// If both are given, the pipeline requires a causal path from exposure to outcome.
    #[serde(default)]
    pub exposure: Option<String>,
    #[serde(default)]
    pub outcome: Option<String>,
    /// Pharmacology for this candidate. Omit to use the synthetic defaults.
    #[serde(default)]
    pub pharmacology: PharmacologyProfile,
}

/// Summary of the molecule and sequence the AI submitted.
#[derive(Debug, Clone, Serialize)]
pub struct CandidateSummary {
    pub heavy_atoms: usize,
    pub elements: BTreeMap<String, usize>,
    pub ring_count: usize,
    pub sequence_length: Option<usize>,
    pub dose_interval: Interval,
}

/// Causal summary, present when exposure and outcome were requested.
#[derive(Debug, Clone, Serialize)]
pub struct CausalSummary {
    pub exposure: String,
    pub outcome: String,
    pub confounders: Vec<String>,
}

/// The proof result, tagged for JSON consumers.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "verdict", rename_all = "snake_case")]
pub enum Outcome {
    Proven { certificate: ProofCertificate },
    Refuted { counterexample: CounterexampleTrace },
}

#[derive(Debug, Clone, Serialize)]
pub struct HypothesisResult {
    pub candidate: CandidateSummary,
    pub state_machine: TwinStateMachine,
    /// The metabolite whose clearance depends on the patient's genotype.
    pub metabolite: String,
    /// Enzyme activity from the twin, used as the model's clearance scale.
    pub activity: f64,
    pub causal: Option<CausalSummary>,
    pub theorem: String,
    /// The pharmacology the model was built from, so results are reproducible.
    pub pharmacology: PharmacologyProfile,
    pub outcome: Outcome,
}

/// Run the whole pipeline. Errors are user-facing messages (bad input or no
/// usable model), not internal faults.
pub fn run_hypothesis(
    request: &HypothesisRequest,
    signing_seed: Option<&[u8]>,
) -> Result<HypothesisResult, String> {
    // 1. Bridge: validate the AI hypothesis.
    let input = map_hypothesis(&request.hypothesis).map_err(|e| e.to_string())?;
    let candidate = CandidateSummary {
        heavy_atoms: input.molecule.heavy_atom_count(),
        elements: input.molecule.element_counts(),
        ring_count: input.molecule.ring_count(),
        sequence_length: input.target_sequence.as_ref().map(|s| s.len()),
        dose_interval: input.dose,
    };

    // 2. Ontology: axioms from every document.
    let store = OntologyStore::new().map_err(|e| e.to_string())?;
    for (i, doc) in request.ontology.iter().enumerate() {
        store
            .load_turtle(doc.as_bytes())
            .map_err(|e| format!("ontology document {}: {e}", i + 1))?;
    }
    let axioms = store.axioms().map_err(|e| e.to_string())?;

    // 3. Twin: patient variants, checked against the reference, compiled to a state machine.
    let variants = parse_vcf(Cursor::new(&request.patient.vcf)).map_err(|e| e.to_string())?;
    let genome = ReferenceGenome::from_fasta(Cursor::new(&request.patient.fasta))
        .map_err(|e| e.to_string())?;
    genome.validate(&variants).map_err(|e| e.to_string())?;
    let patient = PatientProfile {
        id: request.patient.id.clone(),
        variants,
    };
    let state_machine = compile(&patient, &axioms);

    // 4. Causal gate: the outcome must be causally downstream of the exposure.
    let causal = match (&request.exposure, &request.outcome) {
        (Some(exposure), Some(outcome)) => {
            let graph = CausalGraph::from_axioms(&axioms).map_err(|e| e.to_string())?;
            let report = graph
                .confounding(exposure, outcome)
                .map_err(|e| e.to_string())?;
            if !report.causal_path_exists {
                return Err(format!(
                    "no causal path from {exposure} to {outcome}; the mechanism is not supported by the ontology"
                ));
            }
            Some(CausalSummary {
                exposure: exposure.clone(),
                outcome: outcome.clone(),
                confounders: report.confounders.into_iter().collect(),
            })
        }
        _ => None,
    };

    // 5. Prover: the metabolite cleared by a genotyped enzyme sets the model.
    let link = state_machine
        .transitions
        .iter()
        .find(|t| {
            t.relation == Relation::Metabolizes && state_machine.parameters.contains_key(&t.subject)
        })
        .ok_or_else(|| {
            "no Metabolizes axiom links a genotyped gene to a metabolite; cannot build the model"
                .to_string()
        })?;
    let activity = link.rate_factor;
    let pharm = &request.pharmacology;
    let model = LinearModel {
        horizon: pharm.horizon,
        elimination: pharm.elimination,
        clearance: pharm.clearance,
        activity,
        conversion: pharm.conversion,
        efficacy_gain: pharm.efficacy_gain,
        herg_gain: pharm.herg_gain,
        dose: input.dose,
        initial_metabolite: Interval::new(0.0, 0.0).map_err(|e| e.to_string())?,
    };
    let theorem = Theorem::spec_default();
    let verdict = prove_linear(&model, &theorem, signing_seed).map_err(|e| e.to_string())?;
    let outcome = match verdict {
        Verdict::Proven(certificate) => Outcome::Proven { certificate },
        Verdict::Refuted(counterexample) => Outcome::Refuted { counterexample },
    };

    Ok(HypothesisResult {
        candidate,
        metabolite: link.object.clone(),
        activity,
        causal,
        theorem: theorem.to_string(),
        pharmacology: pharm.clone(),
        state_machine,
        outcome,
    })
}
