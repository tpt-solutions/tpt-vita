//! End-to-end tests: fixtures in, state machine out, through the real binary.

use std::path::PathBuf;
use std::process::Command;

fn crate_dir(name: &str) -> PathBuf {
    // CARGO_MANIFEST_DIR is this crate; sibling crates hold the fixtures.
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(name)
        .join("fixtures")
}

fn run(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_tpt-vita"))
        .args(args)
        .output()
        .expect("binary runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn go() -> String {
    crate_dir("tpt-vita-ontology")
        .join("go_sample.ttl")
        .display()
        .to_string()
}

fn reactome() -> String {
    crate_dir("tpt-vita-ontology")
        .join("reactome_sample.ttl")
        .display()
        .to_string()
}

fn vcf() -> String {
    crate_dir("tpt-vita-twin")
        .join("patient_x.vcf")
        .display()
        .to_string()
}

fn fasta() -> String {
    crate_dir("tpt-vita-twin")
        .join("reference.fa")
        .display()
        .to_string()
}

#[test]
fn ontology_load_prints_axioms_as_text() {
    let (ok, stdout, stderr) = run(&["ontology", "load", "--file", &go(), "--file", &reactome()]);
    assert!(ok, "stderr: {stderr}");
    assert!(stdout.contains("axioms"));
    assert!(stdout.contains("Inhibits(KinaseA, PathwayB)"));
    assert!(stdout.contains("PartOf(PathwayB, SignallingNetwork)"));
}

#[test]
fn ontology_load_prints_axioms_as_json() {
    let (ok, stdout, stderr) = run(&["ontology", "load", "--file", &go(), "--format", "json"]);
    assert!(ok, "stderr: {stderr}");
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");
    assert!(parsed.as_array().unwrap().len() >= 4);
}

#[test]
fn twin_compile_produces_a_state_machine_in_text() {
    let (ok, stdout, stderr) = run(&[
        "twin",
        "compile",
        "--vcf",
        &vcf(),
        "--fasta",
        &fasta(),
        "--ontology",
        &go(),
        "--patient-id",
        "PatientX",
    ]);
    assert!(ok, "stderr: {stderr}");
    assert!(stdout.contains("TwinStateMachine for patient PatientX"));
    assert!(stdout.contains("CYP2D6 = PoorMetabolizer"));
    assert!(stdout.contains("Metabolizes(CYP2D6, MetaboliteY) rate x0.10"));
}

#[test]
fn twin_compile_produces_json() {
    let (ok, stdout, stderr) = run(&[
        "twin",
        "compile",
        "--vcf",
        &vcf(),
        "--fasta",
        &fasta(),
        "--ontology",
        &go(),
        "--format",
        "json",
    ]);
    assert!(ok, "stderr: {stderr}");
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");
    assert_eq!(parsed["patient_id"], "patient");
    assert_eq!(parsed["parameters"]["CYP2D6"], "PoorMetabolizer");
}

#[test]
fn missing_input_file_fails_with_a_message() {
    let (ok, _stdout, stderr) = run(&["ontology", "load", "--file", "does-not-exist.ttl"]);
    assert!(!ok);
    assert!(stderr.contains("does-not-exist.ttl"));
}

#[test]
fn hypothesis_check_proves_for_a_normal_metabolizer_and_refutes_for_a_poor_one() {
    let fixtures = |name: &str| crate_dir("tpt-vita-twin").join(name).display().to_string();
    let base = |vcf: String| {
        vec![
            "hypothesis".to_string(),
            "check".into(),
            "--smiles".into(),
            "CC(=O)Oc1ccccc1C(=O)O".into(),
            "--dosage".into(),
            "0.9, 1.1".into(),
            "--vcf".into(),
            vcf,
            "--fasta".into(),
            fixtures("reference.fa"),
            "--ontology".into(),
            go(),
            "--format".into(),
            "json".into(),
        ]
    };

    let args = base(fixtures("patient_normal.vcf"));
    let (ok, stdout, stderr) = run(&args.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(ok, "stderr: {stderr}");
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(json["outcome"]["verdict"], "proven");

    let args = base(fixtures("patient_x.vcf"));
    let (ok, stdout, stderr) = run(&args.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(ok, "stderr: {stderr}");
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(json["outcome"]["verdict"], "refuted");
    assert!((json["activity"].as_f64().unwrap() - 0.1).abs() < 1e-12);
}

#[test]
fn hypothesis_check_text_output_names_the_result() {
    let args = [
        "hypothesis",
        "check",
        "--smiles",
        "CCO",
        "--dosage",
        "1.0, 1.2",
        "--vcf",
        &crate_dir("tpt-vita-twin")
            .join("patient_x.vcf")
            .display()
            .to_string(),
        "--fasta",
        &crate_dir("tpt-vita-twin")
            .join("reference.fa")
            .display()
            .to_string(),
        "--ontology",
        &go(),
    ];
    let (ok, stdout, stderr) = run(&args);
    assert!(ok, "stderr: {stderr}");
    assert!(stdout.contains("Result: REFUTED"));
    assert!(stdout.contains("Metabolite MetaboliteY clearance activity 0.10"));
}
