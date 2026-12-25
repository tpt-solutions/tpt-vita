use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use tpt_vita_core::{Axiom, Relation};

use crate::patient::{MetabolizerStatus, PatientProfile};

/// An ontology axiom instantiated for one patient.
///
/// `rate_factor` scales the rate of the relation: when the subject is a gene
/// with a known phenotype, it is that gene's activity, otherwise 1.0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transition {
    pub relation: Relation,
    pub subject: String,
    pub object: String,
    pub rate_factor: f64,
}

/// The patient-specific state machine that the prover will check.
///
/// `parameters` holds the patient's phenotypes (e.g. `CYP2D6` ->
/// `PoorMetabolizer`). `transitions` holds the instantiated axioms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TwinStateMachine {
    pub patient_id: String,
    pub parameters: BTreeMap<String, MetabolizerStatus>,
    pub transitions: Vec<Transition>,
}

/// Instantiate ontology axioms with a patient's phenotypes.
///
/// Every axiom becomes one transition. Axioms are kept in the order given,
/// so callers that want a stable output should pass sorted axioms.
pub fn compile(patient: &PatientProfile, axioms: &[Axiom]) -> TwinStateMachine {
    let parameters = patient.phenotypes();
    let transitions = axioms
        .iter()
        .map(|axiom| {
            let rate_factor = parameters
                .get(axiom.subject.as_str())
                .map(|status| status.activity())
                .unwrap_or(1.0);
            Transition {
                relation: axiom.relation,
                subject: axiom.subject.as_str().to_string(),
                object: axiom.object.as_str().to_string(),
                rate_factor,
            }
        })
        .collect();

    TwinStateMachine {
        patient_id: patient.id.clone(),
        parameters,
        transitions,
    }
}

impl fmt::Display for TwinStateMachine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "TwinStateMachine for patient {}", self.patient_id)?;
        writeln!(f, "Parameters:")?;
        if self.parameters.is_empty() {
            writeln!(f, "  (none)")?;
        }
        for (gene, status) in &self.parameters {
            writeln!(f, "  {gene} = {status}")?;
        }
        writeln!(f, "Transitions:")?;
        if self.transitions.is_empty() {
            writeln!(f, "  (none)")?;
        }
        for t in &self.transitions {
            writeln!(
                f,
                "  {}({}, {}) rate x{:.2}",
                t.relation.name(),
                t.subject,
                t.object,
                t.rate_factor
            )?;
        }
        Ok(())
    }
}
