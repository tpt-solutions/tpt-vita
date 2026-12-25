use tpt_vita_core::{Axiom, Relation};
use tpt_vita_prover::{
    check_bounded_reachability, digest_of, prove_linear, public_key_of, sign, verify, Dtmc,
    Interval, LinearModel, ProverError, Theorem, Verdict,
};

/// A synthetic model with the given enzyme activity (from the twin's phenotype).
fn model(activity: f64) -> LinearModel {
    LinearModel {
        horizon: 24,
        elimination: 0.5,
        clearance: 0.1,
        activity,
        conversion: 0.5,
        efficacy_gain: 0.5,
        herg_gain: 0.001,
        dose: Interval::new(0.9, 1.1).unwrap(),
        initial_metabolite: Interval::new(0.0, 0.0).unwrap(),
    }
}

const SEED: [u8; 32] = [7u8; 32];

#[test]
fn normal_metabolizer_satisfies_the_spec_theorem() {
    let verdict = prove_linear(&model(1.0), &Theorem::spec_default(), None).unwrap();
    let Verdict::Proven(cert) = verdict else {
        panic!("expected a proof, got {verdict:?}");
    };
    assert_eq!(cert.theorem, "Efficacy > 0.85 AND Toxicity < 0.01");
    assert_eq!(cert.states_checked, 25);
    assert!(cert.signature.is_none());
    assert_eq!(
        cert.model_digest,
        digest_of(&model(1.0), &Theorem::spec_default()).unwrap()
    );
}

#[test]
fn poor_metabolizer_yields_a_counterexample_trace() {
    let verdict = prove_linear(&model(0.1), &Theorem::spec_default(), None).unwrap();
    let Verdict::Refuted(trace) = verdict else {
        panic!("expected a counterexample, got {verdict:?}");
    };
    // One line per time step 0..=24, plus the final efficacy/toxicity line.
    assert_eq!(trace.steps.len(), 26);
    let last = trace.steps.last().unwrap();
    assert!(last.description.contains("hERG blockade"));
    // Toxicity must actually exceed the bound at the end of the replayed witness.
    let tox: f64 = last
        .description
        .split("hERG blockade ")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        tox >= 0.01,
        "witness toxicity {tox} should violate the bound"
    );
}

#[test]
fn signed_certificates_verify_and_tampering_is_detected() {
    let Verdict::Proven(cert) =
        prove_linear(&model(1.0), &Theorem::spec_default(), Some(&SEED)).unwrap()
    else {
        panic!("expected a proof");
    };
    let public = public_key_of(&SEED).unwrap();
    assert!(verify(&cert, &public).unwrap());

    let mut tampered = cert.clone();
    tampered.states_checked += 1;
    assert!(!verify(&tampered, &public).unwrap());

    let unsigned = prove_linear(&model(1.0), &Theorem::spec_default(), None).unwrap();
    let Verdict::Proven(unsigned) = unsigned else {
        panic!()
    };
    assert!(!verify(&unsigned, &public).unwrap());
}

#[test]
fn sign_rejects_wrong_key_length() {
    let Verdict::Proven(cert) = prove_linear(&model(1.0), &Theorem::spec_default(), None).unwrap()
    else {
        panic!("expected a proof");
    };
    assert_eq!(
        sign(&cert, &[1, 2, 3]).unwrap_err(),
        ProverError::BadKeyLength
    );
}

#[test]
fn invalid_models_are_rejected_before_solving() {
    assert!(matches!(
        Interval::new(2.0, 1.0),
        Err(ProverError::InvalidInterval { .. })
    ));
    let mut m = model(1.0);
    m.horizon = 0;
    assert_eq!(
        prove_linear(&m, &Theorem::spec_default(), None).unwrap_err(),
        ProverError::InvalidHorizon(0)
    );
    let mut m = model(1.0);
    m.activity = 1.5;
    assert!(matches!(
        prove_linear(&m, &Theorem::spec_default(), None),
        Err(ProverError::OutOfUnitRange(_))
    ));
}

#[test]
fn twin_axioms_feed_the_model_activity() {
    // The rate factor the twin assigns to Metabolizes(CYP2D6, MetaboliteY)
    // is the enzyme activity used by the linear model.
    use tpt_vita_twin::{compile, MetabolizerStatus, PatientProfile, Variant, VariantFunction};
    let patient = PatientProfile {
        id: "PatientX".into(),
        variants: vec![Variant {
            chrom: "chr".into(),
            pos: 1,
            reference: "A".into(),
            alternate: "G".into(),
            gene: "CYP2D6".into(),
            function: VariantFunction::LossOfFunction,
            copies: 2,
        }],
    };
    let machine = compile(
        &patient,
        &[Axiom::new(Relation::Metabolizes, "CYP2D6", "MetaboliteY")],
    );
    assert_eq!(
        machine.parameters["CYP2D6"],
        MetabolizerStatus::PoorMetabolizer
    );
    let activity = machine.transitions[0].rate_factor;
    let verdict = prove_linear(&model(activity), &Theorem::spec_default(), None).unwrap();
    assert!(matches!(verdict, Verdict::Refuted(_)));
}

#[test]
fn dtmc_bounded_reachability_matches_closed_form() {
    // s0 -> s1 with probability 0.5 each step, else stays; s1 absorbing.
    let dtmc = Dtmc::new(vec![vec![(0, 0.5), (1, 0.5)], vec![(1, 1.0)]]).unwrap();
    for k in 1..=10 {
        let p = dtmc.bounded_reachability(&[1], k)[0];
        let expected = 1.0 - 0.5f64.powi(k as i32);
        assert!((p - expected).abs() < 1e-12, "k={k}: {p} vs {expected}");
    }
}

#[test]
fn dtmc_threshold_check_reports_probability_and_verdict() {
    let dtmc = Dtmc::new(vec![vec![(0, 0.5), (1, 0.5)], vec![(1, 1.0)]]).unwrap();
    let v = check_bounded_reachability(&dtmc, 0, &[1], 3, 0.9).unwrap();
    assert!((v.probability - 0.875).abs() < 1e-12);
    assert!(v.holds);
    let v = check_bounded_reachability(&dtmc, 0, &[1], 3, 0.5).unwrap();
    assert!(!v.holds);
}

#[test]
fn dtmc_rejects_rows_that_are_not_distributions() {
    let err = Dtmc::new(vec![vec![(0, 0.5)]]).unwrap_err();
    assert!(matches!(err, ProverError::NotStochastic { row: 0, .. }));
    let err = Dtmc::new(vec![vec![(3, 1.0)]]).unwrap_err();
    assert!(matches!(err, ProverError::UnknownState { from: 0, to: 3 }));
}
