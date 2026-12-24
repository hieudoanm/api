use std::fmt::Display;

use open_api_core::{
    convert_openapi, convert_openapi_all, parse_http, parse_openapi, prepare_http, select_http,
    ClientFormat, ConvertOptions, HttpFile,
};
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

fn convert_options(name: &str, base_url: &str) -> ConvertOptions {
    ConvertOptions {
        collection_name: optional(name),
        base_url: optional(base_url),
    }
}

fn optional(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn js_error(error: impl Display) -> JsError {
    JsError::new(&error.to_string())
}

fn files_value(files: &[open_api_core::ConversionFile]) -> Value {
    json!({
        "files": files.iter().map(|file| json!({
            "format": file.format.as_str(),
            "path": file.path,
            "content": file.content,
        })).collect::<Vec<_>>()
    })
}

/// Supported client formats as a JSON array of strings.
#[wasm_bindgen]
pub fn formats() -> String {
    json!(ClientFormat::ALL
        .iter()
        .map(|format| format.as_str())
        .collect::<Vec<_>>())
    .to_string()
}

/// Parse an OpenAPI document and return a JSON summary for the UI.
#[wasm_bindgen]
pub fn openapi_info(source: &str) -> Result<String, JsError> {
    let collection = parse_openapi(source).map_err(js_error)?;
    let folders = collection
        .folders
        .iter()
        .map(|folder| {
            json!({
                "name": folder.name,
                "requests": folder.requests.len(),
            })
        })
        .collect::<Vec<_>>();
    let requests = collection
        .folders
        .iter()
        .map(|folder| folder.requests.len())
        .sum::<usize>();
    Ok(json!({
        "name": collection.name,
        "description": collection.description,
        "version": collection.version,
        "servers": collection.servers,
        "folders": folders,
        "requests": requests,
    })
    .to_string())
}

/// Convert an OpenAPI document to one client format. Returns JSON files.
#[wasm_bindgen]
pub fn convert(source: &str, format: &str, name: &str, base_url: &str) -> Result<String, JsError> {
    let format = ClientFormat::parse(format).ok_or_else(|| JsError::new("unsupported format"))?;
    let files =
        convert_openapi(source, format, &convert_options(name, base_url)).map_err(js_error)?;
    Ok(files_value(&files).to_string())
}

/// Convert an OpenAPI document to every supported format. Returns JSON files.
#[wasm_bindgen]
pub fn convert_all(source: &str, name: &str, base_url: &str) -> Result<String, JsError> {
    let files = convert_openapi_all(source, &convert_options(name, base_url)).map_err(js_error)?;
    Ok(files_value(&files).to_string())
}

fn vars_map(vars_json: &str) -> Result<std::collections::HashMap<String, String>, JsError> {
    let trimmed = vars_json.trim();
    if trimmed.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let value: Value = serde_json::from_str(trimmed).map_err(js_error)?;
    let object = value
        .as_object()
        .ok_or_else(|| JsError::new("vars must be a JSON object"))?;
    let mut vars = std::collections::HashMap::new();
    for (key, val) in object {
        let val = val
            .as_str()
            .ok_or_else(|| JsError::new("vars values must be strings"))?;
        vars.insert(key.clone(), val.to_string());
    }
    Ok(vars)
}

/// Parse a `.http` request file; returns JSON `{requests, variables}`.
#[wasm_bindgen]
pub fn http_parse(source: &str) -> Result<String, JsError> {
    let file = parse_http(source).map_err(js_error)?;
    serde_json::to_string(&file).map_err(js_error)
}

/// Parse a `.http` file, resolve `{{variables}}` and return prepared
/// request(s) as JSON. `vars_json` is a JSON object of explicit variables
/// (highest precedence — they override the file's own `@vars`).
/// `request` selects by name or 1-based index; empty/`all` selects every
/// request.
#[wasm_bindgen]
pub fn http_prepare(source: &str, vars_json: &str, request: &str) -> Result<String, JsError> {
    let file: HttpFile = parse_http(source).map_err(js_error)?;
    let provided = vars_map(vars_json)?;
    // File `@vars` fill gaps; caller-provided vars win.
    let mut vars: std::collections::HashMap<String, String> = file
        .variables
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    vars.extend(provided);
    let selected = select_http(&file, request).map_err(js_error)?;
    let prepared: Vec<_> = selected.iter().map(|r| prepare_http(r, &vars)).collect();
    Ok(json!({"requests": prepared}).to_string())
}
