//! The screen: request composer, response viewer, and in-memory history.

use rune::{col, el, row, text, El, ScrollSpec};
use rune_kit::shell::SidebarRow;
use rune_kit::{
    Button, ButtonVariant, CodeEditor, CodeView, ControlSize, Kit, SegmentedControl, TextInput,
};

use crate::model;
use crate::state::{RequestTab, ResponseTab, State};

fn pane_label(label: &'static str, k: &Kit) -> El {
    text(label).font(k.ty.small_medium).color(k.c.text_muted)
}

fn ghost_button(
    label: impl Into<String>,
    on_press: impl Fn(&mut State, &mut rune::Tx) + 'static,
    k: &Kit,
) -> El {
    Button::new(label)
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press(on_press)
        .build(k)
}

fn top_bar(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(
            Button::new(if s.sidebar_open { "‹" } else { "›" })
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State, _: &mut rune::Tx| s.sidebar_open = !s.sidebar_open)
                .build(k)
                .key("sidebar-toggle"),
        )
        .child(
            col()
                .gap(1.0)
                .child(
                    text("open.api Desktop")
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                )
                .child(
                    text("A simple native HTTP client")
                        .font(k.ty.caption())
                        .color(k.c.text_muted),
                ),
        )
        .child(el().grow(1.0))
        .child(ghost_button("New", |s, _| s.new_request(), k).key("tb-new"))
        .child(ghost_button("Open .http…", |s, _| s.open_prompting(), k).key("tb-open"))
        .child(ghost_button("Save .http…", |s, _| s.save_prompting(), k).key("tb-save"))
        .child(
            Button::new(s.theme.label())
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State, _: &mut rune::Tx| s.theme = s.theme.cycle())
                .build(k)
                .key("tb-theme"),
        )
}

fn history_row(index: usize, entry: &model::HistoryEntry, k: &Kit) -> El {
    let label = format!("{} {}", entry.method, model::compact_url(&entry.url, 30));
    let subtitle = entry.url.clone();
    let outcome = entry.outcome();
    SidebarRow::new(label)
        .subtitle(subtitle)
        .detail(outcome)
        .on_select(move |s: &mut State, _| s.apply_history(index))
        .build(k)
        .key(format!("history-{index}"))
}

fn history_sidebar(s: &State, k: &Kit) -> El {
    let mut rows: Vec<El> = s
        .history
        .iter()
        .enumerate()
        .map(|(index, entry)| history_row(index, entry, k))
        .collect();
    if rows.is_empty() {
        rows.push(
            text("Responses you send appear here.")
                .font(k.ty.caption())
                .color(k.c.text_faint)
                .px(8.0),
        );
    }

    col()
        .w(238.0)
        .h_full()
        .min_h(0.0)
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_muted)
        .radius(10.0)
        .px(8.0)
        .py(8.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .items_center()
                .child(pane_label("HISTORY", k))
                .child(el().grow(1.0))
                .child(
                    Button::new("Clear")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .disabled(s.history.is_empty())
                        .on_press(|s: &mut State, _: &mut rune::Tx| s.clear_history())
                        .build(k)
                        .key("clear-history"),
                ),
        )
        .child(
            el().grow(1.0)
                .min_h(0.0)
                .w_full()
                .scroll(ScrollSpec::default())
                .gap(4.0)
                .children(rows),
        )
}

fn url_bar(s: &State, k: &Kit) -> El {
    let url = TextInput::new(&s.url)
        .label("Request URL")
        .placeholder("https://api.example.com/resource")
        .width(None)
        .on_edit(|s: &mut State| &mut s.url)
        .on_submit(|s: &mut State, _| s.send())
        .build(k);

    row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(
            Button::new(s.method.clone())
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State, _: &mut rune::Tx| s.cycle_method())
                .build(k)
                .key("method-cycle"),
        )
        .child(el().grow(1.0).min_w(0.0).child(url))
        .child(
            Button::new(if s.sending { "Sending…" } else { "Send" })
                .variant(ButtonVariant::Submit)
                .control_size(ControlSize::Small)
                .disabled(s.sending)
                .on_press(|s: &mut State, _: &mut rune::Tx| s.send())
                .build(k)
                .key("send"),
        )
}

fn request_editor(s: &State, k: &Kit) -> El {
    match s.request_tab {
        RequestTab::Body => CodeEditor::new(&s.body)
            .key("request-body")
            .label("Request body")
            .language("json")
            .wrap(false)
            .placeholder("{\"hello\": \"world\"}")
            .on_edit(|s: &mut State| &mut s.body)
            .width(None)
            .height(s.request_editor_h)
            .build(k),
        RequestTab::Headers => CodeEditor::new(&s.headers)
            .key("request-headers")
            .label("Request headers")
            .wrap(false)
            .placeholder("Authorization: Bearer {{token}}\nContent-Type: application/json")
            .on_edit(|s: &mut State| &mut s.headers)
            .width(None)
            .height(s.request_editor_h)
            .build(k),
        RequestTab::Variables => CodeEditor::new(&s.vars)
            .key("request-variables")
            .label("Variables")
            .wrap(false)
            .placeholder("host=api.example.com\ntoken=…")
            .on_edit(|s: &mut State| &mut s.vars)
            .width(None)
            .height(s.request_editor_h)
            .build(k),
    }
}

