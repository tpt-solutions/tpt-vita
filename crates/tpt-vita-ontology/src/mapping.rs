use tpt_vita_core::Relation;

/// Namespace of the tpt-vita ontology vocabulary used in the fixtures.
pub const TV_NS: &str = "https://tpt-vita.example/onto#";

/// BFO "part of" (BFO_0000050), used for pathway membership.
pub const OBO_PART_OF: &str = "http://purl.obolibrary.org/obo/BFO_0000050";

/// Predicate IRIs that map to an axiom relation.
const RELATION_IRIS: &[(&str, Relation)] = &[
    ("https://tpt-vita.example/onto#inhibits", Relation::Inhibits),
    (
        "https://tpt-vita.example/onto#activates",
        Relation::Activates,
    ),
    (
        "https://tpt-vita.example/onto#metabolizes",
        Relation::Metabolizes,
    ),
    ("https://tpt-vita.example/onto#binds", Relation::Binds),
    (OBO_PART_OF, Relation::PartOf),
];

/// The relation a predicate IRI expresses, if the mapping knows it.
pub fn relation_for_iri(iri: &str) -> Option<Relation> {
    RELATION_IRIS
        .iter()
        .find(|(known, _)| *known == iri)
        .map(|(_, rel)| *rel)
}

/// All predicate IRIs the mapping reads, in a stable order.
pub(crate) fn known_relation_iris() -> impl Iterator<Item = (&'static str, Relation)> {
    RELATION_IRIS.iter().copied()
}

/// The part of an IRI after the last `#` or `/`, e.g. `KinaseA` for
/// `https://tpt-vita.example/onto#KinaseA`.
pub fn local_name(iri: &str) -> &str {
    iri.rsplit(['#', '/']).next().unwrap_or(iri)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_predicates_map_to_relations() {
        assert_eq!(
            relation_for_iri("https://tpt-vita.example/onto#inhibits"),
            Some(Relation::Inhibits)
        );
        assert_eq!(relation_for_iri(OBO_PART_OF), Some(Relation::PartOf));
    }

    #[test]
    fn unknown_predicates_are_ignored() {
        assert_eq!(
            relation_for_iri("http://www.w3.org/2000/01/rdf-schema#label"),
            None
        );
    }

    #[test]
    fn local_name_takes_the_fragment() {
        assert_eq!(
            local_name("https://tpt-vita.example/onto#KinaseA"),
            "KinaseA"
        );
        assert_eq!(
            local_name("http://purl.obolibrary.org/obo/BFO_0000050"),
            "BFO_0000050"
        );
    }
}
