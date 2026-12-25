use std::fmt;

use serde::{Deserialize, Serialize};

/// A strict comparison used in a theorem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Comparison {
    /// Strictly greater than.
    Gt,
    /// Strictly less than.
    Lt,
}

impl fmt::Display for Comparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Comparison::Gt => ">",
            Comparison::Lt => "<",
        })
    }
}

/// `Efficacy > min_efficacy AND Toxicity < max_toxicity`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Theorem {
    pub min_efficacy: f64,
    pub max_toxicity: f64,
}

impl Theorem {
    /// The theorem from the design spec: `Efficacy > 0.85 AND Toxicity < 0.01`.
    pub fn spec_default() -> Self {
        Theorem {
            min_efficacy: 0.85,
            max_toxicity: 0.01,
        }
    }
}

impl fmt::Display for Theorem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Efficacy {} {} AND Toxicity {} {}",
            Comparison::Gt,
            self.min_efficacy,
            Comparison::Lt,
            self.max_toxicity
        )
    }
}
