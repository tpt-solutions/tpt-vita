//! Orchestration for tpt-vita: hypothesis pipeline, HTTP server, and the CLI.
//!
//! The pipeline runs the crates in the order the design spec gives:
//! bridge (validate the AI hypothesis) -> ontology (axioms) -> twin (patient
//! state machine) -> causal (gate) -> prover (proof or counterexample).

pub mod pipeline;
pub mod server;
