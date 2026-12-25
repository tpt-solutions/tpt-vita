use std::collections::BTreeMap;
use std::fmt;
use std::io::BufRead;

use noodles_vcf::variant::record_buf::info::field::Value;
use serde::{Deserialize, Serialize};

use crate::error::TwinError;

/// Whether a variant removes gene function.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VariantFunction {
    LossOfFunction,
    Normal,
}

/// One variant carried by the patient, read from a VCF record.
///
/// `copies` is the number of copies of the variant allele the patient carries
/// (0, 1 or 2). It is read from the synthetic `COPIES` INFO field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variant {
    pub chrom: String,
    pub pos: usize,
    pub reference: String,
    pub alternate: String,
    pub gene: String,
    pub function: VariantFunction,
    pub copies: u8,
}

/// Metabolizer phenotype for a gene, derived from loss-of-function copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MetabolizerStatus {
    NormalMetabolizer,
    IntermediateMetabolizer,
    PoorMetabolizer,
}

impl MetabolizerStatus {
    /// Relative enzyme activity used to scale rates in the twin model.
    pub fn activity(self) -> f64 {
        match self {
            MetabolizerStatus::NormalMetabolizer => 1.0,
            MetabolizerStatus::IntermediateMetabolizer => 0.5,
            MetabolizerStatus::PoorMetabolizer => 0.1,
        }
    }

    /// Classify by the number of loss-of-function copies (0, 1, or 2+).
    pub fn from_lof_copies(copies: u32) -> Self {
        match copies {
            0 => MetabolizerStatus::NormalMetabolizer,
            1 => MetabolizerStatus::IntermediateMetabolizer,
            _ => MetabolizerStatus::PoorMetabolizer,
        }
    }
}

impl fmt::Display for MetabolizerStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            MetabolizerStatus::NormalMetabolizer => "NormalMetabolizer",
            MetabolizerStatus::IntermediateMetabolizer => "IntermediateMetabolizer",
            MetabolizerStatus::PoorMetabolizer => "PoorMetabolizer",
        };
        f.write_str(name)
    }
}

/// A patient's genomic data, reduced to what the twin model needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatientProfile {
    pub id: String,
    pub variants: Vec<Variant>,
}

impl PatientProfile {
    /// Phenotype per gene, from the loss-of-function copies in `variants`.
    pub fn phenotypes(&self) -> BTreeMap<String, MetabolizerStatus> {
        let mut lof: BTreeMap<String, u32> = BTreeMap::new();
        for v in &self.variants {
            // Only loss-of-function variants count; the gene is still recorded.
            let entry = lof.entry(v.gene.clone()).or_insert(0);
            if v.function == VariantFunction::LossOfFunction {
                *entry += u32::from(v.copies);
            }
        }
        lof.into_iter()
            .map(|(gene, copies)| (gene, MetabolizerStatus::from_lof_copies(copies)))
            .collect()
    }
}

/// Parse a VCF file into variants.
///
/// Each record must have an INFO field `GENE`, an optional `FUNC` equal to
/// `LOF` for loss-of-function, and an optional `COPIES` integer (default 1).
pub fn parse_vcf(reader: impl BufRead) -> Result<Vec<Variant>, TwinError> {
    let mut reader = noodles_vcf::io::Reader::new(reader);
    let header = reader.read_header()?;
    let mut variants = Vec::new();

    for (index, result) in reader.record_bufs(&header).enumerate() {
        let line = index + 1; // 1-based record number, not a physical line
        let record = result?;

        let chrom = record.reference_sequence_name().to_string();
        let pos = record
            .variant_start()
            .map(usize::from)
            .ok_or_else(|| vcf_err(line, "missing POS"))?;
        let reference = record.reference_bases().to_string();
        let alternate = record
            .alternate_bases()
            .as_ref()
            .first()
            .cloned()
            .ok_or_else(|| vcf_err(line, "missing ALT"))?;

        let info = record.info();
        let gene = match info.get("GENE") {
            Some(Some(Value::String(s))) => s.to_string(),
            _ => return Err(vcf_err(line, "INFO GENE is required")),
        };
        let function = match info.get("FUNC") {
            Some(Some(Value::String(s))) if s == "LOF" => VariantFunction::LossOfFunction,
            _ => VariantFunction::Normal,
        };
        let copies = match info.get("COPIES") {
            Some(Some(Value::Integer(n))) if (0..=2).contains(n) => *n as u8,
            Some(Some(_)) => return Err(vcf_err(line, "INFO COPIES must be 0, 1 or 2")),
            _ => 1,
        };

        variants.push(Variant {
            chrom,
            pos,
            reference,
            alternate,
            gene,
            function,
            copies,
        });
    }
    Ok(variants)
}

fn vcf_err(line: usize, message: &str) -> TwinError {
    TwinError::Vcf {
        line,
        message: message.to_string(),
    }
}
