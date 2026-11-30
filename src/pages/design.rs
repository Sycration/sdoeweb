//! The design page: method list, options, preview and apply.
//!
//! Form field names (kept in the page settings, shared with the evaluate page):
//! - `d.method`: id of the selected method
//! - `d.opt.<method id>.<option key>`: value of an option of a method
//! - `d.randomize` (`1`/`0`) and `d.seed` (text): settings of `design.apply`
//!
//! The engine keeps a preview only inside one engine instance, so every
//! request that needs it runs `design.preview` again with the submitted options.

use crate::ctx::{Ctx, Tab};
use crate::ui::{self, esc};
use serde_json::{Map, Value, json};
use std::fmt::Write;

fn methods(ctx: &mut Ctx) -> Vec<Value> {
    ctx.call("design.methods", Value::Null).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default()
}

/// Id of the selected method: the chosen one when available, else the first available.
fn selected(ctx: &Ctx, methods: &[Value]) -> String {
    let want = ctx.val("d.method").unwrap_or("");
    let ok = |m: &Value| m["available"].as_bool().unwrap_or(false);
    methods
        .iter()
        .find(|m| m["id"].as_str() == Some(want) && ok(m))
        .or_else(|| methods.iter().find(|m| ok(m)))
        .or(methods.first())
        .and_then(|m| m["id"].as_str())
        .unwrap_or("")
        .to_string()
}

fn field_name(method: &str, key: &str) -> String {
    format!("d.opt.{method}.{key}")
}

fn default_text(v: &Value) -> String {
    ui::text_of(v)
}

/// Options of a method as the submitted values (defaults for missing ones).
fn collect_options(ctx: &Ctx, method: &Value) -> Map<String, Value> {
    let id = method["id"].as_str().unwrap_or("");
    let mut o = Map::new();
    for spec in method["options"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
        let key = spec["key"].as_str().unwrap_or("");
        let text = ctx.val(&field_name(id, key)).map(String::from);
        let v = match spec["kind"].as_str().unwrap_or("") {
            "bool" => match text {
                Some(t) => json!(ui::truthy(Some(&t))),
                None => spec["default"].clone(),
            },
            _ => match text {
                Some(t) => json!(t.trim()),
                None => json!(default_text(&spec["default"])),
            },
        };
        o.insert(key.to_string(), v);
    }
    o
}

/// Whether an option applies with the given values: a spec may carry
/// `when: {key, value}` and then applies only while that option has the value.
fn option_applies(spec: &Value, values: &Map<String, Value>) -> bool {
    let Some(when) = spec["when"].as_object() else { return true };
    let key = when["key"].as_str().unwrap_or("");
    let want = ui::text_of(&when["value"]);
    values.get(key).map(|v| ui::text_of(v) == want).unwrap_or(false)
}

/// Runs `design.preview` for the selected method with the submitted options.
pub fn run_preview(ctx: &mut Ctx) -> Result<Value, String> {
    let ms = methods(ctx);
    let id = selected(ctx, &ms);
    let method = ms.iter().find(|m| m["id"].as_str() == Some(&id)).cloned().ok_or("There is no design method to preview.")?;
    if !method["available"].as_bool().unwrap_or(false) {
        return Err(method["reason"].as_str().unwrap_or("The method is not available.").to_string());
    }
    let options = collect_options(ctx, &method);
    ctx.call("design.preview", json!({ "method": id, "options": options }))
}

pub fn handle(ctx: &mut Ctx) {
    let action = ctx.action().to_string();
    if let Some(m) = action.strip_prefix("select:") {
        ctx.state.ui.insert("d.method".into(), m.to_string());
        ctx.form.fields.retain(|(k, _)| k != "d.method");
        return;
    }
    let mode = match action.as_str() {
        "apply_replace" => "replace",
        "apply_append" => "append",
        "apply_replace_confirm" => "replace",
        _ => return,
    };
    let preview = match run_preview(ctx) {
        Ok(p) => p,
        Err(e) => {
            ctx.err(e);
            return;
        }
    };
    let added = preview["augment"].as_bool().unwrap_or(false) || mode == "append";
    let runs = ctx.project_state()["runs"].as_u64().unwrap_or(0);
    // Replacing runs that exist asks for confirmation; the page draws the question.
    if action == "apply_replace" && !added && runs > 0 {
        ctx.form.fields.push(("_d.confirm".into(), "1".into()));
        return;
    }
    let mut params = json!({ "mode": mode, "randomize": ui::truthy(Some(ctx.val_or("d.randomize", "1"))) });
    let seed = ctx.val_or("d.seed", "").trim().to_string();
    if !seed.is_empty() {
        match seed.parse::<u64>() {
            Ok(s) => params["seed"] = json!(s),
            Err(_) => {
                ctx.err("The seed is a whole number.");
                return;
            }
        }
    }
    if let Some(r) = ctx.try_call("design.apply", params) {
        let n = r["runs"].as_u64().unwrap_or(0);
        ctx.ok(format!("{} {n} runs", if added { "Added" } else { "Wrote" }));
        ctx.goto = Some(Tab::Runs);
    }
}

