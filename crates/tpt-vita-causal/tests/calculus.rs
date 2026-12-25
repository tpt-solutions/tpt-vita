use tpt_vita_causal::{CausalError, CausalGraph};

fn graph(edges: &[(&str, &str)]) -> CausalGraph {
    let mut g = CausalGraph::new();
    for (a, b) in edges {
        g.add_edge(a, b).unwrap();
    }
    g
}

#[test]
fn chain_is_blocked_by_its_middle_node() {
    let g = graph(&[("X", "M"), ("M", "Y")]);
    assert!(!g.d_separated(&["X"], &["Y"], &[]).unwrap());
    assert!(g.d_separated(&["X"], &["Y"], &["M"]).unwrap());
}

#[test]
fn collider_is_opened_only_by_conditioning() {
    let g = graph(&[("X", "C"), ("Y", "C")]);
    assert!(g.d_separated(&["X"], &["Y"], &[]).unwrap());
    assert!(!g.d_separated(&["X"], &["Y"], &["C"]).unwrap());
}

#[test]
fn direct_edge_is_never_blocked() {
    // Z confounds X and Y, and X also causes Y directly.
    let g = graph(&[("Z", "X"), ("Z", "Y"), ("X", "Y")]);
    assert!(!g.d_separated(&["X"], &["Y"], &[]).unwrap());
    assert!(!g.d_separated(&["X"], &["Y"], &["Z"]).unwrap());
}

#[test]
fn rule2_applies_on_a_pure_mediator_chain() {
    // X -> Z -> Y with no confounding: do(z) and observed z agree.
    let g = graph(&[("X", "Z"), ("Z", "Y")]);
    assert!(g.rule2_applies(&["Y"], &["X"], &["Z"], &[]).unwrap());
}

#[test]
fn rule2_fails_when_a_common_cause_confounds_z_and_y() {
    // U causes both Z and Y: observing z carries information about y that
    // intervening on z does not, so the exchange is not allowed.
    let g = graph(&[("U", "Z"), ("U", "Y"), ("Z", "Y")]);
    assert!(!g.rule2_applies(&["Y"], &[], &["Z"], &[]).unwrap());
}

#[test]
fn rule1_drops_an_irrelevant_observation() {
    // Z is isolated from Y, so observing z adds nothing once do(x) is in place.
    let mut g = graph(&[("X", "Y")]);
    g.add_node("Z");
    assert!(g.rule1_applies(&["Y"], &["X"], &["Z"], &[]).unwrap());
    // With Z -> Y, observing z is informative, so the rule must not apply.
    let g = graph(&[("X", "Y"), ("Z", "Y")]);
    assert!(!g.rule1_applies(&["Y"], &["X"], &["Z"], &[]).unwrap());
}

#[test]
fn rule3_drops_an_irrelevant_action() {
    // do(z) has no effect on Y, so it can be removed from the query.
    let mut g = graph(&[("X", "Y")]);
    g.add_node("Z");
    assert!(g.rule3_applies(&["Y"], &["X"], &["Z"], &[]).unwrap());
    // If Z causes Y, do(z) matters and the rule must not apply.
    let g = graph(&[("X", "Y"), ("Z", "Y")]);
    assert!(!g.rule3_applies(&["Y"], &["X"], &["Z"], &[]).unwrap());
}

#[test]
fn rule3_ignores_an_arrow_into_an_action_that_is_already_cut() {
    // Z -> X is cut by do(x), so do(z) cannot affect Y through X.
    let g = graph(&[("Z", "X"), ("X", "Y")]);
    assert!(g.rule3_applies(&["Y"], &["X"], &["Z"], &[]).unwrap());
}

#[test]
fn overlapping_query_sets_are_rejected() {
    let g = graph(&[("X", "Y")]);
    assert_eq!(
        g.d_separated(&["X"], &["X"], &[]).unwrap_err(),
        CausalError::OverlappingSets("X".into())
    );
}

#[test]
fn unknown_variables_are_rejected_by_the_rules() {
    let g = graph(&[("X", "Y")]);
    assert_eq!(
        g.rule2_applies(&["Y"], &["X"], &["Q"], &[]).unwrap_err(),
        CausalError::UnknownVariable("Q".into())
    );
}
