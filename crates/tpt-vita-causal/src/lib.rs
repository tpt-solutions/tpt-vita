//! Causal inference engine.
//!
//! Builds a causal DAG from axioms (subject causes object), applies Pearl's
//! intervention operator `do(X)` (graph surgery that removes the arrows into
//! `X`), and finds the common causes (confounders) of an exposure and an
//! outcome.
//!
//! Also provides d-separation and the three rules of do-calculus, as graph
//! conditions (see `calculus`). It does not estimate effect
//! sizes from data.

mod calculus;
mod error;
mod graph;

pub use error::CausalError;
pub use graph::{CausalGraph, ConfoundingReport};
