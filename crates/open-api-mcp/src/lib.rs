//! MCP (Model Context Protocol) server for api.
//!
//! Speaks newline-delimited JSON-RPC 2.0 over stdio, protocol version
//! `2024-11-05` — the same shape MCP clients expect:
//! `initialize` → `notifications/initialized` → `tools/list` → `tools/call`.
//!
//! The core is [`handle_message`], which maps one JSON-RPC message to an
//! optional response — testable without stdio. [`serve`] runs the stdio loop.

use std::collections::HashMap;
use std::io::{BufRead, Write};

use serde_json::{json, Value};

use open_api_core::{
    convert_openapi, merge_variables, parse_http, parse_http_env, parse_openapi, prepare_http,
    select_http, ClientFormat, ConvertOptions, HttpFile,
};

pub mod http_exec;

const PROTOCOL_VERSION: &str = "2024-11-05";
const SERVER_NAME: &str = "open-api";
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Tool definitions exposed via `tools/list`.
fn tools() -> Value {
    json!([
        {
            "name": "list_formats",
            "description": "List the API client collection formats open.api can emit (postman, bruno, insomnia, hoppscotch, rest-client, thunder-client, yaak, hurl, kreya, curl).",
            "inputSchema": {"type": "object", "properties": {}}
        },
        {
            "name": "openapi_info",
            "description": "Parse an OpenAPI 3.x document (JSON or YAML) and return a summary: title, version, description, servers, and folders with their request counts. Provide `source` (spec text) or `path` (file on disk).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": {"type": "string", "description": "OpenAPI document text"},
                    "path": {"type": "string", "description": "Path to an OpenAPI JSON/YAML file"}
                }
            }
        },
        {
            "name": "convert_openapi",
            "description": "Convert an OpenAPI 3.x document into API client collection files. Returns the generated files as {format, path, content} entries — the caller decides where to write them. `formats` accepts a comma-separated list or \"all\" (default: postman).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": {"type": "string", "description": "OpenAPI document text"},
                    "path": {"type": "string", "description": "Path to an OpenAPI JSON/YAML file"},
                    "formats": {"type": "string", "description": "Comma-separated formats or \"all\" (default \"postman\")"},
                    "name": {"type": "string", "description": "Collection name override (default: info.title)"},
                    "base_url": {"type": "string", "description": "Base URL override for all requests"}
                }
            }
        },
        {
            "name": "http_parse",
            "description": "Parse a `.http` request file (REST Client / JetBrains Http Client format) and return its requests and `@file` variables. Provide `source` (file text) or `path` (file on disk).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": {"type": "string", "description": ".http file text"},
                    "path": {"type": "string", "description": "Path to a .http file"}
                }
            }
        },
        {
            "name": "http_prepare",
            "description": "Parse a `.http` file, resolve `{{variables}}` and return the prepared request(s) without executing them. `request` selects by name or 1-based index (omit/\"all\" for every request); `vars` is a JSON object of extra variables; `env_file` loads KEY=VALUE pairs. File `@vars` override env_file; `vars` overrides everything.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": {"type": "string", "description": ".http file text"},
                    "path": {"type": "string", "description": "Path to a .http file"},
                    "request": {"type": "string", "description": "Request name or 1-based index (default: all)"},
                    "vars": {"type": "object", "description": "Extra variables, highest precedence"},
                    "env_file": {"type": "string", "description": "Path to a KEY=VALUE env file"}
                }
            }
        },
        {
            "name": "http_run",
            "description": "Parse a `.http` file, resolve variables and execute the selected request(s) over HTTP(S). Returns status, headers, body and elapsed time per request. Non-2xx statuses are returned, not errors; transport failures appear as `error` on that request.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": {"type": "string", "description": ".http file text"},
                    "path": {"type": "string", "description": "Path to a .http file"},
                    "request": {"type": "string", "description": "Request name or 1-based index (default: all)"},
                    "vars": {"type": "object", "description": "Extra variables, highest precedence"},
                    "env_file": {"type": "string", "description": "Path to a KEY=VALUE env file"}
                }
            }
        }
    ])
}

