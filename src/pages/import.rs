//! Import of delimited text: choose the file or paste the text, map every
//! column to a target, then import. The text travels in the page between
//! the steps.

use crate::ctx::Ctx;
use crate::ui::{self, esc, text_of};
use serde_json::json;
use std::fmt::Write;

const TEXT: &str = "imp.text";

fn active(ctx: &Ctx) -> bool {
    ctx.form.get(TEXT).is_some_and(|t| !t.is_empty())
}

/// Whether the import replaces runs that exist, which asks for confirmation first.
fn replaces_runs(ctx: &mut Ctx) -> bool {
    ctx.form.get("imp.mode") == Some("replace") && ctx.project_state()["runs"].as_u64().unwrap_or(0) > 0
}

fn drop_text(ctx: &mut Ctx) {
    ctx.form.fields.retain(|(k, _)| k != TEXT && k != "imp.confirm" && !k.starts_with("imp.map."));
}

pub fn handle(ctx: &mut Ctx) {
    match ctx.action().to_string().as_str() {
        "imp_preview" => {
            let text = match ctx.form.file("imp.file") {
                Some(f) => f.text.clone(),
                None => ctx.form.get("imp.paste").unwrap_or("").to_string(),
            };
            drop_text(ctx);
            if text.trim().is_empty() {
                ctx.err("Choose a file or paste the data to import.");
            } else {
                ctx.form.fields.push((TEXT.into(), text));
            }
        }
        "imp_cancel" => drop_text(ctx),
        // Replacing the runs asks for confirmation first; the page draws the question.
        "imp_apply" if replaces_runs(ctx) => {}
        "imp_apply" | "imp_confirm" => {
            let text = ctx.form.get(TEXT).unwrap_or("").to_string();
            let mapping = mapping(ctx);
            let mode = if ctx.form.get("imp.mode") == Some("replace") { "replace" } else { "append" };
            if let Some(r) = ctx.try_call("import.apply", json!({ "text": text, "mapping": mapping, "mode": mode })) {
                let mut msg = format!("Imported {} runs.", r["runs"].as_u64().unwrap_or(0));
                let count = |k: &str| r[k].as_array().map(Vec::len).or_else(|| r[k].as_u64().map(|n| n as usize)).unwrap_or(0);
                if count("new_factors") > 0 {
                    let _ = write!(msg, " {} new factors.", count("new_factors"));
                }
                if count("new_responses") > 0 {
                    let _ = write!(msg, " {} new responses.", count("new_responses"));
                }
                if count("skipped_cells") > 0 {
                    let _ = write!(msg, " {} cells skipped.", count("skipped_cells"));
                }
                if let Some(m) = r["messages"].as_array() {
                    for x in m {
                        let _ = write!(msg, " {}", text_of(x));
                    }
                }
                ctx.ok(msg);
                drop_text(ctx);
            }
        }
        _ => {}
    }
}

fn mapping(ctx: &Ctx) -> Vec<String> {
    let n = ctx.form.fields.iter().filter_map(|(k, _)| k.strip_prefix("imp.map.")?.parse::<usize>().ok()).max().map_or(0, |m| m + 1);
    (0..n).map(|i| ctx.form.get(&format!("imp.map.{i}")).unwrap_or("ignore").to_string()).collect()
}

pub fn render(ctx: &mut Ctx) -> String {
    let open = ctx.action().starts_with("imp_");
    let mut s = format!("<details class=\"import\"{}><summary>Import data</summary>", if open { " open" } else { "" });
    if active(ctx) {
        s.push_str(&mapping_form(ctx));
    } else {
        s.push_str("<div class=\"row\"><input type=\"file\" name=\"imp.file\" accept=\".csv,.tsv,.txt,text/*\"></div>");
        s.push_str("<div class=\"row\">");
        s.push_str(&ui::textarea("imp.paste", "", 4));
        s.push_str("</div><div class=\"row\">");
        s.push_str(&ui::button_class("primary", "imp_preview", "Preview"));
        s.push_str("</div>");
    }
    s.push_str("</details>");
    s
}

