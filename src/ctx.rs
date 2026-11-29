//! The request context handed to the pages: the submitted form, the engine
//! holding the project, and the messages and downloads the request produces.

use crate::state::State;
use serde_json::Value;
use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Setup,
    Design,
    Runs,
    Analysis,
    Optimize,
    Evaluate,
}

impl Tab {
    pub const ALL: [Tab; 6] = [Tab::Setup, Tab::Design, Tab::Runs, Tab::Analysis, Tab::Optimize, Tab::Evaluate];

    pub fn key(self) -> &'static str {
        match self {
            Tab::Setup => "setup",
            Tab::Design => "design",
            Tab::Runs => "runs",
            Tab::Analysis => "analysis",
            Tab::Optimize => "optimize",
            Tab::Evaluate => "evaluate",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Tab::Setup => "Setup",
            Tab::Design => "Design",
            Tab::Runs => "Runs",
            Tab::Analysis => "Analysis",
            Tab::Optimize => "Optimize",
            Tab::Evaluate => "Evaluate",
        }
    }

    pub fn from_key(s: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.key() == s)
    }
}

/// An uploaded file.
pub struct Upload {
    pub name: String,
    pub text: String,
}

/// The fields of a submitted form. A name may occur several times; `get`
/// returns the last occurrence (a checkbox is preceded by a hidden `0`).
#[derive(Default)]
pub struct Form {
    pub fields: Vec<(String, String)>,
    pub files: HashMap<String, Upload>,
}

impl Form {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.fields.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// Every value of `name`, in order.
    pub fn all(&self, name: &str) -> Vec<&str> {
        self.fields.iter().filter(|(k, _)| k == name).map(|(_, v)| v.as_str()).collect()
    }

    pub fn has(&self, name: &str) -> bool {
        self.fields.iter().any(|(k, _)| k == name)
    }

    /// Fields whose name starts with `prefix`, with the prefix removed.
    pub fn with_prefix<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
        self.fields.iter().filter_map(move |(k, v)| k.strip_prefix(prefix).map(|r| (r, v.as_str())))
    }

    pub fn file(&self, name: &str) -> Option<&Upload> {
        self.files.get(name)
    }
}

pub enum Note {
    Ok(String),
    Err(String),
}

/// A file the response delivers instead of a page.
pub struct Download {
    pub name: String,
    pub mime: &'static str,
    pub data: Vec<u8>,
}

pub struct Ctx {
    pub engine: sdoe::Engine,
    pub form: Form,
    pub state: State,
    /// The page being handled (the one that sent the form).
    pub tab: Tab,
    pub notes: Vec<Note>,
    pub download: Option<Download>,
    /// Page to show next, when it differs from `tab`.
    pub goto: Option<Tab>,
}

impl Ctx {
    /// The button that sent the form (`do`), e.g. `apply` or `delete:3`.
    pub fn action(&self) -> &str {
        self.form.get("do").unwrap_or("")
    }

    /// Value of a field: the submitted one, else the one kept from an earlier page.
    pub fn val(&self, name: &str) -> Option<&str> {
        self.form.get(name).or_else(|| self.state.ui.get(name).map(String::as_str))
    }

    /// Like `val`, with a default.
    pub fn val_or<'a>(&'a self, name: &str, default: &'a str) -> &'a str {
        self.val(name).unwrap_or(default)
    }

    /// Runs an engine command and returns its result, or the error message.
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let started = Instant::now();
        let body = if params.is_null() { String::new() } else { params.to_string() };
        let reply = self.engine.call(method, &body);
        let mut v: Value = serde_json::from_str(&reply).map_err(|e| format!("unreadable engine reply: {e}"))?;
        let ok = v["ok"].as_bool().unwrap_or(false);
        tracing::debug!(method, ok, ms = started.elapsed().as_millis() as u64, "engine call");
        if ok {
            Ok(v["result"].take())
        } else {
            Err(v["error"].as_str().unwrap_or("unknown error").to_string())
        }
    }

    /// Runs an engine command; an error becomes a message and `None`.
    pub fn try_call(&mut self, method: &str, params: Value) -> Option<Value> {
        match self.call(method, params) {
            Ok(v) => Some(v),
            Err(e) => {
                self.err(e);
                None
            }
        }
    }

    pub fn ok(&mut self, msg: impl Into<String>) {
        self.notes.push(Note::Ok(msg.into()));
    }

    pub fn err(&mut self, msg: impl Into<String>) {
        self.notes.push(Note::Err(msg.into()));
    }

    pub fn send_file(&mut self, name: &str, mime: &'static str, data: impl Into<Vec<u8>>) {
        self.download = Some(Download { name: name.into(), mime, data: data.into() });
    }

    /// The factors list (`factors.list`), empty on error.
    pub fn factors(&mut self) -> Vec<Value> {
        self.call("factors.list", Value::Null).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default()
    }

    /// The responses list (`responses.list`), empty on error.
    pub fn responses(&mut self) -> Vec<Value> {
        self.call("responses.list", Value::Null).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default()
    }

    /// The project state (`project.state`).
    pub fn project_state(&mut self) -> Value {
        self.call("project.state", Value::Null).unwrap_or(Value::Null)
    }
}
