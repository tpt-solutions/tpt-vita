//! Pipeline tests: AI hypothesis + patient + ontology in, proof or counterexample out.

use tpt_vita_bridge::Hypothesis;
use tpt_vita_runtime::pipeline::{
    run_hypothesis, HypothesisRequest, Outcome, PatientInput, PharmacologyProfile,
};

const GO: &str = include_str!("../../tpt-vita-ontology/fixtures/go_sample.ttl");
const POOR_VCF: &str = include_str!("../../tpt-vita-twin/fixtures/patient_x.vcf");
const NORMAL_VCF: &str = include_str!("../../tpt-vita-twin/fixtures/patient_normal.vcf");
const FASTA: &str = include_str!("../../tpt-vita-twin/fixtures/reference.fa");

const ASPIRIN: &str = "CC(=O)Oc1ccccc1C(=O)O";

fn request(vcf: &str) -> HypothesisRequest {
    HypothesisRequest {
        hypothesis: Hypothesis {
            smiles: ASPIRIN.into(),
            sequence: Some("MKTLLV".into()),
            dosage: "0.9, 1.1".into(),
        },
        patient: PatientInput {
            id: "PatientX".into(),
            vcf: vcf.into(),
            fasta: FASTA.into(),
        },
        ontology: vec![GO.into()],
        exposure: None,
        outcome: None,
        pharmacology: Default::default(),
    }
}

#[test]
fn normal_metabolizer_is_proven_safe_and_efficacious() {
    let result = run_hypothesis(&request(NORMAL_VCF), None).unwrap();
    assert!(matches!(result.outcome, Outcome::Proven { .. }));
    assert_eq!(result.metabolite, "MetaboliteY");
    assert_eq!(result.activity, 1.0);
    assert_eq!(result.candidate.heavy_atoms, 13);
}

#[test]
fn poor_metabolizer_gets_a_counterexample_with_the_mechanism() {
    let result = run_hypothesis(&request(POOR_VCF), None).unwrap();
    let Outcome::Refuted { counterexample } = &result.outcome else {
        panic!("expected a counterexample");
    };
    assert!(counterexample.steps.len() > 2);
    assert!((result.activity - 0.1).abs() < 1e-12);
}

#[test]
fn signed_proofs_carry_a_signature() {
    let seed = [3u8; 32];
    let result = run_hypothesis(&request(NORMAL_VCF), Some(&seed)).unwrap();
    let Outcome::Proven { certificate } = result.outcome else {
        panic!("expected a proof");
    };
    let public = tpt_vita_prover::public_key_of(&seed).unwrap();
    assert!(tpt_vita_prover::verify(&certificate, &public).unwrap());
}

#[test]
fn causal_gate_passes_when_the_ontology_supports_the_mechanism() {
    let mut req = request(POOR_VCF);
    req.exposure = Some("CYP2D6".into());
    req.outcome = Some("MetaboliteY".into());
    let result = run_hypothesis(&req, None).unwrap();
    let causal = result.causal.expect("causal summary requested");
    assert_eq!(causal.exposure, "CYP2D6");
    assert!(causal.confounders.is_empty());
}

#[test]
fn causal_gate_blocks_unsupported_mechanisms() {
    let mut req = request(POOR_VCF);
    req.exposure = Some("CYP2D6".into());
    req.outcome = Some("KinaseA".into());
    let err = run_hypothesis(&req, None).unwrap_err();
    assert!(err.contains("no causal path"), "{err}");
}

#[test]
fn bad_smiles_is_a_user_error() {
    let mut req = request(POOR_VCF);
    req.hypothesis.smiles = "C(".into();
    let err = run_hypothesis(&req, None).unwrap_err();
    assert!(err.contains("SMILES"), "{err}");
}

#[test]
fn a_patient_without_a_metabolizing_gene_cannot_be_modelled() {
    // Only CYP2C19 is genotyped; the ontology links CYP2D6 to the metabolite.
    let vcf = POOR_VCF.replace("GENE=CYP2D6", "GENE=CYP2C19");
    let err = run_hypothesis(&request(&vcf), None).unwrap_err();
    assert!(err.contains("Metabolizes"), "{err}");
}

#[test]
fn reference_mismatch_is_reported_before_modelling() {
    let mut req = request(NORMAL_VCF);
    req.patient.vcf = NORMAL_VCF.replace("chr_synthetic\t13\t.\tG", "chr_synthetic\t13\t.\tT");
    let err = run_hypothesis(&req, None).unwrap_err();
    assert!(err.contains("does not match"), "{err}");
}

#[test]
fn pharmacology_overrides_change_the_verdict_and_are_reported() {
    // A weaker drug (lower efficacy gain) cannot reach Efficacy > 0.85.
    let mut req = request(NORMAL_VCF);
    req.pharmacology = PharmacologyProfile {
        efficacy_gain: 0.2,
        ..Default::default()
    };
    let result = run_hypothesis(&req, None).unwrap();
    assert!(matches!(result.outcome, Outcome::Refuted { .. }));
    assert_eq!(result.pharmacology.efficacy_gain, 0.2);
    assert_eq!(result.pharmacology.horizon, 24);
}

#[test]
fn default_pharmacology_is_reported_in_the_result() {
    let result = run_hypothesis(&request(NORMAL_VCF), None).unwrap();
    assert_eq!(result.pharmacology, PharmacologyProfile::default());
}

#[test]
fn pharmacology_rejects_unknown_fields() {
    let json = r#"{"efficacy_gain": 0.5, "toxicity_gain": 0.001}"#;
    assert!(serde_json::from_str::<PharmacologyProfile>(json).is_err());
}

#[test]
fn out_of_range_pharmacology_is_a_user_error() {
    let mut req = request(NORMAL_VCF);
    req.pharmacology = PharmacologyProfile {
        elimination: 1.5,
        ..Default::default()
    };
    let err = run_hypothesis(&req, None).unwrap_err();
    assert!(err.contains("1.5"), "{err}");
}
