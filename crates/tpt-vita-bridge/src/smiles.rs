//! SMILES parser for the organic subset, including bracket atoms, branches,
//! ring closures (`1`-`9` and `%nn`), disconnected parts (`.`), and the
//! bond symbols `-`, `=`, `#`, `:` and the directional `/`, `\` (read as single).
//!
//! Stereochemistry (`@`, `@@`, `/`, `\`) is parsed and ignored. Implicit
//! hydrogens are not computed; the graph stores heavy atoms only.

use std::collections::{BTreeMap, HashMap};

use crate::error::BridgeError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BondOrder {
    Single,
    Double,
    Triple,
    Aromatic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atom {
    /// Element symbol as written, e.g. `C`, `Cl`, `n` (aromatic nitrogen is `N` with `aromatic`).
    pub element: String,
    pub aromatic: bool,
    /// Explicit hydrogen count from a bracket atom, e.g. `[nH]` has 1.
    pub explicit_hydrogens: u8,
    pub charge: i8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bond {
    pub from: usize,
    pub to: usize,
    pub order: BondOrder,
}

/// A molecule as an undirected graph of heavy atoms.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MolecularGraph {
    pub atoms: Vec<Atom>,
    pub bonds: Vec<Bond>,
}

// Longest first, so that "Cl" and "Br" are not read as "C" and "B".
const ORGANIC: &[&str] = &["Cl", "Br", "B", "C", "N", "O", "P", "S", "F", "I"];
const AROMATIC_ORGANIC: &[(char, &str)] = &[
    ('b', "B"),
    ('c', "C"),
    ('n', "N"),
    ('o', "O"),
    ('p', "P"),
    ('s', "S"),
];

impl MolecularGraph {
    /// Parse a SMILES string.
    pub fn parse(input: &str) -> Result<Self, BridgeError> {
        Parser::new(input).run()
    }

    pub fn heavy_atom_count(&self) -> usize {
        self.atoms.len()
    }

    /// Count of heavy atoms per element symbol, aromatic or not.
    pub fn element_counts(&self) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for atom in &self.atoms {
            *counts.entry(atom.element.clone()).or_insert(0) += 1;
        }
        counts
    }

    /// Number of rings, from the cyclomatic number `bonds - atoms + components`.
    pub fn ring_count(&self) -> usize {
        let components = self.component_count();
        (self.bonds.len() + components).saturating_sub(self.atoms.len())
    }

    fn component_count(&self) -> usize {
        let n = self.atoms.len();
        let mut parent: Vec<usize> = (0..n).collect();
        fn find(parent: &mut [usize], x: usize) -> usize {
            let mut x = x;
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }
        for b in &self.bonds {
            let (a, c) = (find(&mut parent, b.from), find(&mut parent, b.to));
            parent[a] = c;
        }
        (0..n).filter(|&i| find(&mut parent, i) == i).count()
    }
}

