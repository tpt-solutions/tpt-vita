//! BioAxiom substrate: loads biological ontologies (RDF/Turtle) and turns the
//! relations they assert into [`tpt_vita_core::Axiom`] values.
//!
//! Storage is oxigraph's in-memory store. The crate is built with oxigraph's
//! `default-features = false` because the default RocksDB backend pulls in a
//! GPL-2.0-or-Apache-2.0 C++ library, which the licence policy rejects.

mod error;
mod mapping;
mod store;

pub use error::OntologyError;
pub use mapping::{relation_for_iri, TV_NS};
pub use store::{OntologyStore, Solution};
