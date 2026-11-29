//! Spreadsheet views of the project (`factors`, `responses`, `runs`) as HTML
//! forms: one input per editable cell, row checkboxes and the row actions.

use crate::ctx::Ctx;
use crate::ui::{button, button_class, esc, text_input_attrs};
use serde_json::{Value, json};
use std::fmt::Write;

/// Name of the input of a cell.
fn cell_name(sheet: &str, row: usize, col: usize) -> String {
    format!("cell.{sheet}.{row}.{col}")
}

/// Name of the row checkboxes of a sheet.
fn sel_name(sheet: &str) -> String {
    format!("_sel.{sheet}")
}

/// Rows ticked in the form for `sheet`, ascending.
pub fn selected(ctx: &Ctx, sheet: &str) -> Vec<usize> {
    let mut v: Vec<usize> = ctx.form.all(&sel_name(sheet)).iter().filter_map(|s| s.parse().ok()).collect();
    v.sort_unstable();
    v.dedup();
    v
}

fn get(ctx: &mut Ctx, sheet: &str) -> Option<Value> {
    ctx.try_call("sheet.get", json!({ "sheet": sheet }))
}

fn cell_text(row: &Value, col: usize) -> &str {
    row[col]["text"].as_str().unwrap_or("")
}

/// Sends the edited cells of `sheet` to the engine.
pub fn apply_edits(ctx: &mut Ctx, sheet: &str) {
    let prefix = format!("cell.{sheet}.");
    let edits: Vec<(usize, usize, String)> = ctx
        .form
        .with_prefix(&prefix)
        .filter_map(|(k, v)| {
            let (r, c) = k.split_once('.')?;
            Some((r.parse().ok()?, c.parse().ok()?, v.to_string()))
        })
        .collect();
    if edits.is_empty() {
        return;
    }
    let Some(snapshot) = get(ctx, sheet) else { return };
    let rows = snapshot["rows"].as_array().cloned().unwrap_or_default();
    let cols = snapshot["columns"].as_array().cloned().unwrap_or_default();
    let mut edits = edits;
    edits.sort_by_key(|e| (e.0, e.1));
    for (r, c, text) in edits {
        let old = rows.get(r).map(|row| cell_text(row, c)).unwrap_or("");
        if old == text {
            continue;
        }
        if let Err(e) = ctx.call("sheet.set", json!({ "sheet": sheet, "row": r, "col": c, "text": text })) {
            let title = cols.get(c).and_then(|x| x["title"].as_str()).unwrap_or("");
            let what = match rows.get(r) {
                Some(_) if r + 1 == rows.len() => format!("new row, {title}"),
                Some(_) => format!("row {}, {title}", r + 1),
                None => format!("row {}, {title}", r + 1),
            };
            ctx.err(format!("{what}: {e}"));
        }
    }
}

