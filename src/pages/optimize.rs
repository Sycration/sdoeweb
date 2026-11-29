//! The Optimize page: desirability optimisation, solution profiles and
//! adjustment laws. Settings are stored in the project on every submit;
//! results are computed again whenever the page is rendered.

use crate::ctx::Ctx;
use crate::ui::{self, esc, text_of};
use serde_json::{Map, Value, json};
use std::fmt::Write;

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

fn arr(v: &Value, k: &str) -> Vec<Value> {
    v[k].as_array().cloned().unwrap_or_default()
}

fn set_field(ctx: &mut Ctx, name: &str, value: &str) {
    ctx.form.fields.retain(|(k, _)| k != name);
    ctx.form.fields.push((name.to_string(), value.to_string()));
}

/// Settings in the form, merged over the stored ones.
fn settings(ctx: &Ctx, info: &Value) -> (Value, Value) {
    let mut env = Map::new();
    for e in arr(info, "env") {
        let id = s(&e, "id");
        let get = |k: &str, d: &str| ctx.form.get(&format!("op.env.{id}.{k}")).unwrap_or(d).trim().to_string();
        let mode = get("mode", s(&e, "mode"));
        env.insert(id.to_string(), json!({
            "mode": if mode == "random" { "random" } else { "fixed" },
            "value": get("value", s(&e, "value")),
            "mean": get("mean", s(&e, "mean")),
            "sd": get("sd", s(&e, "sd")),
        }));
    }
    let mut fixed = Map::new();
    let submitted = ctx.form.has("op.page");
    for f in arr(info, "fixed") {
        let id = s(&f, "id");
        let hold = if submitted { ctx.form.get(&format!("op.hold.{id}")) == Some("1") } else { !s(&f, "value").is_empty() };
        if hold {
            let v = ctx.form.get(&format!("op.fv.{id}")).map(|x| x.trim().to_string()).unwrap_or_else(|| s(&f, "value").to_string());
            let v = if v.is_empty() && f["categorical"].as_bool() == Some(true) {
                f["levels"][0].as_str().unwrap_or("").to_string()
            } else {
                v
            };
            fixed.insert(id.to_string(), Value::String(v));
        }
    }
    (Value::Object(env), Value::Object(fixed))
}

pub fn handle(ctx: &mut Ctx) {
    let Some(info) = ctx.call("optimize.get", Value::Null).ok() else { return };
    if ctx.form.has("op.page") {
        let (env, fixed) = settings(ctx, &info);
        if let Err(e) = ctx.call("optimize.set", json!({ "env": env, "fixed": fixed })) {
            ctx.err(e);
            return;
        }
    }
    let action = ctx.action().to_string();
    match action.as_str() {
        "op_run" => {
            set_field(ctx, "op.ran", "1");
            ctx.form.fields.retain(|(k, _)| !k.starts_with("op.pt."));
        }
        "op_profile" => {}
        "op_law" => set_field(ctx, "op.lawshow", "1"),
        "op_confirm" => {
            let values = point(ctx);
            if ctx.try_call("design.add_run", json!({ "values": values, "type": "confirmation" })).is_some() {
                ctx.ok("Added a planned run on the Runs page.");
            }
        }
        a => {
            if a.starts_with("op_load:") {
                ctx.form.fields.retain(|(k, _)| !k.starts_with("op.pt."));
            }
        }
    }
}

fn solutions(ctx: &Ctx) -> u64 {
    ctx.val("op.n").and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(8).clamp(1, 100)
}

fn load_point(ctx: &mut Ctx, values: &Value) {
    if let Some(o) = values.as_object() {
        for (k, v) in o {
            set_field(ctx, &format!("op.pt.{k}"), &text_of(v));
        }
    }
}

/// The profiler point from the fields: submitted values, else kept ones.
fn point(ctx: &Ctx) -> Value {
    let mut m = Map::new();
    for (k, v) in &ctx.state.ui {
        if let Some(id) = k.strip_prefix("op.pt.") {
            m.insert(id.to_string(), Value::String(v.trim().to_string()));
        }
    }
    for (k, v) in &ctx.form.fields {
        if let Some(id) = k.strip_prefix("op.pt.") {
            m.insert(id.to_string(), Value::String(v.trim().to_string()));
        }
    }
    Value::Object(m)
}

fn value_input(name: &str, f: &Value, value: &str) -> String {
    if f["categorical"].as_bool() == Some(true) {
        let opts: Vec<(String, String)> = arr(f, "levels").iter().map(|l| (text_of(l), text_of(l))).collect();
        ui::select(name, &opts, value)
    } else {
        ui::text_input_attrs(name, value, "size=\"8\" class=\"n\"")
    }
}

