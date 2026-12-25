//! Foundational data types for tpt-vita.
//!
//! This crate defines biological entities, logical axioms, proof results and
//! the error type shared across the workspace. It contains no solver or I/O
//! logic: those live in the other crates.

mod axiom;
mod entity;
mod error;
mod proof;

pub use axiom::{Axiom, EntityRef, Relation};
pub use entity::{BioEntity, Gene, Metabolite, Protein};
pub use error::CoreError;
pub use proof::{CounterexampleTrace, ProofCertificate, TraceStep};
