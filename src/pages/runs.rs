//! The runs page: the run sheet, run actions, data import and next run.

use super::{import, nextrun, sheet};
use crate::ctx::Ctx;
use crate::ui::{button, text_input_attrs};
use serde_json::json;

pub fn handle(ctx: &mut Ctx) {
    sheet::apply_edits(ctx, "runs");
    import::handle(ctx);
    nextrun::handle(ctx);
    sheet::apply_action(ctx, "runs");
    let action = ctx.action().to_string();
    match action.as_str() {
        "randomize" => {
            let seed = ctx.form.get("_seed").map(str::trim).unwrap_or("");
            let params = match seed.parse::<u64>() {
                Ok(s) if !seed.is_empty() => json!({ "seed": s }),
                _ if seed.is_empty() => json!({}),
                _ => {
                    ctx.err("The seed must be a whole number.");
                    return;
                }
            };
            ctx.try_call("runs.randomize", params);
        }
        "sort:run" | "sort:std" => {
            let by = &action[5..];
            ctx.try_call("runs.sort", json!({ "by": by }));
        }
        "status:Planned" | "status:Done" | "status:Excluded" => {
            let rows = sheet::selected(ctx, "runs");
            if rows.is_empty() {
                ctx.err("Tick the runs to change.");
            } else {
                ctx.try_call("runs.set_status", json!({ "rows": rows, "status": &action[7..] }));
            }
        }
        _ => {}
    }
}

pub fn render(ctx: &mut Ctx) -> String {
    let st = ctx.project_state();
    let runs = st["runs"].as_u64().unwrap_or(0);
    let done = st["done"].as_u64().unwrap_or(0);
    let mut o = String::from("<section><div class=\"row runbar\">");
    o.push_str(&button("randomize", "Randomize order"));
    o.push_str(&text_input_attrs("_seed", "", "size=\"6\" placeholder=\"seed\" inputmode=\"numeric\" aria-label=\"Seed\""));
    o.push_str(&button("sort:run", "Sort by run"));
    o.push_str(&button("sort:std", "Sort by standard order"));
    o.push_str("<span class=\"grow\"></span>");
    o.push_str(&format!("<progress max=\"{}\" value=\"{done}\"></progress><span class=\"muted\">{done} of {runs} runs done</span>", runs.max(1)));
    o.push_str("</div>");
    o.push_str(&sheet::table(ctx, "runs"));
    let extra = format!("{}{}{}", button("status:Planned", "Planned"), button("status:Done", "Done"), button("status:Excluded", "Excluded"));
    o.push_str(&sheet::actions(ctx, "runs", &extra));
    o.push_str("</section>");
    o.push_str(&import::render(ctx));
    o.push_str(&nextrun::render(ctx));
    o
}
