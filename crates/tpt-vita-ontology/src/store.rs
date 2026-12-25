use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use oxigraph::io::{RdfFormat, RdfParser};
use oxigraph::model::{NamedNodeRef, Subject, Term};
use oxigraph::sparql::QueryResults;
use oxigraph::store::Store;
use tpt_vita_core::Axiom;

use crate::error::OntologyError;
use crate::mapping::{known_relation_iris, local_name};

/// One row of a SPARQL SELECT result: variable name to term text.
///
/// Named nodes are rendered as their full IRI, literals as their lexical
/// value, and blank nodes as `_:id`.
pub type Solution = BTreeMap<String, String>;

/// An in-memory RDF graph holding one or more loaded ontologies.
pub struct OntologyStore {
    store: Store,
}

impl std::fmt::Debug for OntologyStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OntologyStore").finish_non_exhaustive()
    }
}

impl OntologyStore {
    /// An empty store.
    pub fn new() -> Result<Self, OntologyError> {
        let store = Store::new().map_err(|e| OntologyError::Storage(e.to_string()))?;
        Ok(OntologyStore { store })
    }

    /// Parse a Turtle document from a string into a new store.
    pub fn from_turtle_str(input: &str) -> Result<Self, OntologyError> {
        let ontology = Self::new()?;
        ontology.load_turtle(input.as_bytes())?;
        Ok(ontology)
    }

    /// Parse a Turtle file into a new store.
    pub fn from_turtle_file(path: impl AsRef<Path>) -> Result<Self, OntologyError> {
        let file = std::fs::File::open(path)?;
        let ontology = Self::new()?;
        ontology.load_turtle(std::io::BufReader::new(file))?;
        Ok(ontology)
    }

    /// Add the triples from a Turtle document to this store.
    pub fn load_turtle(&self, reader: impl Read) -> Result<(), OntologyError> {
        self.store
            .load_from_reader(RdfParser::from_format(RdfFormat::Turtle), reader)
            .map_err(|e| OntologyError::Parse(e.to_string()))
    }

    /// Number of triples in the store.
    pub fn len(&self) -> Result<usize, OntologyError> {
        self.store
            .len()
            .map_err(|e| OntologyError::Storage(e.to_string()))
    }

    pub fn is_empty(&self) -> Result<bool, OntologyError> {
        Ok(self.len()? == 0)
    }

    /// Map every triple whose predicate is a known relation to an [`Axiom`].
    ///
    /// Only triples with IRI subjects and objects produce axioms; blank-node
    /// triples are skipped. The result is sorted and free of duplicates.
    pub fn axioms(&self) -> Result<Vec<Axiom>, OntologyError> {
        let mut axioms = Vec::new();
        for (iri, relation) in known_relation_iris() {
            let predicate =
                NamedNodeRef::new(iri).map_err(|e| OntologyError::InvalidIri(e.to_string()))?;
            for quad in self
                .store
                .quads_for_pattern(None, Some(predicate), None, None)
            {
                let quad = quad.map_err(|e| OntologyError::Storage(e.to_string()))?;
                if let (Subject::NamedNode(s), Term::NamedNode(o)) = (&quad.subject, &quad.object) {
                    axioms.push(Axiom::new(
                        relation,
                        local_name(s.as_str()),
                        local_name(o.as_str()),
                    ));
                }
            }
        }
        axioms.sort_by_key(|a| a.to_string());
        axioms.dedup();
        Ok(axioms)
    }

    /// Run a SPARQL SELECT query and return its rows.
    pub fn query(&self, sparql: &str) -> Result<Vec<Solution>, OntologyError> {
        let results = self
            .store
            .query(sparql)
            .map_err(|e| OntologyError::Sparql(e.to_string()))?;
        let QueryResults::Solutions(solutions) = results else {
            return Err(OntologyError::UnsupportedQuery);
        };
        let mut rows = Vec::new();
        for solution in solutions {
            let solution = solution.map_err(|e| OntologyError::Sparql(e.to_string()))?;
            let row: Solution = solution
                .iter()
                .map(|(var, term)| (var.as_str().to_string(), term_text(term)))
                .collect();
            rows.push(row);
        }
        Ok(rows)
    }
}

fn term_text(term: &Term) -> String {
    match term {
        Term::NamedNode(n) => n.as_str().to_string(),
        Term::Literal(l) => l.value().to_string(),
        Term::BlankNode(b) => format!("_:{}", b.as_str()),
        other => other.to_string(),
    }
}