fn goal_text(g: &Value) -> String {
    let goal = s(g, "goal");
    let mut t = format!("{}: {}", s(g, "name"), goal);
    if goal != "None" && (!g["lower"].is_null() || !g["upper"].is_null()) {
        let f = |k: &str| if g[k].is_null() { "…".to_string() } else { text_of(&g[k]) };
        let target = if goal == "Target" && !g["target"].is_null() { format!(" → {}", text_of(&g["target"])) } else { String::new() };
        let _ = write!(t, "  [{}{} – {}]", f("lower"), target, f("upper"));
    }
    t
}

fn settings_panel(ctx: &Ctx, info: &Value) -> String {
    let mut h = String::from("<section class=\"op-settings\"><input type=\"hidden\" name=\"op.page\" value=\"1\">");
    h.push_str("<h2>Goals</h2><ul class=\"op-goals\">");
    for g in arr(info, "goals") {
        let cls = if s(&g, "goal") == "None" { " class=\"muted\"" } else { "" };
        let _ = write!(h, "<li{cls}>{}</li>", esc(&goal_text(&g)));
    }
    h.push_str("</ul>");
    let env = arr(info, "env");
    if !env.is_empty() {
        h.push_str("<h2>Environment and noise</h2>");
        for e in &env {
            let id = s(e, "id");
            let fld = |k: &str| ctx.form.get(&format!("op.env.{id}.{k}")).unwrap_or(s(e, k)).to_string();
            let mode = fld("mode");
            let role = if s(e, "role") == "Noise" { "noise" } else { "env" };
            let modes = [("fixed".to_string(), "Fixed".to_string()), ("random".to_string(), "Random".to_string())];
            let _ = write!(h, "<div class=\"op-env {role}\"><div class=\"row\"><strong class=\"grow\">{}</strong>{}</div><div class=\"row\">{}", esc(s(e, "name")), ui::select(&format!("op.env.{id}.mode"), &modes, &mode), value_input(&format!("op.env.{id}.value"), e, &fld("value")));
            if e["categorical"].as_bool() != Some(true) {
                let _ = write!(h, "<span class=\"muted\">Mean</span>{}<span class=\"muted\">SD</span>{}", ui::text_input_attrs(&format!("op.env.{id}.mean"), &fld("mean"), "size=\"7\" class=\"n\""), ui::text_input_attrs(&format!("op.env.{id}.sd"), &fld("sd"), "size=\"7\" class=\"n\""));
            }
            h.push_str("</div></div>");
        }
    }
    let fixed = arr(info, "fixed");
    if !fixed.is_empty() {
        h.push_str("<h2>Hold factors</h2><div class=\"op-hold\">");
        let submitted = ctx.form.has("op.page");
        for f in &fixed {
            let id = s(f, "id");
            let stored = s(f, "value");
            let held = if submitted { ctx.form.get(&format!("op.hold.{id}")) == Some("1") } else { !stored.is_empty() };
            let val = ctx.form.get(&format!("op.fv.{id}")).unwrap_or(stored);
            let _ = write!(h, "<div class=\"row\">{}{}</div>", ui::checkbox(&format!("op.hold.{id}"), held, s(f, "name")), value_input(&format!("op.fv.{id}"), f, val));
        }
        h.push_str("</div>");
    }
    let n = ctx.val("op.n").unwrap_or("8");
    let _ = write!(h, "<div class=\"row\">{}<span class=\"muted\">Solutions</span>{}</div>", ui::button_class("primary", "op_run", "Optimize"), ui::text_input_attrs("op.n", n, "size=\"3\" class=\"n\""));
    let numeric: Vec<&Value> = env.iter().filter(|e| e["categorical"].as_bool() != Some(true) && s(e, "role") == "Environmental").collect();
    if !numeric.is_empty() {
        let opts: Vec<(String, String)> = numeric.iter().map(|e| (s(e, "id").to_string(), s(e, "name").to_string())).collect();
        let sel = ctx.val("op.law").unwrap_or("");
        let _ = write!(h, "<h2 title=\"Best settings of the controlled factors as a function of an environmental factor, with fitted formulas\">Adjustment law</h2><div class=\"row\">{}{}</div>", ui::select("op.law", &opts, sel), ui::button("op_law", "Compute"));
    }
    h.push_str("</section>");
    h
}

