//! The evaluate page: efficiency, prediction variance, correlations and power.
//!
//! Form fields: `e.source` (`runs` or `preview`), `e.model` (`default`, `linear`,
//! `2fi`, `quadratic`, `cubic`, `custom`), `e.formula`, `e.env` (`1`/`0`), `e.snr`.
//! The source `preview` uses the design page's fields (see `design.rs`).

use crate::ctx::Ctx;
use crate::ui::{self, esc};
use serde_json::{Value, json};
use std::fmt::Write;

pub fn handle(_ctx: &mut Ctx) {}

fn evaluate(ctx: &mut Ctx) -> Result<Value, String> {
    let source = ctx.val_or("e.source", "runs").to_string();
    let model = ctx.val_or("e.model", "default").to_string();
    let snr = ctx.val_or("e.snr", "2").trim();
    let mut p = json!({ "source": source, "snr": if snr.is_empty() { "2" } else { snr } });
    if source == "preview" {
        super::design::run_preview(ctx)?;
    }
    match model.as_str() {
        "custom" => p["formula"] = json!(ctx.val_or("e.formula", "")),
        "default" => {}
        preset => p["preset"] = json!(preset),
    }
    p["env_interactions"] = json!(ui::truthy(Some(ctx.val_or("e.env", "0"))));
    ctx.call("evaluate.run", p)
}

pub fn render(ctx: &mut Ctx) -> String {
    let source = ctx.val_or("e.source", "runs").to_string();
    let model = ctx.val_or("e.model", "default").to_string();
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    let mut s = String::from("<div class=\"evaluate\"><section><div class=\"row\">");
    s.push_str(&ui::select("e.source", &[pair("runs", "Current runs"), pair("preview", "Design preview")], &source));
    s.push_str(&ui::select(
        "e.model",
        &[
            pair("default", "Default model"),
            pair("linear", "Linear"),
            pair("2fi", "Two-factor interactions"),
            pair("quadratic", "Quadratic"),
            pair("cubic", "Cubic"),
            pair("custom", "Custom formula"),
        ],
        &model,
    ));
    if model == "custom" {
        s.push_str(&ui::text_input_attrs("e.formula", ctx.val_or("e.formula", ""), "class=\"wide\" placeholder=\"Model formula\""));
    }
    if matches!(model.as_str(), "2fi" | "quadratic" | "cubic") {
        s.push_str(&ui::checkbox("e.env", ui::truthy(Some(ctx.val_or("e.env", "0"))), "Environment interactions"));
    }
    let _ = write!(
        s,
        "<label title=\"Size of the effect to detect, in units of the error standard deviation, for the power column\">Effect / σ {}</label>",
        ui::text_input_attrs("e.snr", ctx.val_or("e.snr", "2"), "class=\"num\" inputmode=\"decimal\"")
    );
    s.push_str(&ui::button_class("primary", "evaluate", "Evaluate"));
    s.push_str("</div></section>");

    match evaluate(ctx) {
        Err(e) => {
            let _ = write!(s, "<p class=\"msg err\">{}</p>", esc(&e));
        }
        Ok(r) => {
            s.push_str("<div class=\"cols\"><section>");
            let _ = write!(s, "<p class=\"formula\">{}</p><dl class=\"stats\">", esc(r["formula"].as_str().unwrap_or("")));
            for st in r["stats"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
                let _ = write!(s, "<dt>{}</dt><dd>{}</dd>", esc(&ui::text_of(&st[0])), esc(&ui::text_of(&st[1])));
            }
            s.push_str("</dl>");
            for w in r["warnings"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
                let _ = write!(s, "<p class=\"warn\">⚠ {}</p>", esc(&ui::text_of(w)));
            }
            s.push_str(&ui::table(&r["table"]));
            s.push_str("</section><section>");
            if !r["correlation"].is_null() {
                s.push_str(&ui::plot(&r["correlation"]));
            }
            if !r["fds"].is_null() {
                s.push_str(&ui::plot(&r["fds"]));
            }
            s.push_str("</section></div>");
        }
    }
    s.push_str("</div>");
    s
}
