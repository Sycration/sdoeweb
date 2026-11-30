//! Plots (engine plot JSON) drawn as inline SVG.
//!
//! The drawing follows the desktop application: axes with ticks and a grid,
//! series (points, lines, bars, bands, segments, labels, polygons), heat
//! maps, projected 3D surfaces, a colour scale and a legend. Colours come
//! from the CSS variables of the page (`--s0` … `--s7`, `--muted`,
//! `--error`) with the light-theme value as fallback, and text uses
//! `currentColor`, so both themes work.

use serde_json::Value;
use std::fmt::Write;

const W: f64 = 640.0;
const FS: f64 = 11.0;
const CHAR_W: f64 = 6.2;

const SERIES_FALLBACK: [&str; 8] = ["#2f6fb2", "#d0782a", "#3c9a5f", "#8e4fb5", "#c0392b", "#6b6b6b", "#1b9aaa", "#b5873a"];
const RAMP: [[f64; 3]; 6] = [[68.0, 1.0, 84.0], [65.0, 68.0, 135.0], [42.0, 120.0, 142.0], [34.0, 168.0, 132.0], [122.0, 209.0, 81.0], [253.0, 231.0, 37.0]];

fn esc(s: &str) -> String {
    crate::ui::esc(s)
}

/// A number with at most one decimal place for coordinates.
fn c(v: f64) -> String {
    let s = format!("{:.1}", v);
    s.strip_suffix(".0").map(String::from).unwrap_or(s)
}

/// A value as shown in tooltips and the colour scale (four significant digits).
fn fmt(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let a = v.abs();
    if a != 0.0 && !(1e-3..1e5).contains(&a) {
        return format!("{:.2e}", v);
    }
    let digits = if a == 0.0 { 1 } else { a.log10().floor() as i32 + 1 };
    let dec = (4 - digits).clamp(0, 8) as usize;
    let s = format!("{:.*}", dec, v);
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(|x| x.as_f64().filter(|f| f.is_finite()).unwrap_or(f64::NAN)).collect()).unwrap_or_default()
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).collect()).unwrap_or_default()
}

fn heat(t: f64) -> String {
    if !t.is_finite() {
        return "none".into();
    }
    let t = t.clamp(0.0, 1.0) * (RAMP.len() - 1) as f64;
    let i = (t.floor() as usize).min(RAMP.len() - 2);
    let u = t - i as f64;
    let (a, b) = (RAMP[i], RAMP[i + 1]);
    let ch = |k: usize| (a[k] + u * (b[k] - a[k])).round() as i32;
    format!("rgb({},{},{})", ch(0), ch(1), ch(2))
}

/// Stroke/fill colour of a palette slot.
fn slot(color: i64) -> String {
    match color {
        -1 => "var(--muted,#6a737d)".into(),
        -2 => "currentColor".into(),
        -3 => "var(--error,#c62828)".into(),
        n => {
            let i = n.rem_euclid(8) as usize;
            format!("var(--s{i},{})", SERIES_FALLBACK[i])
        }
    }
}

fn message(text: &str) -> String {
    format!(
        "<svg class=\"plot\" xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 320 60\" width=\"320\" role=\"img\"><text x=\"10\" y=\"34\" font-size=\"12\" fill=\"currentColor\" opacity=\"0.7\">{}</text></svg>",
        esc(text)
    )
}

struct Axis {
    min: f64,
    max: f64,
    ticks: Vec<(f64, String)>,
}

fn axis(v: &Value) -> Axis {
    let min = num(&v["min"]).unwrap_or(0.0);
    let mut max = num(&v["max"]).unwrap_or(1.0);
    if max == min {
        max = min + 1.0;
    }
    let ticks = v["ticks"]
        .as_array()
        .map(|a| a.iter().filter_map(|t| Some((num(&t["v"])?, t["label"].as_str().map(String::from).unwrap_or_else(|| fmt(num(&t["v"]).unwrap_or(0.0)))))).collect())
        .unwrap_or_default();
    Axis { min, max, ticks }
}

