//! The user manual, compiled into the program and shown as help pages.

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::HashMap;
use std::fmt::Write;
use std::sync::OnceLock;

/// Page name, Markdown text. The first page is the contents page.
const SOURCES: [(&str, &str); 8] = [
    ("README", include_str!("../docs/README.md")),
    ("setup-and-data", include_str!("../docs/setup-and-data.md")),
    ("designs", include_str!("../docs/designs.md")),
    ("models", include_str!("../docs/models.md")),
    ("analysis", include_str!("../docs/analysis.md")),
    ("optimisation", include_str!("../docs/optimisation.md")),
    ("web", include_str!("../docs/web.md")),
    ("api", include_str!("../docs/api.md")),
];

struct Section {
    /// Heading text; empty for text before the first heading.
    heading: String,
    slug: String,
    /// Plain text of the section, heading included.
    text: String,
}

struct Page {
    name: &'static str,
    title: String,
    /// HTML of the body.
    body: String,
    /// Level 2 and 3 headings: level, text, slug.
    outline: Vec<(u8, String, String)>,
    sections: Vec<Section>,
}

static PAGES: OnceLock<Vec<Page>> = OnceLock::new();

fn pages() -> &'static [Page] {
    PAGES.get_or_init(|| SOURCES.iter().map(|(n, md)| build(n, md)).collect())
}

