//! The setup page: project title and notes, factors and responses.

use super::sheet;
use crate::ctx::Ctx;
use crate::ui::{esc, text_input_attrs, textarea};
use serde_json::{Value, json};

pub fn handle(ctx: &mut Ctx) {
    if ctx.form.has("su.title") {
        let st = ctx.project_state();
        let mut set = serde_json::Map::new();
        let title = ctx.form.get("su.title").unwrap_or("");
        if title != st["title"].as_str().unwrap_or("") {
            set.insert("title".into(), json!(title));
        }
        let notes = ctx.form.get("su.notes").unwrap_or("");
        if ctx.form.has("su.notes") && notes != st["notes"].as_str().unwrap_or("") {
            set.insert("notes".into(), json!(notes));
        }
        if let Some(m) = ctx.form.get("su.mixture") {
            let old = st["mixture_total"].as_f64().map(|v| v.to_string()).unwrap_or_default();
            if m.trim() != old && !m.trim().is_empty() {
                set.insert("mixture_total".into(), json!(m.trim()));
            }
        }
        if !set.is_empty() {
            ctx.try_call("project.set", Value::Object(set));
        }
    }
    sheet::apply_edits(ctx, "factors");
    sheet::apply_edits(ctx, "responses");
    sheet::apply_action(ctx, "factors");
    sheet::apply_action(ctx, "responses");
}

pub fn render(ctx: &mut Ctx) -> String {
    let st = ctx.project_state();
    let mut o = String::from("<section class=\"setup-head\"><div class=\"row\">");
    o.push_str(&text_input_attrs("su.title", st["title"].as_str().unwrap_or(""), "class=\"grow title\" placeholder=\"Project title\" aria-label=\"Project title\""));
    if st["has_mixture"].as_bool().unwrap_or(false) {
        let m = st["mixture_total"].as_f64().map(|v| v.to_string()).unwrap_or_else(|| "1".into());
        o.push_str("<span class=\"mixture\">Mixture total ");
        o.push_str(&text_input_attrs("su.mixture", &m, "size=\"6\" class=\"num\" inputmode=\"decimal\""));
        o.push_str("</span>");
    }
    o.push_str("</div>");
    o.push_str(&textarea("su.notes", st["notes"].as_str().unwrap_or(""), 3).replace("<textarea ", "<textarea placeholder=\"Notes\" aria-label=\"Notes\" "));
    o.push_str("</section>");
    for (name, key) in [("Factors", "factors"), ("Responses", "responses")] {
        o.push_str(&format!("<section><h2>{}</h2>", esc(name)));
        o.push_str(&sheet::table(ctx, key));
        o.push_str(&sheet::actions(ctx, key, ""));
        o.push_str("</section>");
    }
    o
}
