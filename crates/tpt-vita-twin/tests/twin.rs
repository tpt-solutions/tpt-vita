use std::io::Cursor;

use tpt_vita_core::{Axiom, Relation};
use tpt_vita_twin::{
    compile, parse_vcf, MetabolizerStatus, PatientProfile, ReferenceGenome, TwinError,
    VariantFunction,
};

const VCF: &str = include_str!("../fixtures/patient_x.vcf");
const FASTA: &str = include_str!("../fixtures/reference.fa");

fn patient() -> PatientProfile {
    PatientProfile {
        id: "PatientX".into(),
        variants: parse_vcf(Cursor::new(VCF)).expect("fixture VCF parses"),
    }
}

#[test]
fn vcf_records_become_variants() {
    let variants = parse_vcf(Cursor::new(VCF)).unwrap();
    assert_eq!(variants.len(), 3);
    let first = &variants[0];
    assert_eq!(first.chrom, "chr_synthetic");
    assert_eq!(first.pos, 5);
    assert_eq!(first.reference, "A");
    assert_eq!(first.alternate, "G");
    assert_eq!(first.gene, "CYP2D6");
    assert_eq!(first.function, VariantFunction::LossOfFunction);
    assert_eq!(first.copies, 2);
    assert_eq!(variants[1].function, VariantFunction::Normal);
}

#[test]
fn phenotypes_come_from_loss_of_function_copies() {
    let phenotypes = patient().phenotypes();
    assert_eq!(phenotypes["CYP2D6"], MetabolizerStatus::PoorMetabolizer);
    assert_eq!(
        phenotypes["CYP2C19"],
        MetabolizerStatus::IntermediateMetabolizer
    );
}

#[test]
fn reference_genome_accepts_matching_ref_alleles() {
    let genome = ReferenceGenome::from_fasta(Cursor::new(FASTA)).unwrap();
    assert_eq!(genome.contig_len("chr_synthetic"), Some(20));
    genome.validate(&patient().variants).unwrap();
}

#[test]
fn reference_genome_rejects_mismatched_ref_alleles() {
    let genome = ReferenceGenome::from_fasta(Cursor::new(FASTA)).unwrap();
    let mut variants = patient().variants;
    variants[0].reference = "T".into(); // position 5 is A in the fixture
    let err = genome.validate(&variants).unwrap_err();
    assert!(matches!(err, TwinError::ReferenceMismatch { pos: 5, .. }));
}

#[test]
fn unknown_contig_is_reported() {
    let genome = ReferenceGenome::from_fasta(Cursor::new(FASTA)).unwrap();
    let mut variants = patient().variants;
    variants[0].chrom = "chr_missing".into();
    assert!(matches!(
        genome.validate(&variants),
        Err(TwinError::UnknownContig(_))
    ));
}

#[test]
fn compile_instantiates_axioms_with_phenotype_rates() {
    let axioms = vec![
        Axiom::new(Relation::Metabolizes, "CYP2D6", "MetaboliteY"),
        Axiom::new(Relation::Inhibits, "KinaseA", "PathwayB"),
    ];
    let machine = compile(&patient(), &axioms);

    assert_eq!(machine.patient_id, "PatientX");
    assert_eq!(
        machine.parameters["CYP2D6"],
        MetabolizerStatus::PoorMetabolizer
    );
    assert_eq!(machine.transitions.len(), 2);
    assert!((machine.transitions[0].rate_factor - 0.1).abs() < f64::EPSILON);
    // KinaseA has no phenotype, so its rate is unscaled.
    assert_eq!(machine.transitions[1].rate_factor, 1.0);
}

#[test]
fn state_machine_renders_as_text_and_json() {
    let axioms = vec![Axiom::new(Relation::Metabolizes, "CYP2D6", "MetaboliteY")];
    let machine = compile(&patient(), &axioms);

    let text = machine.to_string();
    assert!(text.contains("CYP2D6 = PoorMetabolizer"));
    assert!(text.contains("Metabolizes(CYP2D6, MetaboliteY) rate x0.10"));

    let json = serde_json::to_string(&machine).unwrap();
    assert!(json.contains("\"patient_id\":\"PatientX\""));
}

#[test]
fn malformed_copies_are_rejected() {
    let bad = VCF.replace("COPIES=2", "COPIES=7");
    let err = parse_vcf(Cursor::new(bad)).unwrap_err();
    assert!(matches!(err, TwinError::Vcf { line: 1, .. }));
}
