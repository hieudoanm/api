//! Pure request/response helpers: header text parsing, variable resolution,
//! `.http` serialization, and display formatting. No transport or UI here.

use std::collections::HashMap;

use open_api_core::{parse_http_env, prepare_http, HttpHeader, HttpRequest, PreparedRequest};

pub const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResponseSnapshot {
    pub status: u16,
    pub reason: String,
    pub headers_text: String,
    pub body: String,
    pub elapsed_ms: u128,
    pub content_type: String,
}

impl ResponseSnapshot {
    pub fn status_line(&self) -> String {
        if self.reason.is_empty() {
            format!("{} · {} ms", self.status, self.elapsed_ms)
        } else {
            format!("{} {} · {} ms", self.status, self.reason, self.elapsed_ms)
        }
    }

    pub fn language(&self) -> &'static str {
        let content_type = self.content_type.to_ascii_lowercase();
        if content_type.contains("json") {
            "json"
        } else if content_type.contains("html") {
            "html"
        } else if content_type.contains("xml") {
            "xml"
        } else if content_type.contains("yaml") || content_type.contains("yml") {
            "yaml"
        } else {
            ""
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryEntry {
    pub method: String,
    pub url: String,
    pub headers: String,
    pub body: String,
    pub vars: String,
    pub status: Option<u16>,
    pub error: Option<String>,
}

impl HistoryEntry {
    pub fn outcome(&self) -> String {
        if let Some(status) = self.status {
            status.to_string()
        } else if self.error.is_some() {
            "ERR".to_string()
        } else {
            "…".to_string()
        }
    }
}

pub fn parse_headers(text: &str) -> Result<Vec<HttpHeader>, String> {
    let mut headers = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            return Err(format!("header line {} must be `Name: Value`", index + 1));
        };
        let name = name.trim();
        if name.is_empty() || name.chars().any(char::is_whitespace) {
            return Err(format!("header line {} has an invalid name", index + 1));
        }
        headers.push(HttpHeader {
            name: name.to_string(),
            value: value.trim().to_string(),
        });
    }
    Ok(headers)
}

pub fn headers_to_text(headers: &[HttpHeader]) -> String {
    headers
        .iter()
        .map(|h| format!("{}: {}", h.name, h.value))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn build_request(
    method: &str,
    url: &str,
    headers_text: &str,
    body: &str,
) -> Result<HttpRequest, String> {
    let method = method.trim().to_ascii_uppercase();
    if method.is_empty() {
        return Err("choose an HTTP method".to_string());
    }
    let url = url.trim();
    if url.is_empty() {
        return Err("enter a URL".to_string());
    }
    Ok(HttpRequest {
        name: Some("Request".to_string()),
        method,
        url: url.to_string(),
        headers: parse_headers(headers_text)?,
        body: body.to_string(),
    })
}

pub fn prepare_request(request: &HttpRequest, vars_text: &str) -> Result<PreparedRequest, String> {
    let vars: HashMap<String, String> = parse_http_env(vars_text);
    let prepared = prepare_http(request, &vars);
    if prepared.unresolved_variables.is_empty() {
        Ok(prepared)
    } else {
        Err(format!(
            "unresolved variables: {}",
            prepared.unresolved_variables.join(", ")
        ))
    }
}

pub fn response_headers_text(headers: &[(String, String)]) -> String {
    headers
        .iter()
        .map(|(name, value)| format!("{name}: {value}"))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn content_type(headers: &[(String, String)]) -> String {
    headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

pub fn to_http_source(
    method: &str,
    url: &str,
    headers_text: &str,
    body: &str,
    vars_text: &str,
) -> String {
    let mut out = String::new();
    let mut vars: Vec<(String, String)> = parse_http_env(vars_text).into_iter().collect();
    vars.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, value) in vars {
        out.push_str(&format!("@{name} = {value}\n"));
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str("### Request\n");
    out.push_str(method.trim());
    out.push(' ');
    out.push_str(url.trim());
    out.push('\n');
    let headers = headers_text.trim_end();
    if !headers.is_empty() {
        out.push_str(headers);
        out.push('\n');
    }
    if !body.trim().is_empty() {
        out.push('\n');
        out.push_str(body.trim_end());
        out.push('\n');
    }
    out
}

pub fn compact_url(url: &str, max_chars: usize) -> String {
    let mut chars = url.chars();
    let compact: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{compact}…")
    } else {
        compact
    }
}