/// Runs the row actions addressed to `sheet` (`del:`, `ins:`, `clr:`, `paste:`).
pub fn apply_action(ctx: &mut Ctx, sheet: &str) {
    let action = ctx.action().to_string();
    let Some((verb, target)) = action.split_once(':') else { return };
    if target != sheet {
        return;
    }
    let sel = selected(ctx, sheet);
    match verb {
        "del" => {
            if sel.is_empty() {
                ctx.err("Tick the rows to delete.");
            } else if ctx.try_call("sheet.delete_rows", json!({ "sheet": sheet, "rows": sel })).is_some() {
                ctx.ok(format!("Deleted {} row(s).", sel.len()));
            }
        }
        "ins" => {
            let at = match sel.first() {
                Some(r) => *r,
                None => get(ctx, sheet).map(|s| s["rows"].as_array().map(|a| a.len().saturating_sub(1)).unwrap_or(0)).unwrap_or(0),
            };
            ctx.try_call("sheet.insert_row", json!({ "sheet": sheet, "row": at }));
        }
        "clr" => {
            if sel.is_empty() {
                ctx.err("Tick the rows to clear.");
                return;
            }
            let Some(s) = get(ctx, sheet) else { return };
            let ncols = s["columns"].as_array().map(|a| a.len()).unwrap_or(1);
            let mut i = 0;
            while i < sel.len() {
                let mut j = i;
                while j + 1 < sel.len() && sel[j + 1] == sel[j] + 1 {
                    j += 1;
                }
                ctx.try_call(
                    "sheet.clear",
                    json!({ "sheet": sheet, "top": sel[i], "left": 0, "bottom": sel[j], "right": ncols - 1 }),
                );
                i = j + 1;
            }
        }
        "paste" => {
            let text = ctx.form.get(&format!("_paste.{sheet}")).unwrap_or("").to_string();
            if text.trim().is_empty() {
                ctx.err("Enter the text to paste.");
                return;
            }
            let Some(s) = get(ctx, sheet) else { return };
            let n = s["rows"].as_array().map(|a| a.len()).unwrap_or(1);
            let row = ctx
                .form
                .get(&format!("_prow.{sheet}"))
                .and_then(|v| v.trim().parse::<usize>().ok())
                .map(|r| r.saturating_sub(1))
                .unwrap_or(n.saturating_sub(1));
            let col = ctx.form.get(&format!("_pcol.{sheet}")).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
            if let Some(r) = ctx.try_call("sheet.paste", json!({ "sheet": sheet, "row": row, "col": col, "text": text })) {
                let errs: Vec<String> = r["errors"].as_array().map(|a| a.iter().map(|e| e.as_str().map(String::from).unwrap_or_else(|| e.to_string())).collect()).unwrap_or_default();
                if errs.is_empty() {
                    ctx.ok("Pasted.");
                }
                for e in errs.iter().take(10) {
                    ctx.err(e.clone());
                }
            }
        }
        _ => {}
    }
}

fn input_cell(name: &str, text: &str, col: &Value, editable: bool) -> String {
    if !editable {
        return format!("<span class=\"ro\">{}</span>", esc(text));
    }
    let editor = col["editor"].as_str().unwrap_or("text");
    let choices: Vec<String> = col["choices"].as_array().map(|a| a.iter().filter_map(|c| c.as_str().map(String::from)).collect()).unwrap_or_default();
    match editor {
        "choice" => {
            let mut s = format!("<select name=\"{}\">", esc(name));
            if text.is_empty() {
                s.push_str("<option value=\"\" selected></option>");
            } else if !choices.iter().any(|c| c == text) {
                let _ = write!(s, "<option value=\"{0}\" selected>{0}</option>", esc(text));
            }
            for c in &choices {
                let _ = write!(s, "<option value=\"{0}\"{1}>{0}</option>", esc(c), if c == text { " selected" } else { "" });
            }
            s.push_str("</select>");
            s
        }
        "combo" => {
            let list = format!("dl.{}", name.replace('.', "-"));
            let mut s = text_input_attrs(name, text, &format!("list=\"{}\" class=\"cell\"", esc(&list)));
            let _ = write!(s, "<datalist id=\"{}\">", esc(&list));
            for c in &choices {
                let _ = write!(s, "<option value=\"{}\">", esc(c));
            }
            s.push_str("</datalist>");
            s
        }
        _ => text_input_attrs(name, text, if col["numeric"].as_bool().unwrap_or(false) { "class=\"cell num\"" } else { "class=\"cell\"" }),
    }
}

