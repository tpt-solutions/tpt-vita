use serde::{Deserialize, Serialize};

/// A gene, identified by its symbol (e.g. `CYP2D6`) and an optional
/// database identifier (e.g. an Ensembl gene ID).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Gene {
    pub symbol: String,
    pub identifier: Option<String>,
}

/// A protein, optionally linked to the gene that encodes it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Protein {
    pub name: String,
    pub encoded_by: Option<String>,
}

/// A small molecule participating in a metabolic pathway.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Metabolite {
    pub name: String,
}

/// Any biological entity the workspace reasons about.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BioEntity {
    Gene(Gene),
    Protein(Protein),
    Metabolite(Metabolite),
}

impl BioEntity {
    /// The entity's display name: gene symbol, protein name or metabolite name.
    pub fn name(&self) -> &str {
        match self {
            BioEntity::Gene(g) => &g.symbol,
            BioEntity::Protein(p) => &p.name,
            BioEntity::Metabolite(m) => &m.name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_reported_per_kind() {
        let g = BioEntity::Gene(Gene {
            symbol: "CYP2D6".into(),
            identifier: None,
        });
        let p = BioEntity::Protein(Protein {
            name: "KinaseA".into(),
            encoded_by: None,
        });
        let m = BioEntity::Metabolite(Metabolite {
            name: "Metabolite Y".into(),
        });
        assert_eq!(g.name(), "CYP2D6");
        assert_eq!(p.name(), "KinaseA");
        assert_eq!(m.name(), "Metabolite Y");
    }

    #[test]
    fn entities_round_trip_through_json() {
        let e = BioEntity::Protein(Protein {
            name: "KinaseA".into(),
            encoded_by: Some("KNA1".into()),
        });
        let json = serde_json::to_string(&e).unwrap();
        assert!(json.contains("\"kind\":\"protein\""));
        let back: BioEntity = serde_json::from_str(&json).unwrap();
        assert_eq!(back, e);
    }
}
