//! The Analysis page: model editing, fit results, equations and plots for one response.

use crate::ctx::Ctx;
use crate::ui::{self, esc, text_of};
use serde_json::{Value, json};
use std::fmt::Write;

const VIEWS: [(&str, &str); 7] = [
    ("diag", "Diagnostics"),
    ("effects", "Effects"),
    ("profiler", "Profiler"),
    ("surface", "Surface"),
    ("inter", "Interaction"),
    ("data", "Data"),
    ("robust", "Robustness"),
];

fn s(v: &Value, key: &str) -> String {
    v[key].as_str().map(String::from).unwrap_or_else(|| text_of(&v[key]))
}

fn opts<I: IntoIterator<Item = (String, String)>>(it: I) -> Vec<(String, String)> {
    it.into_iter().collect()
}

/// Id of the response being analysed.
fn current_rid(ctx: &mut Ctx) -> Option<String> {
    let responses = ctx.responses();
    let want = ctx.val("an.resp").unwrap_or("").to_string();
    if responses.iter().any(|r| s(r, "id") == want) {
        return Some(want);
    }
    responses.first().map(|r| s(r, "id"))
}

fn view(ctx: &Ctx) -> String {
    let v = ctx.val("an.view").unwrap_or("diag");
    if VIEWS.iter().any(|(k, _)| *k == v) { v.to_string() } else { "diag".to_string() }
}

fn envi(ctx: &Ctx) -> bool {
    ui::truthy(ctx.val("an.envi"))
}

pub fn handle(ctx: &mut Ctx) {
    let action = ctx.action().to_string();
    if let Some(v) = action.strip_prefix("view:") {
        ctx.state.ui.insert("an.view".into(), v.to_string());
        return;
    }
    if action == "center" {
        ctx.state.ui.retain(|k, _| !k.starts_with("an.v."));
        return;
    }
    let Some(rid) = current_rid(ctx) else { return };
    // A change of response clears the results of the earlier one.
    let formula_of = ctx.form.get("an.resp_of").unwrap_or("").to_string();
    if !formula_of.is_empty() && formula_of != rid {
        ctx.state.ui.remove("an.log");
        ctx.state.ui.remove("an.auto");
    }
    let env = envi(ctx);
    match action.as_str() {
        "apply" | "formula" => {
            if formula_of != rid {
                return;
            }
            let Some(model) = ctx.call("model.get", json!({ "response": rid })).ok() else { return };
            let formula = ctx.form.get("an.formula").unwrap_or("").trim().to_string();
            let transform = ctx.form.get("an.transform").unwrap_or("").to_string();
            let mut p = serde_json::Map::new();
            p.insert("response".into(), json!(rid));
            let mut any = false;
            if !formula.is_empty() && formula != s(&model, "formula") {
                p.insert("formula".into(), json!(formula));
                p.insert("hierarchy".into(), json!(ui::truthy(ctx.form.get("an.hier"))));
                any = true;
            }
            if !transform.is_empty() && transform != s(&model, "transform") {
                p.insert("transform".into(), json!(transform));
                any = true;
            }
            if any {
                if ctx.try_call("model.set", Value::Object(p)).is_some() {
                    ctx.state.ui.remove("an.log");
                }
            }
        }
        a if a.starts_with("preset:") => {
            let preset = &a["preset:".len()..];
            if ctx.try_call("model.preset", json!({ "response": rid, "preset": preset, "env_interactions": env })).is_some() {
                ctx.state.ui.remove("an.log");
            }
        }
        a if a.starts_with("remove:") => {
            let term = &a["remove:".len()..];
            if ctx.try_call("model.remove_term", json!({ "response": rid, "term": term })).is_some() {
                ctx.state.ui.remove("an.log");
            }
        }
        a if a.starts_with("select:") => {
            let method = &a["select:".len()..];
            let alpha = ctx.val_or("an.alpha", "0.10").to_string();
            let pool = ctx.val_or("an.pool", "current").to_string();
            let p = json!({ "response": rid, "method": method, "alpha": alpha, "pool": pool, "env_interactions": env });
            if let Some(r) = ctx.try_call("model.select", p) {
                let steps: Vec<String> = r["steps"].as_array().map(|a| a.iter().map(text_of).collect()).unwrap_or_default();
                ctx.state.ui.insert("an.log".into(), steps.join("\n"));
            }
        }
        "auto" => {
            if let Some(r) = ctx.try_call("model.auto", json!({ "response": rid, "env_interactions": env })) {
                ctx.state.ui.insert("an.auto".into(), r["table"].to_string());
                ctx.state.ui.remove("an.log");
            }
        }
        _ => {}
    }
}

