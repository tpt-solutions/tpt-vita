use serde::{Deserialize, Serialize};
use std::fmt;

/// A reference to a named entity in an axiom, such as `KinaseA`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EntityRef(pub String);

impl EntityRef {
    pub fn new(name: impl Into<String>) -> Self {
        EntityRef(name.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EntityRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The relation an axiom asserts between two entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Inhibits,
    Activates,
    Metabolizes,
    Binds,
    PartOf,
}

impl Relation {
    /// Name as it appears in the axiom notation, e.g. `Inhibits`.
    pub fn name(self) -> &'static str {
        match self {
            Relation::Inhibits => "Inhibits",
            Relation::Activates => "Activates",
            Relation::Metabolizes => "Metabolizes",
            Relation::Binds => "Binds",
            Relation::PartOf => "PartOf",
        }
    }
}

/// A machine-checkable biological rule, e.g. `Inhibits(KinaseA, PathwayB)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Axiom {
    pub relation: Relation,
    pub subject: EntityRef,
    pub object: EntityRef,
}

impl Axiom {
    pub fn new(relation: Relation, subject: impl Into<String>, object: impl Into<String>) -> Self {
        Axiom {
            relation,
            subject: EntityRef::new(subject),
            object: EntityRef::new(object),
        }
    }
}

impl fmt::Display for Axiom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}({}, {})",
            self.relation.name(),
            self.subject,
            self.object
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axiom_displays_in_notation_form() {
        let a = Axiom::new(Relation::Inhibits, "KinaseA", "PathwayB");
        assert_eq!(a.to_string(), "Inhibits(KinaseA, PathwayB)");
    }

    #[test]
    fn axioms_round_trip_through_json() {
        let a = Axiom::new(Relation::Metabolizes, "CYP2D6", "MetaboliteY");
        let json = serde_json::to_string(&a).unwrap();
        let back: Axiom = serde_json::from_str(&json).unwrap();
        assert_eq!(back, a);
    }
}
