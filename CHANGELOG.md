# Changelog

All notable changes to tpt-vita are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Cargo workspace with seven crates: `tpt-vita-core`, `tpt-vita-ontology`,
  `tpt-vita-twin`, `tpt-vita-prover`, `tpt-vita-causal`, `tpt-vita-bridge`,
  `tpt-vita-runtime`.
- `tpt-vita-core`: biological entities, axioms, proof certificates,
  counterexample traces, shared error type.
- `tpt-vita-ontology`: loads Turtle ontologies into an in-memory oxigraph
  store, maps predicates to axioms, runs SPARQL SELECT queries.
- `tpt-vita-twin`: parses VCF and FASTA (noodles), checks REF alleles against
  the reference, derives metabolizer phenotypes, and compiles a patient state
  machine by instantiating axioms.
- `tpt-vita-prover`: SMT encoding of a linear metabolism model solved by Z3.
  Proofs carry a SHA-256 model digest and can be signed with Ed25519.
  Counterexamples are replayed into trace steps. A pure-Rust bounded
  reachability checker for discrete-time Markov chains replaces Storm.
- `tpt-vita-causal`: causal DAG from axioms, `do(X)` intervention, and
  confounder detection.
- `tpt-vita-bridge`: SMILES parser (organic subset, brackets, rings,
  branches), amino acid sequence validation, dosage parsing, and mapping of a
  hypothesis onto prover inputs.
- `tpt-vita-runtime`: `tpt-vita` CLI (`ontology load`, `twin compile`,
  `hypothesis check`, `serve`) and an HTTP JSON API (`POST /v1/hypotheses`).
- Licence policy: `deny.toml`, `docs/LICENSING.md`, `LICENSE-MIT`,
  `LICENSE-APACHE`, CI job running `cargo deny check`.

### Changed

- Design: Storm removed (listed as BSD-3, believed to be GPL-3.0; not
  confirmed). Replaced by a pure-Rust bounded Markov-chain checker.
- Design: gRPC replaced by HTTP + JSON. `tonic` pulls in Apache-2.0-only
  `prost`, and `axum` pulls in Apache-2.0-only `sync_wrapper`, so the server is
  built on `hyper` 1.x.
- Design: `candle-core` dropped from `tpt-vita-bridge`. Its tree includes
  Apache-2.0-only crates (`safetensors`, `tokenizers`).
- Design: `petgraph` 0.7 is used instead of 0.8, to avoid the Zlib-licensed
  `foldhash` 0.1.
- Design: `ed25519-dalek` 3.x is used. 2.x depends on `curve25519-dalek` 4.x,
  which has RUSTSEC-2026-0620.
- Design: oxigraph is used with `default-features = false`, so RocksDB is not
  built.

### Security

- Ignored advisories RUSTSEC-2026-0194 and RUSTSEC-2026-0195 (quick-xml,
  reached only through oxigraph's RDF/XML parser). Reasons and exit conditions
  are in `docs/LICENSING.md`.

### Known limitations

- The metabolism model is a linear toy model with synthetic constants. Results
  are for test models only and are not clinical evidence.
- Ontology and patient fixtures are synthetic. The Turtle ontology fixtures
  are not extracts of the Gene Ontology or Reactome.
- Running the prover needs the Z3 library at build and run time. See the
  README.
