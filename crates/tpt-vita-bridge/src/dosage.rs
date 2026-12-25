//! Dosage vectors, e.g. `"0.5, 1.0, 2.0"` (mg/kg per administration).

use crate::error::BridgeError;

/// Parse comma- or whitespace-separated non-negative finite numbers.
pub fn parse_dosage(input: &str) -> Result<Vec<f64>, BridgeError> {
    let values: Vec<&str> = input
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .collect();
    if values.is_empty() {
        return Err(BridgeError::EmptyDosage);
    }
    values
        .into_iter()
        .map(|s| match s.parse::<f64>() {
            Ok(v) if v.is_finite() && v >= 0.0 => Ok(v),
            _ => Err(BridgeError::InvalidDosage {
                value: s.to_string(),
            }),
        })
        .collect()
}
