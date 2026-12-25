use std::collections::BTreeMap;
use std::io::BufRead;

use crate::error::TwinError;
use crate::patient::Variant;

/// Reference sequences keyed by contig name, read from FASTA.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReferenceGenome {
    contigs: BTreeMap<String, Vec<u8>>,
}

impl ReferenceGenome {
    /// Parse a FASTA file. Sequence bases are upper-cased.
    pub fn from_fasta(reader: impl BufRead) -> Result<Self, TwinError> {
        let mut reader = noodles_fasta::io::Reader::new(reader);
        let mut contigs = BTreeMap::new();
        for result in reader.records() {
            let record = result.map_err(|e| TwinError::Fasta(e.to_string()))?;
            let name = String::from_utf8_lossy(record.name()).into_owned();
            let sequence: Vec<u8> = record
                .sequence()
                .as_ref()
                .iter()
                .map(|b| b.to_ascii_uppercase())
                .collect();
            contigs.insert(name, sequence);
        }
        Ok(ReferenceGenome { contigs })
    }

    /// Sequence length of a contig, if present.
    pub fn contig_len(&self, name: &str) -> Option<usize> {
        self.contigs.get(name).map(Vec::len)
    }

    /// Check that every variant's REF allele matches the reference sequence.
    pub fn validate(&self, variants: &[Variant]) -> Result<(), TwinError> {
        for v in variants {
            let seq = self
                .contigs
                .get(&v.chrom)
                .ok_or_else(|| TwinError::UnknownContig(v.chrom.clone()))?;
            let reference = v.reference.to_ascii_uppercase();
            let start = v
                .pos
                .checked_sub(1)
                .ok_or_else(|| TwinError::ReferenceMismatch {
                    chrom: v.chrom.clone(),
                    pos: v.pos,
                    reference: reference.clone(),
                    found: String::new(),
                })?;
            let end = start + reference.len();
            let found = seq.get(start..end).unwrap_or(&[]);
            if found != reference.as_bytes() {
                return Err(TwinError::ReferenceMismatch {
                    chrom: v.chrom.clone(),
                    pos: v.pos,
                    reference: v.reference.clone(),
                    found: String::from_utf8_lossy(found).into_owned(),
                });
            }
        }
        Ok(())
    }
}