struct Parser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    graph: MolecularGraph,
    /// Atom index each open branch returns to.
    branch_stack: Vec<usize>,
    /// Atom that the next atom will bond to (None at the start or after `.`).
    prev: Option<usize>,
    /// Pending bond symbol set before the next atom or ring closure.
    pending_bond: Option<BondOrder>,
    /// Open ring closures: label -> (atom index, bond symbol written there).
    rings: HashMap<u32, (usize, Option<BondOrder>)>,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        Parser {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            graph: MolecularGraph::default(),
            branch_stack: Vec::new(),
            prev: None,
            pending_bond: None,
            rings: HashMap::new(),
        }
    }

    fn err(&self, message: impl Into<String>) -> BridgeError {
        BridgeError::Smiles {
            position: self.pos,
            message: message.into(),
        }
    }

    fn run(mut self) -> Result<MolecularGraph, BridgeError> {
        if self.src.trim().is_empty() {
            return Err(self.err("empty SMILES"));
        }
        while self.pos < self.bytes.len() {
            let c = self.bytes[self.pos] as char;
            match c {
                '(' => {
                    let anchor = self
                        .prev
                        .ok_or_else(|| self.err("branch with no atom before it"))?;
                    self.branch_stack.push(anchor);
                    self.pos += 1;
                }
                ')' => {
                    self.prev = Some(
                        self.branch_stack
                            .pop()
                            .ok_or_else(|| self.err("unmatched ')'"))?,
                    );
                    self.pos += 1;
                }
                '.' => {
                    self.prev = None;
                    self.pending_bond = None;
                    self.pos += 1;
                }
                '-' => self.set_bond(BondOrder::Single)?,
                '/' | '\\' => self.set_bond(BondOrder::Single)?,
                '=' => self.set_bond(BondOrder::Double)?,
                '#' => self.set_bond(BondOrder::Triple)?,
                ':' => self.set_bond(BondOrder::Aromatic)?,
                '0'..='9' => {
                    self.pos += 1;
                    self.ring_label(c.to_digit(10).unwrap())?;
                }
                '%' => {
                    let digits = self.src.get(self.pos + 1..self.pos + 3).unwrap_or("");
                    let label: u32 = digits
                        .parse()
                        .map_err(|_| self.err("'%' must be followed by two digits"))?;
                    self.pos += 3;
                    self.ring_label(label)?;
                }
                '[' => self.bracket_atom()?,
                '*' => {
                    self.pos += 1;
                    self.push_atom(Atom {
                        element: "*".into(),
                        aromatic: false,
                        explicit_hydrogens: 0,
                        charge: 0,
                    });
                }
                _ => {
                    if let Some(atom) = self.organic_atom()? {
                        self.push_atom(atom);
                    } else {
                        return Err(self.err(format!("unexpected character {c:?}")));
                    }
                }
            }
        }
        if !self.branch_stack.is_empty() {
            return Err(self.err("unclosed '('"));
        }
        if let Some(label) = self.rings.keys().min() {
            return Err(self.err(format!("ring closure {label} is never closed")));
        }
        Ok(self.graph)
    }

    fn set_bond(&mut self, order: BondOrder) -> Result<(), BridgeError> {
        if self.prev.is_none() {
            return Err(self.err("bond symbol with no atom before it"));
        }
        self.pending_bond = Some(order);
        self.pos += 1;
        Ok(())
    }

    /// Parse an organic-subset atom at the current position, if there is one.
    fn organic_atom(&mut self) -> Result<Option<Atom>, BridgeError> {
        let rest = &self.src[self.pos..];
        for sym in ORGANIC {
            if rest.starts_with(sym) {
                self.pos += sym.len();
                return Ok(Some(Atom {
                    element: (*sym).into(),
                    aromatic: false,
                    explicit_hydrogens: 0,
                    charge: 0,
                }));
            }
        }
        let c = rest.chars().next().unwrap_or('\0');
        if let Some((_, sym)) = AROMATIC_ORGANIC.iter().find(|(lc, _)| *lc == c) {
            self.pos += 1;
            return Ok(Some(Atom {
                element: (*sym).into(),
                aromatic: true,
                explicit_hydrogens: 0,
                charge: 0,
            }));
        }
        Ok(None)
    }

    /// Parse `[...]`: isotope, element, chirality, H count, charge, class.
    fn bracket_atom(&mut self) -> Result<(), BridgeError> {
        let start = self.pos;
        let close = self.src[start..]
            .find(']')
            .ok_or_else(|| self.err("unclosed '['"))?
            + start;
        let inner = &self.src[start + 1..close];
        self.pos = close + 1;

        // Isotope: leading digits are ignored.
        let body = inner.trim_start_matches(|c: char| c.is_ascii_digit());
        let mut rest = body;
        let (element, aromatic) = match rest.chars().next() {
            Some('*') => {
                rest = &rest[1..];
                ("*".to_string(), false)
            }
            Some(c) if c.is_ascii_uppercase() => {
                let two: String = rest.chars().take(2).collect();
                if two.len() == 2 && is_two_letter_element(&two) {
                    rest = &rest[2..];
                    (two, false)
                } else {
                    rest = &rest[1..];
                    (c.to_string(), false)
                }
            }
            Some(c) => {
                let sym = AROMATIC_ORGANIC
                    .iter()
                    .find(|(lc, _)| *lc == c)
                    .map(|(_, sym)| *sym)
                    .ok_or_else(|| self.err(format!("bad element in bracket atom [{inner}]")))?;
                rest = &rest[c.len_utf8()..];
                (sym.to_string(), true)
            }
            None => return Err(self.err("empty bracket atom")),
        };

        // Chirality (ignored), hydrogens, charge, atom class.
        let mut explicit_hydrogens = 0u8;
        let mut charge = 0i8;
        rest = rest.trim_start_matches('@');
        if let Some(after_h) = rest.strip_prefix('H') {
            let digits: String = after_h.chars().take_while(|c| c.is_ascii_digit()).collect();
            explicit_hydrogens = if digits.is_empty() {
                1
            } else {
                digits.parse().map_err(|_| self.err("bad hydrogen count"))?
            };
            rest = &after_h[digits.len()..];
        }
        if let Some(sign) = rest.chars().next().filter(|c| *c == '+' || *c == '-') {
            let unit: i8 = if sign == '+' { 1 } else { -1 };
            let after = &rest[1..];
            let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            charge = unit
                * if digits.is_empty() {
                    1
                } else {
                    digits.parse().map_err(|_| self.err("bad charge"))?
                };
            rest = &after[digits.len()..];
        }
        if let Some(after_colon) = rest.strip_prefix(':') {
            if after_colon.is_empty() || !after_colon.chars().all(|c| c.is_ascii_digit()) {
                return Err(self.err(format!("bad atom class in [{inner}]")));
            }
            rest = "";
        }
        if !rest.is_empty() {
            return Err(self.err(format!("unsupported bracket content {rest:?} in [{inner}]")));
        }

        self.push_atom(Atom {
            element,
            aromatic,
            explicit_hydrogens,
            charge,
        });
        Ok(())
    }

    fn push_atom(&mut self, atom: Atom) {
        let idx = self.graph.atoms.len();
        let aromatic_pair = |a: &Atom, b: &Atom| a.aromatic && b.aromatic;
        self.graph.atoms.push(atom);
        if let Some(prev) = self.prev {
            let order = self.pending_bond.take().unwrap_or_else(|| {
                if aromatic_pair(&self.graph.atoms[prev], &self.graph.atoms[idx]) {
                    BondOrder::Aromatic
                } else {
                    BondOrder::Single
                }
            });
            self.graph.bonds.push(Bond {
                from: prev,
                to: idx,
                order,
            });
        }
        self.pending_bond = None;
        self.prev = Some(idx);
    }

    fn ring_label(&mut self, label: u32) -> Result<(), BridgeError> {
        let here = self
            .prev
            .ok_or_else(|| self.err("ring closure with no atom"))?;
        let written = self.pending_bond.take();
        if let Some((other, other_bond)) = self.rings.remove(&label) {
            if other == here {
                return Err(self.err("ring closure bonds an atom to itself"));
            }
            let order = written.or(other_bond).unwrap_or_else(|| {
                if self.graph.atoms[other].aromatic && self.graph.atoms[here].aromatic {
                    BondOrder::Aromatic
                } else {
                    BondOrder::Single
                }
            });
            self.graph.bonds.push(Bond {
                from: other,
                to: here,
                order,
            });
        } else {
            self.rings.insert(label, (here, written));
        }
        Ok(())
    }
}

