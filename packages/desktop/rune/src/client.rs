//! Background HTTP execution. Rune views stay synchronous; ureq runs in a
//! Rune task and results re-enter through `AppHandle::update_if` with a
//! request-generation guard.

use open_api_mcp::http_exec;

use crate::model::{self, HistoryEntry, ResponseSnapshot};
use crate::state::State;

const HISTORY_LIMIT: usize = 50;

pub fn send(state: &mut State) {
    if state.sending {
        return;
    }
    let request = match model::build_request(
        &state.method,
        &state.url.text,
        &state.headers.text,
        &state.body.text,
    ) {
        Ok(request) => request,
        Err(error) => {
            state.error = Some(error);
            return;
        }
    };
    let prepared = match model::prepare_request(&request, &state.vars.text) {
        Ok(prepared) => prepared,
        Err(error) => {
            state.error = Some(error);
            return;
        }
    };
    let Some(handle) = state.handle.clone() else {
        state.error = Some("application handle unavailable".to_string());
        return;
    };

    state.request_id = state.request_id.wrapping_add(1);
    let request_id = state.request_id;
    state.sending = true;
    state.error = None;

    let entry = HistoryEntry {
        method: request.method.clone(),
        url: request.url.clone(),
        headers: state.headers.text.clone(),
        body: state.body.text.clone(),
        vars: state.vars.text.clone(),
        status: None,
        error: None,
    };

    let _ = rune::task::spawn("http request", move || {
        let result = http_exec::execute(&prepared);
        handle.update_if(move |state, _| {
            if state.request_id != request_id {
                return false;
            }
            state.sending = false;
            let mut entry = entry;
            match result {
                Ok(response) => {
                    let snapshot = ResponseSnapshot {
                        status: response.status,
                        reason: response.reason,
                        headers_text: model::response_headers_text(&response.headers),
                        body: response.body,
                        elapsed_ms: response.elapsed_ms,
                        content_type: model::content_type(&response.headers),
                    };
                    entry.status = Some(snapshot.status);
                    state.response = Some(snapshot);
                    state.error = None;
                }
                Err(error) => {
                    entry.error = Some(error.clone());
                    state.response = None;
                    state.error = Some(error);
                }
            }
            state.history.insert(0, entry);
            state.history.truncate(HISTORY_LIMIT);
            true
        });
    });
}
