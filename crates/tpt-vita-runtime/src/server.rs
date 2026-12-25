//! HTTP API, built on hyper directly.
//!
//! `POST /v1/hypotheses` takes a [`HypothesisRequest`] as JSON and returns a
//! [`HypothesisResult`](crate::pipeline::HypothesisResult) with status 200, or
//! `{"error": ...}` with status 422 for bad input or when no model can be built.
//! `GET /healthz` returns `ok`.
//!
//! axum was considered first but its `sync_wrapper` dependency is Apache-2.0
//! only, which the licence policy bans; see docs/LICENSING.md.

use std::convert::Infallible;
use std::sync::Arc;

use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Body;
use hyper::header::CONTENT_TYPE;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use serde::Serialize;
use tokio::net::TcpListener;

use crate::pipeline::{run_hypothesis, HypothesisRequest};

/// Largest request body accepted, in bytes.
pub const MAX_BODY_BYTES: usize = 8 * 1024 * 1024;

/// Shared server state: the optional 32-byte Ed25519 seed for signing certificates.
#[derive(Clone, Default)]
pub struct AppState {
    pub signing_seed: Option<Arc<[u8; 32]>>,
}

/// Handle one request. Generic over the body so it can be tested without a socket.
pub async fn handle<B>(req: Request<B>, state: AppState) -> Response<Full<Bytes>>
where
    B: Body<Data = Bytes> + Send,
    B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    match (req.method(), req.uri().path()) {
        (&Method::GET, "/healthz") => text(StatusCode::OK, "ok"),
        (&Method::POST, "/v1/hypotheses") => post_hypothesis(req.into_body(), state).await,
        _ => json_error(StatusCode::NOT_FOUND, "not found".to_string()),
    }
}

async fn post_hypothesis<B>(body: B, state: AppState) -> Response<Full<Bytes>>
where
    B: Body<Data = Bytes> + Send,
    B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    let bytes = match Limited::new(body, MAX_BODY_BYTES).collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(e) => {
            return json_error(
                StatusCode::PAYLOAD_TOO_LARGE,
                format!("cannot read body: {e}"),
            )
        }
    };
    let request: HypothesisRequest = match serde_json::from_slice(&bytes) {
        Ok(r) => r,
        Err(e) => return json_error(StatusCode::BAD_REQUEST, format!("invalid JSON: {e}")),
    };

    // Z3 and the pipeline are CPU-bound; keep them off the async workers.
    let seed = state.signing_seed.clone();
    let joined = tokio::task::spawn_blocking(move || {
        run_hypothesis(&request, seed.as_deref().map(|s| s.as_slice()))
    })
    .await;

    match joined {
        Ok(Ok(result)) => json(StatusCode::OK, &result),
        Ok(Err(message)) => json_error(StatusCode::UNPROCESSABLE_ENTITY, message),
        Err(_) => json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal error".to_string(),
        ),
    }
}

/// Bind and serve until the process is stopped.
pub async fn serve(addr: &str, state: AppState) -> std::io::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    loop {
        let (stream, _) = listener.accept().await?;
        let state = state.clone();
        tokio::spawn(async move {
            let service = service_fn(move |req| {
                let state = state.clone();
                async move { Ok::<_, Infallible>(handle(req, state).await) }
            });
            if let Err(e) = http1::Builder::new()
                .serve_connection(TokioIo::new(stream), service)
                .await
            {
                eprintln!("connection error: {e}");
            }
        });
    }
}

fn json<T: Serialize>(status: StatusCode, value: &T) -> Response<Full<Bytes>> {
    match serde_json::to_vec_pretty(value) {
        Ok(bytes) => respond(status, "application/json", bytes),
        Err(_) => json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "serialization failed".to_string(),
        ),
    }
}

fn json_error(status: StatusCode, message: String) -> Response<Full<Bytes>> {
    let body = serde_json::json!({ "error": message }).to_string();
    respond(status, "application/json", body.into_bytes())
}

fn text(status: StatusCode, body: &'static str) -> Response<Full<Bytes>> {
    respond(
        status,
        "text/plain; charset=utf-8",
        body.as_bytes().to_vec(),
    )
}

fn respond(status: StatusCode, content_type: &'static str, body: Vec<u8>) -> Response<Full<Bytes>> {
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, content_type)
        .body(Full::new(Bytes::from(body)))
        .expect("static response parts are valid")
}
