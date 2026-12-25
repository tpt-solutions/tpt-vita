use thiserror::Error;

/// Errors raised while parsing patient data or compiling a twin.
#[derive(Debug, Error)]
pub enum TwinError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("VCF record {line}: {message}")]
    Vcf { line: usize, message: String },

    #[error("FASTA: {0}")]
    Fasta(String),

    #[error(
        "variant {chrom}:{pos} REF {reference:?} does not match the reference sequence ({found:?})"
    )]
    ReferenceMismatch {
        chrom: String,
        pos: usize,
        reference: String,
        found: String,
    },

    #[error("variant references unknown chromosome or contig: {0}")]
    UnknownContig(String),
}
