use tpt_vita_causal::{CausalError, CausalGraph};
use tpt_vita_core::{Axiom, Relation};

/// Z confounds X (drug exposure) and Y (outcome): Z -> X, Z -> Y, X -> M -> Y.
fn confounded() -> CausalGraph {
    let mut g = CausalGraph::new();
    g.add_edge("Z", "X").unwrap();
    g.add_edge("Z", "Y").unwrap();
    g.add_edge("X", "M").unwrap();
    g.add_edge("M", "Y").unwrap();
    g
}

#[test]
fn finds_common_causes_as_confounders() {
    let report = confounded().confounding("X", "Y").unwrap();
    assert_eq!(report.confounders.iter().collect::<Vec<_>>(), vec!["Z"]);
    assert!(report.causal_path_exists);
}

#[test]
fn mediators_are_not_confounders() {
    // M is downstream of X, so it must not be reported as a confounder.
    let report = confounded().confounding("X", "Y").unwrap();
    assert!(!report.confounders.contains("M"));
}

#[test]
fn intervention_removes_arrows_into_the_treatment() {
    let g = confounded();
    let surgery = g.intervene("X").unwrap();
    // After do(X), Z no longer reaches X, so Z is no longer a confounder.
    let report = surgery.confounding("X", "Y").unwrap();
    assert!(report.confounders.is_empty());
    // The causal path through M is intact.
    assert!(report.causal_path_exists);
    // Original graph is unchanged.
    assert!(g.ancestors("X").unwrap().contains("Z"));
}

#[test]
fn cycles_are_rejected_and_not_added() {
    let mut g = CausalGraph::new();
    g.add_edge("A", "B").unwrap();
    g.add_edge("B", "C").unwrap();
    let err = g.add_edge("C", "A").unwrap_err();
    assert!(matches!(err, CausalError::Cycle { .. }));
    // The failed edge must not remain: A still has no ancestors.
    assert!(g.ancestors("A").unwrap().is_empty());
}

#[test]
fn unknown_variables_are_reported() {
    let g = confounded();
    assert_eq!(
        g.ancestors("Q").unwrap_err(),
        CausalError::UnknownVariable("Q".into())
    );
}

#[test]
fn graph_is_built_from_axioms() {
    let axioms = vec![
        Axiom::new(Relation::Metabolizes, "CYP2D6", "MetaboliteY"),
        Axiom::new(Relation::Inhibits, "MetaboliteY", "hERG"),
    ];
    let g = CausalGraph::from_axioms(&axioms).unwrap();
    assert!(g.descendants("CYP2D6").unwrap().contains("hERG"));
    let report = g.confounding("CYP2D6", "hERG").unwrap();
    assert!(report.causal_path_exists);
    assert!(report.confounders.is_empty());
}
