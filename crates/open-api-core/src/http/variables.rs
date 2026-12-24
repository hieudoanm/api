use std::collections::{BTreeSet, HashMap};

use super::{merge_variables, HttpError};
use super::{HttpFile, HttpHeader, HttpRequest, HttpResult, PreparedRequest};

/// Maximum substitution passes — bounds `{{a}}` → `{{b}}` → `{{c}}` chains.
const MAX_PASSES: usize = 10;

/// Replace every `{{name}}` whose name exists in `vars`. Names without a
/// value are left literal and reported. Because a variable's *value* may
/// itself contain placeholders, substitution repeats until a pass makes no
/// replacements (bounded by [`MAX_PASSES`]).
///
/// Returns `(rendered, unresolved)` — `unresolved` is sorted and deduped.
pub fn substitute(template: &str, vars: &HashMap<String, String>) -> (String, Vec<String>) {
    let mut text = template.to_string();
    let mut unresolved = BTreeSet::new();

    for _ in 0..MAX_PASSES {
        let (next, changed) = substitute_pass(&text, vars, &mut unresolved);
        text = next;
        if !changed {
            break;
        }
    }
    (text, unresolved.into_iter().collect())
}

/// One left-to-right pass: resolvable placeholders are replaced, unresolvable
/// ones stay literal and their names are recorded.
fn substitute_pass(
    template: &str,
    vars: &HashMap<String, String>,
    unresolved: &mut BTreeSet<String>,
) -> (String, bool) {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    let mut changed = false;

    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + 2..];
        match after_open.find("}}") {
            Some(end) => {
                let name = after_open[..end].trim();
                match vars.get(name) {
                    Some(value) => {
                        out.push_str(value);
                        changed = true;
                    }
                    None => {
                        out.push_str("{{");
                        out.push_str(&after_open[..end]);
                        out.push_str("}}");
                        unresolved.insert(name.to_string());
                    }
                }
                rest = &after_open[end + 2..];
            }
            // Unterminated `{{` — emit literally and stop.
            None => {
                out.push_str("{{");
                out.push_str(after_open);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    (out, changed)
}

/// Resolve all `{{variables}}` in a parsed request. `vars` should already be
/// merged (see [`merge_variables`]); file variables are *not* applied
/// automatically so callers control precedence.
pub fn prepare(request: &HttpRequest, vars: &HashMap<String, String>) -> PreparedRequest {
    let (method, u1) = substitute(&request.method, vars);
    let (url, u2) = substitute(&request.url, vars);

    let mut unresolved = BTreeSet::new();
    unresolved.extend(u1);
    unresolved.extend(u2);

    let mut headers = Vec::with_capacity(request.headers.len());
    for HttpHeader { name, value } in &request.headers {
        let (name, un) = substitute(name, vars);
        let (value, uv) = substitute(value, vars);
        unresolved.extend(un);
        unresolved.extend(uv);
        headers.push(HttpHeader { name, value });
    }

    let body = if request.body.trim().is_empty() {
        None
    } else {
        let (text, ub) = substitute(&request.body, vars);
        unresolved.extend(ub);
        Some(text)
    };

    PreparedRequest {
        method: method.to_ascii_uppercase(),
        url,
        headers,
        body,
        unresolved_variables: unresolved.into_iter().collect(),
    }
}

/// Convenience: prepare with file variables layered over `environment`.
pub fn prepare_with_file_vars(
    request: &HttpRequest,
    file: &HttpFile,
    environment: &HashMap<String, String>,
) -> PreparedRequest {
    let vars = merge_variables(environment, &file.variables);
    prepare(request, &vars)
}

/// Parse `.env`-style `KEY=VALUE` lines into a variable map: `#` comments,
/// optional `export ` prefix, optional surrounding single/double quotes.
/// Malformed lines are skipped.
pub fn parse_env(text: &str) -> HashMap<String, String> {
    let mut vars = HashMap::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line).trim_start();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let value = value.trim().trim_matches(|c| c == '"' || c == '\'');
        vars.insert(key.to_string(), value.to_string());
    }
    vars
}

