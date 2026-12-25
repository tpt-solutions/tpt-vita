use thiserror::Error;

/// Errors raised while loading an ontology or querying it.
#[derive(Debug, Error)]
pub enum OntologyError {
    #[error("failed to parse RDF: {0}")]
    Parse(String),

    #[error("ontology storage error: {0}")]
    Storage(String),

    #[error("SPARQL error: {0}")]
    Sparql(String),

    #[error("only SELECT queries are supported by OntologyStore::query")]
    UnsupportedQuery,

    #[error("invalid IRI: {0}")]
    InvalidIri(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
