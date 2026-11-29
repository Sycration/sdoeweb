//! Sequential experimentation: settings for the next run at the current
//! environmental conditions, chosen for information or for the best
//! predicted outcome.

use crate::ctx::Ctx;
use crate::ui::{self, esc, text_of};
use serde_json::{Map, Value, json};
use std::fmt::Write;

fn env_factors(ctx: &mut Ctx) -> Vec<Value> {
    ctx.factors().into_iter().filter(|f| f["role"].as_str().is_some_and(|r| r.eq_ignore_ascii_case("environmental"))).collect()
}

fn env_values(ctx: &Ctx, factors: &[Value]) -> Map<String, Value> {
    let mut m = Map::new();
    for f in factors {
        let id = text_of(&f["id"]);
        let v = ctx.form.get(&format!("nxt.env.{id}")).map(str::to_string).unwrap_or_else(|| text_of(&f["center"]));
        m.insert(id, Value::String(v));
    }
    m
}

fn params(ctx: &Ctx, factors: &[Value]) -> Value {
    let mode = if ctx.form.get("nxt.mode") == Some("best") { "best" } else { "info" };
    let mut p = json!({ "env": env_values(ctx, factors), "mode": mode });
    let formula = ctx.form.get("nxt.formula").unwrap_or("").trim();
    if mode == "info" && !formula.is_empty() {
        p["formula"] = json!(formula);
    }
    p
}

pub fn handle(ctx: &mut Ctx) {
    if ctx.action() != "nxt_add" {
        return;
    }
    let factors = env_factors(ctx);
    let p = params(ctx, &factors);
    let best = p["mode"] == "best";
    let Some(r) = ctx.try_call("design.next_run", p) else { return };
    let values = r["values"].clone();
    if ctx.try_call("design.add_run", json!({ "values": values, "type": if best { "best" } else { "sequential" } })).is_some() {
        ctx.ok("Added a planned run.");
    }
}

pub fn render(ctx: &mut Ctx) -> String {
    let factors = env_factors(ctx);
    let open = ctx.action().starts_with("nxt_");
    let mut s = format!("<details class=\"nextrun\"{}><summary>Next run</summary>", if open { " open" } else { "" });
    if !factors.is_empty() {
        s.push_str("<div class=\"fields\">");
        for f in &factors {
            let id = text_of(&f["id"]);
            let name = text_of(&f["name"]);
            let units = text_of(&f["units"]);
            let label = if units.is_empty() { name } else { format!("{name} [{units}]") };
            let key = format!("nxt.env.{id}");
            let cur = ctx.form.get(&key).map(str::to_string).unwrap_or_else(|| text_of(&f["center"]));
            let levels: Vec<(String, String)> = f["levels"].as_array().map(|a| a.iter().map(|l| (text_of(l), text_of(l))).collect()).unwrap_or_default();
            let input = if !levels.is_empty() { ui::select(&key, &levels, &cur) } else { ui::text_input_attrs(&key, &cur, "size=\"10\"") };
            let _ = write!(s, "<label>{}</label>{}", esc(&label), input);
        }
        s.push_str("</div>");
    }
    let best = ctx.form.get("nxt.mode") == Some("best");
    let _ = write!(
        s,
        "<div class=\"row\"><label class=\"check\"><input type=\"radio\" name=\"nxt.mode\" value=\"info\"{}> Most informative</label><label class=\"check\"><input type=\"radio\" name=\"nxt.mode\" value=\"best\"{}> Best predicted</label>",
        if best { "" } else { " checked" },
        if best { " checked" } else { "" }
    );
    if !best {
        s.push_str(&ui::text_input_attrs("nxt.formula", ctx.form.get("nxt.formula").unwrap_or(""), "placeholder=\"formula\" size=\"28\""));
    }
    s.push_str(&ui::button_class("primary", "nxt_compute", "Suggest"));
    s.push_str("</div>");
    if ctx.action() == "nxt_compute" {
        let p = params(ctx, &factors);
        if let Some(r) = ctx.try_call("design.next_run", p) {
            s.push_str(&ui::table(&r["table"]));
            let lines: Vec<String> = r["predictions"].as_array().map(|a| a.iter().map(text_of).collect()).unwrap_or_default();
            s.push_str(&ui::lines(&lines));
            s.push_str("<div class=\"row\">");
            s.push_str(&ui::button("nxt_add", "Add as planned run"));
            s.push_str("</div>");
        }
    }
    s.push_str("</details>");
    s
}
