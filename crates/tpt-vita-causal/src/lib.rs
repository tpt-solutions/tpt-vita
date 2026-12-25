//! Causal inference engine.
//!
//! Builds a causal DAG from axioms (subject causes object), applies Pearl's
//! intervention operator `do(X)` (graph surgery that removes the arrows into
//! `X`), and finds the common causes (confounders) of an exposure and an
//! outcome.
//!
//! This is the graph-level part of do-calculus. It does not estimate effect
//! sizes from data, and it does not implement the full rules 1-3 of
//! do-calculus. Those are left for later work.

mod error;
mod graph;

pub use error::CausalError;
pub use graph::{CausalGraph, ConfoundingReport};
