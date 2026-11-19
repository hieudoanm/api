use super::{HttpError, HttpFile, HttpHeader, HttpRequest, HttpResult};

const KNOWN_METHODS: &[&str] = &[
    "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "TRACE", "CONNECT",
];

#[derive(PartialEq)]
enum State {
    /// Before the first `###` — only comments, `@vars` and blanks allowed.
    Preamble,
    /// Inside a request, headers still being read.
    Headers,
    /// First blank line seen — everything else is body.
    Body,
}

/// Parse a `.http` document into requests + file variables.
///
/// Requests are separated by lines starting with `###`; the text after the
/// marker (trimmed) becomes the request name. The first non-comment line of
/// a block is the request line (`METHOD url`, method optional), following
/// `Key: Value` lines are headers, and the first blank line switches to
/// body mode. `@name = value` lines are file variables and may appear
/// anywhere outside a body. Lines starting with `#` or `//` are comments
/// (outside bodies).
pub fn parse(source: &str) -> HttpResult<HttpFile> {
    let mut file = HttpFile::default();
    let mut current: Option<HttpRequest> = None;
    let mut state = State::Preamble;
    let mut body = String::new();

    for (idx, raw) in source.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();

        if let Some(rest) = trimmed.strip_prefix("###") {
            finish(&mut file, &mut current, &mut body);
            let name = rest.trim();
            current = Some(HttpRequest {
                name: (!name.is_empty()).then(|| name.to_string()),
                method: "GET".to_string(),
                ..HttpRequest::default()
            });
            state = State::Headers;
            continue;
        }

        if state != State::Body {
            if trimmed.is_empty() {
                // The header block ends at the first blank line — but only
                // once a request line exists; leading blanks are ignored.
                if state == State::Headers && current.as_ref().is_some_and(|r| !r.url.is_empty()) {
                    state = State::Body;
                }
                continue;
            }
            if is_comment(trimmed) {
                continue;
            }
            if let Some((name, value)) = parse_file_var(trimmed) {
                file.variables.insert(name, value);
                continue;
            }
        }

        match state {
            State::Preamble => {
                return Err(HttpError::Parse {
                    line: line_no,
                    message: format!("content before first `###` separator: {trimmed:?}"),
                });
            }
            State::Headers => {
                let req = current.as_mut().expect("request open in Headers state");
                if req.url.is_empty() {
                    let (method, url) = parse_request_line(trimmed, line_no)?;
                    req.method = method;
                    req.url = url;
                } else if let Some(header) = parse_header(trimmed) {
                    req.headers.push(header);
                } else {
                    return Err(HttpError::Parse {
                        line: line_no,
                        message: format!("expected `Name: Value` header, got {trimmed:?}"),
                    });
                }
            }
            State::Body => {
                if !body.is_empty() {
                    body.push('\n');
                }
                body.push_str(raw.trim_end());
            }
        }
    }

    finish(&mut file, &mut current, &mut body);
    if file.requests.is_empty() {
        return Err(HttpError::Empty);
    }
    Ok(file)
}

fn finish(file: &mut HttpFile, current: &mut Option<HttpRequest>, body: &mut String) {
    if let Some(mut req) = current.take() {
        req.body = std::mem::take(body).trim_end().to_string();
        file.requests.push(req);
    }
}

fn is_comment(line: &str) -> bool {
    line.starts_with('#') || line.starts_with("//")
}

/// `@name = value` — name is everything between `@` and the first `=`.
fn parse_file_var(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix('@')?;
    let (name, value) = rest.split_once('=')?;
    let name = name.trim();
    if name.is_empty() || name.chars().any(char::is_whitespace) {
        return None;
    }
    Some((name.to_string(), value.trim().to_string()))
}

/// `METHOD url` or bare `url` (defaults to GET). The method token must be a
/// known verb (case-insensitive); anything else means the whole line is a
/// URL.
fn parse_request_line(line: &str, line_no: usize) -> HttpResult<(String, String)> {
    let ws = line.find(char::is_whitespace);
    let (head, rest) = match ws {
        Some(i) => (&line[..i], line[i..].trim_start()),
        None => (line, ""),
    };
    if KNOWN_METHODS.contains(&head.to_ascii_uppercase().as_str()) {
        if rest.is_empty() {
            return Err(HttpError::Parse {
                line: line_no,
                message: "request line has a method but no URL".to_string(),
            });
        }
        return Ok((head.to_ascii_uppercase(), rest.to_string()));
    }
    Ok(("GET".to_string(), line.to_string()))
}