fn results_panel(ctx: &mut Ctx, info: &Value) -> String {
    let mut h = String::new();
    if ctx.val("op.ran") == Some("1") {
        let n = solutions(ctx);
        match ctx.call("optimize.run", json!({ "solutions": n })) {
            Err(e) => {
                let _ = write!(h, "<p class=\"msg err\">{}</p>", esc(&e));
            }
            Ok(r) => {
                let pick = match ctx.action() {
                    "op_run" => Some(0),
                    a => a.strip_prefix("op_load:").and_then(|n| n.parse::<usize>().ok()),
                };
                if let Some(i) = pick {
                    let v = r["solutions"][i]["values"].clone();
                    load_point(ctx, &v);
                }
                h.push_str("<section><h2>Solutions</h2>");
                let notes: Vec<String> = arr(&r, "notes").iter().map(text_of).collect();
                h.push_str(&ui::lines(&notes));
                if r["robust"].as_bool() == Some(true) {
                    h.push_str("<p class=\"muted\">Desirability averaged over the random factors.</p>");
                }
                h.push_str(&ui::table(&r["table"]));
                let count = arr(&r, "solutions").len();
                if count > 0 {
                    h.push_str("<div class=\"row op-load\">");
                    for i in 0..count {
                        h.push_str(&ui::button_class("link", &format!("op_load:{i}"), &format!("Profile {}", i + 1)));
                    }
                    h.push_str("</div>");
                }
                h.push_str("</section>");
            }
        }
    }
    h.push_str(&profile_panel(ctx, info));
    if ctx.val("op.lawshow") == Some("1") {
        h.push_str(&law_panel(ctx));
    }
    h
}

fn profile_panel(ctx: &mut Ctx, info: &Value) -> String {
    if ctx.val("op.ran") != Some("1") && point(ctx).as_object().is_none_or(|o| o.is_empty()) {
        return String::new();
    }
    let values = point(ctx);
    if values.as_object().is_none_or(|o| o.is_empty()) {
        return String::new();
    }
    let mut h = String::from("<section><h2>Profile</h2><div class=\"row op-point\">");
    let mut all: Vec<Value> = arr(info, "fixed");
    all.extend(arr(info, "env"));
    for f in &all {
        let id = s(f, "id");
        let v = values[id].as_str().unwrap_or("");
        let _ = write!(h, "<label class=\"op-pt\">{} {}</label>", esc(s(f, "name")), value_input(&format!("op.pt.{id}"), f, v));
    }
    h.push_str(&ui::button("op_profile", "Update"));
    h.push_str("</div>");
    match ctx.call("optimize.profile", json!({ "values": values })) {
        Err(e) => {
            let _ = write!(h, "<p class=\"msg err\">{}</p>", esc(&e));
        }
        Ok(p) => {
            let d = p["desirability"].as_f64().unwrap_or(0.0);
            let _ = write!(h, "<div class=\"row\"><strong>Desirability {d:.4}</strong>");
            let goals: Vec<Value> = arr(info, "goals").into_iter().filter(|g| s(g, "goal") != "None").collect();
            let preds = arr(&p, "values");
            let parts: Vec<String> = preds.iter().enumerate().map(|(i, v)| if goals.len() == preds.len() { format!("{} {}", s(&goals[i], "name"), text_of(v)) } else { text_of(v) }).collect();
            if !parts.is_empty() {
                let _ = write!(h, "<span class=\"muted\">{}</span>", esc(&parts.join(", ")));
            }
            let _ = write!(h, "<span class=\"grow\"></span>{}</div>", ui::button("op_confirm", "Add as confirmation run"));
            h.push_str("<div class=\"op-plots\">");
            for row in arr(&p, "rows") {
                h.push_str("<div class=\"op-plotrow\">");
                for plot in row.as_array().into_iter().flatten() {
                    h.push_str(&ui::plot(plot));
                }
                h.push_str("</div>");
            }
            h.push_str("</div>");
        }
    }
    h.push_str("</section>");
    h
}

fn law_panel(ctx: &mut Ctx) -> String {
    let Some(id) = ctx.val("op.law").map(String::from).filter(|v| !v.is_empty()).or_else(|| {
        let info = ctx.call("optimize.get", Value::Null).ok()?;
        arr(&info, "env").iter().find(|e| e["categorical"].as_bool() != Some(true) && s(e, "role") == "Environmental").map(|e| s(e, "id").to_string())
    }) else {
        return String::new();
    };
    match ctx.call("optimize.control_law", json!({ "factor": id })) {
        Err(e) => format!("<p class=\"msg err\">{}</p>", esc(&e)),
        Ok(r) => {
            let mut h = String::from("<section><h2>Adjustment law</h2>");
            let formulas: Vec<String> = arr(&r, "formulas").iter().map(text_of).collect();
            if !formulas.is_empty() {
                h.push_str(&ui::pre(&formulas.join("\n")));
            }
            h.push_str("<div class=\"op-law\">");
            for p in arr(&r, "plots") {
                h.push_str(&ui::plot(&p));
            }
            h.push_str("</div>");
            h.push_str(&ui::table(&r["table"]));
            h.push_str("</section>");
            h
        }
    }
}

pub fn render(ctx: &mut Ctx) -> String {
    let info = match ctx.call("optimize.get", Value::Null) {
        Ok(i) => i,
        Err(e) => return format!("<p class=\"msg err\">{}</p>", esc(&e)),
    };
    let left = settings_panel(ctx, &info);
    let right = results_panel(ctx, &info);
    format!("<div class=\"op-layout\"><div class=\"op-left\">{left}</div><div class=\"op-right\">{right}</div></div>")
}
