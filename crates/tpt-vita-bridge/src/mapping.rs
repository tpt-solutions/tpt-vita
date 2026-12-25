//! Map a validated AI hypothesis onto the prover's input types.

use serde::{Deserialize, Serialize};
use tpt_vita_prover::Interval;

use crate::dosage::parse_dosage;
use crate::error::BridgeError;
use crate::sequence::ProteinSequence;
use crate::smiles::MolecularGraph;

/// A candidate intervention as an AI model submits it. Raw text, not yet validated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hypothesis {
    pub smiles: String,
    #[serde(default)]
    pub sequence: Option<String>,
    /// Dosage text, e.g. `"0.9, 1.1"`. Its range becomes the prover's dose interval.
    pub dosage: String,
}

/// The validated inputs the prover needs for one hypothesis.
#[derive(Debug, Clone, PartialEq)]
pub struct ProverInput {
    pub molecule: MolecularGraph,
    pub target_sequence: Option<ProteinSequence>,
    /// Range of doses the regimen may use, from the dosage vector.
    pub dose: Interval,
}

/// Validate every part of a hypothesis and map it to prover inputs.
///
/// The molecule and sequence are checked for well-formedness only. Their
/// pharmacological effect (efficacy and toxicity gains) is not computed here;
/// the caller supplies those as part of the pharmacology model.
pub fn map_hypothesis(hypothesis: &Hypothesis) -> Result<ProverInput, BridgeError> {
    let molecule = MolecularGraph::parse(&hypothesis.smiles)?;
    let target_sequence = hypothesis
        .sequence
        .as_deref()
        .map(ProteinSequence::parse)
        .transpose()?;
    let doses = parse_dosage(&hypothesis.dosage)?;
    let lo = doses.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = doses.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    Ok(ProverInput {
        molecule,
        target_sequence,
        dose: Interval::new(lo, hi)?,
    })
}