/// `Name: Value` — the name must be a non-empty token without whitespace.
fn parse_header(line: &str) -> Option<HttpHeader> {
    let (name, value) = line.split_once(':')?;
    let name = name.trim();
    if name.is_empty() || name.chars().any(char::is_whitespace) {
        return None;
    }
    Some(HttpHeader {
        name: name.to_string(),
        value: value.trim().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_request_with_headers_and_body() {
        let src = "### Create user\nPOST https://api.example.com/users\nContent-Type: application/json\nX-Trace: abc\n\n{\"name\":\"ada\"}\n";
        let file = parse(src).unwrap();
        assert_eq!(file.requests.len(), 1);
        let req = &file.requests[0];
        assert_eq!(req.name.as_deref(), Some("Create user"));
        assert_eq!(req.method, "POST");
        assert_eq!(req.url, "https://api.example.com/users");
        assert_eq!(req.headers.len(), 2);
        assert_eq!(req.headers[0].name, "Content-Type");
        assert_eq!(req.headers[0].value, "application/json");
        assert_eq!(req.body, "{\"name\":\"ada\"}");
    }

    #[test]
    fn multiple_requests_and_file_vars() {
        let src = "@host = api.example.com\n@version = v1\n\n### List\nGET https://{{host}}/{{version}}/users\n\n### Delete\nDELETE https://{{host}}/users/1\n";
        let file = parse(src).unwrap();
        assert_eq!(file.requests.len(), 2);
        assert_eq!(file.variables["host"], "api.example.com");
        assert_eq!(file.variables["version"], "v1");
        assert_eq!(file.requests[0].name.as_deref(), Some("List"));
        assert_eq!(file.requests[0].method, "GET");
        assert_eq!(file.requests[1].method, "DELETE");
    }

    #[test]
    fn unnamed_request_defaults_get() {
        let file = parse("###\nhttps://example.com/ping\n").unwrap();
        let req = &file.requests[0];
        assert_eq!(req.name, None);
        assert_eq!(req.method, "GET");
        assert_eq!(req.url, "https://example.com/ping");
    }

    #[test]
    fn multiline_body_preserved() {
        let src = "### Upload\nPUT https://x.test/f\n\nline1\nline2\n\nline4\n";
        let file = parse(src).unwrap();
        assert_eq!(file.requests[0].body, "line1\nline2\n\nline4");
    }

    #[test]
    fn comments_and_hash_in_url() {
        let src = "# leading comment\n### Get\n// another comment\nGET https://x.test/a#frag\n# trailing comment\n\n";
        let file = parse(src).unwrap();
        assert_eq!(file.requests[0].url, "https://x.test/a#frag");
    }

    #[test]
    fn preamble_content_is_error() {
        let err = parse("GET https://x.test\n").unwrap_err();
        assert!(matches!(err, HttpError::Parse { .. }));
    }

    #[test]
    fn empty_file_is_error() {
        assert!(matches!(parse("# nothing\n"), Err(HttpError::Empty)));
    }

    #[test]
    fn bad_header_is_error() {
        let err = parse("### X\nGET https://x.test\nnot a header\n").unwrap_err();
        assert!(matches!(err, HttpError::Parse { .. }));
    }

    #[test]
    fn method_without_url_is_error() {
        let err = parse("### X\nPOST\n").unwrap_err();
        assert!(matches!(err, HttpError::Parse { .. }));
    }

    #[test]
    fn file_var_with_equals_in_value() {
        let file = parse("### X\n@token = abc==\nGET https://x.test\n").unwrap();
        assert_eq!(file.variables["token"], "abc==");
    }

    #[test]
    fn request_after_body() {
        let src = "### A\nGET https://a.test\n\nbody a\n### B\nGET https://b.test\n";
        let file = parse(src).unwrap();
        assert_eq!(file.requests.len(), 2);
        assert_eq!(file.requests[0].body, "body a");
        assert_eq!(file.requests[1].url, "https://b.test");
    }
}
