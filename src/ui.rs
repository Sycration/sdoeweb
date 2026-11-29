//! HTML building blocks shared by the pages.

use crate::ctx::{Ctx, Note, Tab};
use serde_json::Value;
use std::fmt::Write;

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

/// Text of a JSON value as shown in a page.
pub fn text_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

/// A submit button that sends `do=<action>`.
pub fn button(action: &str, label: &str) -> String {
    format!("<button type=\"submit\" name=\"do\" value=\"{}\">{}</button>", esc(action), esc(label))
}

/// A submit button with a CSS class (e.g. `primary`, `danger`, `link`).
pub fn button_class(class: &str, action: &str, label: &str) -> String {
    format!("<button type=\"submit\" class=\"{}\" name=\"do\" value=\"{}\">{}</button>", esc(class), esc(action), esc(label))
}

pub fn hidden(name: &str, value: &str) -> String {
    format!("<input type=\"hidden\" name=\"{}\" value=\"{}\">", esc(name), esc(value))
}

/// A text input with extra attributes (e.g. `size=\"8\"`, `class=\"n\"`).
pub fn text_input_attrs(name: &str, value: &str, attrs: &str) -> String {
    format!("<input type=\"text\" name=\"{}\" value=\"{}\" autocomplete=\"off\" {attrs}>", esc(name), esc(value))
}

pub fn textarea(name: &str, value: &str, rows: usize) -> String {
    format!("<textarea name=\"{}\" rows=\"{rows}\" spellcheck=\"false\">{}</textarea>", esc(name), esc(value))
}

/// A checkbox; a hidden `0` before it makes an unchecked box submit `0`,
/// so `Form::get` returns `1` or `0`.
pub fn checkbox(name: &str, checked: bool, label: &str) -> String {
    format!(
        "<label class=\"check\"><input type=\"hidden\" name=\"{n}\" value=\"0\"><input type=\"checkbox\" name=\"{n}\" value=\"1\"{}> {}</label>",
        if checked { " checked" } else { "" },
        esc(label),
        n = esc(name)
    )
}

/// A drop-down list of `(value, label)` options.
pub fn select(name: &str, options: &[(String, String)], selected: &str) -> String {
    let mut s = format!("<select name=\"{}\">", esc(name));
    for (v, l) in options {
        let _ = write!(s, "<option value=\"{}\"{}>{}</option>", esc(v), if v == selected { " selected" } else { "" }, esc(l));
    }
    s.push_str("</select>");
    s
}

/// Reads `1`/`true`/`on` style form values.
pub fn truthy(s: Option<&str>) -> bool {
    matches!(s.map(str::trim), Some("1" | "true" | "on" | "yes"))
}

/// An engine table (`{columns, rows, tags, emphasis, numeric}`) as HTML.
pub fn table(t: &Value) -> String {
    let cols = t["columns"].as_array().cloned().unwrap_or_default();
    let rows = t["rows"].as_array().cloned().unwrap_or_default();
    let numeric: Vec<bool> = t["numeric"].as_array().map(|a| a.iter().map(|b| b.as_bool().unwrap_or(false)).collect()).unwrap_or_default();
    let emphasis = t["emphasis"].as_array().cloned().unwrap_or_default();
    let is_num = |i: usize| numeric.get(i).copied().unwrap_or(false);
    let mut s = String::from("<div class=\"scroll\"><table class=\"result\"><thead><tr>");
    for (i, c) in cols.iter().enumerate() {
        let _ = write!(s, "<th{}>{}</th>", if is_num(i) { " class=\"n\"" } else { "" }, esc(&text_of(c)));
    }
    s.push_str("</tr></thead><tbody>");
    for (r, row) in rows.iter().enumerate() {
        let em = emphasis.get(r).and_then(Value::as_str).unwrap_or("");
        let _ = write!(s, "<tr class=\"{}\">", esc(em));
        for (i, c) in row.as_array().map(|a| a.as_slice()).unwrap_or(&[]).iter().enumerate() {
            let _ = write!(s, "<td{}>{}</td>", if is_num(i) { " class=\"n\"" } else { "" }, esc(&text_of(c)));
        }
        s.push_str("</tr>");
    }
    s.push_str("</tbody></table></div>");
    s
}