fn request_pane(s: &State, k: &Kit) -> El {
    let tabs = ["Body", "Headers", "Variables"];
    let strip = SegmentedControl::new(&tabs, Some(s.request_tab.index()))
        .label("Request sections")
        .fit()
        .on_pick(|s: &mut State, index, _tx| {
            s.request_tab = RequestTab::from_index(index);
        })
        .build(k);

    let help = match s.request_tab {
        RequestTab::Body => "JSON, text, or any request payload.",
        RequestTab::Headers => "One `Name: Value` header per line.",
        RequestTab::Variables => "KEY=value lines; use them as {{KEY}} anywhere.",
    };

    col()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_muted)
        .radius(10.0)
        .px(12.0)
        .pt(10.0)
        .pb(12.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .items_center()
                .child(pane_label("REQUEST", k))
                .child(el().grow(1.0))
                .child(strip),
        )
        .child(
            el().grow(1.0)
                .min_h(0.0)
                .w_full()
                .on_layout(|s: &mut State, rect: [f32; 4]| s.set_request_editor_height(rect[3]))
                .child(request_editor(s, k)),
        )
        .child(text(help).font(k.ty.caption()).color(k.c.text_faint))
}

fn response_content(s: &State, k: &Kit) -> El {
    let Some(response) = &s.response else {
        return el().w_full().h_full().center().child(
            text(if s.sending {
                "Waiting for response…"
            } else {
                "Send a request to see the response."
            })
            .font(k.ty.small)
            .color(k.c.text_faint),
        );
    };

    let (source, language) = match s.response_tab {
        ResponseTab::Body => (response.body.as_str(), response.language()),
        ResponseTab::Headers => (response.headers_text.as_str(), ""),
    };
    if source.trim().is_empty() {
        return el()
            .w_full()
            .h_full()
            .center()
            .child(text("(empty)").font(k.ty.small).color(k.c.text_faint));
    }
    CodeView::new(source)
        .key("response-content")
        .label("Response content")
        .language(language)
        .wrap(true)
        .wrap_anywhere(true)
        .width(None)
        .height(s.response_view_h)
        .build(k)
}

fn response_pane(s: &State, k: &Kit) -> El {
    let tabs = ["Body", "Headers"];
    let strip = SegmentedControl::new(&tabs, Some(s.response_tab.index()))
        .label("Response sections")
        .fit()
        .on_pick(|s: &mut State, index, _tx| {
            s.response_tab = ResponseTab::from_index(index);
        })
        .build(k);

    let (status, color) = if s.sending {
        ("Sending…".to_string(), k.c.text_accent)
    } else if let Some(error) = &s.error {
        (error.clone(), k.c.danger.fg)
    } else if let Some(response) = &s.response {
        (response.status_line(), k.c.text_muted)
    } else {
        ("No response yet".to_string(), k.c.text_faint)
    };

    col()
        .grow(1.25)
        .flex_basis(0.0)
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_muted)
        .radius(10.0)
        .px(12.0)
        .pt(10.0)
        .pb(12.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .items_center()
                .child(pane_label("RESPONSE", k))
                .child(el().grow(1.0))
                .child(strip),
        )
        .child(
            text(status)
                .font(k.ty.small_medium)
                .color(color)
                .w_full()
                .min_w(0.0),
        )
        .child(
            el().grow(1.0)
                .min_h(0.0)
                .w_full()
                .on_layout(|s: &mut State, rect: [f32; 4]| s.set_response_view_height(rect[3]))
                .child(response_content(s, k)),
        )
}

fn workspace(s: &State, k: &Kit) -> El {
    let mut content = row().w_full().grow(1.0).min_h(0.0).gap(8.0);
    if s.sidebar_open {
        content = content.child(history_sidebar(s, k));
    }
    content.child(
        col()
            .grow(1.0)
            .flex_basis(0.0)
            .min_w(0.0)
            .h_full()
            .min_h(0.0)
            .gap(8.0)
            .child(url_bar(s, k))
            .child(
                row()
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .gap(8.0)
                    .child(request_pane(s, k))
                    .child(response_pane(s, k)),
            ),
    )
}

fn status_bar(s: &State, k: &Kit) -> El {
    let left = format!(
        "{} request{} in history",
        s.history.len(),
        if s.history.len() == 1 { "" } else { "s" }
    );
    let right = if s.sending {
        "network in flight"
    } else {
        "⌘↩ send · ⌘N new · ⌘O open · ⌘S save"
    };
    row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(text(left).font(k.ty.caption()).color(k.c.text_faint))
        .child(el().grow(1.0))
        .child(text(right).font(k.ty.caption()).color(k.c.text_faint))
}

pub fn view(s: &State, k: &Kit) -> El {
    col().w_full().h_full().fill(k.c.page).child(
        col()
            .key("frame")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .padding(8.0)
            .gap(8.0)
            // Clears the macOS traffic lights; harmless on other platforms.
            .child(el().h(14.0))
            .child(top_bar(s, k))
            .child(workspace(s, k))
            .child(status_bar(s, k)),
    )
}