fn center_value(f: &Value) -> String {
    s(f, "center")
}

/// Current value of a factor in the point used by the plots.
fn point_value(ctx: &Ctx, f: &Value) -> String {
    let id = s(f, "id");
    if ctx.action() != "center" {
        if let Some(v) = ctx.val(&format!("an.v.{id}")) {
            if !v.trim().is_empty() {
                return v.to_string();
            }
        }
    }
    center_value(f)
}

fn point(ctx: &Ctx, factors: &[Value]) -> Value {
    let mut m = serde_json::Map::new();
    for f in factors {
        m.insert(s(f, "id"), json!(point_value(ctx, f)));
    }
    Value::Object(m)
}

/// Input for the value of one factor.
fn value_input(ctx: &Ctx, f: &Value) -> String {
    let id = s(f, "id");
    let name = format!("an.v.{id}");
    let cur = point_value(ctx, f);
    let levels: Vec<String> = f["levels"].as_array().map(|a| a.iter().map(text_of).collect()).unwrap_or_default();
    let label = format!("{}", s(f, "symbol"));
    if f["categorical"].as_bool().unwrap_or(false) || (!levels.is_empty() && f["kind"] == "Discrete") {
        let mut o: Vec<(String, String)> = levels.iter().map(|l| (l.clone(), l.clone())).collect();
        if !levels.contains(&cur) {
            o.push((cur.clone(), cur.clone()));
        }
        format!("<label class=\"pv\" title=\"{}\"><span>{}</span>{}</label>", esc(&s(f, "name")), esc(&label), ui::select(&name, &o, &cur))
    } else {
        format!(
            "<label class=\"pv\" title=\"{}\"><span>{}</span>{}</label>",
            esc(&s(f, "name")),
            esc(&label),
            ui::text_input_attrs(&name, &cur, "size=\"8\" class=\"n\"")
        )
    }
}

fn plot_call(ctx: &mut Ctx, rid: &str, kind: &str, extra: Value, values: &Value) -> Result<Value, String> {
    let mut p = json!({ "response": rid, "kind": kind, "values": values });
    if let (Some(m), Some(e)) = (p.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            m.insert(k.clone(), v.clone());
        }
    }
    ctx.call("analysis.plot", p)
}

fn plot_html(ctx: &mut Ctx, rid: &str, kind: &str, extra: Value, values: &Value) -> String {
    match plot_call(ctx, rid, kind, extra, values) {
        Ok(p) => format!("<div class=\"plotcell\">{}</div>", ui::plot(&p)),
        Err(e) => format!("<p class=\"muted\">{}</p>", esc(&e)),
    }
}

/// An engine table with a Remove button on the rows that carry a term tag.
fn table_with_remove(t: &Value) -> String {
    let cols = t["columns"].as_array().cloned().unwrap_or_default();
    let rows = t["rows"].as_array().cloned().unwrap_or_default();
    let tags = t["tags"].as_array().cloned().unwrap_or_default();
    let emphasis = t["emphasis"].as_array().cloned().unwrap_or_default();
    let numeric: Vec<bool> = t["numeric"].as_array().map(|a| a.iter().map(|b| b.as_bool().unwrap_or(false)).collect()).unwrap_or_default();
    let has_tags = tags.iter().any(|t| t.as_str().is_some_and(|s| !s.is_empty()));
    let mut o = String::from("<div class=\"scroll\"><table class=\"result\"><thead><tr>");
    for (i, c) in cols.iter().enumerate() {
        let _ = write!(o, "<th{}>{}</th>", if numeric.get(i).copied().unwrap_or(false) { " class=\"n\"" } else { "" }, esc(&text_of(c)));
    }
    if has_tags {
        o.push_str("<th></th>");
    }
    o.push_str("</tr></thead><tbody>");
    for (r, row) in rows.iter().enumerate() {
        let em = emphasis.get(r).and_then(Value::as_str).unwrap_or("");
        let _ = write!(o, "<tr class=\"{}\">", esc(em));
        for (i, c) in row.as_array().map(|a| a.as_slice()).unwrap_or(&[]).iter().enumerate() {
            let _ = write!(o, "<td{}>{}</td>", if numeric.get(i).copied().unwrap_or(false) { " class=\"n\"" } else { "" }, esc(&text_of(c)));
        }
        if has_tags {
            let tag = tags.get(r).and_then(Value::as_str).unwrap_or("");
            if tag.is_empty() {
                o.push_str("<td></td>");
            } else {
                let _ = write!(o, "<td>{}</td>", ui::button_class("link", &format!("remove:{tag}"), "Remove"));
            }
        }
        o.push_str("</tr>");
    }
    o.push_str("</tbody></table></div>");
    o
}

