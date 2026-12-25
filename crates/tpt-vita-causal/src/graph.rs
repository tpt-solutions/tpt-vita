use std::collections::{BTreeMap, BTreeSet};

use petgraph::algo::is_cyclic_directed;
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::{Dfs, Reversed};
use tpt_vita_core::Axiom;

use crate::error::CausalError;

/// A directed acyclic graph over named variables. An edge `a -> b` means `a`
/// is a direct cause of `b`.
#[derive(Debug, Clone, Default)]
pub struct CausalGraph {
    pub(crate) graph: DiGraph<String, ()>,
    pub(crate) index: BTreeMap<String, NodeIndex>,
}

/// Confounding of an exposure `x` and outcome `y`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfoundingReport {
    /// Common causes of `x` and `y` that are not caused by `x`. Adjusting for
    /// these blocks the backdoor paths `x <- z -> y`.
    pub confounders: BTreeSet<String>,
    /// Whether any directed path leads from `x` to `y`.
    pub causal_path_exists: bool,
}

impl CausalGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Build a graph with one edge per axiom, from subject to object.
    pub fn from_axioms(axioms: &[Axiom]) -> Result<Self, CausalError> {
        let mut g = CausalGraph::new();
        for a in axioms {
            g.add_edge(a.subject.as_str(), a.object.as_str())?;
        }
        Ok(g)
    }

    /// Add a variable with no edges, if it is not already present.
    pub fn add_node(&mut self, name: &str) -> NodeIndex {
        if let Some(&ix) = self.index.get(name) {
            return ix;
        }
        let ix = self.graph.add_node(name.to_string());
        self.index.insert(name.to_string(), ix);
        ix
    }

    /// Add a directed edge `cause -> effect`. Refuses edges that would create a cycle.
    pub fn add_edge(&mut self, cause: &str, effect: &str) -> Result<(), CausalError> {
        let from = self.add_node(cause);
        let to = self.add_node(effect);
        if self.graph.find_edge(from, to).is_some() {
            return Ok(());
        }
        self.graph.add_edge(from, to, ());
        if is_cyclic_directed(&self.graph) {
            self.graph
                .remove_edge(self.graph.find_edge(from, to).unwrap());
            return Err(CausalError::Cycle {
                cause: cause.to_string(),
                effect: effect.to_string(),
            });
        }
        Ok(())
    }

    pub fn contains(&self, name: &str) -> bool {
        self.index.contains_key(name)
    }

    pub fn variables(&self) -> impl Iterator<Item = &str> {
        self.index.keys().map(String::as_str)
    }

    /// Pearl's intervention `do(x)`: a copy of the graph with every arrow into
    /// `x` removed. Downstream effects are unchanged.
    pub fn intervene(&self, x: &str) -> Result<CausalGraph, CausalError> {
        let xi = self.node(x)?;
        let mut g = self.clone();
        let incoming: Vec<_> = g
            .graph
            .edges_directed(xi, petgraph::Direction::Incoming)
            .map(|e| petgraph::visit::EdgeRef::id(&e))
            .collect();
        for e in incoming {
            g.graph.remove_edge(e);
        }
        Ok(g)
    }

    /// Variables that can reach `name` by a directed path (excludes `name`).
    pub fn ancestors(&self, name: &str) -> Result<BTreeSet<String>, CausalError> {
        Ok(self.reach(self.node(name)?, true))
    }

    /// Variables reachable from `name` by a directed path (excludes `name`).
    pub fn descendants(&self, name: &str) -> Result<BTreeSet<String>, CausalError> {
        Ok(self.reach(self.node(name)?, false))
    }

    /// Confounders and causal-path information for exposure `x` and outcome `y`.
    pub fn confounding(&self, x: &str, y: &str) -> Result<ConfoundingReport, CausalError> {
        let anc_x = self.ancestors(x)?;
        let anc_y = self.ancestors(y)?;
        let desc_x = self.descendants(x)?;
        let confounders = anc_x
            .intersection(&anc_y)
            .filter(|z| z.as_str() != x && z.as_str() != y && !desc_x.contains(*z))
            .cloned()
            .collect();
        let causal_path_exists = desc_x.contains(y);
        Ok(ConfoundingReport {
            confounders,
            causal_path_exists,
        })
    }

    pub(crate) fn node(&self, name: &str) -> Result<NodeIndex, CausalError> {
        self.index
            .get(name)
            .copied()
            .ok_or_else(|| CausalError::UnknownVariable(name.to_string()))
    }

    pub(crate) fn reach(&self, start: NodeIndex, backwards: bool) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        if backwards {
            let rev = Reversed(&self.graph);
            let mut dfs = Dfs::new(rev, start);
            while let Some(n) = dfs.next(rev) {
                if n != start {
                    out.insert(self.graph[n].clone());
                }
            }
        } else {
            let mut dfs = Dfs::new(&self.graph, start);
            while let Some(n) = dfs.next(&self.graph) {
                if n != start {
                    out.insert(self.graph[n].clone());
                }
            }
        }
        out
    }
}
