use thiserror::Error;

/// Errors shared across the tpt-vita crates.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    #[error("invalid entity identifier: {0:?}")]
    InvalidIdentifier(String),

    #[error("unknown entity referenced by axiom: {0}")]
    UnknownEntity(String),

    #[error("malformed input: {0}")]
    Malformed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_display_their_context() {
        let e = CoreError::UnknownEntity("KinaseA".into());
        assert_eq!(e.to_string(), "unknown entity referenced by axiom: KinaseA");
    }
}