/// The sheet table. Returns an empty note when the sheet could not be read.
pub fn table(ctx: &mut Ctx, sheet: &str) -> String {
    let Some(s) = get(ctx, sheet) else { return String::new() };
    let cols = s["columns"].as_array().cloned().unwrap_or_default();
    let rows = s["rows"].as_array().cloned().unwrap_or_default();
    let mut o = format!("<div class=\"scroll sheetwrap\"><table class=\"sheet sheet-{}\"><thead><tr><th class=\"rowhead\"></th>", esc(sheet));
    for c in &cols {
        let kind = c["kind"].as_str().unwrap_or("text");
        let _ = write!(
            o,
            "<th class=\"k-{}\" title=\"{}\">{}</th>",
            esc(kind),
            esc(c["tip"].as_str().unwrap_or("")),
            esc(c["title"].as_str().unwrap_or(""))
        );
    }
    o.push_str("</tr></thead><tbody>");
    let last = rows.len().saturating_sub(1);
    let placeholder = s["placeholder"].as_bool().unwrap_or(true);
    for (r, row) in rows.iter().enumerate() {
        let is_ph = placeholder && r == last;
        let _ = write!(o, "<tr{}>", if is_ph { " class=\"placeholder\"" } else { "" });
        if is_ph {
            o.push_str("<th class=\"rowhead\">+</th>");
        } else {
            let _ = write!(
                o,
                "<th class=\"rowhead\"><label><input type=\"checkbox\" name=\"{}\" value=\"{r}\"> {}</label></th>",
                esc(&sel_name(sheet)),
                r + 1
            );
        }
        for (c, col) in cols.iter().enumerate() {
            let cell = &row[c];
            let state = cell["state"].as_str().unwrap_or("normal");
            let editable = cell["editable"].as_bool().unwrap_or(false);
            let kind = col["kind"].as_str().unwrap_or("text");
            let text = cell["text"].as_str().unwrap_or("");
            let _ = write!(
                o,
                "<td class=\"k-{} s-{}\">{}</td>",
                esc(kind),
                esc(state),
                input_cell(&cell_name(sheet, r, c), text, col, editable)
            );
        }
        o.push_str("</tr>");
    }
    o.push_str("</tbody></table></div>");
    o
}

/// The row actions, paste box and copy box below a sheet.
/// `extra` is added to the first row of buttons.
pub fn actions(ctx: &mut Ctx, sheet: &str, extra: &str) -> String {
    let mut o = String::from("<div class=\"row sheetactions\">");
    o.push_str(&button(&format!("ins:{sheet}"), "Insert row"));
    o.push_str(&button_class("danger", &format!("del:{sheet}"), "Delete rows"));
    o.push_str(&button(&format!("clr:{sheet}"), "Clear rows"));
    o.push_str(&button(&format!("copy:{sheet}"), "Copy rows"));
    o.push_str(extra);
    o.push_str("</div>");
    // Copy result.
    if ctx.action() == format!("copy:{sheet}") {
        let sel = selected(ctx, sheet);
        let Some(s) = get(ctx, sheet) else { return o };
        let n = s["rows"].as_array().map(|a| a.len()).unwrap_or(1).saturating_sub(1);
        let ncols = s["columns"].as_array().map(|a| a.len()).unwrap_or(1);
        let (top, bottom) = match (sel.first(), sel.last()) {
            (Some(a), Some(b)) => (*a, *b),
            _ => (0, n.saturating_sub(1)),
        };
        if n > 0 {
            if let Some(r) = ctx.try_call("sheet.copy", json!({ "sheet": sheet, "top": top, "left": 0, "bottom": bottom, "right": ncols - 1, "header": true })) {
                let _ = write!(o, "<textarea readonly rows=\"6\" class=\"copybox\">{}</textarea>", esc(r["text"].as_str().unwrap_or("")));
            }
        }
    }
    // Paste box.
    let cols: Vec<String> = get(ctx, sheet)
        .and_then(|s| s["columns"].as_array().map(|a| a.iter().map(|c| c["title"].as_str().unwrap_or("").to_string()).collect()))
        .unwrap_or_default();
    let mut colsel = format!("<select name=\"_pcol.{}\">", esc(sheet));
    for (i, c) in cols.iter().enumerate() {
        let _ = write!(colsel, "<option value=\"{i}\">{}</option>", esc(c));
    }
    colsel.push_str("</select>");
    let _ = write!(
        o,
        "<details class=\"paste\"><summary>Paste</summary><div class=\"row\">{}<input type=\"text\" name=\"_prow.{}\" size=\"5\" placeholder=\"row\" inputmode=\"numeric\">{}</div><textarea name=\"_paste.{}\" rows=\"5\" spellcheck=\"false\"></textarea></details>",
        colsel,
        esc(sheet),
        button(&format!("paste:{sheet}"), "Paste"),
        esc(sheet)
    );
    o
}

