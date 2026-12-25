# tpt-vita

Formal verification for personalized medicine. tpt-vita checks whether a
candidate intervention (for example a drug proposed by a generative AI model)
meets a safety and efficacy theorem, for a given patient's genotype and a set
of biological rules.

> **Research use only.** tpt-vita is not a medical device. Its models are
> synthetic. Do not use its output for clinical decisions. See
> [docs/LICENSING.md](docs/LICENSING.md) and [spec.txt](spec.txt).

## What it does

1. **Bridge**: validates the AI hypothesis (SMILES, protein sequence, dosage).
2. **Ontology**: loads Turtle ontologies and turns their relations into axioms
   such as `Metabolizes(CYP2D6, MetaboliteY)`.
3. **Twin**: reads the patient's VCF, checks alleles against the reference FASTA,
   derives metabolizer phenotypes, and compiles a patient state machine.
4. **Causal gate**: optionally requires a causal path from exposure to outcome.
5. **Prover**: checks `Efficacy > 0.85 AND Toxicity < 0.01` with Z3. It returns
   a proof certificate, or a counterexample trace that can be sent back to
   the AI to redesign the candidate.

## Layout

| Crate | Role |
|---|---|
| `tpt-vita-core` | Shared types: entities, axioms, certificates, traces |
| `tpt-vita-ontology` | RDF/Turtle loading, axiom mapping, SPARQL (oxigraph) |
| `tpt-vita-twin` | VCF/FASTA parsing, phenotypes, state machine (noodles) |
| `tpt-vita-prover` | Z3 linear-model checker, Markov-chain checker, signing |
| `tpt-vita-causal` | Causal DAG, `do(X)`, confounders (petgraph) |
| `tpt-vita-bridge` | SMILES, sequence and dosage parsing |
| `tpt-vita-runtime` | `tpt-vita` CLI and HTTP API; the end-to-end pipeline |

## Build

Requirements:

- Rust 1.88 or newer (the `z3` crate sets this minimum).
- The Z3 SMT solver library, version 4.x or 5.x, with its header and import
  library. The prover links it dynamically.
- `cargo-deny`, if you want to run the licence checks.

### Windows

The build looks for Z3 through `Z3_LIBRARY_PATH_OVERRIDE`. Point it at the
folder that contains `libz3.lib`. At run time, `libz3.dll` must be on `PATH`.

```powershell
$env:Z3_LIBRARY_PATH_OVERRIDE = "C:\path\to\z3\bin"
$env:PATH = "C:\path\to\z3\bin;$env:PATH"
cargo build --workspace
cargo test --workspace
```

### Linux

```sh
sudo apt-get install -y libz3-dev
cargo test --workspace
```

### Licence and advisory checks

```sh
cargo install cargo-deny --locked
cargo deny check
```

## Usage

Synthetic fixtures are in `crates/*/fixtures/`.

Load an ontology and print its axioms:

```sh
tpt-vita ontology load --file crates/tpt-vita-ontology/fixtures/go_sample.ttl
```

Compile a patient into a state machine:

```sh
tpt-vita twin compile \
  --vcf crates/tpt-vita-twin/fixtures/patient_x.vcf \
  --fasta crates/tpt-vita-twin/fixtures/reference.fa \
  --ontology crates/tpt-vita-ontology/fixtures/go_sample.ttl \
  --patient-id PatientX
```

Check a hypothesis against a patient. Add `--format json` for JSON output, and
`--signing-key FILE` to sign a proof with a 32-byte Ed25519 seed:

```sh
tpt-vita hypothesis check \
  --smiles "CC(=O)Oc1ccccc1C(=O)O" \
  --dosage "0.9, 1.1" \
  --vcf crates/tpt-vita-twin/fixtures/patient_x.vcf \
  --fasta crates/tpt-vita-twin/fixtures/reference.fa \
  --ontology crates/tpt-vita-ontology/fixtures/go_sample.ttl \
  --exposure CYP2D6 --outcome MetaboliteY
```

With the synthetic poor-metabolizer patient (`patient_x.vcf`), the dose range
above produces a counterexample. The normal-metabolizer patient
(`patient_normal.vcf`) gets a proof.

Run the HTTP API:

```sh
tpt-vita serve --addr 127.0.0.1:8080
curl -s http://127.0.0.1:8080/healthz
```

`POST /v1/hypotheses` accepts a JSON body with `hypothesis`, `patient`
(`id`, `vcf`, `fasta` as text), `ontology` (Turtle documents as text), and
optional `exposure` and `outcome`. The response is the pipeline result, with
`outcome.verdict` set to `proven` or `refuted`. Invalid input gives status 422
with `{"error": "..."}`.

## Status

See [todo.md](todo.md) for the plan and what is done. The default pharmacology
values (`PharmacologyProfile` in `crates/tpt-vita-runtime/src/pipeline.rs`) are
placeholders, not measured pharmacology. Each request can override them with a
`pharmacology` object, and the CLI accepts `--pharmacology FILE`. Toxicity in the
model is hERG blockade caused by metabolite Y.

## Licence

Dual-licensed under MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE). Dependency policy: [docs/LICENSING.md](docs/LICENSING.md).