struct Frame {
    pl: f64,
    pt: f64,
    pw: f64,
    ph: f64,
    x: Axis,
    y: Axis,
}

impl Frame {
    fn sx(&self, v: f64) -> f64 {
        self.pl + (v - self.x.min) / (self.x.max - self.x.min) * self.pw
    }
    fn sy(&self, v: f64) -> f64 {
        self.pt + self.ph - (v - self.y.min) / (self.y.max - self.y.min) * self.ph
    }
}

fn text(out: &mut String, x: f64, y: f64, anchor: &str, extra: &str, s: &str) {
    let _ = write!(out, "<text x=\"{}\" y=\"{}\" text-anchor=\"{anchor}\" {extra}>{}</text>", c(x), c(y), esc(s));
}

/// Draws `plot` (the JSON of the engine's plot format) as an `<svg class="plot">`.
pub fn render(plot: &Value) -> String {
    if !plot.is_object() {
        return message("No plot.");
    }
    let kind = plot["kind"].as_str().unwrap_or("xy");
    let is3d = kind == "3d";
    let is_matrix = kind == "matrix";
    let series: Vec<&Value> = plot["series"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    let heatmap = plot.get("heatmap").filter(|h| h.is_object());
    if series.is_empty() && heatmap.is_none() {
        return message("No data to plot.");
    }
    let title = plot["title"].as_str().unwrap_or("");
    let note = plot["note"].as_str().filter(|n| !n.is_empty() && !n.chars().all(|c| c.is_ascii_digit())).unwrap_or("");
    let value_range = plot["value_range"].as_array().and_then(|a| Some((num(a.first()?)?, num(a.get(1)?)?)));
    let has_scale = value_range.is_some() || (heatmap.is_some() && !is_matrix);
    let xa = axis(&plot["x"]);
    let ya = axis(&plot["y"]);

    let hbars = series.iter().filter(|s| s["kind"] == "hbars").map(|s| s["x"].as_array().map(|a| a.len()).unwrap_or(0)).max().unwrap_or(0);
    let mut h: f64 = if is_matrix { 480.0_f64.max(60.0 + ya.ticks.len() as f64 * 22.0).min(900.0) } else { 420.0 };
    if hbars > 12 {
        h = h.max(80.0 + hbars as f64 * 22.0);
    }
    if is3d {
        h = 440.0;
    }
    let mut ml = 10.0;
    let mut mr = 12.0;
    let mt = if title.is_empty() { 10.0 } else { 26.0 };
    let mut mb = 10.0;
    let mut x_rot = false;
    let x_label = plot["x_label"].as_str().unwrap_or("");
    let y_label = plot["y_label"].as_str().unwrap_or("");
    if !is3d {
        let max_y = ya.ticks.iter().map(|t| t.1.chars().count()).max().unwrap_or(0) as f64 * CHAR_W;
        ml = max_y + 14.0 + if y_label.is_empty() { 0.0 } else { 18.0 };
        let max_x = xa.ticks.iter().map(|t| t.1.chars().count()).max().unwrap_or(0) as f64 * CHAR_W;
        let spacing = if xa.ticks.len() > 1 { (W - ml - mr) / xa.ticks.len() as f64 } else { W };
        x_rot = max_x > spacing * 0.95;
        mb = if x_rot { (max_x * 0.75).min(h * 0.35) + 12.0 } else { 22.0 } + if x_label.is_empty() { 0.0 } else { 18.0 };
    }
    if has_scale {
        mr += 62.0;
    }
    let f = Frame { pl: ml, pt: mt, pw: (W - ml - mr).max(10.0), ph: (h - mt - mb).max(10.0), x: xa, y: ya };

    let mut o = String::with_capacity(8192);
    let _ = write!(
        o,
        "<svg class=\"plot\" xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" role=\"img\" font-family=\"system-ui, sans-serif\" font-size=\"{}\" fill=\"currentColor\">",
        c(W),
        c(h),
        c(W),
        c(FS)
    );
    if !title.is_empty() {
        let _ = write!(o, "<title>{}</title>", esc(title));
        text(&mut o, W / 2.0, 17.0, "middle", &format!("font-size=\"{}\" font-weight=\"bold\"", c(FS + 1.0)), title);
    }
    let _ = write!(o, "<clipPath id=\"clip\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath>", c(f.pl - 1.0), c(f.pt - 1.0), c(f.pw + 2.0), c(f.ph + 2.0));

    // Grid.
    if !is3d && !is_matrix {
        o.push_str("<g stroke=\"currentColor\" stroke-opacity=\"0.12\" stroke-width=\"1\" fill=\"none\">");
        for t in &f.x.ticks {
            let x = f.sx(t.0).round() + 0.5;
            let _ = write!(o, "<path d=\"M{} {}V{}\"/>", c(x), c(f.pt), c(f.pt + f.ph));
        }
        for t in &f.y.ticks {
            let y = f.sy(t.0).round() + 0.5;
            let _ = write!(o, "<path d=\"M{} {}H{}\"/>", c(f.pl), c(y), c(f.pl + f.pw));
        }
        o.push_str("</g>");
    }

    // Heat map.
    if let Some(hm) = heatmap {
        let nx = hm["nx"].as_u64().unwrap_or(0) as usize;
        let ny = hm["ny"].as_u64().unwrap_or(0) as usize;
        let vals = nums(&hm["values"]);
        let vmin = num(&hm["vmin"]).unwrap_or(0.0);
        let vmax = num(&hm["vmax"]).unwrap_or(1.0);
        let span = if (vmax - vmin).abs() < 1e-300 { 1.0 } else { vmax - vmin };
        let _ = write!(o, "<g clip-path=\"url(#clip)\" stroke=\"none\">");
        if vals.len() >= nx * ny && nx > 0 && ny > 0 {
            let rl = strs(&hm["row_labels"]);
            let cl = strs(&hm["col_labels"]);
            if is_matrix {
                for j in 0..ny {
                    for i in 0..nx {
                        let v = vals[j * nx + i];
                        if !v.is_finite() {
                            continue;
                        }
                        let (xa, xb) = (f.sx(i as f64 - 0.5), f.sx(i as f64 + 0.5));
                        let (ya, yb) = (f.sy(j as f64 - 0.5), f.sy(j as f64 + 0.5));
                        let _ = write!(
                            o,
                            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"><title>{}{}: {}</title></rect>",
                            c(xa.min(xb)),
                            c(ya.min(yb)),
                            c((xb - xa).abs() + 0.5),
                            c((yb - ya).abs() + 0.5),
                            heat((v - vmin) / span),
                            esc(rl.get(j).map(String::as_str).unwrap_or("")),
                            esc(&cl.get(i).map(|s| format!(" / {s}")).unwrap_or_default()),
                            fmt(v)
                        );
                    }
                }
            } else {
                let dx = (num(&hm["x1"]).unwrap_or(1.0) - num(&hm["x0"]).unwrap_or(0.0)) / (nx.max(2) - 1) as f64;
                let dy = (num(&hm["y1"]).unwrap_or(1.0) - num(&hm["y0"]).unwrap_or(0.0)) / (ny.max(2) - 1) as f64;
                let (hx0, hy0) = (num(&hm["x0"]).unwrap_or(0.0), num(&hm["y0"]).unwrap_or(0.0));
                for j in 0..ny {
                    for i in 0..nx {
                        let v = vals[j * nx + i];
                        if !v.is_finite() {
                            continue;
                        }
                        let (cx, cy) = (hx0 + i as f64 * dx, hy0 + j as f64 * dy);
                        let (xa, xb) = (f.sx(cx - dx / 2.0), f.sx(cx + dx / 2.0));
                        let (ya, yb) = (f.sy(cy + dy / 2.0), f.sy(cy - dy / 2.0));
                        let _ = write!(
                            o,
                            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
                            c(xa),
                            c(ya),
                            c(xb - xa + 0.6),
                            c(yb - ya + 0.6),
                            heat((v - vmin) / span)
                        );
                    }
                }
            }
        }
        o.push_str("</g>");
    }

    // Series.
    if is3d {
        o.push_str("<g>");
    } else {
        o.push_str("<g clip-path=\"url(#clip)\">");
    }
    for s in &series {
        draw_series(&mut o, s, &f, kind, heatmap.is_some(), value_range);
    }
    o.push_str("</g>");

    // Axes.
    if !is3d {
        let _ = write!(
            o,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"currentColor\" stroke-opacity=\"0.4\"/>",
            c(f.pl + 0.5),
            c(f.pt + 0.5),
            c(f.pw),
            c(f.ph)
        );
        for t in &f.x.ticks {
            let x = f.sx(t.0);
            if x < f.pl - 1.0 || x > f.pl + f.pw + 1.0 {
                continue;
            }
            if x_rot {
                let _ = write!(o, "<text transform=\"translate({} {}) rotate(-45)\" text-anchor=\"end\" dominant-baseline=\"middle\">{}</text>", c(x + 3.0), c(f.pt + f.ph + 8.0), esc(&t.1));
            } else {
                text(&mut o, x, f.pt + f.ph + 15.0, "middle", "", &t.1);
            }
        }
        for t in &f.y.ticks {
            let y = f.sy(t.0);
            if y < f.pt - 1.0 || y > f.pt + f.ph + 1.0 {
                continue;
            }
            text(&mut o, f.pl - 5.0, y + 4.0, "end", "", &t.1);
        }
        if !x_label.is_empty() {
            text(&mut o, f.pl + f.pw / 2.0, h - 4.0, "middle", "", x_label);
        }
        if !y_label.is_empty() {
            let _ = write!(o, "<text transform=\"translate(12 {}) rotate(-90)\" text-anchor=\"middle\">{}</text>", c(f.pt + f.ph / 2.0), esc(y_label));
        }
    }

    // Colour scale.
    if has_scale {
        let (lo, hi) = value_range.unwrap_or_else(|| {
            let hm = heatmap.unwrap();
            (num(&hm["vmin"]).unwrap_or(0.0), num(&hm["vmax"]).unwrap_or(1.0))
        });
        let bx = W - mr + 12.0;
        let by = f.pt + 4.0;
        let bh = f.ph - 8.0;
        let steps = 48;
        for i in 0..steps {
            let t = 1.0 - (i as f64 + 0.5) / steps as f64;
            let _ = write!(
                o,
                "<rect x=\"{}\" y=\"{}\" width=\"12\" height=\"{}\" fill=\"{}\"/>",
                c(bx),
                c(by + bh * i as f64 / steps as f64),
                c(bh / steps as f64 + 0.6),
                heat(t)
            );
        }
        text(&mut o, bx + 16.0, by + 8.0, "start", "", &fmt(hi));
        text(&mut o, bx + 16.0, by + bh - 1.0, "start", "", &fmt(lo));
    }

    // Legend.
    if plot["legend"].as_bool().unwrap_or(false) {
        let items: Vec<&&Value> = series.iter().filter(|s| s["name"].as_str().is_some_and(|n| !n.is_empty()) && s["kind"] != "labels" && s["kind"] != "segments").collect();
        if !items.is_empty() {
            let lw = items.iter().map(|s| s["name"].as_str().unwrap_or("").chars().count()).max().unwrap_or(0) as f64 * CHAR_W;
            let lh = 16.0;
            let bottom = series.iter().any(|s| s["kind"] == "hbars");
            let lx = f.pl + f.pw - lw - 38.0;
            let ly = if bottom { f.pt + f.ph - items.len() as f64 * lh - 6.0 } else { f.pt + 6.0 };
            let _ = write!(
                o,
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"var(--panel,#fff)\" fill-opacity=\"0.85\"/>",
                c(lx - 4.0),
                c(ly - 4.0),
                c(lw + 38.0),
                c(items.len() as f64 * lh + 6.0)
            );
            for (i, s) in items.iter().enumerate() {
                let y = ly + i as f64 * lh + 6.0;
                let col = slot(s["color"].as_i64().unwrap_or(0));
                let dash = if s["dashed"].as_bool().unwrap_or(false) { " stroke-dasharray=\"4 3\"" } else { "" };
                if s["kind"] == "points" {
                    let _ = write!(o, "<circle cx=\"{}\" cy=\"{}\" r=\"3.5\" fill=\"{col}\"/>", c(lx + 9.0), c(y));
                } else {
                    let _ = write!(o, "<path d=\"M{} {}h18\" stroke=\"{col}\" stroke-width=\"2\" fill=\"none\"{dash}/>", c(lx), c(y));
                }
                text(&mut o, lx + 24.0, y + 4.0, "start", "", s["name"].as_str().unwrap_or(""));
            }
        }
    }

    // Note.
    let mut svg_h = h;
    if !note.is_empty() {
        let max_chars = ((W - 16.0) / CHAR_W) as usize;
        let mut lines: Vec<String> = Vec::new();
        for para in note.split('\n') {
            let mut cur = String::new();
            for word in para.split_whitespace() {
                if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > max_chars {
                    lines.push(std::mem::take(&mut cur));
                }
                if !cur.is_empty() {
                    cur.push(' ');
                }
                cur.push_str(word);
            }
            lines.push(cur);
        }
        for (i, l) in lines.iter().enumerate() {
            text(&mut o, 8.0, h + 4.0 + i as f64 * 14.0, "start", "opacity=\"0.65\"", l);
        }
        svg_h = h + 8.0 + lines.len() as f64 * 14.0;
    }
    o.push_str("</svg>");
    if svg_h != h {
        o = o.replacen(&format!("viewBox=\"0 0 {} {}\"", c(W), c(h)), &format!("viewBox=\"0 0 {} {}\"", c(W), c(svg_h)), 1);
    }
    o
}

fn draw_series(o: &mut String, s: &Value, f: &Frame, plot_kind: &str, has_heatmap: bool, value_range: Option<(f64, f64)>) {
    let kind = s["kind"].as_str().unwrap_or("");
    let x = nums(&s["x"]);
    let y = nums(&s["y"]);
    let y2 = nums(&s["y2"]);
    let n = x.len().min(y.len().max(if kind == "vline" { x.len() } else { 0 }));
    let color = s["color"].as_i64().unwrap_or(0);
    let col = slot(color);
    let name = s["name"].as_str().unwrap_or("");
    let dashed = s["dashed"].as_bool().unwrap_or(false);
    let ids: Vec<i64> = s["ids"].as_array().map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
    let labels = strs(&s["labels"]);
    let values = nums(&s["values"]);
    let ok = |v: f64| v.is_finite();
    let dash = |d: &str| if dashed { format!(" stroke-dasharray=\"{d}\"") } else { String::new() };
    match kind {
        "line" | "linepoints" => {
            let mut d = String::new();
            let mut started = false;
            for i in 0..n {
                if !ok(x[i]) || !ok(y[i]) {
                    started = false;
                    continue;
                }
                let _ = write!(d, "{}{} {}", if started { "L" } else { "M" }, c(f.sx(x[i])), c(f.sy(y[i])));
                started = true;
            }
            if !d.is_empty() {
                let _ = write!(o, "<path d=\"{d}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"1.8\" stroke-linejoin=\"round\"{}>", dash("5 4"));
                if !name.is_empty() {
                    let _ = write!(o, "<title>{}</title>", esc(name));
                }
                o.push_str("</path>");
            }
            if kind == "linepoints" {
                for i in 0..n {
                    if ok(x[i]) && ok(y[i]) {
                        let _ = write!(o, "<circle cx=\"{}\" cy=\"{}\" r=\"3.5\" fill=\"{col}\"><title>{}{}, {}</title></circle>", c(f.sx(x[i])), c(f.sy(y[i])), if name.is_empty() { String::new() } else { format!("{}: ", esc(name)) }, fmt(x[i]), fmt(y[i]));
                    }
                }
            }
        }
        "points" => {
            for i in 0..n {
                if !ok(x[i]) || !ok(y[i]) {
                    continue;
                }
                let mut tip = String::new();
                if let Some(id) = ids.get(i).filter(|id| **id >= 0) {
                    let _ = writeln!(tip, "Run {id}");
                }
                if let Some(l) = labels.get(i).filter(|l| !l.is_empty()) {
                    let _ = writeln!(tip, "{l}");
                }
                let _ = write!(tip, "{}, {}", fmt(x[i]), fmt(y[i]));
                let stroke = if color == -1 { " stroke=\"var(--panel,#fff)\" stroke-width=\"1\"" } else { "" };
                let _ = write!(o, "<circle cx=\"{}\" cy=\"{}\" r=\"3.8\" fill=\"{col}\"{stroke}><title>{}</title></circle>", c(f.sx(x[i])), c(f.sy(y[i])), esc(&tip));
            }
        }
        "band" => {
            if n > 0 && y2.len() >= n {
                let mut d = String::new();
                for i in 0..n {
                    if ok(x[i]) && ok(y[i]) {
                        let _ = write!(d, "{}{} {}", if d.is_empty() { "M" } else { "L" }, c(f.sx(x[i])), c(f.sy(y[i])));
                    }
                }
                for i in (0..n).rev() {
                    if ok(x[i]) && ok(y2[i]) {
                        let _ = write!(d, "L{} {}", c(f.sx(x[i])), c(f.sy(y2[i])));
                    }
                }
                if !d.is_empty() {
                    let _ = write!(o, "<path d=\"{d}Z\" fill=\"{col}\" fill-opacity=\"0.18\" stroke=\"none\"/>");
                }
            }
        }
        "errorbars" => {
            let mut d = String::new();
            for i in 0..n.min(y2.len()) {
                if ok(x[i]) && ok(y[i]) && ok(y2[i]) {
                    let (px, a, b) = (f.sx(x[i]), f.sy(y[i]), f.sy(y2[i]));
                    let _ = write!(d, "M{} {}V{}M{} {}h10M{} {}h10", c(px), c(a), c(b), c(px - 5.0), c(a), c(px - 5.0), c(b));
                }
            }
            if !d.is_empty() {
                let _ = write!(o, "<path d=\"{d}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"1.8\"/>");
            }
        }
        "bars" => {
            let step = if n > 1 { ((f.pw / n as f64).min((f.sx(x[1]) - f.sx(x[0])).abs())).max(1.0) } else { f.pw };
            let bw = (step * 0.7).clamp(2.0, 28.0);
            let base = f.sy(0.0f64.clamp(f.y.min.min(f.y.max), f.y.min.max(f.y.max)));
            for i in 0..n {
                if !ok(x[i]) || !ok(y[i]) {
                    continue;
                }
                let (px, py) = (f.sx(x[i]), f.sy(y[i]));
                let _ = write!(o, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{col}\"><title>{}, {}</title></rect>", c(px - bw / 2.0), c(py.min(base)), c(bw), c((base - py).abs()), fmt(x[i]), fmt(y[i]));
            }
        }
        "hbars" => {
            let bh = (f.ph / n.max(1) as f64 * 0.7).clamp(3.0, 22.0);
            let base = f.sx(0.0);
            for i in 0..n {
                if !ok(x[i]) || !ok(y[i]) {
                    continue;
                }
                let neg = values.get(i).is_some_and(|v| *v < 0.0);
                let fill = if neg { slot(1) } else { col.clone() };
                let (px, py) = (f.sx(x[i]), f.sy(y[i]));
                let tip = labels.get(i).map(|l| format!("{l}: ")).unwrap_or_default();
                let _ = write!(o, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{fill}\"><title>{}{}</title></rect>", c(px.min(base)), c(py - bh / 2.0), c((px - base).abs()), c(bh), esc(&tip), fmt(x[i]));
            }
        }
        "hline" => {
            let mut d = String::new();
            for v in y.iter().filter(|v| ok(**v)) {
                let _ = write!(d, "M{} {}H{}", c(f.pl), c(f.sy(*v).round() + 0.5), c(f.pl + f.pw));
            }
            if !d.is_empty() {
                let _ = write!(o, "<path d=\"{d}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"1.2\"{}/>", dash("5 4"));
            }
        }
        "vline" => {
            let mut d = String::new();
            for v in x.iter().filter(|v| ok(**v)) {
                let _ = write!(d, "M{} {}V{}", c(f.sx(*v).round() + 0.5), c(f.pt), c(f.pt + f.ph));
            }
            if !d.is_empty() {
                let _ = write!(o, "<path d=\"{d}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"1.2\"{}/>", dash("5 4"));
            }
        }
        "segments" => {
            let mut d = String::new();
            let mut i = 0;
            while i + 1 < n {
                if ok(x[i]) && ok(y[i]) && ok(x[i + 1]) && ok(y[i + 1]) {
                    let _ = write!(d, "M{} {}L{} {}", c(f.sx(x[i])), c(f.sy(y[i])), c(f.sx(x[i + 1])), c(f.sy(y[i + 1])));
                }
                i += 2;
            }
            if !d.is_empty() {
                let w = if plot_kind == "3d" { 1.0 } else { 1.1 };
                let _ = write!(o, "<path d=\"{d}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{w}\"{}/>", dash("5 4"));
            }
        }
        "labels" => {
            for i in 0..n {
                let Some(l) = labels.get(i) else { continue };
                if !ok(x[i]) || !ok(y[i]) {
                    continue;
                }
                let (px, py) = (f.sx(x[i]) + 4.0, f.sy(y[i]) - 2.0);
                if has_heatmap && plot_kind != "matrix" {
                    let w = l.chars().count() as f64 * CHAR_W + 4.0;
                    let _ = write!(o, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"var(--panel,#fff)\" fill-opacity=\"0.75\"/>", c(px - 2.0), c(py - FS), c(w), c(FS + 3.0));
                    text(o, px, py, "start", "", l);
                } else {
                    text(o, px, py, "start", &format!("fill=\"{col}\""), l);
                }
            }
        }
        "polygons" => {
            let (lo, span) = match value_range {
                Some((lo, hi)) => (lo, if (hi - lo).abs() < 1e-300 { 1.0 } else { hi - lo }),
                None => (0.0, 1.0),
            };
            o.push_str("<g stroke=\"#000\" stroke-opacity=\"0.35\" stroke-width=\"0.4\">");
            for k in 0..values.len() {
                if 4 * k + 3 >= x.len() || 4 * k + 3 >= y.len() {
                    break;
                }
                let mut d = String::new();
                for j in 0..4 {
                    let (px, py) = (x[4 * k + j], y[4 * k + j]);
                    if !ok(px) || !ok(py) {
                        d.clear();
                        break;
                    }
                    let _ = write!(d, "{}{} {}", if j == 0 { "M" } else { "L" }, c(f.sx(px)), c(f.sy(py)));
                }
                if d.is_empty() {
                    continue;
                }
                let _ = write!(o, "<path d=\"{d}Z\" fill=\"{}\"/>", heat((values[k] - lo) / span));
            }
            o.push_str("</g>");
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Checks that tags are properly nested.
    fn balanced(svg: &str) {
        let mut stack: Vec<String> = Vec::new();
        let b = svg.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'<' {
                let end = svg[i..].find('>').expect("unterminated tag") + i;
                let tag = &svg[i + 1..end];
                if let Some(name) = tag.strip_prefix('/') {
                    assert_eq!(stack.pop().as_deref(), Some(name.trim()), "closing tag mismatch near {}", &svg[i..(i + 60).min(svg.len())]);
                } else if !tag.ends_with('/') {
                    let name = tag.split([' ', '\n']).next().unwrap().to_string();
                    stack.push(name);
                }
                i = end;
            }
            i += 1;
        }
        assert!(stack.is_empty(), "unclosed tags: {stack:?}");
        assert!(!svg.contains("NaN") && !svg.contains("inf"), "bad number in output");
    }

    fn call(e: &mut sdoe::Engine, m: &str, p: Value) -> Value {
        let body = if p.is_null() { String::new() } else { p.to_string() };
        let r: Value = serde_json::from_str(&e.call(m, &body)).unwrap();
        assert_eq!(r["ok"], true, "{m}: {r}");
        r["result"].clone()
    }

    /// Replaces CSS variables by their fallbacks so rsvg can draw the file.
    fn flatten(svg: &str) -> String {
        let mut out = String::new();
        let mut rest = svg;
        while let Some(i) = rest.find("var(--") {
            out.push_str(&rest[..i]);
            let r = &rest[i..];
            let comma = r.find(',').unwrap();
            let close = r.find(')').unwrap();
            out.push_str(&r[comma + 1..close]);
            rest = &r[close + 1..];
        }
        out.push_str(rest);
        out.replace("currentColor", "#222").replace("<svg class=\"plot\"", "<svg style=\"background:#fff\" class=\"plot\"")
    }

    fn save(name: &str, svg: &str) {
        if let Ok(dir) = std::env::var("PLOT_SVG_OUT") {
            let _ = std::fs::create_dir_all(&dir);
            std::fs::write(format!("{dir}/{name}.svg"), flatten(svg)).unwrap();
        }
    }

    fn check(name: &str, p: &Value) {
        let svg = render(p);
        balanced(&svg);
        assert!(svg.starts_with("<svg"), "{name}");
        save(name, &svg);
    }

    #[test]
    fn engine_plots() {
        let mut e = sdoe::Engine::new();
        call(&mut e, "project.example", json!({"name": "reactor"}));
        let resp = call(&mut e, "responses.list", Value::Null)[0]["id"].as_str().unwrap().to_string();
        let factors = call(&mut e, "factors.list", Value::Null);
        let ids: Vec<String> = factors.as_array().unwrap().iter().filter(|f| f["numeric"] == true).map(|f| f["id"].as_str().unwrap().to_string()).collect();
        call(&mut e, "model.preset", json!({"response": resp, "preset": "quadratic"}));
        for kind in ["pred_actual", "resid_fitted", "resid_normal", "resid_order", "cooks", "boxcox", "pareto", "halfnormal", "data"] {
            let r = call(&mut e, "analysis.plot", json!({"response": resp, "kind": kind, "x": ids[0]}));
            check(kind, &r);
        }
        let r = call(&mut e, "analysis.plot", json!({"response": resp, "kind": "profiler"}));
        for (i, p) in r["plots"].as_array().unwrap().iter().enumerate() {
            check(&format!("profiler{i}"), p);
        }
        for kind in ["interaction", "contour", "surface"] {
            let r = call(&mut e, "analysis.plot", json!({"response": resp, "kind": kind, "x": ids[0], "y": ids[1]}));
            check(kind, &r);
        }
        let r = call(&mut e, "evaluate.run", json!({"source": "runs", "preset": "quadratic"}));
        check("correlation", &r["correlation"]);
        check("fds", &r["fds"]);
        let r = call(&mut e, "optimize.profile", json!({}));
        for (i, row) in r["rows"].as_array().unwrap().iter().enumerate() {
            let plots = row.as_array().cloned().unwrap_or_else(|| row["plots"].as_array().cloned().unwrap_or_default());
            for (j, p) in plots.iter().enumerate() {
                check(&format!("profile{i}_{j}"), p);
            }
        }
    }

    #[test]
    fn degenerate_input() {
        for p in [json!(null), json!({}), json!({"series": []}), json!({"series": [{"kind": "points", "x": [null], "y": [null]}], "x": {}, "y": {}}), json!({"kind": "matrix", "heatmap": {"nx": 2, "ny": 2, "values": [1.0]}, "series": []})] {
            let svg = render(&p);
            balanced(&svg);
        }
    }

    #[test]
    fn escapes_text() {
        let p = json!({"title": "<b>&", "x": {"min": 0, "max": 1, "ticks": []}, "y": {"min": 0, "max": 1, "ticks": []},
            "series": [{"name": "<i>", "kind": "points", "x": [0.5], "y": [0.5], "labels": ["<s>"], "color": 0}], "legend": true});
        let svg = render(&p);
        assert!(!svg.contains("<b>") && !svg.contains("<i>") && !svg.contains("<s>"));
        balanced(&svg);
    }
}
