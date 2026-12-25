use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum ProverError {
    #[error("invalid interval [{lo}, {hi}]: lower bound must not exceed upper bound")]
    InvalidInterval { lo: f64, hi: f64 },

    #[error("value {0} is not finite or is too large to encode exactly")]
    NotRepresentable(f64),

    #[error("model must have horizon >= 1, got {0}")]
    InvalidHorizon(usize),

    #[error("value {0} is outside [0, 1]")]
    OutOfUnitRange(f64),

    #[error("SMT solver returned unknown: {0}")]
    SolverUnknown(String),

    #[error("solver produced no model for a satisfiable query")]
    MissingModel,

    #[error("transition matrix row {row} is not a probability distribution (sum {sum})")]
    NotStochastic { row: usize, sum: f64 },

    #[error("transition from state {from} points to unknown state {to}")]
    UnknownState { from: usize, to: usize },

    #[error("could not serialize model: {0}")]
    Serialization(String),

    #[error("signature is not valid hex of the expected length")]
    BadSignature,

    #[error("signing key must be 32 bytes")]
    BadKeyLength,
}
