//! HTTP transport for prepared `.http` requests.
//!
//! Lives in `open-api-mcp` (a native crate) rather than `open-api-core`, which stays
//! pure/offline per its conventions. Both `open-api run` and the `http_run` MCP
//! tool go through [`execute`].

use std::time::Instant;

use open_api_core::PreparedRequest;
use ureq::http::{Method, Request, Uri};

/// Result of one executed request.
#[derive(Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub reason: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub elapsed_ms: u128,
}

/// Execute a [`PreparedRequest`] over HTTPS/HTTP via ureq.
///
/// All non-2xx statuses are returned as `Ok` — the caller decides whether a
/// 404 is an error. Transport-level failures (DNS, TLS, timeout) are `Err`.
pub fn execute(request: &PreparedRequest) -> Result<HttpResponse, String> {
    let method = Method::from_bytes(request.method.as_bytes())
        .map_err(|e| format!("invalid HTTP method {:?}: {}", request.method, e))?;
    let uri: Uri = request
        .url
        .parse()
        .map_err(|e| format!("invalid URL {:?}: {}", request.url, e))?;

    let mut builder = Request::builder().method(method).uri(uri);
    for header in &request.headers {
        builder = builder.header(&header.name, &header.value);
    }
    let started = Instant::now();
    let response = match &request.body {
        Some(body) => {
            let req = builder
                .body(body.clone())
                .map_err(|e| format!("failed to build request: {}", e))?;
            ureq::run(req)
        }
        None => {
            let req = builder
                .body(())
                .map_err(|e| format!("failed to build request: {}", e))?;
            ureq::run(req)
        }
    }
    .map_err(|e| format!("request failed: {}", e))?;
    let elapsed_ms = started.elapsed().as_millis();

    let status = response.status();
    let headers: Vec<(String, String)> = response
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_string(),
                value.to_str().unwrap_or("").to_string(),
            )
        })
        .collect();
    let reason = status.canonical_reason().unwrap_or("").to_string();

    let bytes = response
        .into_body()
        .read_to_vec()
        .map_err(|e| format!("failed to read response body: {}", e))?;
    let text = String::from_utf8_lossy(&bytes).into_owned();

    Ok(HttpResponse {
        status: status.as_u16(),
        reason,
        headers,
        body: text,
        elapsed_ms,
    })
}
