use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum BridgeError {
    #[error("SMILES error at position {position}: {message}")]
    Smiles { position: usize, message: String },

    #[error("invalid amino acid {residue:?} at position {position}")]
    InvalidResidue { position: usize, residue: char },

    #[error("protein sequence is empty")]
    EmptySequence,

    #[error("dosage value {value:?} is not a finite non-negative number")]
    InvalidDosage { value: String },

    #[error("dosage vector is empty")]
    EmptyDosage,

    #[error("tensor error: {0}")]
    Tensor(String),

    #[error(transparent)]
    Prover(#[from] tpt_vita_prover::ProverError),
}
