//! One request: restore the project from the page state, run the action the
//! user chose, and produce the next page (or a file to download).

use crate::ctx::{Ctx, Download, Form, Tab};
use crate::state::State;
use crate::{examples, pages, ui};
use serde_json::json;

pub enum Outcome {
    Page(String),
    File(Download),
}

/// Form fields that are never kept in the page settings.
const NOT_STICKY: [&str; 6] = ["state", "cur", "do", "goto", "example", "project_file"];
/// Longest value kept in the page settings.
const STICKY_LIMIT: usize = 4096;
/// Most characters kept in the page settings in all.
const STICKY_TOTAL: usize = 64 * 1024;

fn file_name(title: &str, ext: &str) -> String {
    let base: String = title
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string();
    let base = if base.is_empty() { "project".to_string() } else { base };
    format!("{base}.{ext}")
}

pub fn process(form: Form, max_history: usize, engine: sdoe::Engine) -> Outcome {
    let mut notes = Vec::new();
    let mut state = match form.get("state").filter(|s| !s.is_empty()) {
        Some(s) => State::decode(s).unwrap_or_else(|e| {
            notes.push(e);
            State::default()
        }),
        None => State::default(),
    };
    let cur = form.get("cur").and_then(Tab::from_key).or_else(|| Tab::from_key(&state.tab)).unwrap_or(Tab::Setup);
    let mut ctx = Ctx { engine, form, state: State::default(), tab: cur, notes: Vec::new(), download: None, goto: None };
    for n in notes {
        ctx.err(n);
    }
    // Load the project of the page.
    let mut project = std::mem::take(&mut state.project);
    if !project.is_empty() {
        if let Err(e) = ctx.call("project.open", json!({ "text": project })) {
            ctx.err(format!("The project could not be loaded: {e}"));
            project.clear();
        }
    }
    // Canonical text of the project as loaded; used to detect changes.
    let start_text = ctx.call("project.save", json!(null)).ok().and_then(|v| v["text"].as_str().map(String::from)).unwrap_or_default();
    ctx.state = state;
    let mut replaced = false;
    let mut history_done = false;

    let action = ctx.action().to_string();
    match action.as_str() {
        "new" => {
            if ctx.try_call("project.new", json!(null)).is_some() {
                replaced = true;
                ctx.goto = Some(Tab::Setup);
            }
        }
        "open" => match ctx.form.file("project_file").map(|f| (f.name.clone(), f.text.clone())) {
            None => ctx.err("Choose a project file to open."),
            Some((name, text)) => {
                if ctx.try_call("project.open", json!({ "text": text })).is_some() {
                    replaced = true;
                    ctx.goto = Some(Tab::Setup);
                    ctx.ok(format!("Opened {name}"));
                }
            }
        },
        "open_example" => {
            let sel = ctx.form.get("example").unwrap_or("").to_string();
            let done = if let Some(name) = sel.strip_prefix("engine:") {
                ctx.try_call("project.example", json!({ "name": name })).is_some()
            } else if let Some(text) = sel.strip_prefix("file:").and_then(examples::file_text) {
                ctx.try_call("project.open", json!({ "text": text })).is_some()
            } else {
                ctx.err("Choose an example.");
                false
            };
            if done {
                replaced = true;
                ctx.goto = Some(Tab::Runs);
            }
        }
        "undo" | "redo" => {
            let undo = action == "undo";
            let stack = if undo { &mut ctx.state.undo } else { &mut ctx.state.redo };
            match stack.pop() {
                None => ctx.err(if undo { "Nothing to undo." } else { "Nothing to redo." }),
                Some(text) => {
                    if ctx.try_call("project.open", json!({ "text": text })).is_some() {
                        let other = if undo { &mut ctx.state.redo } else { &mut ctx.state.undo };
                        other.push(start_text.clone());
                        history_done = true;
                    }
                }
            }
        }
        _ => {
            pages::handle(cur, &mut ctx);
            global_after(&mut ctx, &action);
        }
    }
    if replaced {
        ctx.state.ui.clear();
    }
    if let Some(d) = ctx.download.take() {
        return Outcome::File(d);
    }

    let next = ctx.goto.or_else(|| ctx.form.get("goto").and_then(Tab::from_key)).unwrap_or(cur);
    ctx.tab = next;

    // Keep the settings of the page that sent the form.
    if !replaced {
        let mut total = 0;
        let fields: Vec<(String, String)> = ctx.form.fields.iter().cloned().collect();
        for (k, v) in fields {
            if NOT_STICKY.contains(&k.as_str()) || k.starts_with("cell.") || k.starts_with('_') || v.len() > STICKY_LIMIT {
                continue;
            }
            total += k.len() + v.len();
            if total > STICKY_TOTAL {
                break;
            }
            ctx.state.ui.insert(k, v);
        }
    }

    let body = pages::render(next, &mut ctx);

    // The project after the request.
    let end_text = ctx.call("project.save", json!(null)).ok().and_then(|v| v["text"].as_str().map(String::from)).unwrap_or(start_text.clone());
    if !history_done && end_text != start_text {
        ctx.state.push_undo(start_text);
    }
    let mut st = std::mem::take(&mut ctx.state);
    st.project = if end_text == default_text() { String::new() } else { end_text };
    st.tab = next.key().to_string();
    let encoded = st.encode_within(max_history);
    let title = ctx.project_state().get("title").and_then(|t| t.as_str()).filter(|t| !t.is_empty()).unwrap_or("Untitled").to_string();
    Outcome::Page(ui::layout(&ctx, next, &body, &encoded, &title))
}

fn default_text() -> String {
    let mut e = sdoe::Engine::new();
    serde_json::from_str::<serde_json::Value>(&e.call("project.save", ""))
        .ok()
        .and_then(|v| v["result"]["text"].as_str().map(String::from))
        .unwrap_or_default()
}

/// Actions every page offers: downloads of the project and its exports.
fn global_after(ctx: &mut Ctx, action: &str) {
    let title = ctx.project_state().get("title").and_then(|t| t.as_str()).unwrap_or("").to_string();
    match action {
        "save" => {
            if let Some(v) = ctx.try_call("project.save", json!(null)) {
                let text = v["text"].as_str().unwrap_or("").to_string();
                ctx.send_file(&file_name(&title, "sdoe"), "application/json", text);
            }
        }
        "export_csv" => {
            if let Some(v) = ctx.try_call("export.csv", json!(null)) {
                let text = v["text"].as_str().unwrap_or("").to_string();
                ctx.send_file(&file_name(&format!("{title}-runs"), "csv"), "text/csv; charset=utf-8", text);
            }
        }
        "export_report" => {
            if let Some(v) = ctx.try_call("export.report", json!(null)) {
                let text = v["html"].as_str().unwrap_or("").to_string();
                ctx.send_file(&file_name(&format!("{title}-report"), "html"), "text/html; charset=utf-8", text);
            }
        }
        "export_r" => {
            if let Some(v) = ctx.try_call("export.r", json!(null)) {
                let text = v["text"].as_str().unwrap_or("").to_string();
                ctx.send_file(&file_name(&format!("{title}-analysis"), "R"), "text/plain; charset=utf-8", text);
            }
        }
        _ => {}
    }
}
