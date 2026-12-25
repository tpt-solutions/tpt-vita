//! Core verification engine for tpt-vita.
//!
//! Two checkers live here:
//!
//! * [`smt`]: encodes a discrete-time linear model of drug and metabolite
//!   levels as SMT (linear real arithmetic, solved by Z3). The theorem is
//!   checked for every dosing schedule and initial state inside the declared
//!   intervals. UNSAT of the negated theorem gives a [`ProofCertificate`];
//!   SAT gives a [`CounterexampleTrace`].
//! * [`dtmc`]: a pure-Rust bounded reachability checker for discrete-time
//!   Markov chains. It replaces Storm, which is GPL-3.0 and cannot be used.
//!
//! Results apply only to the models supplied. They are not clinical evidence.

mod certificate;
mod dtmc;
mod error;
mod model;
mod smt;
mod theorem;

pub use certificate::{digest_of, public_key_of, sign, verify, SIGNATURE_LEN};
pub use dtmc::{check_bounded_reachability, Dtmc, ProbabilisticVerdict};
pub use error::ProverError;
pub use model::{Interval, LinearModel};
pub use smt::{prove_linear, Verdict};
pub use theorem::{Comparison, Theorem};
