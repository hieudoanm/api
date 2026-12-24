//! Application state and user actions. Network execution itself lives in
//! `client`; this module owns the editable models and pure state transitions.

use std::path::PathBuf;
use std::time::Duration;

use rune::{AppHandle, Key, KeyEvent, TextEdit, Tx};

use crate::{client, model};

const DEFAULT_EDITOR_H: f32 = 360.0;
const DEFAULT_URL: &str = "https://jsonplaceholder.typicode.com/todos/1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// `RUNE_THEME=light|dark|system` overrides the OS appearance (used by e2e).
    pub fn from_env() -> Self {
        match std::env::var("RUNE_THEME").as_deref() {
            Ok("light") => Self::Light,
            Ok("dark") => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn effective(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestTab {
    Body,
    Headers,
    Variables,
}

impl RequestTab {
    pub fn index(self) -> usize {
        match self {
            Self::Body => 0,
            Self::Headers => 1,
            Self::Variables => 2,
        }
    }

    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Headers,
            2 => Self::Variables,
            _ => Self::Body,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponseTab {
    Body,
    Headers,
}

impl ResponseTab {
    pub fn index(self) -> usize {
        match self {
            Self::Body => 0,
            Self::Headers => 1,
        }
    }

    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Headers,
            _ => Self::Body,
        }
    }
}

pub struct State {
    pub method: String,
    pub url: TextEdit,
    pub body: TextEdit,
    pub headers: TextEdit,
    pub vars: TextEdit,
    pub request_tab: RequestTab,
    pub response_tab: ResponseTab,

    pub response: Option<model::ResponseSnapshot>,
    pub error: Option<String>,
    pub sending: bool,
    pub request_id: u64,
    pub history: Vec<model::HistoryEntry>,

    pub sidebar_open: bool,
    pub request_editor_h: f32,
    pub response_view_h: f32,
    pub theme: ThemeMode,
    pub handle: Option<AppHandle<State>>,
}

impl State {
    pub fn new(handle: AppHandle<State>) -> Self {
        Self {
            handle: Some(handle),
            ..Self::empty()
        }
    }

    pub fn empty() -> Self {
        Self {
            method: "GET".to_string(),
            url: TextEdit::new(DEFAULT_URL),
            body: TextEdit::default(),
            headers: TextEdit::new("Accept: application/json"),
            vars: TextEdit::default(),
            request_tab: RequestTab::Body,
            response_tab: ResponseTab::Body,
            response: None,
            error: None,
            sending: false,
            request_id: 0,
            history: Vec::new(),
            sidebar_open: true,
            request_editor_h: DEFAULT_EDITOR_H,
            response_view_h: DEFAULT_EDITOR_H,
            theme: ThemeMode::from_env(),
            handle: None,
        }
    }

    pub fn poll(&mut self, tx: &mut Tx) -> bool {
        if self.sending {
            tx.wake_after(Duration::from_millis(250));
        }
        false
    }

    pub fn cycle_method(&mut self) {
        let index = model::METHODS
            .iter()
            .position(|method| *method == self.method)
            .map(|i| i + 1)
            .unwrap_or(0);
        self.method = model::METHODS[index % model::METHODS.len()].to_string();
    }

    pub fn send(&mut self) {
        client::send(self);
    }

    pub fn new_request(&mut self) {
        self.method = "GET".to_string();
        self.url = TextEdit::new(DEFAULT_URL);
        self.body = TextEdit::default();
        self.headers = TextEdit::new("Accept: application/json");
        self.response = None;
        self.error = None;
        self.request_tab = RequestTab::Body;
        self.response_tab = ResponseTab::Body;
    }

    pub fn apply_history(&mut self, index: usize) {
        let Some(entry) = self.history.get(index).cloned() else {
            return;
        };
        self.method = entry.method;
        self.url = TextEdit::new(entry.url);
        self.headers = TextEdit::new(entry.headers);
        self.body = TextEdit::new(entry.body);
        self.vars = TextEdit::new(entry.vars);
        self.response = None;
        self.error = None;
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    pub fn set_request_editor_height(&mut self, height: f32) {
        let height = height.max(120.0);
        if (self.request_editor_h - height).abs() > 0.5 {
            self.request_editor_h = height;
        }
    }

    pub fn set_response_view_height(&mut self, height: f32) {
        let height = height.max(120.0);
        if (self.response_view_h - height).abs() > 0.5 {
            self.response_view_h = height;
        }
    }

    pub fn http_source(&self) -> String {
        model::to_http_source(
            &self.method,
            &self.url.text,
            &self.headers.text,
            &self.body.text,
            &self.vars.text,
        )
    }

    pub fn load_http_source(&mut self, source: &str) -> Result<(), String> {
        let file = open_api_core::parse_http(source).map_err(|e| e.to_string())?;
        let request = file
            .requests
            .first()
            .cloned()
            .ok_or_else(|| "no requests found in file".to_string())?;
        self.method = request.method;
        self.url = TextEdit::new(request.url);
        self.headers = TextEdit::new(model::headers_to_text(&request.headers));
        self.body = TextEdit::new(request.body);
        self.vars = TextEdit::new(
            file.variables
                .iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        self.response = None;
        self.error = None;
        Ok(())
    }

    pub fn open_prompting(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter("HTTP requests", &["http", "rest", "txt"])
            .pick_file();
        if let Some(path) = picked {
            self.open_path(path);
        }
    }

    pub fn open_path(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path) {
            Ok(source) => {
                if let Err(error) = self.load_http_source(&source) {
                    self.error = Some(format!("cannot load {}: {error}", path.display()));
                }
            }
            Err(error) => {
                self.error = Some(format!("cannot read {}: {error}", path.display()));
            }
        }
    }

    pub fn save_prompting(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter("HTTP requests", &["http"])
            .set_file_name("request.http")
            .save_file();
        if let Some(path) = picked {
            let path = if path.extension().is_some() {
                path
            } else {
                path.with_extension("http")
            };
            if let Err(error) = std::fs::write(&path, self.http_source()) {
                self.error = Some(format!("cannot save {}: {error}", path.display()));
            }
        }
    }
}

pub fn on_key(s: &mut State, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if ev.key == Key::Enter && ev.mods.cmd {
        s.send();
        return true;
    }
    if ev.is_command('n') {
        s.new_request();
        return true;
    }
    if ev.is_command('o') {
        s.open_prompting();
        return true;
    }
    if ev.is_command('s') {
        s.save_prompting();
        return true;
    }
    false
}
