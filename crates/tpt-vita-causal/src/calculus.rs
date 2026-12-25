//! d-separation and the three rules of do-calculus (Pearl, 2009, Thm 3.4.1).
//!
//! Each rule is a graphical condition: it says an interventional query can be
//! rewritten as an observational one when `Y` and `Z` are d-separated given
//! `X` and `W` in a modified graph. The modified graphs are built by surgery:
//!
//! * `G_X̄`: remove every arrow into `X`.
//! * `G_Z̲`: remove every arrow out of `Z`.
//! * `G_Z̄(W)`: remove every arrow into `Z(W)`, where `Z(W)` is the part of `Z`
//!   that is not an ancestor of `W` in `G_X̄`.
//!
//! The d-separation test uses the moral graph of the ancestral set (Lauritzen
//! et al., 1990), so it is exact for DAGs.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use petgraph::Direction;

use crate::error::CausalError;
use crate::graph::CausalGraph;

type Set = BTreeSet<String>;

fn to_set(names: &[&str]) -> Set {
    names.iter().map(|s| s.to_string()).collect()
}

/// Error unless the sets are pairwise disjoint.
fn check_disjoint(sets: &[&Set]) -> Result<(), CausalError> {
    let mut seen = BTreeSet::new();
    for set in sets {
        for name in set.iter() {
            if !seen.insert(name.clone()) {
                return Err(CausalError::OverlappingSets(name.clone()));
            }
        }
    }
    Ok(())
}

impl CausalGraph {
    fn check_known(&self, set: &Set) -> Result<(), CausalError> {
        for name in set {
            self.node(name)?;
        }
        Ok(())
    }

    /// A copy with every arrow into the nodes of `targets` removed.
    fn remove_incoming(&self, targets: &Set) -> Result<CausalGraph, CausalError> {
        let mut g = self.clone();
        for name in targets {
            let ix = g.node(name)?;
            let incoming: Vec<_> = g
                .graph
                .edges_directed(ix, Direction::Incoming)
                .map(|e| petgraph::visit::EdgeRef::id(&e))
                .collect();
            for e in incoming {
                g.graph.remove_edge(e);
            }
        }
        Ok(g)
    }

    /// A copy with every arrow out of the nodes of `sources` removed.
    fn remove_outgoing(&self, sources: &Set) -> Result<CausalGraph, CausalError> {
        let mut g = self.clone();
        for name in sources {
            let ix = g.node(name)?;
            let outgoing: Vec<_> = g
                .graph
                .edges_directed(ix, Direction::Outgoing)
                .map(|e| petgraph::visit::EdgeRef::id(&e))
                .collect();
            for e in outgoing {
                g.graph.remove_edge(e);
            }
        }
        Ok(g)
    }

    /// `Z(W)`: the nodes of `z` that are not ancestors of any node of `w` in
    /// this graph (the graph should already be `G_X̄`).
    fn z_of_w(&self, z: &Set, w: &Set) -> Result<Set, CausalError> {
        let mut ancestors_of_w = Set::new();
        for name in w {
            ancestors_of_w.extend(self.ancestors(name)?);
        }
        Ok(z.iter()
            .filter(|v| !ancestors_of_w.contains(*v))
            .cloned()
            .collect())
    }

    /// The ancestral set of `names`: the names themselves plus all their ancestors.
    fn ancestral_set(&self, names: &Set) -> Result<Set, CausalError> {
        let mut out = names.clone();
        for name in names {
            out.extend(self.ancestors(name)?);
        }
        Ok(out)
    }

