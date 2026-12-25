//! HTTP API tests, driving the request handler in-process (no socket).

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{Request, StatusCode};
use tpt_vita_runtime::server::{handle, AppState};

const GO: &str = include_str!("../../tpt-vita-ontology/fixtures/go_sample.ttl");
const NORMAL_VCF: &str = include_str!("../../tpt-vita-twin/fixtures/patient_normal.vcf");
const FASTA: &str = include_str!("../../tpt-vita-twin/fixtures/reference.fa");

fn hypothesis_body(smiles: &str) -> String {
    serde_json::json!({
        "hypothesis": { "smiles": smiles, "dosage": "0.9, 1.1" },
        "patient": { "id": "PatientX", "vcf": NORMAL_VCF, "fasta": FASTA },
        "ontology": [GO],
    })
    .to_string()
}

async fn send(req: Request<Full<Bytes>>) -> (StatusCode, serde_json::Value) {
    let response = handle(req, AppState::default()).await;
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, json)
}

fn post(body: String) -> Request<Full<Bytes>> {
    Request::post("/v1/hypotheses")
        .header("content-type", "application/json")
        .body(Full::new(Bytes::from(body)))
        .unwrap()
}

#[tokio::test]
async fn health_endpoint_is_up() {
    let req = Request::get("/healthz")
        .body(Full::new(Bytes::new()))
        .unwrap();
    let (status, _) = send(req).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn unknown_paths_are_not_found() {
    let req = Request::get("/nope").body(Full::new(Bytes::new())).unwrap();
    let (status, json) = send(req).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json["error"], "not found");
}

#[tokio::test]
async fn valid_hypothesis_returns_a_proof_as_json() {
    let (status, json) = send(post(hypothesis_body("CC(=O)Oc1ccccc1C(=O)O"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["outcome"]["verdict"], "proven");
    assert_eq!(json["theorem"], "Efficacy > 0.85 AND Toxicity < 0.01");
}

#[tokio::test]
async fn invalid_smiles_is_unprocessable_with_a_message() {
    let (status, json) = send(post(hypothesis_body("C("))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(json["error"].as_str().unwrap().contains("SMILES"));
}

#[tokio::test]
async fn malformed_json_is_a_bad_request() {
    let (status, json) = send(post("{not json".to_string())).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(json["error"].as_str().unwrap().starts_with("invalid JSON"));
}
