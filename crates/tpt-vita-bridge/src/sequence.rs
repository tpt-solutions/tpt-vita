//! Amino acid sequences in one-letter code.

use std::fmt;

use crate::error::BridgeError;

/// The 20 standard amino acids, one-letter code.
const STANDARD: &str = "ACDEFGHIKLMNPQRSTVWY";

/// A validated protein sequence in one-letter code, upper-cased.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProteinSequence {
    residues: String,
}

impl ProteinSequence {
    /// Parse and validate a sequence. Whitespace is ignored; case is folded.
    /// Any character outside the 20 standard residues is an error.
    pub fn parse(input: &str) -> Result<Self, BridgeError> {
        let mut residues = String::new();
        for (position, c) in input.chars().filter(|c| !c.is_whitespace()).enumerate() {
            let upper = c.to_ascii_uppercase();
            if !STANDARD.contains(upper) {
                return Err(BridgeError::InvalidResidue {
                    position,
                    residue: c,
                });
            }
            residues.push(upper);
        }
        if residues.is_empty() {
            return Err(BridgeError::EmptySequence);
        }
        Ok(ProteinSequence { residues })
    }

    pub fn len(&self) -> usize {
        self.residues.len()
    }

    pub fn is_empty(&self) -> bool {
        self.residues.is_empty()
    }

    pub fn as_str(&self) -> &str {
        &self.residues
    }

    /// Count of each residue type, in alphabetical order.
    pub fn composition(&self) -> Vec<(char, usize)> {
        STANDARD
            .chars()
            .filter_map(|aa| {
                let n = self.residues.chars().filter(|&c| c == aa).count();
                (n > 0).then_some((aa, n))
            })
            .collect()
    }
}

impl fmt::Display for ProteinSequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.residues)
    }
}
