use tpt_vita_core::{Axiom, Relation};
use tpt_vita_ontology::OntologyStore;

const GO: &str = include_str!("../fixtures/go_sample.ttl");
const REACTOME: &str = include_str!("../fixtures/reactome_sample.ttl");

fn loaded() -> OntologyStore {
    let store = OntologyStore::from_turtle_str(GO).expect("GO fixture parses");
    store
        .load_turtle(REACTOME.as_bytes())
        .expect("Reactome fixture parses");
    store
}

#[test]
fn maps_triples_to_named_axioms() {
    let axioms = loaded().axioms().unwrap();
    assert!(axioms.contains(&Axiom::new(Relation::Inhibits, "KinaseA", "PathwayB")));
    assert!(axioms.contains(&Axiom::new(Relation::Activates, "KinaseC", "PathwayB")));
    assert!(axioms.contains(&Axiom::new(Relation::Metabolizes, "CYP2D6", "MetaboliteY")));
    assert!(axioms.contains(&Axiom::new(Relation::Binds, "KinaseA", "MetaboliteY")));
    assert!(axioms.contains(&Axiom::new(
        Relation::PartOf,
        "PathwayB",
        "SignallingNetwork"
    )));
}

#[test]
fn duplicate_triples_yield_one_axiom() {
    let axioms = loaded().axioms().unwrap();
    let count = axioms
        .iter()
        .filter(|a| a.to_string() == "Inhibits(KinaseA, PathwayB)")
        .count();
    assert_eq!(count, 1);
}

#[test]
fn blank_node_subjects_are_skipped() {
    let axioms = loaded().axioms().unwrap();
    assert!(!axioms.iter().any(|a| a.subject.as_str().starts_with("_:")));
    assert!(!axioms.iter().any(|a| a.subject.as_str() == "anon"));
}

#[test]
fn sparql_select_returns_rows() {
    let store = loaded();
    let rows = store
        .query(
            "PREFIX tv: <https://tpt-vita.example/onto#>
             SELECT ?target WHERE { tv:KinaseA tv:inhibits ?target }",
        )
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["target"], "https://tpt-vita.example/onto#PathwayB");
}

#[test]
fn sparql_ask_is_rejected_with_a_clear_error() {
    let store = loaded();
    let err = store.query("ASK { ?s ?p ?o }").unwrap_err();
    assert!(err.to_string().contains("SELECT"));
}

#[test]
fn malformed_turtle_is_a_parse_error() {
    let err = OntologyStore::from_turtle_str("tv:KinaseA tv:inhibits").unwrap_err();
    assert!(matches!(err, tpt_vita_ontology::OntologyError::Parse(_)));
}
