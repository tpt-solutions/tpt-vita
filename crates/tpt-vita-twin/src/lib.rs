//! TwinState engine: compiles a patient's genomic data into a state machine
//! by instantiating ontology axioms with the patient's phenotypes.
//!
//! Inputs are VCF (variants) and FASTA (reference sequence). Patient data in
//! this repository is synthetic; never commit real patient data.

mod compile;
mod error;
mod genome;
mod patient;

pub use compile::{compile, Transition, TwinStateMachine};
pub use error::TwinError;
pub use genome::ReferenceGenome;
pub use patient::{parse_vcf, MetabolizerStatus, PatientProfile, Variant, VariantFunction};
