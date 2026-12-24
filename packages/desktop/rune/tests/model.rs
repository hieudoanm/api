use open_api_desktop::model;

#[test]
fn parses_header_lines() {
    let headers = model::parse_headers("Accept: application/json\nX-Trace: abc\n").unwrap();
    assert_eq!(headers.len(), 2);
    assert_eq!(headers[0].name, "Accept");
    assert_eq!(headers[0].value, "application/json");
    assert_eq!(headers[1].name, "X-Trace");
}

#[test]
fn rejects_malformed_header_line() {
    let error = model::parse_headers("not-a-header").unwrap_err();
    assert!(error.contains("Name: Value"));
}

#[test]
fn prepares_variables_across_request_fields() {
    let request = model::build_request(
        "post",
        "https://{{host}}/users",
        "Authorization: Bearer {{token}}",
        "{\"name\": \"Ada\"}",
    )
    .unwrap();
    assert_eq!(request.method, "POST");
    let prepared = model::prepare_request(&request, "host=api.example.com\ntoken=secret").unwrap();
    assert_eq!(prepared.url, "https://api.example.com/users");
    assert_eq!(prepared.headers[0].value, "Bearer secret");
}

#[test]
fn unresolved_variables_are_an_error() {
    let request = model::build_request("GET", "https://{{host}}", "", "").unwrap();
    let error = model::prepare_request(&request, "").unwrap_err();
    assert!(error.contains("host"));
}

#[test]
fn serializes_http_source_with_variables_headers_and_body() {
    let source = model::to_http_source(
        "POST",
        "https://{{host}}/users",
        "Content-Type: application/json",
        "{\"name\":\"Ada\"}\n",
        "host=api.example.com",
    );
    assert!(source.contains("@host = api.example.com"));
    assert!(source.contains("POST https://{{host}}/users"));
    assert!(source.contains("Content-Type: application/json"));
    assert!(source.ends_with("{\"name\":\"Ada\"}\n"));
}

#[test]
fn compact_url_truncates_without_splitting_chars() {
    assert_eq!(
        model::compact_url("https://example.com/abcdef", 12),
        "https://exam…"
    );
    assert_eq!(model::compact_url("short", 12), "short");
}