/// Anchor of a heading: lower case, spaces as hyphens, other characters
/// than letters, digits, '-' and '_' removed.
fn slug(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

fn esc(s: &str) -> String {
    crate::ui::esc(s)
}

/// New target of a link of the manual, or `None` when the link is reduced to its text.
fn map_link(dest: &str) -> Option<String> {
    if dest.contains("://") || dest.starts_with("mailto:") {
        return Some(dest.to_string());
    }
    let (file, anchor) = dest.split_once('#').map(|(f, a)| (f, Some(a))).unwrap_or((dest, None));
    let tail = anchor.map(|a| format!("#{a}")).unwrap_or_default();
    if file.is_empty() {
        return Some(format!("#{}", anchor.unwrap_or("")));
    }
    let file = file.trim_start_matches("./");
    if file == "../API.md" || file == "api" {
        return Some(format!("/help/api{tail}"));
    }
    let stem = file.strip_suffix(".md").unwrap_or(file);
    if SOURCES.iter().any(|(n, _)| *n == stem) {
        return Some(format!("/help/{stem}{tail}"));
    }
    None
}

fn level_n(l: HeadingLevel) -> u8 {
    match l {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn build(name: &'static str, md: &str) -> Page {
    let events: Vec<Event> = Parser::new_ext(md, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH).collect();
    let mut out: Vec<Event> = Vec::with_capacity(events.len());
    let mut title = name.to_string();
    let mut outline = Vec::new();
    let mut sections = vec![Section { heading: String::new(), slug: String::new(), text: String::new() }];
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut dropped_links: Vec<bool> = Vec::new();
    let mut i = 0;
    while i < events.len() {
        match &events[i] {
            Event::Start(Tag::Heading { level, .. }) => {
                let mut text = String::new();
                let mut j = i + 1;
                while j < events.len() && !matches!(events[j], Event::End(TagEnd::Heading(_))) {
                    if let Event::Text(t) | Event::Code(t) = &events[j] {
                        text.push_str(t);
                    }
                    j += 1;
                }
                let base = slug(&text);
                let n = seen.entry(base.clone()).or_insert(0);
                let id = if *n == 0 { base.clone() } else { format!("{base}-{n}") };
                *n += 1;
                let lv = level_n(*level);
                if lv == 1 && title == name {
                    title = text.clone();
                }
                if lv == 2 || lv == 3 {
                    outline.push((lv, text.clone(), id.clone()));
                }
                out.push(Event::Html(format!("<h{lv} id=\"{}\">", esc(&id)).into()));
                for e in &events[i + 1..j] {
                    out.push(e.clone());
                }
                out.push(Event::Html(format!("<a class=\"anchor\" href=\"#{}\" aria-label=\"Link to this section\">#</a></h{lv}>", esc(&id)).into()));
                sections.push(Section { heading: text.clone(), slug: id, text: format!("{text}\n") });
                i = j + 1;
                continue;
            }
            Event::Start(Tag::Link { link_type, dest_url, title: t, id }) => match map_link(dest_url) {
                Some(d) => {
                    dropped_links.push(false);
                    out.push(Event::Start(Tag::Link { link_type: *link_type, dest_url: d.into(), title: t.clone(), id: id.clone() }));
                }
                None => dropped_links.push(true),
            },
            Event::End(TagEnd::Link) => {
                if dropped_links.pop() != Some(true) {
                    out.push(Event::End(TagEnd::Link));
                }
            }
            Event::Html(s) | Event::InlineHtml(s) => out.push(Event::Text(s.clone())),
            other => {
                let sec = sections.last_mut().unwrap();
                match other {
                    Event::Text(t) | Event::Code(t) => sec.text.push_str(t),
                    Event::SoftBreak | Event::HardBreak => sec.text.push(' '),
                    Event::End(TagEnd::Paragraph | TagEnd::Item | TagEnd::TableRow | TagEnd::TableHead) => sec.text.push('\n'),
                    Event::End(TagEnd::TableCell) => sec.text.push(' '),
                    _ => {}
                }
                out.push(other.clone());
            }
        }
        i += 1;
    }
    let mut body = String::new();
    pulldown_cmark::html::push_html(&mut body, out.into_iter());
    // Tables scroll sideways on narrow screens.
    let body = body.replace("<table>", "<div class=\"scroll\"><table>").replace("</table>", "</table></div>");
    Page { name, title, body, outline, sections }
}

fn find_page(page: &str) -> Option<&'static Page> {
    let key = page.trim_end_matches(".md");
    let key = if key.is_empty() { "README" } else { key };
    pages().iter().find(|p| p.name == key)
}

/// Position of `term` in `text` at a word start, at or after `from`.
fn find_word(text: &str, term: &str, from: usize) -> Option<usize> {
    let mut start = from;
    while let Some(off) = text.get(start..)?.find(term) {
        let p = start + off;
        let prev = text[..p].chars().next_back();
        if prev.is_none_or(|c| !c.is_alphanumeric()) {
            return Some(p);
        }
        start = p + text[p..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

struct Hit {
    page: &'static Page,
    section: &'static Section,
    score: usize,
    snippet: String,
}

fn search(query: &str) -> Vec<Hit> {
    let terms: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
    let mut hits = Vec::new();
    if terms.is_empty() {
        return hits;
    }
    for page in pages() {
        for section in &page.sections {
            let lower = section.text.to_lowercase();
            // Offsets in `lower` can differ from `section.text` for rare characters: work on `lower` only.
            let head_end = lower.find('\n').unwrap_or(lower.len());
            let (mut first, mut count, mut in_head) = (usize::MAX, 0usize, 0usize);
            let mut all = true;
            for t in &terms {
                let Some(p) = find_word(&lower, t, 0) else {
                    all = false;
                    break;
                };
                if p < head_end {
                    in_head += 1;
                }
                first = first.min(p);
                let mut q = Some(p);
                while let Some(x) = q {
                    count += 1;
                    q = find_word(&lower, t, x + t.len());
                }
            }
            if !all {
                continue;
            }
            let from = lower[..first].char_indices().rev().nth(50).map_or(0, |(i, _)| i);
            let to = lower[first..].char_indices().nth(140).map_or(lower.len(), |(i, _)| first + i);
            let flat = lower[from..to].split_whitespace().collect::<Vec<_>>().join(" ");
            let snippet = format!("{}{flat}{}", if from > 0 { "…" } else { "" }, if to < lower.len() { "…" } else { "" });
            hits.push(Hit { page, section, score: count + 10 * in_head, snippet });
        }
    }
    hits.sort_by_key(|a| std::cmp::Reverse(a.score));
    hits.truncate(200);
    hits
}

/// Wraps the occurrences of the query words in the (escaped) snippet in `<mark>`.
fn mark(snippet: &str, terms: &[String]) -> String {
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for t in terms {
        let mut from = 0;
        while let Some(p) = find_word(snippet, t, from) {
            spans.push((p, p + t.len()));
            from = p + t.len();
        }
    }
    spans.sort();
    let mut out = String::new();
    let mut at = 0;
    for (a, b) in spans {
        if a < at {
            continue;
        }
        out.push_str(&esc(&snippet[at..a]));
        let _ = write!(out, "<mark>{}</mark>", esc(&snippet[a..b]));
        at = b;
    }
    out.push_str(&esc(&snippet[at..]));
    out
}

fn results_html(query: &str) -> String {
    let hits = search(query);
    let terms: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
    let mut s = format!("<h1>Search: {}</h1>", esc(query));
    if hits.is_empty() {
        s.push_str("<p>No section contains all of these words.</p>");
        return s;
    }
    let _ = write!(s, "<p class=\"muted\">{} section{}</p><ol class=\"results\">", hits.len(), if hits.len() == 1 { "" } else { "s" });
    for h in hits {
        let place = if h.section.heading.is_empty() || h.section.heading == h.page.title {
            h.page.title.clone()
        } else {
            format!("{} › {}", h.page.title, h.section.heading)
        };
        let _ = write!(
            s,
            "<li><a href=\"/help/{}#{}\">{}</a><div class=\"excerpt\">{}</div></li>",
            h.page.name,
            esc(&h.section.slug),
            esc(&place),
            mark(&h.snippet, &terms)
        );
    }
    s.push_str("</ol>");
    s
}

fn sidebar(current: Option<&Page>, query: &str) -> String {
    let mut s = String::from("<nav class=\"toc\"><a class=\"back\" href=\"/\">← Back to sdoe</a>");
    let _ = write!(
        s,
        "<form method=\"get\" action=\"/help\" role=\"search\"><input type=\"search\" name=\"q\" value=\"{}\" aria-label=\"Search\" placeholder=\"Search\"><button type=\"submit\">Search</button></form><ul>",
        esc(query)
    );
    for p in pages() {
        let is_cur = current.is_some_and(|c| c.name == p.name);
        let label = if p.name == "README" { "Contents".to_string() } else { p.title.clone() };
        let _ = write!(s, "<li><a href=\"/help/{}\"{}>{}</a>", p.name, if is_cur { " class=\"current\"" } else { "" }, esc(&label));
        if is_cur && p.name != "README" {
            s.push_str("<ul>");
            for (lv, text, id) in &p.outline {
                let _ = write!(s, "<li class=\"l{lv}\"><a href=\"#{}\">{}</a></li>", esc(id), esc(text));
            }
            s.push_str("</ul>");
        }
        s.push_str("</li>");
    }
    s.push_str("</ul></nav>");
    s
}

fn layout(title: &str, query: &str, current: Option<&Page>, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{} — sdoe help</title><link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\"><link rel=\"stylesheet\" href=\"/style.css\"></head><body class=\"help\"><div class=\"helpwrap\">{}<article class=\"doc\">{}</article></div></body></html>",
        esc(title),
        sidebar(current, query),
        body
    )
}

/// The HTML page for `page` (empty: the contents page), or `None` when there is no such page.
/// A non-empty `query` shows the search results instead of the page.
pub fn render(page: &str, query: &str) -> Option<String> {
    let p = find_page(page)?;
    if !query.trim().is_empty() {
        return Some(layout("Search", query, Some(p), &results_html(query)));
    }
    Some(layout(&p.title, "", Some(p), &p.body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_renders() {
        for (name, _) in SOURCES {
            let html = render(name, "").unwrap_or_else(|| panic!("no page {name}"));
            assert!(html.starts_with("<!doctype html>") && html.contains("<article"));
            assert!(render(&format!("{name}.md"), "").is_some());
        }
        assert!(render("", "").unwrap().contains("Workflow"));
        assert!(render("nope", "").is_none());
    }

    #[test]
    fn links_have_targets() {
        let mut ids: HashMap<&str, Vec<String>> = HashMap::new();
        for p in pages() {
            let mut v = Vec::new();
            let mut rest = p.body.as_str();
            while let Some(i) = rest.find(" id=\"") {
                rest = &rest[i + 5..];
                v.push(rest[..rest.find('"').unwrap()].to_string());
            }
            ids.insert(p.name, v);
        }
        for p in pages() {
            let mut rest = p.body.as_str();
            while let Some(i) = rest.find("href=\"") {
                rest = &rest[i + 6..];
                let href = &rest[..rest.find('"').unwrap()];
                if href.contains("://") || href.starts_with("mailto:") {
                    continue;
                }
                let (file, anchor) = match href.strip_prefix("/help/") {
                    Some(r) => r.split_once('#').unwrap_or((r, "")),
                    None => (p.name, href.strip_prefix('#').unwrap_or_else(|| panic!("{}: bad link {href}", p.name))),
                };
                let list = ids.get(file).unwrap_or_else(|| panic!("{}: no page {file}", p.name));
                assert!(anchor.is_empty() || list.iter().any(|a| a == anchor), "{}: no anchor #{anchor} in {file} (link {href})", p.name);
            }
        }
    }

    #[test]
    fn raw_html_is_escaped() {
        let p = build("t", "# T\n\n<script>alert(1)</script> and `<b>`\n");
        assert!(!p.body.contains("<script>"));
    }

    #[test]
    fn search_finds_sections() {
        let html = render("", "lenth pse").unwrap();
        assert!(html.contains("/help/analysis#"), "{html}");
        assert!(render("", "zzzzqq").unwrap().contains("No section"));
        assert!(!search("lenth").is_empty());
        assert!(find_word("a bcd", "cd", 0).is_none());
        assert_eq!(find_word("a bcd", "bc", 0), Some(2));
    }

    #[test]
    fn heading_anchor_matches_desktop_rules() {
        assert_eq!(slug("Effects tab: screening"), "effects-tab-screening");
    }
}
