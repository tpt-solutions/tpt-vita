use serde::{Deserialize, Serialize};

use crate::error::ProverError;

/// A closed interval of possible values.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Interval {
    pub lo: f64,
    pub hi: f64,
}

impl Interval {
    pub fn new(lo: f64, hi: f64) -> Result<Self, ProverError> {
        if !(lo.is_finite() && hi.is_finite()) || lo > hi {
            return Err(ProverError::InvalidInterval { lo, hi });
        }
        Ok(Interval { lo, hi })
    }
}

/// Discrete-time linear model with hourly steps.
///
/// Let `d_t` be the parent drug level, `m_t` the metabolite level, and `u_t`
/// the dose given at step `t` (chosen freely inside `dose`):
///
/// ```text
/// d_0 = 0,            d_{t+1} = (1 - elimination) * d_t + u_t
/// m_0 in initial,     m_{t+1} = (1 - clearance * activity) * m_t + conversion * elimination * d_t
/// Efficacy  = efficacy_gain  * d_T
/// Toxicity  = hERG blockade = herg_gain * m_T  (metabolite Y blocks the hERG channel)
/// ```
///
/// `activity` is the enzyme activity from the twin (see
/// `MetabolizerStatus::activity`), so a poor metabolizer clears the metabolite
/// more slowly and it accumulates. The model is linear so that Z3 can decide
/// it exactly (linear real arithmetic). It is a toy model for testing the
/// pipeline, not a pharmacokinetic model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinearModel {
    pub horizon: usize,
    pub elimination: f64,
    pub clearance: f64,
    pub activity: f64,
    pub conversion: f64,
    pub efficacy_gain: f64,
    pub herg_gain: f64,
    pub dose: Interval,
    pub initial_metabolite: Interval,
}

impl LinearModel {
    /// Check that all rates and gains are in range. Called before encoding.
    pub fn validate(&self) -> Result<(), ProverError> {
        if self.horizon == 0 {
            return Err(ProverError::InvalidHorizon(self.horizon));
        }
        for v in [
            self.elimination,
            self.clearance,
            self.activity,
            self.conversion,
        ] {
            if !(0.0..=1.0).contains(&v) {
                return Err(ProverError::OutOfUnitRange(v));
            }
        }
        for v in [self.efficacy_gain, self.herg_gain] {
            if !v.is_finite() || v < 0.0 {
                return Err(ProverError::OutOfUnitRange(v));
            }
        }
        Ok(())
    }

    /// Simulate one concrete trajectory for given doses and initial metabolite.
    /// Returns `(drug, metabolite)` levels for `t = 0..=horizon`.
    pub fn simulate(&self, doses: &[f64], initial_metabolite: f64) -> (Vec<f64>, Vec<f64>) {
        let mut drug = vec![0.0];
        let mut metabolite = vec![initial_metabolite];
        for t in 0..self.horizon {
            let d = drug[t];
            let m = metabolite[t];
            let u = doses.get(t).copied().unwrap_or(0.0);
            drug.push((1.0 - self.elimination) * d + u);
            metabolite.push(
                (1.0 - self.clearance * self.activity) * m + self.conversion * self.elimination * d,
            );
        }
        (drug, metabolite)
    }
}