fn tool_result(payload: Value) -> Value {
    json!({
        "content": [{"type": "text", "text": payload.to_string()}],
        "isError": false
    })
}

fn tool_error(message: &str) -> Value {
    json!({
        "content": [{"type": "text", "text": message}],
        "isError": true
    })
}

fn arg_str<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

/// Resolve the OpenAPI document text from `source` or `path`.
fn spec_source(args: &Value) -> Result<String, String> {
    if let Some(source) = arg_str(args, "source") {
        return Ok(source.to_string());
    }
    if let Some(path) = arg_str(args, "path") {
        return std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path, e));
    }
    Err("missing required argument: source or path".to_string())
}

fn parse_formats_arg(value: Option<&str>) -> Result<Vec<ClientFormat>, String> {
    let Some(raw) = value else {
        return Ok(vec![ClientFormat::Postman]);
    };
    let mut formats = Vec::new();
    for part in raw.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.eq_ignore_ascii_case("all") {
            for format in ClientFormat::ALL {
                if !formats.contains(&format) {
                    formats.push(format);
                }
            }
            continue;
        }
        let format = ClientFormat::parse(trimmed).ok_or_else(|| {
            format!(
                "unsupported format {trimmed}; expected one of: postman, bruno, insomnia, hoppscotch, rest-client, thunder-client, yaak, hurl, kreya, curl"
            )
        })?;
        if !formats.contains(&format) {
            formats.push(format);
        }
    }
    if formats.is_empty() {
        return Err("no formats given".to_string());
    }
    Ok(formats)
}

fn convert_options(args: &Value) -> ConvertOptions {
    ConvertOptions {
        collection_name: arg_str(args, "name").map(str::to_string),
        base_url: arg_str(args, "base_url").map(str::to_string),
    }
}

/// `.http` source text from `source` or `path` (same contract as specs).
fn http_source(args: &Value) -> Result<String, String> {
    spec_source(args)
}

/// Variables from the `vars` JSON object argument.
fn vars_arg(args: &Value) -> Result<HashMap<String, String>, String> {
    let mut vars = HashMap::new();
    if let Some(obj) = args.get("vars") {
        let obj = obj
            .as_object()
            .ok_or_else(|| "vars must be a JSON object".to_string())?;
        for (key, value) in obj {
            let value = value
                .as_str()
                .ok_or_else(|| format!("vars.{} must be a string", key))?;
            vars.insert(key.clone(), value.to_string());
        }
    }
    Ok(vars)
}

/// Parse the `.http` source and merge variables with precedence
/// env_file < file `@vars` < `vars` argument.
fn http_context(args: &Value) -> Result<(HttpFile, HashMap<String, String>), String> {
    let source = http_source(args)?;
    let file = parse_http(&source).map_err(|e| e.to_string())?;

    let mut env = HashMap::new();
    if let Some(path) = arg_str(args, "env_file") {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read env_file {}: {}", path, e))?;
        env.extend(parse_http_env(&text));
    }
    let mut vars = merge_variables(&env, &file.variables);
    vars.extend(vars_arg(args)?);
    Ok((file, vars))
}

fn selected_requests<'a>(
    file: &'a HttpFile,
    args: &Value,
) -> Result<Vec<&'a open_api_core::HttpRequest>, String> {
    let selector = arg_str(args, "request").unwrap_or("");
    select_http(file, selector).map_err(|e| e.to_string())
}