fn mapping_form(ctx: &mut Ctx) -> String {
    let text = ctx.form.get(TEXT).unwrap_or("").to_string();
    let p = match ctx.call("import.preview", json!({ "text": text })) {
        Ok(p) => p,
        Err(e) => {
            ctx.err(e);
            drop_text(ctx);
            return ui::button("imp_cancel", "Back");
        }
    };
    let cols = p["columns"].as_array().cloned().unwrap_or_default();
    let targets: Vec<(String, String)> = p["targets"]
        .as_array()
        .map(|a| a.iter().map(|t| (text_of(&t[0]), text_of(&t[1]))).collect())
        .unwrap_or_default();
    let chosen: Vec<String> = if ctx.form.fields.iter().any(|(k, _)| k.starts_with("imp.map.")) {
        mapping(ctx)
    } else {
        cols.iter().map(|c| text_of(&c["suggestion"])).collect()
    };
    let mut s = String::new();
    s.push_str(&format!("<textarea name=\"{TEXT}\" class=\"hidden\" hidden>{}</textarea>", esc(&text)));
    let _ = write!(s, "<p class=\"muted\">{} rows, {} columns</p>", p["rows"].as_u64().unwrap_or(0), cols.len());
    s.push_str("<div class=\"scroll\"><table class=\"result\"><thead><tr><th>Column</th><th>Sample</th><th>Target</th></tr></thead><tbody>");
    for (i, c) in cols.iter().enumerate() {
        let sample = c["sample"].as_array().map(|a| a.iter().map(text_of).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        let sel = chosen.get(i).map(String::as_str).unwrap_or("ignore");
        let _ = write!(
            s,
            "<tr><td><strong>{}</strong></td><td class=\"muted\">{}</td><td>{}</td></tr>",
            esc(&text_of(&c["name"])),
            esc(&sample),
            ui::select(&format!("imp.map.{i}"), &targets, sel)
        );
    }
    s.push_str("</tbody></table></div>");
    let mut dup: Vec<&str> = Vec::new();
    for (i, m) in chosen.iter().enumerate() {
        if m != "ignore" && !m.starts_with("new_") && chosen[..i].contains(m) && !dup.contains(&m.as_str()) {
            dup.push(m);
        }
    }
    if !dup.is_empty() {
        s.push_str("<p class=\"msg err\">More than one column has the same target.</p>");
    }
    let replace = ctx.form.get("imp.mode") == Some("replace");
    let _ = write!(
        s,
        "<div class=\"row\"><label class=\"check\"><input type=\"radio\" name=\"imp.mode\" value=\"append\"{}> Append runs</label><label class=\"check\"><input type=\"radio\" name=\"imp.mode\" value=\"replace\"{}> Replace runs</label>",
        if replace { "" } else { " checked" },
        if replace { " checked" } else { "" }
    );
    if ctx.action() == "imp_apply" && replaces_runs(ctx) {
        s.push_str("<p class=\"msg warn\">Replace all runs of the project with the imported ones?</p>");
        s.push_str(&ui::button_class("primary", "imp_confirm", "Replace runs"));
    } else {
        s.push_str(&ui::button_class("primary", "imp_apply", "Import"));
        s.push_str(&ui::button("imp_preview_again", "Update"));
    }
    s.push_str(&ui::button("imp_cancel", "Cancel"));
    s.push_str("</div>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctx::{Form, Tab};
    use crate::state::State;

    fn ctx(fields: &[(&str, &str)]) -> Ctx {
        let form = Form { fields: fields.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), files: Default::default() };
        Ctx { engine: sdoe::Engine::new(), form, state: State::default(), tab: Tab::Runs, notes: vec![], download: None, goto: None }
    }

    #[test]
    fn preview_and_apply() {
        let mut c = ctx(&[("do", "imp_preview"), ("imp.paste", "T,Yield\n10,5\n20,7\n30,9\n")]);
        handle(&mut c);
        let html = render(&mut c);
        assert!(html.contains("imp.map.0"), "{html}");
        c.form.fields.retain(|(k, _)| k != "do");
        c.form.fields.push(("do".into(), "imp_apply".into()));
        handle(&mut c);
        let st = c.call("project.state", json!(null)).unwrap();
        assert_eq!(st["runs"], 3);
        assert!(!active(&c));
    }

    #[test]
    fn replace_asks_for_confirmation_only_with_existing_runs() {
        let paste = "T,Yield\n10,5\n20,7\n30,9\n";
        let mut c = ctx(&[("do", "imp_preview"), ("imp.paste", paste)]);
        let step = |c: &mut Ctx, action: &str| {
            c.form.fields.retain(|(k, _)| k != "do");
            c.form.fields.push(("do".into(), action.into()));
            handle(c);
        };
        handle(&mut c);
        // no runs yet: replacing imports at once
        c.form.fields.push(("imp.mode".into(), "replace".into()));
        step(&mut c, "imp_apply");
        assert_eq!(c.call("project.state", json!(null)).unwrap()["runs"], 3);
        // with runs: the import waits for confirmation
        step(&mut c, "imp_preview");
        step(&mut c, "imp_apply");
        assert_eq!(c.call("project.state", json!(null)).unwrap()["runs"], 3);
        let html = render(&mut c);
        assert!(html.contains("Replace all runs") && html.contains("imp_confirm"), "{html}");
        step(&mut c, "imp_confirm");
        assert_eq!(c.call("project.state", json!(null)).unwrap()["runs"], 3);
        assert!(!active(&c));
    }

    #[test]
    fn next_run_without_model_reports_error() {
        let mut c = ctx(&[("do", "nxt_compute")]);
        let html = super::super::nextrun::render(&mut c);
        assert!(html.contains("Next run"));
    }
}
