use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CausalError {
    #[error("adding {cause} -> {effect} would create a cycle; causal graphs must be acyclic")]
    Cycle { cause: String, effect: String },

    #[error("unknown variable: {0}")]
    UnknownVariable(String),
}