fn call_tool(name: &str, args: &Value) -> Value {
    match name {
        "list_formats" => {
            let formats: Vec<&str> = ClientFormat::ALL.iter().map(|f| f.as_str()).collect();
            tool_result(json!({"formats": formats}))
        }
        "openapi_info" => {
            match spec_source(args).and_then(|src| parse_openapi(&src).map_err(|e| e.to_string())) {
                Ok(collection) => {
                    let folders: Vec<Value> = collection
                        .folders
                        .iter()
                        .map(|f| {
                            json!({
                                "name": f.name,
                                "requests": f.requests.len(),
                            })
                        })
                        .collect();
                    let requests: usize = collection.folders.iter().map(|f| f.requests.len()).sum();
                    tool_result(json!({
                        "name": collection.name,
                        "description": collection.description,
                        "version": collection.version,
                        "servers": collection.servers,
                        "folders": folders,
                        "requests": requests,
                    }))
                }
                Err(e) => tool_error(&e),
            }
        }
        "convert_openapi" => {
            let formats = match parse_formats_arg(arg_str(args, "formats")) {
                Ok(f) => f,
                Err(e) => return tool_error(&e),
            };
            let source = match spec_source(args) {
                Ok(s) => s,
                Err(e) => return tool_error(&e),
            };
            let options = convert_options(args);
            let mut files = Vec::new();
            for format in formats {
                match convert_openapi(&source, format, &options) {
                    Ok(mut produced) => files.append(&mut produced),
                    Err(e) => return tool_error(&format!("{}: {}", format.as_str(), e)),
                }
            }
            let files: Vec<Value> = files
                .iter()
                .map(|f| {
                    json!({
                        "format": f.format.as_str(),
                        "path": f.path,
                        "content": f.content,
                    })
                })
                .collect();
            tool_result(json!({"files": files, "count": files.len()}))
        }
        "http_parse" => {
            match http_source(args).and_then(|src| parse_http(&src).map_err(|e| e.to_string())) {
                Ok(file) => tool_result(json!(file)),
                Err(e) => tool_error(&e),
            }
        }
        "http_prepare" => match http_context(args).and_then(|(file, vars)| {
            selected_requests(&file, args).map(|reqs| {
                reqs.iter()
                    .map(|r| prepare_http(r, &vars))
                    .collect::<Vec<_>>()
            })
        }) {
            Ok(prepared) => tool_result(json!({"requests": prepared})),
            Err(e) => tool_error(&e),
        },
        "http_run" => match http_context(args) {
            Err(e) => tool_error(&e),
            Ok((file, vars)) => match selected_requests(&file, args) {
                Err(e) => tool_error(&e),
                Ok(reqs) => {
                    let results: Vec<Value> = reqs
                        .iter()
                        .map(|req| {
                            let prepared = prepare_http(req, &vars);
                            let mut entry = json!({
                                "name": req.name,
                                "method": prepared.method,
                                "url": prepared.url,
                                "unresolved_variables": prepared.unresolved_variables,
                            });
                            match http_exec::execute(&prepared) {
                                Ok(resp) => {
                                    entry["response"] = json!({
                                        "status": resp.status,
                                        "reason": resp.reason,
                                        "headers": resp.headers,
                                        "body": resp.body,
                                        "elapsed_ms": resp.elapsed_ms,
                                    });
                                }
                                Err(e) => {
                                    entry["error"] = json!(e);
                                }
                            }
                            entry
                        })
                        .collect();
                    tool_result(json!({"requests": results}))
                }
            },
        },
        other => tool_error(&format!("unknown tool: {}", other)),
    }
}

/// Handle one JSON-RPC message. Returns `Some(response)` for requests,
/// `None` for notifications (and malformed input).
pub fn handle_message(msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(Value::as_str)?;
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));

    let result = match method {
        "initialize" => json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {"tools": {}},
            "serverInfo": {"name": SERVER_NAME, "version": SERVER_VERSION}
        }),
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools()}),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            call_tool(name, &args)
        }
        // notifications/initialized and anything else: no response.
        _ if id.is_none() => return None,
        _ => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {"code": -32601, "message": format!("method not found: {}", method)}
            }));
        }
    };

    Some(json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    }))
}

/// Run the MCP stdio server loop (newline-delimited JSON-RPC).
pub fn serve() -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(msg) = serde_json::from_str::<Value>(trimmed) else {
            continue; // ignore malformed lines
        };
        if let Some(resp) = handle_message(&msg) {
            writeln!(out, "{}", resp)?;
            out.flush()?;
        }
    }
    Ok(())
}
