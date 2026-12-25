//! SMT encoding of [`LinearModel`] and the proof / counterexample decision.

use tpt_vita_core::{CounterexampleTrace, ProofCertificate, TraceStep};
use z3::ast::{Bool, Real};
use z3::{SatResult, Solver};

use crate::certificate::{digest_of, sign};
use crate::error::ProverError;
use crate::model::LinearModel;
use crate::theorem::Theorem;

/// Denominator used when turning an f64 into an exact rational for Z3.
const SCALE: i64 = 1_000_000;

/// Outcome of checking a theorem against a model.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// The theorem holds for every state inside the model's intervals.
    Proven(ProofCertificate),
    /// A concrete state where the theorem fails.
    Refuted(CounterexampleTrace),
}

/// Check `theorem` against `model` for all doses and initial metabolite levels
/// inside the model's intervals.
///
/// The negated theorem is asserted together with the dynamics. UNSAT means the
/// theorem holds for all states (a proof); SAT gives a witness state that is
/// replayed to build the counterexample trace. If `signing_seed` is given, a
/// proof certificate is signed with it (Ed25519, 32-byte seed).
pub fn prove_linear(
    model: &LinearModel,
    theorem: &Theorem,
    signing_seed: Option<&[u8]>,
) -> Result<Verdict, ProverError> {
    model.validate()?;
    let n = model.horizon;

    // Model generation must be enabled, or the solver returns no model for SAT.
    z3::set_global_param("model", "true");
    let solver = Solver::new();
    let doses: Vec<Real> = (0..n).map(|t| Real::new_const(format!("u_{t}"))).collect();
    let m0 = Real::new_const("m_init");
    let drug: Vec<Real> = (0..=n).map(|t| Real::new_const(format!("d_{t}"))).collect();
    let met: Vec<Real> = (0..=n).map(|t| Real::new_const(format!("m_{t}"))).collect();

    // Parameter ranges: every dose and the initial metabolite level.
    for u in &doses {
        solver.assert(u.ge(&rat(model.dose.lo)?));
        solver.assert(u.le(&rat(model.dose.hi)?));
    }
    solver.assert(m0.ge(&rat(model.initial_metabolite.lo)?));
    solver.assert(m0.le(&rat(model.initial_metabolite.hi)?));

    // Dynamics, exactly as documented on LinearModel.
    let keep_drug = rat(1.0 - model.elimination)?;
    let keep_met = rat(1.0 - model.clearance * model.activity)?;
    let produce = rat(model.conversion * model.elimination)?;
    solver.assert(drug[0].eq(rat(0.0)?));
    solver.assert(met[0].eq(&m0));
    for t in 0..n {
        solver.assert(drug[t + 1].eq(&(&drug[t] * &keep_drug) + &doses[t]));
        solver.assert(met[t + 1].eq(&(&met[t] * &keep_met) + &(&drug[t] * &produce)));
    }

    // Efficacy and toxicity at the final step.
    let efficacy = &drug[n] * rat(model.efficacy_gain)?;
    let toxicity = &met[n] * rat(model.herg_gain)?;
    let min_eff = rat(theorem.min_efficacy)?;
    let max_tox = rat(theorem.max_toxicity)?;
    let theorem_holds = Bool::and(&[efficacy.gt(&min_eff), toxicity.lt(&max_tox)]);
    solver.assert(theorem_holds.not());

    match solver.check() {
        SatResult::Unsat => {
            let model_digest = digest_of(model, theorem)?;
            let mut cert = ProofCertificate {
                theorem: theorem.to_string(),
                model_digest,
                states_checked: (n as u64) + 1,
                signature: None,
            };
            if let Some(seed) = signing_seed {
                cert = sign(&cert, seed)?;
            }
            Ok(Verdict::Proven(cert))
        }
        SatResult::Sat => {
            let z3_model = solver.get_model().ok_or(ProverError::MissingModel)?;
            let read = |x: &Real| -> Result<f64, ProverError> {
                let value = z3_model.eval(x, true).ok_or(ProverError::MissingModel)?;
                numeral_to_f64(&value).ok_or(ProverError::MissingModel)
            };
            let doses_value: Vec<f64> = doses.iter().map(read).collect::<Result<_, _>>()?;
            let initial = read(&m0)?;

            // Replay the witness so every step is consistent with the model.
            let (drug_levels, met_levels) = model.simulate(&doses_value, initial);
            let mut steps: Vec<TraceStep> = (0..=n)
                .map(|t| TraceStep {
                    time_hours: t as f64,
                    description: format!(
                        "drug {:.4}, metabolite Y {:.4}, hERG blockade {:.4}",
                        drug_levels[t],
                        met_levels[t],
                        model.herg_gain * met_levels[t]
                    ),
                })
                .collect();
            let efficacy_value = model.efficacy_gain * drug_levels[n];
            let toxicity_value = model.herg_gain * met_levels[n];
            steps.push(TraceStep {
                time_hours: n as f64,
                description: format!(
                    "efficacy {efficacy_value:.4} (need > {}), hERG blockade {toxicity_value:.4} = toxicity (need < {})",
                    theorem.min_efficacy, theorem.max_toxicity
                ),
            });
            Ok(Verdict::Refuted(CounterexampleTrace {
                theorem: theorem.to_string(),
                steps,
            }))
        }
        SatResult::Unknown => Err(ProverError::SolverUnknown(
            solver.get_reason_unknown().unwrap_or_default(),
        )),
    }
}

/// An exact rational for an f64, with precision 1e-6.
fn rat(x: f64) -> Result<Real, ProverError> {
    let scaled = (x * SCALE as f64).round();
    if !x.is_finite() || scaled.abs() > i64::MAX as f64 / 4.0 {
        return Err(ProverError::NotRepresentable(x));
    }
    Ok(Real::from_rational(scaled as i64, SCALE))
}

/// The f64 value of a Z3 numeral. Z3 prints huge rationals as `(/ a b)` with
/// decimal integers, which do not fit `as_rational`, so fall back to parsing.
fn numeral_to_f64(value: &Real) -> Option<f64> {
    if let Some((num, den)) = value.as_rational() {
        return Some(num as f64 / den as f64);
    }
    let text = value.to_string();
    let (negative, body) = match text.strip_prefix("(- ") {
        Some(rest) => (true, rest.trim_end_matches(')')),
        None => (false, text.as_str()),
    };
    let magnitude = match body.strip_prefix("(/ ") {
        Some(rest) => {
            let rest = rest.trim_end_matches(')');
            let mut parts = rest.split_whitespace();
            let num: f64 = parts.next()?.parse().ok()?;
            let den: f64 = parts.next()?.parse().ok()?;
            num / den
        }
        None => body.parse().ok()?,
    };
    Some(if negative { -magnitude } else { magnitude })
}
