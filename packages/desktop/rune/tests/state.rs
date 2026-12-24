use open_api_desktop::state::{RequestTab, ResponseTab, State};

#[test]
fn loads_first_http_request_into_editor_state() {
    let mut state = State::empty();
    state
        .load_http_source(
            "@host = api.example.com\n\n### Create\nPOST https://{{host}}/users\nContent-Type: application/json\n\n{\"name\":\"Ada\"}\n",
        )
        .unwrap();
    assert_eq!(state.method, "POST");
    assert_eq!(state.url.text, "https://{{host}}/users");
    assert_eq!(state.headers.text, "Content-Type: application/json");
    assert_eq!(state.body.text, "{\"name\":\"Ada\"}");
    assert_eq!(state.vars.text, "host=api.example.com");
}

#[test]
fn history_selection_restores_the_request() {
    let mut state = State::empty();
    state.history.insert(
        0,
        open_api_desktop::model::HistoryEntry {
            method: "DELETE".into(),
            url: "https://api.example.com/users/1".into(),
            headers: "X-Test: yes".into(),
            body: String::new(),
            vars: "token=t".into(),
            status: Some(204),
            error: None,
        },
    );
    state.apply_history(0);
    assert_eq!(state.method, "DELETE");
    assert_eq!(state.url.text, "https://api.example.com/users/1");
    assert_eq!(state.headers.text, "X-Test: yes");
    assert_eq!(state.vars.text, "token=t");
}

#[test]
fn method_cycles_through_common_verbs() {
    let mut state = State::empty();
    assert_eq!(state.method, "GET");
    state.cycle_method();
    assert_eq!(state.method, "POST");
    state.method = "CUSTOM".into();
    state.cycle_method();
    assert_eq!(state.method, "GET");
}

#[test]
fn tab_indices_round_trip() {
    assert_eq!(RequestTab::from_index(2), RequestTab::Variables);
    assert_eq!(ResponseTab::from_index(1), ResponseTab::Headers);
    assert_eq!(RequestTab::Headers.index(), 1);
    assert_eq!(ResponseTab::Body.index(), 0);
}
