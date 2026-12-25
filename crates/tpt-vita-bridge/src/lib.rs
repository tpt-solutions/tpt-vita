//! SynthBridge: the boundary between AI-generated hypotheses and the prover.
//!
//! An AI model submits a candidate drug as a SMILES string, a protein sequence
//! and a dosage vector. This crate parses and validates each part, then maps the
//! result onto the prover's input types. Everything here is pure parsing and
//! validation; no inference is done in this crate.

mod dosage;
mod error;
mod mapping;
mod sequence;
mod smiles;

pub use dosage::parse_dosage;
pub use error::BridgeError;
pub use mapping::{map_hypothesis, Hypothesis, ProverInput};
pub use sequence::ProteinSequence;
pub use smiles::{Atom, Bond, BondOrder, MolecularGraph};