fn option_row(ctx: &Ctx, method: &str, spec: &Value) -> String {
    let key = spec["key"].as_str().unwrap_or("");
    let name = field_name(method, key);
    let label = spec["label"].as_str().unwrap_or(key);
    let tip = spec["tooltip"].as_str().unwrap_or("");
    let title = if tip.is_empty() { String::new() } else { format!(" title=\"{}\"", esc(tip)) };
    let cur = ctx.val(&name).map(String::from);
    let kind = spec["kind"].as_str().unwrap_or("text");
    if kind == "bool" {
        let checked = match &cur {
            Some(t) => ui::truthy(Some(t)),
            None => spec["default"].as_bool().unwrap_or(false),
        };
        return format!("<span class=\"span2\"{title}>{}</span>", ui::checkbox(&name, checked, label));
    }
    let value = cur.unwrap_or_else(|| default_text(&spec["default"]));
    let control = match kind {
        "choice" => {
            let opts: Vec<(String, String)> = spec["choices"]
                .as_array()
                .map(|a| a.iter().map(|c| (ui::text_of(&c[0]), ui::text_of(&c[1]))).collect())
                .unwrap_or_default();
            ui::select(&name, &opts, &value)
        }
        "int" | "float" => {
            let hint = match (spec["min"].is_null(), spec["max"].is_null()) {
                (false, false) => format!(" placeholder=\"{}–{}\"", esc(&ui::text_of(&spec["min"])), esc(&ui::text_of(&spec["max"]))),
                _ => String::new(),
            };
            ui::text_input_attrs(&name, &value, &format!("inputmode=\"decimal\" class=\"num\"{hint}"))
        }
        _ => ui::text_input_attrs(&name, &value, "class=\"wide\""),
    };
    format!("<label{title}>{}</label><span>{control}</span>", esc(label))
}

fn preview_view(p: &Value) -> String {
    let mut s = String::new();
    let runs = p["runs"].as_u64().unwrap_or(0);
    let blocks = p["blocks"].as_u64().unwrap_or(0);
    let mut line = format!("{runs} runs");
    if blocks > 1 {
        let _ = write!(line, ", {blocks} blocks");
    }
    if p["augment"].as_bool().unwrap_or(false) {
        line.push_str(", added to the existing runs");
    }
    let _ = write!(s, "<p><strong>{}</strong></p>", esc(&line));
    let notes: Vec<String> = p["notes"].as_array().map(|a| a.iter().map(ui::text_of).collect()).unwrap_or_default();
    if !notes.is_empty() || p["model"].as_str().is_some_and(|m| !m.is_empty()) {
        let mut t = notes.join("\n");
        if let Some(m) = p["model"].as_str().filter(|m| !m.is_empty()) {
            let _ = write!(t, "\n\nModel: {m}");
        }
        s.push_str(&ui::pre(t.trim()));
    }
    s.push_str(&ui::table(&p["table"]));
    s
}