/// Select requests from a parsed file. `selector` may be:
/// - empty / `"all"` → every request
/// - a 1-based index (`"2"`) → that request
/// - a request name → all requests with that name
pub fn select<'a>(file: &'a HttpFile, selector: &str) -> HttpResult<Vec<&'a HttpRequest>> {
    let sel = selector.trim();
    if sel.is_empty() || sel.eq_ignore_ascii_case("all") {
        return Ok(file.requests.iter().collect());
    }
    if let Ok(idx) = sel.parse::<usize>() {
        return file
            .requests
            .get(idx.wrapping_sub(1))
            .map(|r| vec![r])
            .ok_or_else(|| HttpError::NotFound(sel.to_string()));
    }
    let matches: Vec<&HttpRequest> = file
        .requests
        .iter()
        .filter(|r| r.name.as_deref() == Some(sel))
        .collect();
    if matches.is_empty() {
        return Err(HttpError::NotFound(sel.to_string()));
    }
    Ok(matches)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn substitutes_simple() {
        let (out, un) = substitute(
            "https://{{host}}/u/{{id}}",
            &vars(&[("host", "x.test"), ("id", "7")]),
        );
        assert_eq!(out, "https://x.test/u/7");
        assert!(un.is_empty());
    }

    #[test]
    fn unresolved_reported_and_left_literal() {
        let (out, un) = substitute("{{a}}-{{b}}", &vars(&[("a", "1")]));
        assert_eq!(out, "1-{{b}}");
        assert_eq!(un, vec!["b".to_string()]);
    }

    #[test]
    fn nested_variable_values() {
        // {{a}} -> {{b}} -> value: two passes resolve the chain.
        let (out, un) = substitute("{{a}}", &vars(&[("a", "{{b}}"), ("b", "deep")]));
        assert_eq!(out, "deep");
        assert!(un.is_empty());
    }

    #[test]
    fn unterminated_placeholder_is_literal() {
        let (out, un) = substitute("x {{oops", &vars(&[]));
        assert_eq!(out, "x {{oops");
        assert!(un.is_empty());
    }

    #[test]
    fn empty_name_and_whitespace_name() {
        let (out, un) = substitute("{{ }}-{{}}", &vars(&[("", "e")]));
        // "{{}}" has an empty name which CAN resolve; "{{ }}" trims to "" too.
        assert_eq!(un, Vec::<String>::new());
        assert!(out.contains('e'));
    }

    #[test]
    fn prepare_resolves_all_fields() {
        let req = HttpRequest {
            name: Some("t".into()),
            method: "post".into(),
            url: "https://{{h}}/x".into(),
            headers: vec![HttpHeader {
                name: "Authorization".into(),
                value: "Bearer {{tok}}".into(),
            }],
            body: "{\"a\": {{v}}}".into(),
        };
        let p = prepare(&req, &vars(&[("h", "h.test"), ("tok", "T"), ("v", "1")]));
        assert_eq!(p.method, "POST");
        assert_eq!(p.url, "https://h.test/x");
        assert_eq!(p.headers[0].value, "Bearer T");
        assert_eq!(p.body.as_deref(), Some("{\"a\": 1}"));
        assert!(p.unresolved_variables.is_empty());
    }

    #[test]
    fn prepare_empty_body_is_none() {
        let req = HttpRequest {
            method: "GET".into(),
            url: "https://x".into(),
            body: "   \n  ".into(),
            ..HttpRequest::default()
        };
        assert!(prepare(&req, &vars(&[])).body.is_none());
    }

    #[test]
    fn prepare_collects_unresolved_across_fields() {
        let req = HttpRequest {
            method: "GET".into(),
            url: "https://{{h}}/{{p}}".into(),
            headers: vec![HttpHeader {
                name: "X".into(),
                value: "{{p}}".into(),
            }],
            body: String::new(),
            ..HttpRequest::default()
        };
        let p = prepare(&req, &vars(&[("h", "h")]));
        assert_eq!(p.unresolved_variables, vec!["p".to_string()]);
    }

    #[test]
    fn parse_env_handles_comments_quotes_export() {
        let text =
            "# comment\nHOST=api.test\nexport TOKEN=\"abc=123\"\nSINGLE='x y'\nBAD LINE\nEMPTY=\n";
        let vars = parse_env(text);
        assert_eq!(vars["HOST"], "api.test");
        assert_eq!(vars["TOKEN"], "abc=123");
        assert_eq!(vars["SINGLE"], "x y");
        assert_eq!(vars["EMPTY"], "");
        assert!(!vars.contains_key("BAD LINE"));
    }

    #[test]
    fn select_all_and_index_and_name() {
        let file = HttpFile {
            requests: vec![
                HttpRequest {
                    name: Some("a".into()),
                    ..HttpRequest::default()
                },
                HttpRequest {
                    name: Some("b".into()),
                    ..HttpRequest::default()
                },
                HttpRequest {
                    name: Some("a".into()),
                    ..HttpRequest::default()
                },
            ],
            ..HttpFile::default()
        };
        assert_eq!(select(&file, "").unwrap().len(), 3);
        assert_eq!(select(&file, "all").unwrap().len(), 3);
        assert_eq!(select(&file, "2").unwrap()[0].name.as_deref(), Some("b"));
        assert!(select(&file, "999")
            .unwrap_err()
            .to_string()
            .contains("999"));
        assert_eq!(select(&file, "a").unwrap().len(), 2);
        assert!(select(&file, "zzz").is_err());
    }
}