/// Two-letter element symbols that may appear inside brackets or as organic atoms.
fn is_two_letter_element(sym: &str) -> bool {
    matches!(
        sym,
        "Cl" | "Br"
            | "Na"
            | "Mg"
            | "Si"
            | "Se"
            | "Fe"
            | "Zn"
            | "Li"
            | "Ca"
            | "Cu"
            | "Co"
            | "Mn"
            | "Ni"
            | "Hg"
            | "Pt"
            | "Gd"
            | "Sn"
            | "As"
            | "Al"
            | "Ag"
            | "Au"
            | "Ru"
            | "Rh"
            | "Pd"
            | "Ba"
            | "Bi"
            | "Ga"
            | "Ge"
            | "He"
            | "Ne"
            | "Ar"
            | "Kr"
            | "Xe"
            | "Rb"
            | "Sr"
            | "Cs"
            | "Te"
            | "Tl"
            | "Pb"
            | "Cr"
            | "Ti"
            | "Mo"
            | "Zr"
            | "Nb"
            | "Sb"
            | "Ce"
            | "Eu"
            | "Tb"
            | "Yb"
            | "Lu"
            | "Hf"
            | "Ta"
            | "Re"
            | "Os"
            | "Ir"
            | "Cd"
            | "In"
            | "Sm"
            | "Nd"
            | "Pr"
            | "La"
            | "Ho"
            | "Er"
            | "Tm"
            | "Dy"
    )
}