/// Lines of text (notes, warnings) as a list.
pub fn lines(items: &[String]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let mut s = String::from("<ul class=\"notes\">");
    for i in items {
        let _ = write!(s, "<li>{}</li>", esc(i));
    }
    s.push_str("</ul>");
    s
}

/// Preformatted text.
pub fn pre(text: &str) -> String {
    format!("<pre>{}</pre>", esc(text))
}

/// A plot (engine plot JSON) as inline SVG.
pub fn plot(p: &Value) -> String {
    crate::plot_svg::render(p)
}

pub const CSS: &str = concat!(
    include_str!("../static/css/base.css"),
    include_str!("../static/css/setup.css"),
    include_str!("../static/css/design.css"),
    include_str!("../static/css/runs.css"),
    include_str!("../static/css/analysis.css"),
    include_str!("../static/css/optimize.css"),
    include_str!("../static/css/evaluate.css"),
    include_str!("../static/css/help.css"),
);

/// The full page around `body`: file bar, tabs, messages and the state field.
pub fn layout(ctx: &Ctx, tab: Tab, body: &str, state: &str, title: &str) -> String {
    let mut s = String::with_capacity(body.len() + 4096);
    let _ = write!(
        s,
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{} — sdoe</title><link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\"><link rel=\"stylesheet\" href=\"/style.css\"></head><body>",
        esc(title)
    );
    s.push_str("<form method=\"post\" action=\"/\" enctype=\"multipart/form-data\" autocomplete=\"off\">");
    // The first button is the one the Enter key presses: it only applies the edits.
    s.push_str("<button type=\"submit\" name=\"do\" value=\"apply\" class=\"defaultbtn\" tabindex=\"-1\" aria-hidden=\"true\"></button>");
    let _ = write!(s, "<input type=\"hidden\" name=\"state\" value=\"{state}\"><input type=\"hidden\" name=\"cur\" value=\"{}\">", tab.key());
    s.push_str("<header class=\"bar\"><div class=\"filebar\">");
    s.push_str("<a class=\"brand\" href=\"/\" title=\"sdoe\"><img src=\"/favicon.svg\" alt=\"sdoe\" width=\"22\" height=\"22\"></a>");
    s.push_str(&button("new", "New"));
    s.push_str("<span class=\"group\"><input type=\"file\" name=\"project_file\" accept=\".sdoe,.json,application/json\">");
    s.push_str(&button("open", "Open"));
    s.push_str("</span><span class=\"group\">");
    s.push_str(&crate::examples::select("example"));
    s.push_str(&button("open_example", "Open example"));
    s.push_str("</span>");
    s.push_str(&button("save", "Save"));
    s.push_str(&button("undo", "Undo"));
    s.push_str(&button("redo", "Redo"));
    s.push_str("<span class=\"group\">");
    s.push_str(&button("export_csv", "CSV"));
    s.push_str(&button("export_report", "Report"));
    s.push_str(&button("export_r", "R script"));
    s.push_str("</span><a class=\"help\" href=\"/help\" target=\"_blank\" rel=\"noopener\">Help</a></div>");
    s.push_str("<nav class=\"tabs\">");
    for t in Tab::ALL {
        let _ = write!(
            s,
            "<button type=\"submit\" name=\"goto\" value=\"{k}\" class=\"tab{}\">{}</button>",
            if t == tab { " current" } else { "" },
            t.title(),
            k = t.key()
        );
    }
    s.push_str("</nav></header>");
    s.push_str("<main>");
    for n in &ctx.notes {
        match n {
            Note::Ok(m) => {
                let _ = write!(s, "<p class=\"msg ok\" role=\"status\">{}</p>", esc(m));
            }
            Note::Err(m) => {
                let _ = write!(s, "<p class=\"msg err\" role=\"alert\">{}</p>", esc(m));
            }
        }
    }
    s.push_str(body);
    s.push_str("</main></form></body></html>");
    s
}