    /// Is every node of `xs` d-separated from every node of `ys` given `given`?
    ///
    /// Method: restrict to the ancestral set of all query nodes, moralize it
    /// (connect co-parents, drop directions), delete `given`, and check whether
    /// any path connects `xs` to `ys`. Connected means d-connected.
    pub fn d_separated(
        &self,
        xs: &[&str],
        ys: &[&str],
        given: &[&str],
    ) -> Result<bool, CausalError> {
        let (xs, ys, given) = (to_set(xs), to_set(ys), to_set(given));
        self.check_known(&xs)?;
        self.check_known(&ys)?;
        self.check_known(&given)?;
        check_disjoint(&[&xs, &ys, &given])?;
        if xs.is_empty() || ys.is_empty() {
            return Ok(true);
        }

        let all: Set = xs.iter().chain(&ys).chain(&given).cloned().collect();
        let anc = self.ancestral_set(&all)?;

        // Moral graph over the ancestral set as an undirected adjacency map.
        let mut adj: BTreeMap<String, Set> = anc.iter().map(|n| (n.clone(), Set::new())).collect();
        for child in &anc {
            let child_ix = self.node(child)?;
            let parents: Vec<String> = self
                .graph
                .neighbors_directed(child_ix, Direction::Incoming)
                .map(|p| self.graph[p].clone())
                .filter(|p| anc.contains(p))
                .collect();
            for p in &parents {
                adj.get_mut(child).unwrap().insert(p.clone());
                adj.get_mut(p).unwrap().insert(child.clone());
            }
            for (i, a) in parents.iter().enumerate() {
                for b in &parents[i + 1..] {
                    adj.get_mut(a).unwrap().insert(b.clone());
                    adj.get_mut(b).unwrap().insert(a.clone());
                }
            }
        }

        // Search from xs, never entering the conditioning set.
        let mut seen: Set = xs.clone();
        let mut queue: VecDeque<String> = xs.iter().cloned().collect();
        while let Some(v) = queue.pop_front() {
            if ys.contains(&v) {
                return Ok(false);
            }
            for n in &adj[&v] {
                if !given.contains(n) && seen.insert(n.clone()) {
                    queue.push_back(n.clone());
                }
            }
        }
        Ok(true)
    }

    /// Rule 1 (insertion/deletion of observations):
    /// `P(y | do(x), z, w) = P(y | do(x), w)` if `(Y ⊥ Z | X, W)` in `G_X̄`.
    pub fn rule1_applies(
        &self,
        y: &[&str],
        x: &[&str],
        z: &[&str],
        w: &[&str],
    ) -> Result<bool, CausalError> {
        let (y, x, z, w) = (to_set(y), to_set(x), to_set(z), to_set(w));
        self.check_known(&y)?;
        self.check_known(&x)?;
        self.check_known(&z)?;
        self.check_known(&w)?;
        check_disjoint(&[&y, &x, &z, &w])?;
        let g = self.remove_incoming(&x)?;
        g.d_separated_sets(&y, &z, &x, &w)
    }

    /// Rule 2 (action/observation exchange):
    /// `P(y | do(x), do(z), w) = P(y | do(x), z, w)` if `(Y ⊥ Z | X, W)` in `G_X̄Z̲`.
    pub fn rule2_applies(
        &self,
        y: &[&str],
        x: &[&str],
        z: &[&str],
        w: &[&str],
    ) -> Result<bool, CausalError> {
        let (y, x, z, w) = (to_set(y), to_set(x), to_set(z), to_set(w));
        self.check_known(&y)?;
        self.check_known(&x)?;
        self.check_known(&z)?;
        self.check_known(&w)?;
        check_disjoint(&[&y, &x, &z, &w])?;
        let g = self.remove_incoming(&x)?.remove_outgoing(&z)?;
        g.d_separated_sets(&y, &z, &x, &w)
    }

    /// Rule 3 (insertion/deletion of actions):
    /// `P(y | do(x), do(z), w) = P(y | do(x), w)` if `(Y ⊥ Z | X, W)` in `G_X̄Z̄(W)`.
    pub fn rule3_applies(
        &self,
        y: &[&str],
        x: &[&str],
        z: &[&str],
        w: &[&str],
    ) -> Result<bool, CausalError> {
        let (y, x, z, w) = (to_set(y), to_set(x), to_set(z), to_set(w));
        self.check_known(&y)?;
        self.check_known(&x)?;
        self.check_known(&z)?;
        self.check_known(&w)?;
        check_disjoint(&[&y, &x, &z, &w])?;
        let g_x = self.remove_incoming(&x)?;
        let z_w = g_x.z_of_w(&z, &w)?;
        let g = g_x.remove_incoming(&z_w)?;
        g.d_separated_sets(&y, &z, &x, &w)
    }

    /// d-separation with the sets already converted: `Y ⊥ Z | X ∪ W`.
    fn d_separated_sets(&self, y: &Set, z: &Set, x: &Set, w: &Set) -> Result<bool, CausalError> {
        let y: Vec<&str> = y.iter().map(String::as_str).collect();
        let z: Vec<&str> = z.iter().map(String::as_str).collect();
        let given: Vec<&str> = x.iter().chain(w).map(String::as_str).collect();
        self.d_separated(&y, &z, &given)
    }
}
