use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CausalError {
    #[error("adding {cause} -> {effect} would create a cycle; causal graphs must be acyclic")]
    Cycle { cause: String, effect: String },

    #[error("unknown variable: {0}")]
    UnknownVariable(String),

    #[error(
        "variable {0} appears in more than one of the query sets (X, Y, Z, W must be disjoint)"
    )]
    OverlappingSets(String),
}
