//! Bounded reachability for discrete-time Markov chains (pure Rust).
//!
//! This is the probabilistic checker that replaces Storm. It computes, for each
//! state, the probability of reaching a target set within `k` steps, by value
//! iteration over the transition matrix. Exact for finite chains; the only
//! error is floating-point rounding.

use crate::error::ProverError;

const STOCHASTIC_TOLERANCE: f64 = 1e-9;

/// A finite discrete-time Markov chain as sparse rows: `rows[s]` lists
/// `(next_state, probability)` pairs, which must sum to 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Dtmc {
    rows: Vec<Vec<(usize, f64)>>,
}

/// Result of a probabilistic threshold check.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProbabilisticVerdict {
    /// The probability of reaching the target within the bound, from the start state.
    pub probability: f64,
    /// Whether `probability` is strictly less than the threshold (the property `P < p`).
    pub holds: bool,
}

impl Dtmc {
    /// Validate and build a chain. Each row must sum to 1 and point at known states.
    pub fn new(rows: Vec<Vec<(usize, f64)>>) -> Result<Self, ProverError> {
        let n = rows.len();
        for (row, entries) in rows.iter().enumerate() {
            let mut sum = 0.0;
            for &(to, p) in entries {
                if to >= n {
                    return Err(ProverError::UnknownState { from: row, to });
                }
                if !(0.0..=1.0).contains(&p) {
                    return Err(ProverError::OutOfUnitRange(p));
                }
                sum += p;
            }
            if (sum - 1.0).abs() > STOCHASTIC_TOLERANCE {
                return Err(ProverError::NotStochastic { row, sum });
            }
        }
        Ok(Dtmc { rows })
    }

    pub fn state_count(&self) -> usize {
        self.rows.len()
    }

    /// For every state, the probability of reaching `target` within `steps` steps.
    pub fn bounded_reachability(&self, target: &[usize], steps: usize) -> Vec<f64> {
        let n = self.rows.len();
        let mut is_target = vec![false; n];
        for &t in target {
            if t < n {
                is_target[t] = true;
            }
        }
        let mut prob: Vec<f64> = is_target
            .iter()
            .map(|&b| if b { 1.0 } else { 0.0 })
            .collect();
        for _ in 0..steps {
            let next: Vec<f64> = (0..n)
                .map(|s| {
                    if is_target[s] {
                        1.0
                    } else {
                        self.rows[s].iter().map(|&(to, p)| p * prob[to]).sum()
                    }
                })
                .collect();
            prob = next;
        }
        prob
    }
}

/// Check `P(reach target within steps from start) < threshold`.
pub fn check_bounded_reachability(
    dtmc: &Dtmc,
    start: usize,
    target: &[usize],
    steps: usize,
    threshold: f64,
) -> Result<ProbabilisticVerdict, ProverError> {
    if start >= dtmc.state_count() {
        return Err(ProverError::UnknownState {
            from: start,
            to: start,
        });
    }
    let probability = dtmc.bounded_reachability(target, steps)[start];
    Ok(ProbabilisticVerdict {
        probability,
        holds: probability < threshold,
    })
}
