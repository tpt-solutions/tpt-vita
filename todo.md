# tpt-vita TODO

Owner: TPT Solutions
Source spec: [spec.txt](spec.txt) (v0.5.0)

## Decisions so far

- [x] Own license: dual **MIT OR Apache-2.0** (ship `LICENSE-MIT` and `LICENSE-APACHE`)
- [x] Dependency rule: MIT, BSD, ISC, Unlicense, or dual-licensed with MIT elected. No Apache-2.0-only crate anywhere in the transitive tree. No copyleft (GPL, LGPL, AGPL, MPL).
- [x] Storm is removed. The spec lists it as BSD-3, but I believe it is GPL-3.0 (not confirmed). Probabilistic checking is a pure-Rust bounded checker we wrote ourselves (`tpt-vita-prover/src/dtmc.rs`).
- [x] API layer is HTTP + JSON, not gRPC. tonic pulls in prost, which is Apache-2.0 only.
- [x] MVP = core + ontology + twin, with a minimal CLI.
- [x] No research-only or clinical disclaimer yet. Revisit before any clinical use. (The README and SECURITY.md state research-use only.)
- [x] Allow `Unicode-3.0` and `Unicode-DFS-2016` (permissive, notice-only). Added to the spec's allow-list.
- [x] axum rejected: its `sync_wrapper` is Apache-2.0 only. The HTTP server uses hyper 1.x directly (found while running cargo-deny).
- [x] candle-core rejected: its tree includes Apache-2.0-only crates (`safetensors`, `tokenizers`) and Zlib (`foldhash`) in every version checked (0.8.4, 0.9.2, 0.11.1). The bridge has no tensor dependency now.
- [x] petgraph 0.7 is used, not 0.8: 0.8 pulls `foldhash` 0.1 (Zlib).
- [x] ed25519-dalek 3.x is used: 2.x uses curve25519-dalek 4.x, which has RUSTSEC-2026-0620.
- [x] oxigraph is used with `default-features = false`. The default RocksDB feature brings in GPL-2.0-or-Apache-2.0 and Apache-only `clang-sys`. oxigraph 0.5 was rejected: `ryu-js` is `Apache-2.0 OR BSL-1.0`.
- [x] Advisory exceptions: RUSTSEC-2026-0194 and RUSTSEC-2026-0195 (quick-xml via oxigraph's RDF/XML parser, which tpt-vita never calls). Recorded in `deny.toml` and `docs/LICENSING.md`. **Needs your sign-off**, because it is a risk acceptance. Removal condition: oxigraph moves to quick-xml >= 0.41.

## Phase 0: Setup

- [x] Run `git init` in `c:\Programming\tpt-vita` (already a git repo, origin `github.com/tpt-solutions/tpt-vita`; nothing to init)
- [x] Check Rust toolchain on Windows (`rustup`, `cargo --version`) (cargo 1.97.1, MSVC host)
- [x] Install `cargo-deny` (0.20.2, already installed)
- [x] Create workspace root `Cargo.toml` with `workspace.package` license = `"MIT OR Apache-2.0"` (copyright lives in the LICENSE files, since cargo rejects a `copyright` key)
- [x] Add `LICENSE-MIT` and `LICENSE-APACHE`
- [x] Add `README.md` (research-use status, build steps)
- [x] Add `.gitignore` (`target/`) (already present; no change needed)

## Phase 1: License enforcement

- [x] Add `deny.toml` with allow-list: MIT, BSD-2-Clause, BSD-3-Clause, ISC, Unlicense (+ Unicode, see Decisions)
- [x] Allow `Unicode-3.0` and `Unicode-DFS-2016` (decided; see Decisions)
- [x] Ban GPL, LGPL, AGPL, MPL (enforced by the allow-list. cargo-deny v2 has no separate deny list.)
- [x] Ban Apache-2.0-only (dual `X OR Apache-2.0` is OK when MIT is available)
- [x] Run `cargo deny check licenses` and record the result (passes; see `docs/LICENSING.md`)
- [x] Add `docs/LICENSING.md` with the policy, the decisions above, and the list of elected-MIT dependencies
- [x] Add a CI job that fails on license violations (`.github/workflows/ci.yml`, `licenses` job). **Not run yet: the workflow has only been written, not executed on GitHub.**

## Phase 2: tpt-vita-core (MVP)

- [x] Define `BioEntity`, `Gene`, `Protein`, `Metabolite`
- [x] Define `Axiom`, `ProofCertificate`, `CounterexampleTrace` (types only, no logic yet)
- [x] Add error types with `thiserror`
- [x] Add `serde` derives
- [x] Unit tests for all types

## Phase 3: tpt-vita-ontology (MVP)

- [x] Verify `oxigraph` and its full transitive tree passes `cargo deny` (passes with `default-features = false` and the two advisory exceptions above)
- [x] Load a small Gene Ontology OWL/RDF fixture (**synthetic Turtle**, `fixtures/go_sample.ttl`. It is not an extract of the Gene Ontology, and it is Turtle, not OWL/XML.)
- [x] Load a small Reactome fixture (**synthetic Turtle**, `fixtures/reactome_sample.ttl`; not a Reactome extract)
- [x] Map triples to `Axiom` (e.g., `Inhibits(KinaseA, PathwayB)`)
- [x] Add a SPARQL query helper
- [x] Tests against the fixtures

## Phase 4: tpt-vita-twin (MVP)

- [x] Verify each `noodles` sub-crate you use is MIT, or elected MIT (`noodles-vcf` 0.74, `noodles-fasta` 0.49, and their transitive `noodles-core`, `noodles-bgzf`, `noodles-csi`, `noodles-tabix`: all MIT)
- [x] Parse VCF and FASTA
- [x] Define the patient model (e.g., `PatientX.CYP2D6 = PoorMetabolizer`) (the phenotype is derived from loss-of-function copies, a simplified synthetic rule)
- [x] Compile patient data into a state machine
- [x] Instantiate ontology axioms with patient parameters
- [x] Use synthetic fixture data only. No real patient data in the repo.

## Phase 5: tpt-vita-runtime CLI (MVP)

- [x] Add a `clap` CLI with `ontology load` and `twin compile` subcommands
- [x] Output the state machine as text and as JSON
- [x] End-to-end test: fixture in, state machine out

## Later phases (not MVP)

### tpt-vita-prover

- [x] Add the `z3` crate (MIT) and check its build on Windows (builds and links against an installed Z3. It needs `Z3_LIBRARY_PATH_OVERRIDE` at build time and `libz3.dll` on `PATH` at run time. See README.)
- [x] Encode state machines as SMT formulas (the twin's rate factors set a linear discrete-time model, which Z3 solves in linear real arithmetic. The full twin state machine is not encoded directly.)
- [x] Write the bounded Markov-chain checker in pure Rust (replaces Storm) (`dtmc.rs`: bounded reachability by value iteration, tested against a closed form)
- [x] Check the theorem `Efficacy > 0.85 AND Toxicity < 0.01` on the test models (normal metabolizer: proven; poor metabolizer: refuted. Checked against an independent Python simulation.)
- [x] Return `ProofCertificate` on success
- [x] Return `CounterexampleTrace` on failure (e.g., CYP2D6 accumulation and hERG blockade) (each trace step reports the metabolite Y level and the hERG blockade it causes; toxicity is hERG blockade)
- [x] Choose a signing crate for `ProofCertificate`. **ed25519-dalek 3.x** (BSD-3-Clause, verified by cargo-deny)

### tpt-vita-causal

- [x] Use `petgraph` (elected MIT). Version 0.7, not 0.8 (see Decisions)
- [x] Implement a causal graph type
- [x] Implement do-calculus interventions (`do(X)` graph surgery, d-separation, and do-calculus rules 1-3 as graph conditions in `calculus.rs`, with tests. The rules say when a query can be rewritten, but the crate does not estimate probabilities from data.)
- [x] Check for confounding variables (common causes of exposure and outcome, not descendants of the exposure)

### tpt-vita-bridge

- [x] Verify `candle-core` tree passes `cargo deny` (**FAILED**. Apache-2.0-only `safetensors` and `tokenizers`, Zlib `foldhash`. Removed. See Decisions.)
- [x] Parse SMILES strings into molecular graphs (organic subset, bracket atoms, branches, ring closures, `.`. Stereochemistry is parsed and ignored.)
- [x] Parse amino acid sequences (20 standard residues, one-letter code)
- [x] Parse dosage vectors
- [x] Map AI outputs to prover input types (the dosage range becomes the dose interval. Each hypothesis carries its own `pharmacology` profile, which sets the gains. The molecule and sequence are validated and reported but do not yet determine the gains; that needs a validated structure-activity model.)

### HTTP API (replaces gRPC)

- [x] Choose an HTTP stack and check its tree passes `cargo deny`: **hyper 1.x** (MIT). axum was rejected (see Decisions).
- [x] Define JSON request and response schemas (`HypothesisRequest`, `HypothesisResult`, serde-derived; documented in README)
- [x] Add an endpoint that accepts a hypothesis and returns a proof or counterexample (`POST /v1/hypotheses`, plus `GET /healthz`)

## Cross-cutting

- [x] Update `spec.txt` to match these decisions (Storm and gRPC removed; candle-core and axum rejections noted; version 0.5.0)
- [x] Add a changelog (`CHANGELOG.md`)
- [x] Add a security policy and contact (`SECURITY.md`). **The contact address is a placeholder. Set it before publishing.**
- [ ] Review again before any clinical or regulated use (IVD/SaMD status). Not started, and it should not be until the model is replaced with validated pharmacology.

## Open questions

- [x] Which signing crate for `ProofCertificate`? (Prover phase) Answered: ed25519-dalek 3.x.
- [ ] Clinical disclaimer and regulatory status: deferred, per your answer
- [ ] Accept the two quick-xml advisory exceptions in `deny.toml`? (Currently accepted, pending your confirmation.)
- [ ] Replace the placeholder pharmacology defaults with values from a cited source. The defaults in `PharmacologyProfile` are still placeholders. Callers can now override them per request (`pharmacology` field, or `--pharmacology` on the CLI).
- [ ] Choose the source for real Gene Ontology and Reactome extracts. GO is CC BY 4.0, so attribution and a licence note are needed for any fixture taken from it.
- [ ] Choose how the molecule should determine efficacy and toxicity (a validated structure-activity model). Until then the bridge validates the molecule but does not affect the gains.
- [ ] Set the security contact in `SECURITY.md`.
- [ ] Commit the work. Nothing has been committed; the tree is in the working directory.
