//! `.http` request-file parsing, `{{variable}}` resolution and request
//! preparation — the transport-agnostic half of the HTTP client.
//!
//! The grammar follows the JetBrains/REST-Client convention:
//!
//! ```text
//! ### Get user
//! GET https://api.example.com/users/{{userId}}
//! Authorization: Bearer {{token}}
//!
//! ### Create user
//! @host = api.example.com
//! POST https://{{host}}/users
//! Content-Type: application/json
//!
//! { "name": "ada" }
//! ```
//!
//! `###` starts a named request, `Key: Value` lines are headers, the first
//! blank line ends the header block and everything after it is the body.
//! `@name = value` lines (anywhere outside a body) are file variables.
//! `{{name}}` placeholders are resolved against a caller-supplied variable
//! map; unresolved names are reported, never silently dropped.

mod parser;
mod variables;

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

pub use parser::parse;
pub use variables::{parse_env, prepare, prepare_with_file_vars, select, substitute};

/// A parsed `.http` file: requests in file order plus file-level variables.
#[derive(Debug, Clone, Default, Serialize)]
pub struct HttpFile {
    pub requests: Vec<HttpRequest>,
    pub variables: BTreeMap<String, String>,
}

/// One request block inside a `.http` file.
#[derive(Debug, Clone, Default, Serialize)]
pub struct HttpRequest {
    /// Name from the `### Name` separator line, if any.
    pub name: Option<String>,
    /// HTTP method, uppercased (`GET` when the request line omits it).
    pub method: String,
    /// Raw URL template — may contain `{{variables}}`.
    pub url: String,
    pub headers: Vec<HttpHeader>,
    /// Raw body template; empty when the request has no body.
    pub body: String,
}

/// A single `Name: Value` header line.
#[derive(Debug, Clone, Serialize)]
pub struct HttpHeader {
    pub name: String,
    pub value: String,
}

/// A request with every `{{variable}}` resolved against a variable map.
#[derive(Debug, Clone, Serialize)]
pub struct PreparedRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<HttpHeader>,
    /// `None` when the source request had an empty/whitespace body.
    pub body: Option<String>,
    /// Variable names that had no value after resolution — sorted, deduped.
    pub unresolved_variables: Vec<String>,
}

/// File- and CLI-supplied variables merged into the lookup map used by
/// [`prepare`]. File variables (`@name = value`) take precedence over
/// environment/CLI values, matching REST Client's local-over-global rule.
pub fn merge_variables(
    environment: &HashMap<String, String>,
    file: &BTreeMap<String, String>,
) -> HashMap<String, String> {
    let mut merged = environment.clone();
    for (k, v) in file {
        merged.insert(k.clone(), v.clone());
    }
    merged
}

#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    #[error("line {line}: {message}")]
    Parse { line: usize, message: String },
    #[error("no requests found in file")]
    Empty,
    #[error("request selector {0:?} matched nothing")]
    NotFound(String),
}

pub type HttpResult<T> = std::result::Result<T, HttpError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_variables_file_wins_over_environment() {
        let env: HashMap<String, String> = [
            ("a".to_string(), "env".to_string()),
            ("b".to_string(), "env".to_string()),
        ]
        .into_iter()
        .collect();
        let file: BTreeMap<String, String> = [("b".to_string(), "file".to_string())]
            .into_iter()
            .collect();
        let merged = merge_variables(&env, &file);
        assert_eq!(merged["a"], "env");
        assert_eq!(merged["b"], "file");
    }
}
