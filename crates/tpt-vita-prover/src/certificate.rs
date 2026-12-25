//! Digests and Ed25519 signatures for proof certificates.

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};
use tpt_vita_core::ProofCertificate;

use crate::error::ProverError;
use crate::model::LinearModel;
use crate::theorem::Theorem;

/// Length of an Ed25519 signature in bytes.
pub const SIGNATURE_LEN: usize = 64;

/// SHA-256 (hex) over the JSON encoding of the model and theorem.
pub fn digest_of(model: &LinearModel, theorem: &Theorem) -> Result<String, ProverError> {
    let body = serde_json::to_vec(&(model, theorem))
        .map_err(|e| ProverError::Serialization(e.to_string()))?;
    Ok(hex(&Sha256::digest(&body)))
}

/// The bytes a signature covers. The signature field itself is excluded.
fn signed_bytes(cert: &ProofCertificate) -> Vec<u8> {
    format!(
        "{}\n{}\n{}",
        cert.theorem, cert.model_digest, cert.states_checked
    )
    .into_bytes()
}

/// Return a copy of `cert` with an Ed25519 signature over its body.
pub fn sign(cert: &ProofCertificate, seed: &[u8]) -> Result<ProofCertificate, ProverError> {
    let key = signing_key(seed)?;
    let signature = key.sign(&signed_bytes(cert));
    let mut signed = cert.clone();
    signed.signature = Some(hex(&signature.to_bytes()));
    Ok(signed)
}

/// Check a certificate's signature against a public key (32 bytes).
/// Returns `Ok(false)` for a missing or invalid signature.
pub fn verify(cert: &ProofCertificate, public_key: &[u8]) -> Result<bool, ProverError> {
    let Some(sig_hex) = &cert.signature else {
        return Ok(false);
    };
    let key_bytes: [u8; 32] = public_key
        .try_into()
        .map_err(|_| ProverError::BadKeyLength)?;
    let key = VerifyingKey::from_bytes(&key_bytes).map_err(|_| ProverError::BadKeyLength)?;
    let sig_bytes = unhex(sig_hex).ok_or(ProverError::BadSignature)?;
    let sig_array: [u8; SIGNATURE_LEN] = sig_bytes
        .try_into()
        .map_err(|_| ProverError::BadSignature)?;
    let signature = Signature::from_bytes(&sig_array);
    Ok(key.verify(&signed_bytes(cert), &signature).is_ok())
}

/// The public key matching a 32-byte signing seed.
pub fn public_key_of(seed: &[u8]) -> Result<[u8; 32], ProverError> {
    Ok(signing_key(seed)?.verifying_key().to_bytes())
}

fn signing_key(seed: &[u8]) -> Result<SigningKey, ProverError> {
    let bytes: [u8; 32] = seed.try_into().map_err(|_| ProverError::BadKeyLength)?;
    Ok(SigningKey::from_bytes(&bytes))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}
