use serde::{Deserialize, Serialize};

/// Evidence that a theorem holds for every modelled biological state.
///
/// Types only for now: the signature field is filled in by the prover once a
/// signing crate has been chosen (see the prover section of the TODO).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProofCertificate {
    /// The theorem that was proven, e.g. `Efficacy > 0.85 AND Toxicity < 0.01`.
    pub theorem: String,
    /// Digest of the state machine and axioms the proof was run against.
    pub model_digest: String,
    /// Number of states explored by the checker.
    pub states_checked: u64,
    /// Detached signature over the certificate body, hex-encoded, if signed.
    pub signature: Option<String>,
}

/// One step of a counterexample, e.g. `t = 12h: Metabolite Y accumulates`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraceStep {
    pub time_hours: f64,
    pub description: String,
}

/// A run that violates the theorem, returned so the AI can redesign the drug.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CounterexampleTrace {
    /// The theorem that failed.
    pub theorem: String,
    pub steps: Vec<TraceStep>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counterexample_round_trips_through_json() {
        let trace = CounterexampleTrace {
            theorem: "Toxicity < 0.01".into(),
            steps: vec![TraceStep {
                time_hours: 12.0,
                description: "Metabolite Y accumulates due to CYP2D6 mutation".into(),
            }],
        };
        let json = serde_json::to_string(&trace).unwrap();
        let back: CounterexampleTrace = serde_json::from_str(&json).unwrap();
        assert_eq!(back, trace);
    }

    #[test]
    fn certificate_is_unsigned_by_default() {
        let cert = ProofCertificate {
            theorem: "Efficacy > 0.85".into(),
            model_digest: "abc".into(),
            states_checked: 10,
            signature: None,
        };
        assert!(cert.signature.is_none());
    }
}