pub fn render(ctx: &mut Ctx) -> String {
    let ms = methods(ctx);
    let sel = selected(ctx, &ms);
    let current = ms.iter().find(|m| m["id"].as_str() == Some(&sel)).cloned();
    let mut out = String::new();

    // method list
    out.push_str("<div class=\"design\"><nav class=\"methods\">");
    let mut group = String::new();
    for m in &ms {
        let g = m["group"].as_str().unwrap_or("");
        if g != group {
            let _ = write!(out, "<h3>{}</h3>", esc(g));
            group = g.to_string();
        }
        let id = m["id"].as_str().unwrap_or("");
        let avail = m["available"].as_bool().unwrap_or(false);
        let title = if avail { String::new() } else { format!(" title=\"{}\"", esc(m["reason"].as_str().unwrap_or(""))) };
        let _ = write!(
            out,
            "<button type=\"submit\" name=\"do\" value=\"select:{}\" class=\"method{}{}\"{}{}>{}</button>",
            esc(id),
            if id == sel { " current" } else { "" },
            if avail { "" } else { " unavailable" },
            if avail { "" } else { " disabled" },
            title,
            esc(m["name"].as_str().unwrap_or(id))
        );
        if !avail {
            let _ = write!(out, "<small class=\"reason\">{}</small>", esc(m["reason"].as_str().unwrap_or("")));
        }
    }
    out.push_str("</nav>");

    out.push_str("<div class=\"options\">");
    match &current {
        None => out.push_str("<p class=\"muted\">Add factors on the Setup page first.</p>"),
        Some(m) => {
            let _ = write!(out, "<h2>{}</h2><p class=\"muted\">{}</p>", esc(m["name"].as_str().unwrap_or("")), esc(m["description"].as_str().unwrap_or("")));
            if !m["available"].as_bool().unwrap_or(false) {
                let _ = write!(out, "<p class=\"msg err\">{}</p>", esc(m["reason"].as_str().unwrap_or("")));
            }
            let specs = m["options"].as_array().cloned().unwrap_or_default();
            let values = collect_options(ctx, m);
            let shown: Vec<&Value> = specs.iter().filter(|s| option_applies(s, &values)).collect();
            if !shown.is_empty() {
                out.push_str("<div class=\"optgrid\">");
                for spec in shown {
                    out.push_str(&option_row(ctx, &sel, spec));
                }
                out.push_str("</div>");
            }
            let randomize = ui::truthy(Some(ctx.val_or("d.randomize", "1")));
            out.push_str("<div class=\"row actions\">");
            out.push_str(&ui::button_class("primary", "preview", "Preview"));
            out.push_str(&ui::checkbox("d.randomize", randomize, "Randomize run order"));
            let _ = write!(out, "<label>Seed {}</label>", ui::text_input_attrs("d.seed", ctx.val_or("d.seed", ""), "inputmode=\"numeric\" class=\"num\""));
            out.push_str("</div>");
        }
    }
    out.push_str("</div>");

    // preview
    out.push_str("<div class=\"preview\">");
    if ctx.action() == "preview" || ctx.form.get("_d.confirm").is_some() {
        match run_preview(ctx) {
            Ok(p) => {
                out.push_str("<div class=\"row actions\">");
                if ctx.form.get("_d.confirm").is_some() {
                    out.push_str("<p class=\"msg warn grow\">Replace all runs of the project with the generated runs?</p>");
                    out.push_str(&ui::button_class("primary", "apply_replace_confirm", "Replace runs"));
                    out.push_str(&ui::button("preview", "Cancel"));
                } else if p["augment"].as_bool().unwrap_or(false) {
                    out.push_str(&ui::button_class("primary", "apply_replace", "Add runs"));
                } else {
                    out.push_str(&ui::button_class("primary", "apply_replace", "Replace runs"));
                    out.push_str(&ui::button("apply_append", "Append to runs"));
                }
                out.push_str("</div>");
                out.push_str(&preview_view(&p));
            }
            Err(e) => {
                let _ = write!(out, "<p class=\"msg err\">{}</p>", esc(&e));
            }
        }
    }
    out.push_str("</div></div>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctx::{Form, Tab};
    use crate::state::State;

    fn ctx(fields: &[(&str, &str)]) -> Ctx {
        let form = Form { fields: fields.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), files: Default::default() };
        Ctx { engine: sdoe::Engine::new(), form, state: State::default(), tab: Tab::Design, notes: vec![], download: None, goto: None }
    }

    #[test]
    fn options_with_a_condition_apply_only_when_it_holds() {
        let spec = json!({ "key": "resolution", "when": { "key": "runs", "value": "auto" } });
        let mut values = Map::new();
        values.insert("runs".into(), json!("auto"));
        assert!(option_applies(&spec, &values));
        values.insert("runs".into(), json!("16"));
        assert!(!option_applies(&spec, &values));
        assert!(option_applies(&json!({ "key": "replicates" }), &values));
    }

    #[test]
    fn replacing_existing_runs_asks_for_confirmation() {
        let mut c = ctx(&[
            ("do", "apply_replace"),
            ("d.method", "full_factorial"),
            ("d.opt.full_factorial.center_points", "0"),
            ("d.opt.full_factorial.replicates", "1"),
            ("d.randomize", "1"),
        ]);
        let text = crate::examples::file_text("chem-esterification-factorial-data").unwrap();
        c.call("project.open", json!({ "text": text })).unwrap();
        let before = c.call("project.state", json!(null)).unwrap()["runs"].as_u64().unwrap();
        assert!(before > 0);
        handle(&mut c);
        assert_eq!(c.call("project.state", json!(null)).unwrap()["runs"].as_u64().unwrap(), before);
        assert!(c.form.get("_d.confirm").is_some());
        assert!(render(&mut c).contains("Replace all runs of the project with the generated runs?"));
        c.form.fields.retain(|(k, _)| k != "do");
        c.form.fields.push(("do".into(), "apply_replace_confirm".into()));
        handle(&mut c);
        assert_eq!(c.goto, Some(Tab::Runs));
    }
}
