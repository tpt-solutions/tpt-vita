# tpt-vita TODO

Owner: TPT Solutions
Source spec: [spec.txt](spec.txt) (v0.4.0)

## Decisions so far

- [x] Own license: dual **MIT OR Apache-2.0** (ship `LICENSE-MIT` and `LICENSE-APACHE`)
- [x] Dependency rule: MIT, BSD, ISC, Unlicense, or dual-licensed with MIT elected. No Apache-2.0-only crate anywhere in the transitive tree. No copyleft (GPL, LGPL, AGPL, MPL).
- [x] Storm is removed. The spec lists it as BSD-3, but I believe it is GPL-3.0 (not confirmed). Probabilistic checking will be a pure-Rust bounded checker we write ourselves.
- [x] API layer is HTTP + JSON, not gRPC. tonic pulls in prost, which is Apache-2.0 only.
- [x] MVP = core + ontology + twin, with a minimal CLI.
- [x] No research-only or clinical disclaimer yet. Revisit before any clinical use.
- [x] Allow `Unicode-3.0` and `Unicode-DFS-2016` (permissive, notice-only). Added to the spec's allow-list.

## Phase 0: Setup

- [ ] Run `git init` in `c:\Programming\tpt-vita`
- [ ] Check Rust toolchain on Windows (`rustup`, `cargo --version`)
- [ ] Install `cargo-deny`
- [ ] Create workspace root `Cargo.toml` with `workspace.package` license = `"MIT OR Apache-2.0"` and copyright TPT Solutions
- [ ] Add `LICENSE-MIT` and `LICENSE-APACHE`
- [ ] Add `README.md` (research-use status, build steps)
- [ ] Add `.gitignore` (`target/`)

## Phase 1: License enforcement

- [ ] Add `deny.toml` with allow-list: MIT, BSD-2-Clause, BSD-3-Clause, ISC, Unlicense
- [x] Allow `Unicode-3.0` and `Unicode-DFS-2016` (decided; see Decisions)
- [ ] Ban GPL, LGPL, AGPL, MPL
- [ ] Ban Apache-2.0-only (dual `X OR Apache-2.0` is OK when MIT is available)
- [ ] Run `cargo deny check licenses` and record the result
- [ ] Add `docs/LICENSING.md` with the policy and the list of elected-MIT dependencies
- [ ] Add a CI job that fails on license violations

## Phase 2: tpt-vita-core (MVP)

- [ ] Define `BioEntity`, `Gene`, `Protein`, `Metabolite`
- [ ] Define `Axiom`, `ProofCertificate`, `CounterexampleTrace` (types only, no logic yet)
- [ ] Add error types with `thiserror`
- [ ] Add `serde` derives
- [ ] Unit tests for all types

## Phase 3: tpt-vita-ontology (MVP)

- [ ] Verify `oxigraph` and its full transitive tree passes `cargo deny`
- [ ] Load a small Gene Ontology OWL/RDF fixture
- [ ] Load a small Reactome fixture
- [ ] Map triples to `Axiom` (e.g., `Inhibits(KinaseA, PathwayB)`)
- [ ] Add a SPARQL query helper
- [ ] Tests against the fixtures

## Phase 4: tpt-vita-twin (MVP)

- [ ] Verify each `noodles` sub-crate you use is MIT, or elected MIT
- [ ] Parse VCF and FASTA
- [ ] Define the patient model (e.g., `PatientX.CYP2D6 = PoorMetabolizer`)
- [ ] Compile patient data into a state machine
- [ ] Instantiate ontology axioms with patient parameters
- [ ] Use synthetic fixture data only. No real patient data in the repo.

## Phase 5: tpt-vita-runtime CLI (MVP)

- [ ] Add a `clap` CLI with `ontology load` and `twin compile` subcommands
- [ ] Output the state machine as text and as JSON
- [ ] End-to-end test: fixture in, state machine out

## Later phases (not MVP)

### tpt-vita-prover

- [ ] Add the `z3` crate (MIT) and check its build on Windows
- [ ] Encode state machines as SMT formulas
- [ ] Write the bounded Markov-chain checker in pure Rust (replaces Storm)
- [ ] Check the theorem `Efficacy > 0.85 AND Toxicity < 0.01` on the test models
- [ ] Return `ProofCertificate` on success
- [ ] Return `CounterexampleTrace` on failure (e.g., CYP2D6 accumulation and hERG blockade)
- [ ] Choose a signing crate for `ProofCertificate`. Check it is not Apache-only (e.g., `ed25519-dalek` is BSD-3, to be verified)

### tpt-vita-causal

- [ ] Use `petgraph` (MIT OR Apache-2.0, elect MIT)
- [ ] Implement a causal graph type
- [ ] Implement do-calculus interventions
- [ ] Check for confounding variables

### tpt-vita-bridge

- [ ] Verify `candle-core` tree passes `cargo deny`
- [ ] Parse SMILES strings into molecular graphs
- [ ] Parse amino acid sequences
- [ ] Parse dosage vectors
- [ ] Map AI outputs to prover input types

### HTTP API (replaces gRPC)

- [ ] Choose an HTTP stack (e.g., `axum`, MIT) and check its tree passes `cargo deny`
- [ ] Define JSON request and response schemas
- [ ] Add an endpoint that accepts a hypothesis and returns a proof or counterexample

## Cross-cutting

- [ ] Update `spec.txt` to match these decisions (remove Storm, replace gRPC with HTTP+JSON)
- [ ] Add a changelog
- [ ] Add a security policy and contact (`SECURITY.md`)
- [ ] Review again before any clinical or regulated use (IVD/SaMD status)

## Open questions

- [ ] Which signing crate for `ProofCertificate`? (Prover phase)
- [ ] Clinical disclaimer and regulatory status: deferred, per your answer