fn factor_options(factors: &[&Value]) -> Vec<(String, String)> {
    opts(factors.iter().map(|f| (s(f, "id"), format!("{}: {}", s(f, "symbol"), s(f, "name")))))
}

/// Selected id from `name`, valid within `list` and different from `avoid`.
fn pick(ctx: &Ctx, name: &str, list: &[&Value], avoid: Option<&str>, nth: usize) -> String {
    let want = ctx.val(name).unwrap_or("");
    if list.iter().any(|f| s(f, "id") == want) && Some(want) != avoid {
        return want.to_string();
    }
    list.iter().map(|f| s(f, "id")).filter(|id| Some(id.as_str()) != avoid).nth(if avoid.is_some() { 0 } else { nth }).unwrap_or_default()
}

pub fn render(ctx: &mut Ctx) -> String {
    let responses = ctx.responses();
    let factors = ctx.factors();
    let mut out = String::new();
    let Some(rid) = current_rid(ctx) else {
        return "<p class=\"muted\">Add a response on the Setup page.</p>".into();
    };
    let model = match ctx.call("model.get", json!({ "response": rid })) {
        Ok(m) => m,
        Err(e) => return format!("<p class=\"msg err\">{}</p>", esc(&e)),
    };
    let model_formula = s(&model, "formula");
    let model_transform = s(&model, "transform");
    let failed = ctx.action() == "formula" || ctx.action() == "apply";
    let had_error = ctx.notes.iter().any(|n| matches!(n, crate::ctx::Note::Err(_)));
    let formula_shown = if failed && had_error { ctx.form.get("an.formula").unwrap_or(&model_formula).to_string() } else { model_formula.clone() };
    let hier = ctx.val("an.hier").map(|v| v == "1").unwrap_or(true);

    // Model bar
    let resp_opts = opts(responses.iter().map(|r| (s(r, "id"), s(r, "name"))));
    let transforms: Vec<(String, String)> = model["transforms"].as_array().map(|a| a.iter().map(|t| (text_of(t), text_of(t))).collect()).unwrap_or_default();
    let mut tr = transforms.clone();
    if !tr.iter().any(|(v, _)| *v == model_transform) {
        tr.push((model_transform.clone(), model_transform.clone()));
    }
    let _ = write!(
        out,
        "<section class=\"modelbar\"><div class=\"row\">{}{}{}{}{}{}</div>",
        ui::select("an.resp", &resp_opts, &rid),
        ui::hidden("an.resp_of", &rid),
        ui::text_input_attrs("an.formula", &formula_shown, "class=\"grow formula\" placeholder=\"A + B + A*B + A^2\" title=\"Terms joined by +. Products with *, powers with ^, (A+B+C)^2 for all interactions up to order 2, - to remove a term.\""),
        ui::checkbox("an.hier", hier, "Hierarchical"),
        ui::select("an.transform", &tr, &model_transform),
        ui::button_class("primary", "apply", "Apply"),
    );
    out.push_str("<div class=\"row\">");
    let presets = model["presets"].as_array().cloned().unwrap_or_default();
    for p in &presets {
        let key = p[0].as_str().unwrap_or("");
        let label = p[1].as_str().unwrap_or(key);
        if matches!(key, "main" | "interactions") {
            continue;
        }
        out.push_str(&ui::button(&format!("preset:{key}"), label));
    }
    out.push_str(&ui::checkbox("an.envi", envi(ctx), "Environment × factor interactions"));
    out.push_str("</div><div class=\"row\">");
    let pool_opts: Vec<(String, String)> = std::iter::once(("current".to_string(), "Current terms".to_string()))
        .chain(presets.iter().filter_map(|p| {
            let k = p[0].as_str()?;
            (!matches!(k, "main" | "interactions")).then(|| (k.to_string(), p[1].as_str().unwrap_or(k).to_string()))
        }))
        .collect();
    out.push_str(&ui::button("select:aicc", "Stepwise (AICc)"));
    out.push_str(&ui::button("select:backward", "Backward elimination"));
    let _ = write!(out, "{}{}", ui::text_input_attrs("an.alpha", ctx.val_or("an.alpha", "0.10"), "size=\"5\" class=\"n\" title=\"Removal threshold p\""), ui::select("an.pool", &pool_opts, ctx.val_or("an.pool", "current")));
    out.push_str(&ui::button("auto", "Find best model and transform"));
    out.push_str("</div></section>");

    // Fit
    let fit = ctx.call("analysis.fit", json!({ "response": rid }));
    let mut left = String::new();
    match &fit {
        Err(e) => {
            let _ = write!(left, "<p class=\"msg err\">{}</p>", esc(e));
        }
        Ok(f) => {
            let warnings: Vec<String> = f["warnings"].as_array().map(|a| a.iter().map(|w| format!("⚠ {}", text_of(w))).collect()).unwrap_or_default();
            for w in &warnings {
                let _ = write!(left, "<p class=\"warn\">{}</p>", esc(w));
            }
            left.push_str("<dl class=\"stats\">");
            for st in f["stats"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
                let _ = write!(left, "<div><dt>{}</dt><dd>{}</dd></div>", esc(&text_of(&st[0])), esc(&text_of(&st[1])));
            }
            left.push_str("</dl>");
            for l in f["canonical"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
                let _ = write!(left, "<p>{}</p>", esc(&text_of(l)));
            }
            let _ = write!(left, "<h3>Coefficients (coded units)</h3>{}", table_with_remove(&f["coefficients"]));
            let _ = write!(left, "<h3>Analysis of variance</h3>{}", table_with_remove(&f["anova"]));
            // Equation
            let units = ctx.val_or("an.units", "actual").to_string();
            let syntaxes: Vec<(String, String)> = model["syntaxes"].as_array().map(|a| a.iter().map(|x| (text_of(&x[0]), text_of(&x[1]))).collect()).unwrap_or_default();
            let syn = {
                let w = ctx.val_or("an.syntax", "plain");
                if syntaxes.iter().any(|(k, _)| k == w) { w.to_string() } else { "plain".to_string() }
            };
            let eq = match ctx.call("analysis.equation", json!({ "response": rid, "units": units, "syntax": syn })) {
                Ok(r) => s(&r, "text"),
                Err(e) => e,
            };
            let _ = write!(
                left,
                "<h3>Equation</h3><div class=\"row\">{}{}{}</div><textarea readonly rows=\"{}\" spellcheck=\"false\" class=\"equation\">{}</textarea>",
                ui::select("an.units", &[("actual".into(), "Actual units".into()), ("coded".into(), "Coded units".into())], &units),
                ui::select("an.syntax", &syntaxes, &syn),
                ui::button("apply", "Show"),
                (eq.lines().count() + 1).clamp(3, 16),
                esc(&eq)
            );
        }
    }
    if let Some(a) = ctx.state.ui.get("an.auto").and_then(|t| serde_json::from_str::<Value>(t).ok()) {
        let _ = write!(left, "<h3>Model search</h3>{}", ui::table(&a));
    }
    if let Some(l) = ctx.state.ui.get("an.log").filter(|l| !l.is_empty()) {
        let _ = write!(left, "<pre class=\"log\">{}</pre>", esc(l));
    }

    // Views
    let v = view(ctx);
    let mut right = String::from("<nav class=\"subtabs\">");
    for (k, label) in VIEWS {
        let _ = write!(right, "<button type=\"submit\" name=\"do\" value=\"view:{k}\" class=\"subtab{}\">{label}</button>", if k == v { " current" } else { "" });
    }
    right.push_str("</nav>");
    let values = point(ctx, &factors);
    let in_model: Vec<&Value> = factors.iter().filter(|f| model["factors"].as_array().is_some_and(|a| a.iter().any(|x| text_of(x) == s(f, "id")))).collect();
    let numeric_in_model: Vec<&Value> = in_model.iter().copied().filter(|f| !f["categorical"].as_bool().unwrap_or(false)).collect();
    let fit_ok = fit.is_ok();
    match v.as_str() {
        "diag" if fit_ok => {
            right.push_str("<div class=\"plotgrid\">");
            for k in ["pred_actual", "resid_normal", "resid_fitted", "resid_order", "cooks", "boxcox"] {
                right.push_str(&plot_html(ctx, &rid, k, json!({}), &values));
            }
            right.push_str("</div>");
        }
        "effects" if fit_ok => {
            if let Ok(f) = &fit {
                let l = &f["lenth"];
                if l.is_object() {
                    let _ = write!(
                        right,
                        "<p class=\"muted\">Lenth PSE {} · ME {} · SME {}</p>",
                        esc(&text_of(&l["pse"])),
                        esc(&text_of(&l["me"])),
                        esc(&text_of(&l["sme"]))
                    );
                }
            }
            right.push_str("<div class=\"plotgrid\">");
            for k in ["pareto", "halfnormal"] {
                right.push_str(&plot_html(ctx, &rid, k, json!({}), &values));
            }
            right.push_str("</div>");
        }
        "profiler" if fit_ok => {
            match plot_call(ctx, &rid, "profiler", json!({}), &values) {
                Ok(r) => {
                    let pr = &r["prediction"];
                    if pr.is_object() {
                        let _ = write!(
                            right,
                            "<p class=\"prediction\"><strong>Prediction {}</strong> <span class=\"muted\">95% CI {} to {} · 95% PI {} to {}</span></p>",
                            esc(&text_of(&pr["y"])),
                            esc(&text_of(&pr["ci"][0])),
                            esc(&text_of(&pr["ci"][1])),
                            esc(&text_of(&pr["pi"][0])),
                            esc(&text_of(&pr["pi"][1]))
                        );
                    }
                    right.push_str("<div class=\"plotgrid profiler\">");
                    for p in r["plots"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
                        let fid = s(p, "note");
                        let input = factors.iter().find(|f| s(f, "id") == fid).map(|f| value_input(ctx, f)).unwrap_or_default();
                        let _ = write!(right, "<div class=\"plotcell\">{}<div class=\"center\">{}</div></div>", ui::plot(p), input);
                    }
                    right.push_str("</div>");
                    // Factors outside the model keep their value in the point.
                    for f in factors.iter().filter(|f| !in_model.iter().any(|m| s(m, "id") == s(f, "id"))) {
                        right.push_str(&ui::hidden(&format!("an.v.{}", s(f, "id")), &point_value(ctx, f)));
                    }
                    let _ = write!(right, "<div class=\"row\">{}{}</div>", ui::button("apply", "Update"), ui::button("center", "Center"));
                }
                Err(e) => {
                    let _ = write!(right, "<p class=\"muted\">{}</p>", esc(&e));
                }
            }
        }
        "surface" if fit_ok => {
            let cx = pick(ctx, "an.cx", &numeric_in_model, None, 0);
            let cy = pick(ctx, "an.cy", &numeric_in_model, Some(&cx), 1);
            let o = factor_options(&numeric_in_model);
            let d3 = ui::truthy(ctx.val("an.s3d"));
            let az = ctx.val_or("an.az", "35").to_string();
            let el = ctx.val_or("an.el", "30").to_string();
            let _ = write!(
                right,
                "<div class=\"row\">{}{}{}{}{}{}</div>",
                ui::select("an.cx", &o, &cx),
                ui::select("an.cy", &o, &cy),
                ui::checkbox("an.s3d", d3, "3D"),
                if d3 { ui::text_input_attrs("an.az", &az, "size=\"4\" class=\"n\" title=\"Azimuth\"") } else { String::new() },
                if d3 { ui::text_input_attrs("an.el", &el, "size=\"4\" class=\"n\" title=\"Elevation\"") } else { String::new() },
                ui::button("apply", "Update"),
            );
            if cx.is_empty() || cy.is_empty() || cx == cy {
                right.push_str("<p class=\"muted\">Two numeric factors in the model are needed.</p>");
            } else {
                let (kind, extra) = if d3 { ("surface", json!({ "x": cx, "y": cy, "azimuth": az, "elevation": el })) } else { ("contour", json!({ "x": cx, "y": cy })) };
                right.push_str(&plot_html(ctx, &rid, kind, extra, &values));
                right.push_str(&other_values(ctx, &factors, &[&cx, &cy], &rid, &values));
            }
        }
        "inter" if fit_ok => {
            let ix = pick(ctx, "an.ix", &in_model, None, 0);
            let iy = pick(ctx, "an.iy", &in_model, Some(&ix), 1);
            let o = factor_options(&in_model);
            let _ = write!(right, "<div class=\"row\">{}{}{}</div>", ui::select("an.ix", &o, &ix), ui::select("an.iy", &o, &iy), ui::button("apply", "Update"));
            if ix.is_empty() || iy.is_empty() || ix == iy {
                right.push_str("<p class=\"muted\">Two factors in the model are needed.</p>");
            } else {
                right.push_str(&plot_html(ctx, &rid, "interaction", json!({ "x": ix, "y": iy }), &values));
                right.push_str(&other_values(ctx, &factors, &[&ix, &iy], &rid, &values));
            }
        }
        "data" => {
            let all: Vec<&Value> = factors.iter().collect();
            let dx = pick(ctx, "an.dx", &all, None, 0);
            let _ = write!(right, "<div class=\"row\">{}{}</div>", ui::select("an.dx", &factor_options(&all), &dx), ui::button("apply", "Update"));
            if !dx.is_empty() {
                right.push_str(&plot_html(ctx, &rid, "data", json!({ "x": dx }), &values));
            }
        }
        "robust" => {
            let sn = ctx.val_or("an.sn", "nominal").to_string();
            let o = [("nominal".to_string(), "Nominal is best".to_string()), ("larger".into(), "Larger is better".into()), ("smaller".into(), "Smaller is better".into())];
            let _ = write!(right, "<div class=\"row\">{}{}</div>", ui::select("an.sn", &o, &sn), ui::button("apply", "Update"));
            match ctx.call("analysis.robustness", json!({ "response": rid, "sn": sn })) {
                Ok(r) => {
                    let best: Vec<String> = r["best"].as_array().map(|a| a.iter().map(text_of).collect()).unwrap_or_default();
                    if !best.is_empty() {
                        let _ = write!(right, "<p>Highest S/N: {}</p>", esc(&best.join(", ")));
                    }
                    right.push_str("<div class=\"plotgrid\">");
                    for p in r["plots"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
                        let _ = write!(right, "<div class=\"plotcell\">{}</div>", ui::plot(p));
                    }
                    right.push_str("</div>");
                    right.push_str(&ui::table(&r["table"]));
                }
                Err(e) => {
                    let _ = write!(right, "<p class=\"muted\">{}</p>", esc(&e));
                }
            }
        }
        _ => {
            right.push_str("<p class=\"muted\">No fit is available for this response.</p>");
        }
    }
    let _ = write!(out, "<div class=\"analysis\"><div class=\"left\">{left}</div><div class=\"right\">{right}</div></div>");
    out
}

/// Values of the factors that are not on the axes, with the prediction at that point.
fn other_values(ctx: &mut Ctx, factors: &[Value], axes: &[&str], rid: &str, values: &Value) -> String {
    let mut o = String::from("<div class=\"row values\">");
    for f in factors.iter().filter(|f| !axes.contains(&s(f, "id").as_str())) {
        o.push_str(&value_input(ctx, f));
    }
    for f in factors.iter().filter(|f| axes.contains(&s(f, "id").as_str())) {
        o.push_str(&ui::hidden(&format!("an.v.{}", s(f, "id")), &point_value(ctx, f)));
    }
    let _ = write!(o, "{}{}</div>", ui::button("apply", "Update"), ui::button("center", "Center"));
    if let Ok(p) = ctx.call("analysis.predict", json!({ "response": rid, "values": values })) {
        let _ = write!(
            o,
            "<p class=\"prediction\"><strong>Prediction {}</strong> <span class=\"muted\">95% CI {} to {} · 95% PI {} to {}</span></p>",
            esc(&text_of(&p["y"])),
            esc(&text_of(&p["ci"][0])),
            esc(&text_of(&p["ci"][1])),
            esc(&text_of(&p["pi"][0])),
            esc(&text_of(&p["pi"][1]))
        );
    }
    o
}
