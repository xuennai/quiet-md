//! Clipboard import: HTML (other apps, web pages) and Markdown to DocxXML
//! blocks. Reading the pasteboard itself is `clipboard.rs`.

use crate::model::*;
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};

pub fn html_to_blocks(html: &str) -> Vec<Block> {
    read_html(html, Off::default())
}

fn read_html(html: &str, off: Off) -> Vec<Block> {
    read_html_with_seq(html, off, std::rc::Rc::new(std::cell::Cell::new(0)))
}

fn read_html_with_seq(html: &str, off: Off, row_seq: std::rc::Rc<std::cell::Cell<u64>>) -> Vec<Block> {
    let Some((dom, body)) = html_document_and_body(html) else { return vec![] };
    let mut out = vec![];
    container(&body, &Ctx { file: off.file, alt: off.alt, row_seq, ..Ctx::default() }, &mut out);
    // Markdown typed into another app's rich text still converts (inline).
    if !off.file && !has_class(&dom.document, "lark-doc") {
        reparse_markdown(&mut out);
    }
    out
}

pub(crate) fn html_document_and_body(html: &str) -> Option<(RcDom, Handle)> {
    let dom = html5ever::parse_document(RcDom::default(), Default::default()).from_utf8().read_from(&mut html.as_bytes()).ok()?;
    let body = find(&dom.document, "body").unwrap_or_else(|| dom.document.clone());
    Some((dom, body))
}

fn has_class(n: &Handle, class: &str) -> bool {
    has_own_class(n, class) || n.children.borrow().iter().any(|c| has_class(c, class))
}

fn has_own_class(n: &Handle, class: &str) -> bool {
    attr(n, "class").is_some_and(|c| c.split_whitespace().any(|c| c == class))
}

/// A callout: colours snap to the nearest swatch, the emoji id
/// (`data-emoji-id`) to its character.
fn callout(n: &Handle, ctx: &Ctx) -> Block {
    let st = style(n);
    let get = |k: &str| st.iter().find(|(p, _)| p == k).and_then(|(_, v)| parse_color(v));
    let near = |c: (u8, u8, u8, f32), names: &mut dyn Iterator<Item = &str>, f: fn(&str) -> Option<crate::palette::Rgba>| {
        names
            .filter_map(|n| Some((n, f(n)?)))
            .min_by_key(|(_, p)| {
                let d = |a: u8, b: u8| (a as i32 - b as i32).pow(2);
                d(c.0, p.r) + d(c.1, p.g) + d(c.2, p.b)
            })
            .map(|(n, _)| ColorName(n.into()))
    };
    let bg = get("background-color").and_then(|c| near(c, &mut crate::palette::CALLOUT_BG_COLORS.iter().flatten().copied(), crate::palette::callout_bg));
    let border = get("border-color").and_then(|c| near(c, &mut crate::palette::HUES.iter().copied(), crate::palette::callout_border));
    let emoji = n
        .parent
        .take()
        .and_then(|w| {
            let p = w.upgrade();
            n.parent.set(Some(w));
            p
        })
        .and_then(|p| attr(&p, "data-emoji-id"))
        .and_then(|id| crate::emoji::by_id(&id))
        .unwrap_or("💡");
    let mut kids = vec![];
    container(n, ctx, &mut kids);
    if kids.is_empty() {
        kids.push(Block::text(""));
    }
    Block::new(BlockKind::Callout { emoji: emoji.into(), bg, border, text_color: None, md: None }, RichText::default()).with_children(kids)
}

/// Unmarked runs of text blocks are read as inline Markdown.
fn reparse_markdown(blocks: &mut [Block]) {
    for b in blocks {
        reparse_markdown(&mut b.children);
        if let BlockKind::Table(t) = &mut b.kind {
            for cell in t.rows.iter_mut().flatten() {
                reparse_markdown(&mut cell.blocks);
            }
        }
        if !b.kind.has_text() || matches!(b.kind, BlockKind::Code { .. }) {
            continue;
        }
        let mut out = RichText::default();
        for (r, m) in b.text.spans() {
            if *m == Marks::default() {
                out.append(&md_inline(&b.text.text[r]));
            } else {
                out.append(&b.text.slice(r));
            }
        }
        b.text = out;
    }
}

/// Content that never becomes document text.
const SKIP: &[&str] = &[
    "head", "title", "meta", "link", "style", "script", "noscript", "template", "object", "embed", "video", "audio",
    "canvas", "svg", "math", "button", "select", "option", "textarea", "input", "map", "area", "source", "track",
];

/// Elements that break the inline flow (their content forms new paragraphs).
const BLOCK: &[&str] = &[
    "p", "div", "section", "article", "header", "footer", "main", "aside", "nav", "figure", "figcaption", "center", "address",
    "dl", "dt", "dd", "form", "fieldset", "legend", "details", "summary", "hgroup", "html", "body", "tbody", "thead", "tfoot", "tr",
    "td", "th", "caption",
];

#[derive(Clone, Default)]
struct Ctx {
    marks: Marks,
    align: Option<Align>,
    file: bool,
    alt: bool,
    row_seq: std::rc::Rc<std::cell::Cell<u64>>,
}

impl Ctx {
    fn next_row(&self) -> u64 {
        let n = self.row_seq.get() + 1;
        self.row_seq.set(n);
        n
    }
}

fn tag(n: &Handle) -> Option<String> {
    match &n.data {
        NodeData::Element { name, .. } => Some(name.local.to_string().to_ascii_lowercase()),
        _ => None,
    }
}

fn attr(n: &Handle, key: &str) -> Option<String> {
    match &n.data {
        NodeData::Element { attrs, .. } => attrs.borrow().iter().find(|a| &*a.name.local == key).map(|a| a.value.to_string()),
        _ => None,
    }
}

fn find(n: &Handle, name: &str) -> Option<Handle> {
    if tag(n).as_deref() == Some(name) {
        return Some(n.clone());
    }
    n.children.borrow().iter().find_map(|c| find(c, name))
}

/// Declarations of the inline `style` attribute, lowercased.
fn style(n: &Handle) -> Vec<(String, String)> {
    attr(n, "style")
        .unwrap_or_default()
        .split(';')
        .filter_map(|d| {
            let (k, v) = d.split_once(':')?;
            Some((k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase()))
        })
        .collect()
}

fn font_px(st: &[(String, String)]) -> Option<f32> {
    let v = &st.iter().find(|(k, _)| k == "font-size")?.1;
    if let Some(n) = v.strip_suffix("px") {
        return n.trim().parse().ok();
    }
    v.strip_suffix("pt").and_then(|n| n.trim().parse::<f32>().ok()).map(|pt| pt * 4. / 3.)
}

fn hidden(st: &[(String, String)]) -> bool {
    // `mso-list:Ignore`: Word's list marker, which the item kind stands for.
    st.iter().any(|(k, v)| (k == "display" && v.starts_with("none")) || (k == "visibility" && v == "hidden") || (k == "mso-list" && v == "ignore"))
}

/// Word's list paragraph (`mso-list:l0 level2 lfo1`): its level, from 1.
fn word_list_level(st: &[(String, String)]) -> Option<usize> {
    let v = &st.iter().find(|(k, _)| k == "mso-list")?.1;
    v.split_whitespace().find_map(|w| w.strip_prefix("level")?.parse().ok()).filter(|&l| l >= 1)
}

/// The text of Word's list marker (`1.`, `a)`, `一、`, `·`, `o`).
fn word_marker(n: &Handle) -> Option<String> {
    if style(n).iter().any(|(k, v)| k == "mso-list" && v == "ignore") {
        let mut s = String::new();
        raw_text(n, &mut s);
        return Some(s.trim().to_string());
    }
    n.children.borrow().iter().find_map(word_marker)
}

fn align_of(n: &Handle, st: &[(String, String)]) -> Option<Align> {
    if tag(n).as_deref() == Some("center") { return Some(Align::Center); }
    let v = st.iter().find(|(k, _)| k == "text-align").map(|(_, v)| v.clone()).or_else(|| attr(n, "align"))?;
    match v.trim().to_ascii_lowercase().as_str() {
        "center" | "-webkit-center" => Some(Align::Center),
        "right" | "end" | "-webkit-right" => Some(Align::Right),
        "left" | "start" | "justify" => Some(Align::Left),
        _ => None,
    }
}

/// `ctx` with the marks an inline element and its style add.
fn inline_ctx(n: &Handle, t: &str, st: &[(String, String)], ctx: &Ctx) -> Ctx {
    let mut c = ctx.clone();
    let m = &mut c.marks;
    match t {
        "b" | "strong" => m.bold = true,
        "i" | "em" | "cite" | "dfn" | "var" => m.italic = true,
        "u" | "ins" => m.underline = true,
        "s" | "strike" | "del" => m.strike = true,
        "code" | "kbd" | "samp" | "tt" => m.code = true,
        "a" => {
            if let Some(h) = attr(n, "href").map(|h| h.trim().to_string()).filter(|h| link_ok(h) || ctx.file && (relative_link(h) || h.starts_with("quiet-wiki:"))) {
                m.link = Some(h);
            }
        }
        _ => {}
    }
    for (k, v) in st {
        match k.as_str() {
            "font-weight" => {
                m.bold = match v.as_str() {
                    "bold" | "bolder" => true,
                    "normal" | "lighter" => false,
                    n => n.parse::<u32>().map_or(m.bold, |w| w >= 700),
                }
            }
            "font-style" => m.italic = v.starts_with("italic") || v.starts_with("oblique"),
            "text-decoration" | "text-decoration-line" => {
                m.underline |= v.contains("underline");
                m.strike |= v.contains("line-through");
            }
            // Only colors of the palette survive.
            "color" => {
                if let Some(n) = parse_color(v).and_then(palette_text) {
                    m.text_color = n;
                }
            }
            "background-color" | "background" => {
                if let Some(n) = parse_color(v).and_then(palette_bg) {
                    m.bg_color = n;
                }
            }
            _ => {}
        }
    }
    c
}

/// `#rgb`, `#rrggbb`, `rgb(…)` / `rgba(…)`, CSS named colors → (r, g, b, alpha).
fn parse_color(v: &str) -> Option<(u8, u8, u8, f32)> {
    let v = v.trim().trim_end_matches("!important").trim();
    let c = crate::board::color::parse_color(v)?;
    Some((c.r, c.g, c.b, c.a as f32 / 255.))
}

fn same(a: (u8, u8, u8, f32), b: (u8, u8, u8, f32)) -> bool {
    a.0 == b.0 && a.1 == b.1 && a.2 == b.2 && (a.3 - b.3).abs() < 0.02
}

/// Some(None) is the default text color.
fn palette_text(c: (u8, u8, u8, f32)) -> Option<Option<ColorName>> {
    crate::palette::FONT_COLORS
        .iter()
        .find(|(_, v)| same(c, ((v >> 16) as u8, (v >> 8) as u8, *v as u8, 1.)))
        .map(|(n, _)| n.map(|n| ColorName(n.into())))
}

fn palette_bg(c: (u8, u8, u8, f32)) -> Option<Option<ColorName>> {
    if c.3 == 0. {
        return Some(None);
    }
    crate::palette::BG_COLORS
        .iter()
        .flatten()
        .find(|n| crate::palette::bg_color(n).is_some_and(|p| same(c, (p.r, p.g, p.b, p.a))))
        .map(|n| Some(ColorName(n.to_string())))
}

pub fn link_ok(h: &str) -> bool {
    let l = h.to_ascii_lowercase();
    ["http://", "https://", "mailto:", "ftp://"].iter().any(|p| l.starts_with(p))
}

/// Relative Markdown file references, including fragments on the current page.
pub fn relative_link(s: &str) -> bool {
    !s.is_empty() && !s.contains([':', '\\']) && !s.starts_with('/') && !s.chars().any(char::is_control)
        && (s.starts_with(['.', '#']) || s.contains('/') || s.split('#').next().and_then(|p| std::path::Path::new(p).extension()).is_some())
}

fn container(n: &Handle, ctx: &Ctx, out: &mut Vec<Block>) {
    let mut para = RichText::default();
    for c in n.children.borrow().iter() {
        node(c, ctx, out, &mut para);
    }
    flush(&mut para, ctx, out);
}

fn node(n: &Handle, ctx: &Ctx, out: &mut Vec<Block>, para: &mut RichText) {
    match &n.data {
        NodeData::Text { contents } => push_text(para, &contents.borrow(), &ctx.marks),
        NodeData::Element { .. } => {
            let t = tag(n).unwrap_or_default();
            let st = style(n);
            if SKIP.contains(&t.as_str()) || hidden(&st) {
                return;
            }
            let mut bctx = ctx.clone();
            if let Some(a) = align_of(n, &st) {
                bctx.align = Some(a);
            }
            match t.as_str() {
                "span" if ctx.file && let Some(source) = attr(n, "data-quiet-math") => {
                    let mut marks = ctx.marks.clone();
                    marks.inline = Some(crate::docxml::to_inline(InlineKind::Equation(markdown_equation_source(&source))));
                    para.push(crate::editor::core::EQUATION, marks);
                }
                "span" if ctx.file && let Some(id) = attr(n, "data-quiet-footnote") => {
                    let mut marks = ctx.marks.clone();
                    marks.inline = Some(crate::docxml::to_inline(InlineKind::Footnote(id)));
                    para.push(crate::editor::core::EQUATION, marks);
                }
                "br" => {
                    trim_end_spaces(para);
                    para.push("\n", ctx.marks.clone());
                }
                // Superscript / subscript: inline Script object drawn smaller and vertically offset.
                "sup" | "sub" => {
                    let mut text = String::new();
                    raw_text(n, &mut text);
                    let collapsed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    if !collapsed.is_empty() {
                        let mut marks = ctx.marks.clone();
                        marks.inline = Some(crate::docxml::to_inline(InlineKind::Script { sup: t == "sup", text: collapsed }));
                        para.push(crate::editor::core::EQUATION, marks);
                    }
                }
                "img" => {
                    flush(para, ctx, out);
                    out.extend(image(n, &bctx));
                }
                "picture" => {
                    flush(para, ctx, out);
                    let dark = picture_dark_src(n, &bctx);
                    let before = out.len();
                    for ch in n.children.borrow().iter() {
                        node(ch, &bctx, out, para);
                    }
                    flush(para, &bctx, out);
                    if let Some(dark) = dark {
                        for b in &mut out[before..] {
                            if matches!(b.kind, BlockKind::Image { .. }) && b.dark_src.is_none() {
                                b.dark_src = Some(dark.clone());
                            }
                        }
                    }
                }
                "hr" => {
                    flush(para, ctx, out);
                    out.push(Block::new(BlockKind::Divider, RichText::default()));
                }
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    flush(para, ctx, out);
                    let level = t[1..].parse().unwrap_or(1);
                    let mut kids = vec![];
                    container(n, &bctx, &mut kids);
                    let mut text = RichText::default();
                    for (i, k) in kids.iter().filter(|k| k.kind.has_text()).enumerate() {
                        if i > 0 {
                            text.push("\n", Marks::default());
                        }
                        text.append(&k.text);
                    }
                    if !text.is_empty() {
                        let mut b = Block::new(BlockKind::Heading { level, seq_auto: false }, text);
                        b.align = bctx.align.unwrap_or_default();
                        out.push(b);
                    }
                    out.extend(kids.into_iter().filter(|k| !k.kind.has_text()));
                }
                "ul" | "ol" | "menu" => {
                    flush(para, ctx, out);
                    list(n, &bctx, out, t == "ol");
                }
                "dl" => {
                    flush(para, ctx, out);
                    definition_list(n, &bctx, out);
                }
                "details" => {
                    flush(para, ctx, out);
                    html_details(n, &bctx, out);
                }
                "iframe" => {
                    flush(para, ctx, out);
                    if let Some(b) = iframe_card(n) {
                        out.push(b);
                    }
                }
                "dt" => {
                    flush(para, ctx, out);
                    let mut dt_ctx = bctx.clone();
                    dt_ctx.marks.bold = true;
                    container(n, &dt_ctx, out);
                }
                "li" => {
                    flush(para, ctx, out);
                    out.push(item(n, &bctx, false, None));
                }
                "blockquote" => {
                    flush(para, ctx, out);
                    let mut kids = vec![];
                    container(n, &bctx, &mut kids);
                    if !kids.is_empty() {
                        out.push(Block::new(BlockKind::Quote, RichText::default()).with_children(kids));
                    }
                }
                "pre" if code_lang(n).is_some() || find(n, "code").is_some() => {
                    flush(para, ctx, out);
                    out.push(code(n));
                }
                // A `<pre>` that isn't code is text with its line breaks.
                "pre" => {
                    flush(para, ctx, out);
                    let mut text = String::new();
                    raw_text(n, &mut text);
                    for line in text.replace("\r\n", "\n").trim_end_matches('\n').split('\n') {
                        let mut b = Block::new(BlockKind::Text, RichText::default());
                        b.text.push(&line.replace('\t', " "), ctx.marks.clone());
                        b.align = bctx.align.unwrap_or_default();
                        out.push(b);
                    }
                }
                "table" => {
                    flush(para, ctx, out);
                    out.extend(table(n, &bctx));
                }
                // Word's lists are paragraphs with a level; deeper ones go
                // under the item before them.
                _ if t == "p" && word_list_level(&st).is_some() => {
                    flush(para, ctx, out);
                    let ordered = word_marker(n).is_some_and(|m| m.ends_with(['.', ')', '、', '）']));
                    let b = item(n, &bctx, ordered, None);
                    let (mut depth, mut list) = (0, &*out);
                    while depth + 1 < word_list_level(&st).unwrap_or(1)
                        && let Some(l) = list.last().filter(|l| matches!(l.kind, BlockKind::Bullet | BlockKind::Ordered { .. } | BlockKind::Todo { .. }))
                    {
                        (depth, list) = (depth + 1, &l.children);
                    }
                    let mut list = &mut *out;
                    for _ in 0..depth {
                        list = &mut list.last_mut().unwrap().children;
                    }
                    list.push(b);
                }
                // 高亮块: `.callout-block` carries the colours, the container
                // above it the emoji id.
                _ if has_own_class(n, "callout-block") => {
                    flush(para, ctx, out);
                    out.push(callout(n, &bctx));
                }
                _ if BLOCK.contains(&t.as_str()) => {
                    flush(para, ctx, out);
                    let before = out.len();
                    container(n, &bctx, out);
                    // Inline badge/button strips (`<p><img ...><img ...></p>`) use `alt`
                    // as accessibility text, not as visible captions under each badge,
                    // and lay out horizontally in a single wrapping row.
                    if out[before..].len() >= 2
                        && out[before..].iter().all(|b| matches!(b.kind, BlockKind::Image { .. }) && b.inline_row.is_none())
                    {
                        let group = ctx.next_row();
                        for b in &mut out[before..] {
                            if let BlockKind::Image { caption, .. } = &mut b.kind {
                                *caption = None;
                            }
                            b.inline_row = Some(group);
                        }
                    }
                    // Big text (a styled title) reads as a heading 1.
                    if font_px(&st).is_some_and(|px| px >= 20.) {
                        for b in &mut out[before..] {
                            if matches!(b.kind, BlockKind::Text) && b.children.is_empty() {
                                b.kind = BlockKind::Heading { level: 1, seq_auto: false };
                            }
                        }
                    }
                    // An empty paragraph is a blank line.
                    if out.len() == before && t == "p" {
                        let mut b = Block::text("");
                        b.align = bctx.align.unwrap_or_default();
                        out.push(b);
                    }
                }
                _ => {
                    let c = inline_ctx(n, &t, &st, ctx);
                    for ch in n.children.borrow().iter() {
                        node(ch, &c, out, para);
                    }
                }
            }
        }
        _ => {
            for ch in n.children.borrow().iter() {
                node(ch, ctx, out, para);
            }
        }
    }
}

/// HTML whitespace collapsing: runs become one space, none at line start.
fn push_text(para: &mut RichText, s: &str, marks: &Marks) {
    let mut t = String::with_capacity(s.len());
    let mut space = para.text.is_empty() || para.text.ends_with([' ', '\n']);
    for c in s.chars() {
        if c.is_ascii_whitespace() {
            if !space {
                t.push(' ');
                space = true;
            }
        } else {
            t.push(if c == '\u{a0}' { ' ' } else { c });
            space = false;
        }
    }
    if !t.is_empty() {
        para.push(&t, marks.clone());
    }
}

fn trim_end_spaces(t: &mut RichText) {
    let end = t.text.trim_end_matches(' ').len();
    if end < t.text.len() {
        *t = t.slice(0..end);
    }
}

fn flush(para: &mut RichText, ctx: &Ctx, out: &mut Vec<Block>) {
    let t = std::mem::take(para);
    let start = t.text.len() - t.text.trim_start_matches([' ', '\n']).len();
    let end = t.text.trim_end_matches([' ', '\n']).len();
    if end <= start {
        return;
    }
    let t = t.slice(start..end);
    if ctx.file {
        let mut b = Block::new(BlockKind::Text, t);
        b.align = ctx.align.unwrap_or_default();
        out.push(b);
        return;
    }
    // A `<br>` starts a new block on HTML clipboard import.
    let mut at = 0;
    for line in t.text.split('\n') {
        let mut b = Block::new(BlockKind::Text, t.slice(at..at + line.len()));
        b.align = ctx.align.unwrap_or_default();
        out.push(b);
        at += line.len() + 1;
    }
}

/// HTML `<dl>` (also produced from Markdown definition lists): each `<dt>` is a bold term
/// block and each following `<dd>` nests as indented children under that term.
fn definition_list(n: &Handle, ctx: &Ctx, out: &mut Vec<Block>) {
    fn walk(n: &Handle, ctx: &Ctx, out: &mut Vec<Block>, term: &mut Option<usize>) {
        for ch in n.children.borrow().iter() {
            let Some(t) = tag(ch) else { continue };
            let st = style(ch);
            if SKIP.contains(&t.as_str()) || hidden(&st) { continue; }
            let mut bctx = ctx.clone();
            if let Some(a) = align_of(ch, &st) { bctx.align = Some(a); }
            match t.as_str() {
                "div" => walk(ch, &bctx, out, term),
                "dt" => {
                    let mut dt_ctx = bctx;
                    dt_ctx.marks.bold = true;
                    let before = out.len();
                    container(ch, &dt_ctx, out);
                    if out.len() > before {
                        *term = (before..out.len()).rev().find(|&i| out[i].kind.nests());
                    }
                }
                "dd" => {
                    let mut kids = vec![];
                    container(ch, &bctx, &mut kids);
                    if let Some(ti) = *term {
                        out[ti].children.extend(kids);
                    } else {
                        out.extend(kids);
                    }
                }
                _ => {
                    let before = out.len();
                    let mut para = RichText::default();
                    node(ch, &bctx, out, &mut para);
                    flush(&mut para, &bctx, out);
                    if out.len() > before { *term = None; }
                }
            }
        }
    }
    let mut term = None;
    walk(n, ctx, out, &mut term);
}

/// HTML `<details>`: `<summary>` becomes a foldable text block (`folded = !open`) and the rest
/// of its children nest underneath.
fn html_details(n: &Handle, ctx: &Ctx, out: &mut Vec<Block>) {
    let is_open = attr(n, "open").is_some();
    let mut summary = None;
    let mut kids = vec![];
    let mut para = RichText::default();
    for ch in n.children.borrow().iter() {
        if summary.is_none() && tag(ch).as_deref() == Some("summary") {
            let mut sum_blocks = vec![];
            container(ch, ctx, &mut sum_blocks);
            if let Some(first) = sum_blocks.into_iter().find(|b| !b.text.is_empty()) {
                summary = Some(first.text);
            }
            continue;
        }
        node(ch, ctx, &mut kids, &mut para);
    }
    flush(&mut para, ctx, &mut kids);
    let mut b = Block::new(BlockKind::Text, summary.unwrap_or_else(|| RichText::plain("Details"))).with_children(kids);
    b.folded = !is_open && !b.children.is_empty();
    out.push(b);
}

/// Embedded `<iframe>`: rendered as a clickable card with title and external link
/// (YouTube `/embed/<id>` URLs normalize to `watch?v=<id>` so opening in browser plays cleanly).
fn iframe_card(n: &Handle) -> Option<Block> {
    let raw = attr(n, "src")?.trim().to_string();
    if !link_ok(&raw) { return None; }
    let url = youtube_watch_url(&raw).unwrap_or(raw);
    let title = attr(n, "title")
        .or_else(|| attr(n, "aria-label"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| url.clone());
    let is_video = url.contains("youtube.com") || url.contains("youtu.be") || url.contains("vimeo.com") || url.contains("bilibili.com");
    let emoji = if is_video { "🎬" } else { "🌐" };
    let mut head = RichText::default();
    head.push(&title, Marks { bold: true, link: Some(url.clone()), ..Marks::default() });
    let mut link_line = RichText::default();
    link_line.push(&url, Marks { link: Some(url.clone()), ..Marks::default() });
    let kids = if title == link_line.text {
        vec![Block::new(BlockKind::Text, head)]
    } else {
        vec![Block::new(BlockKind::Text, head), Block::new(BlockKind::Text, link_line)]
    };
    let kind = BlockKind::Callout {
        emoji: emoji.into(),
        bg: Some(ColorName("light-gray".into())),
        border: Some(ColorName("gray".into())),
        text_color: None,
        md: None,
    };
    Some(Block::new(kind, RichText::default()).with_children(kids))
}

fn youtube_watch_url(src: &str) -> Option<String> {
    let lower = src.to_ascii_lowercase();
    let pos = lower.find("youtube.com/embed/").or_else(|| lower.find("youtube-nocookie.com/embed/"))?;
    let id_pos = pos + lower[pos..].find("/embed/")? + "/embed/".len();
    let id = src[id_pos..].split(['?', '&', '#', '/']).next()?.trim();
    if id.is_empty() { return None; }
    Some(format!("https://www.youtube.com/watch?v={id}"))
}

fn list(n: &Handle, ctx: &Ctx, out: &mut Vec<Block>, ordered: bool) {
    let start: Option<u32> = attr(n, "start").and_then(|s| s.trim().parse().ok()).filter(|&s| s != 1);
    let mut items: Vec<Block> = vec![];
    for c in n.children.borrow().iter() {
        match tag(c).as_deref() {
            Some("li") => {
                let seq = if items.is_empty() { start } else { None };
                items.push(item(c, ctx, ordered, seq));
            }
            // A list nested straight in a list belongs to the item before it.
            Some(t @ ("ul" | "ol")) => {
                let mut kids = vec![];
                list(c, ctx, &mut kids, t == "ol");
                match items.last_mut() {
                    Some(last) => last.children.extend(kids),
                    None => items.extend(kids),
                }
            }
            Some(_) => {
                let mut kids = vec![];
                container(c, ctx, &mut kids);
                items.extend(kids);
            }
            None => {}
        }
    }
    out.extend(items);
}

/// One `<li>`: its first paragraph is the item's text, the rest children.
fn item(li: &Handle, ctx: &Ctx, ordered: bool, seq: Option<u32>) -> Block {
    let kind = match checkbox(li) {
        Some(done) => BlockKind::Todo { done },
        None if ordered => BlockKind::Ordered { seq: attr(li, "value").and_then(|v| v.trim().parse().ok()).or(seq) },
        None => BlockKind::Bullet,
    };
    let mut kids = vec![];
    container(li, ctx, &mut kids);
    let text = match kids.first() {
        Some(b) if matches!(b.kind, BlockKind::Text) && b.children.is_empty() => kids.remove(0).text,
        _ => RichText::default(),
    };
    Block::new(kind, text).with_children(kids)
}

/// `Some(checked)` when the item carries a checkbox of its own (GFM task lists).
fn checkbox(li: &Handle) -> Option<bool> {
    // `<li data-list="done">` (checked) / `"check"` (inferred, unchecked).
    match attr(li, "data-list").as_deref() {
        Some("done") => return Some(true),
        Some("check" | "undone" | "todo") => return Some(false),
        _ => {}
    }
    fn walk(n: &Handle) -> Option<bool> {
        for c in n.children.borrow().iter() {
            match tag(c).as_deref() {
                Some("ul" | "ol") => {}
                Some("input") if attr(c, "type").is_some_and(|t| t.eq_ignore_ascii_case("checkbox")) => {
                    return Some(attr(c, "checked").is_some());
                }
                Some(_) => {
                    if let Some(v) = walk(c) {
                        return Some(v);
                    }
                }
                None => {}
            }
        }
        None
    }
    walk(li)
}

fn raw_text(n: &Handle, out: &mut String) {
    match &n.data {
        NodeData::Text { contents } => out.push_str(&contents.borrow().replace('\u{a0}', " ")),
        NodeData::Element { .. } => match tag(n).as_deref() {
            Some("br") => out.push('\n'),
            Some(t) if SKIP.contains(&t) => {}
            Some(t) => {
                let block = matches!(t, "div" | "p" | "li" | "tr");
                if block && !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                for c in n.children.borrow().iter() {
                    raw_text(c, out);
                }
            }
            None => {}
        },
        _ => {
            for c in n.children.borrow().iter() {
                raw_text(c, out);
            }
        }
    }
}

fn code(pre: &Handle) -> Block {
    let mut text = String::new();
    raw_text(pre, &mut text);
    let text = text.replace("\r\n", "\n");
    let text = text.strip_suffix('\n').unwrap_or(&text).to_string();
    let lang = code_lang(pre).map_or(crate::lang::from_token(""), |l| crate::lang::resolve(&l).to_string());
    Block::new(BlockKind::Code { lang, caption: None, wrap: false, show_code: false }, RichText::plain(text))
}

/// Language from `language-x` / `lang-x` / `highlight-source-x` classes or a
/// `lang` attribute on the `<pre>`, its `<code>` or a wrapping element.
fn code_lang(pre: &Handle) -> Option<String> {
    let mut nodes = vec![pre.clone()];
    nodes.extend(pre.children.borrow().iter().filter(|c| tag(c).as_deref() == Some("code")).cloned());
    if let Some(p) = pre.parent.take() {
        if let Some(p) = p.upgrade() {
            nodes.push(p);
        }
        pre.parent.set(Some(p));
    }
    for n in &nodes {
        for key in ["data-lark-language", "data-lang", "data-language"] {
            if let Some(v) = attr(n, key).filter(|v| !v.trim().is_empty()) {
                return Some(v);
            }
        }
        let classes = attr(n, "class").unwrap_or_default();
        let classes: Vec<&str> = classes.split_whitespace().collect();
        if classes.contains(&"hljs")
            && let Some(l) = classes.iter().find(|c| **c != "hljs" && !c.starts_with("hljs-"))
        {
            return Some(l.to_string());
        }
        for c in classes {
            for p in ["language-", "lang-", "highlight-source-", "data-lark-language-"] {
                if let Some(l) = c.strip_prefix(p).filter(|l| !l.is_empty()) {
                    return Some(l.to_string());
                }
            }
        }
    }
    None
}

fn normalize_image_src(raw: &str, file: bool) -> Option<String> {
    let src = raw.trim().to_string();
    if src.is_empty() {
        return None;
    }
    let l = src.to_ascii_lowercase();
    if l.starts_with("http://") || l.starts_with("https://") || l.starts_with("data:image/")
        || file && (!src.contains(':') || src.starts_with("file://"))
    {
        Some(src)
    } else {
        let p = src.strip_prefix("file://")?;
        Some(percent_encoding::percent_decode_str(p).decode_utf8_lossy().into_owned())
    }
}

fn picture_dark_src(picture: &Handle, ctx: &Ctx) -> Option<String> {
    for ch in picture.children.borrow().iter() {
        if tag(ch).as_deref() != Some("source") {
            continue;
        }
        let media = attr(ch, "media").unwrap_or_default().to_ascii_lowercase();
        if !media.contains("prefers-color-scheme") || !media.contains("dark") {
            continue;
        }
        let Some(srcset) = attr(ch, "srcset") else {
            continue;
        };
        let Some(candidate) = srcset.split(',').next().and_then(|s| s.split_whitespace().next()) else {
            continue;
        };
        if let Some(src) = normalize_image_src(candidate, ctx.file) {
            return Some(src);
        }
    }
    None
}

fn image(n: &Handle, ctx: &Ctx) -> Option<Block> {
    let src = normalize_image_src(&attr(n, "src")?, ctx.file)?;
    let width = ctx.file.then(|| width_px(n)).flatten();
    let height = ctx.file.then(|| attr(n, "height")?.trim().trim_end_matches("px").parse::<f32>().ok().filter(|h| h.is_finite() && *h > 0.)).flatten();
    let caption = if ctx.alt { attr(n, "alt").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) } else { None };
    let mut b = Block::new(
        BlockKind::Image { src_kind: "src".into(), src, width, height, caption, link: ctx.marks.link.clone(), crop: None },
        RichText::default(),
    );
    b.align = ctx.align.unwrap_or(Align::Center);
    Some(b)
}

fn width_px(n: &Handle) -> Option<f32> {
    let st = style(n);
    let v = st.iter().find(|(k, _)| k == "width").map(|(_, v)| v.clone()).or_else(|| attr(n, "width"))?;
    let v = v.trim();
    v.strip_suffix("px").unwrap_or(v).trim().parse::<f32>().ok().filter(|w| w.is_finite() && *w > 0.)
}

/// Column widths from `<col>`s, else the first row's single-column cells.
fn col_widths(table: &Handle, trs: &[(Handle, bool)], ncols: usize) -> Vec<f32> {
    let mut w: Vec<Option<f32>> = vec![None; ncols];
    let mut cols = vec![];
    for c in table.children.borrow().iter() {
        match tag(c).as_deref() {
            Some("colgroup") => cols.extend(c.children.borrow().iter().filter(|x| tag(x).as_deref() == Some("col")).cloned()),
            Some("col") => cols.push(c.clone()),
            _ => {}
        }
    }
    let mut i = 0;
    for col in &cols {
        let span: usize = attr(col, "span").and_then(|s| s.parse().ok()).unwrap_or(1);
        for _ in 0..span {
            if let Some(x) = w.get_mut(i) {
                *x = width_px(col);
            }
            i += 1;
        }
    }
    if let Some((tr, _)) = trs.first() {
        let mut c = 0;
        for td in tr.children.borrow().iter().filter(|x| matches!(tag(x).as_deref(), Some("td" | "th"))) {
            let span: usize = attr(td, "colspan").and_then(|s| s.trim().parse().ok()).unwrap_or(1).max(1);
            if span == 1
                && let Some(x) = w.get_mut(c)
                && x.is_none()
            {
                *x = width_px(td);
            }
            c += span;
        }
    }
    w.into_iter().map(|x| x.map_or(Table::DEFAULT_WIDTH, |x| x.round().max(Table::MIN_WIDTH))).collect()
}

fn table(n: &Handle, ctx: &Ctx) -> Option<Block> {
    fn rows_of(n: &Handle, out: &mut Vec<(Handle, bool)>, head: bool) {
        for c in n.children.borrow().iter() {
            match tag(c).as_deref() {
                Some("thead") => rows_of(c, out, true),
                Some("tbody" | "tfoot") => rows_of(c, out, head),
                Some("tr") => out.push((c.clone(), head)),
                _ => {}
            }
        }
    }
    let mut trs = vec![];
    rows_of(n, &mut trs, false);
    let mut rows: Vec<Vec<TableCell>> = vec![];
    let mut taken: Vec<Vec<bool>> = vec![];
    let mut all_th = vec![];
    for (r, (tr, _)) in trs.iter().enumerate() {
        if rows.len() <= r {
            rows.resize_with(r + 1, Vec::new);
            taken.resize_with(r + 1, Vec::new);
        }
        let mut c = 0;
        let mut th = true;
        for td in tr.children.borrow().iter() {
            let t = tag(td).unwrap_or_default();
            if t != "td" && t != "th" {
                continue;
            }
            th &= t == "th";
            while taken[r].get(c).copied().unwrap_or(false) {
                c += 1;
            }
            let colspan: usize = attr(td, "colspan").and_then(|v| v.trim().parse().ok()).unwrap_or(1).clamp(1, 64);
            let rowspan: usize = attr(td, "rowspan").and_then(|v| v.trim().parse().ok()).unwrap_or(1).clamp(1, trs.len() - r);
            for rr in r..r + rowspan {
                if rows.len() <= rr {
                    rows.resize_with(rr + 1, Vec::new);
                    taken.resize_with(rr + 1, Vec::new);
                }
                if taken[rr].len() < c + colspan {
                    taken[rr].resize(c + colspan, false);
                }
                if rows[rr].len() < c + colspan {
                    rows[rr].resize_with(c + colspan, TableCell::covered);
                }
                for cc in c..c + colspan {
                    taken[rr][cc] = true;
                }
            }
            let mut blocks = vec![];
            container(td, &Ctx { align: align_of(td, &style(td)).or(ctx.align), ..Ctx::default() }, &mut blocks);
            // Cells hold no nested tables.
            blocks.retain(|b| !matches!(b.kind, BlockKind::Table(_)));
            if blocks.is_empty() {
                blocks.push(Block::text(""));
            }
            rows[r][c] = TableCell { blocks, colspan: colspan as u32, rowspan: rowspan as u32, ..TableCell::empty() };
            c += colspan;
        }
        all_th.push(th && c > 0);
    }
    let ncols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if ncols == 0 {
        return None;
    }
    for (r, row) in rows.iter_mut().enumerate() {
        row.resize_with(ncols, TableCell::covered);
        for (c, cell) in row.iter_mut().enumerate() {
            if cell.is_covered() && !taken[r].get(c).copied().unwrap_or(false) {
                *cell = TableCell::empty();
            }
        }
    }
    let head = trs.iter().take_while(|(_, h)| *h).count();
    let header_rows = if head > 0 { head } else { usize::from(all_th.first().copied().unwrap_or(false)) };
    let mut t = Table { col_widths: col_widths(n, &trs, ncols), header_rows, header_col: false, caption: None, rows };
    t.repair();
    Some(Block::new(BlockKind::Table(t), RichText::default()))
}

// ---- Markdown (plain-text paste, behavior-spec §2.5)

/// Parses Markdown into blocks with the same rules as the live shortcuts plus
/// fences, nesting by indentation, pipe tables, images and links.
pub fn markdown_to_blocks(text: &str, off: Off) -> Vec<Block> {
    let text = normalize_markdown_lines(text);
    let lines = markdown_lines(&text);
    let _file = FileRules::set(off.file);
    md_blocks(&lines, off, None)
}

thread_local! { static FILE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// While a whole file is read (`Off::file`), its own rules: `~x~` is the text
/// itself (Obsidian, Typora and GitHub never read it as an underline, which a
/// paste from Feishu means by it). Restores the previous setting when dropped.
struct FileRules(bool);
impl FileRules {
    fn set(on: bool) -> Self { FileRules(FILE.with(|f| f.replace(on))) }
}
impl Drop for FileRules { fn drop(&mut self) { FILE.with(|f| f.set(self.0)) } }

/// `markdown_to_blocks`, and the lines (`[start, end)` of `text` split at
/// `\n`, CRs removed) each top-level block was read from.
pub fn markdown_to_blocks_with_lines(text: &str, off: Off) -> (Vec<Block>, Vec<(usize, usize)>) {
    let text = normalize_markdown_lines(text);
    let lines = markdown_lines(&text);
    let mut spans = vec![];
    let _file = FileRules::set(off.file);
    let blocks = md_blocks(&lines, off, Some(&mut spans));
    (blocks, spans)
}

/// Inline rules only (pasting into a non-empty block): one block per line,
/// except a display equation, which becomes its own block.
pub fn markdown_inline_lines(text: &str) -> Vec<Block> {
    let text = normalize_markdown_lines(text);
    let lines = markdown_lines(&text);
    let mut out = vec![];
    let mut i = 0;
    while i < lines.len() {
        if let Some((b, n)) = display_math(&lines[i..]) {
            if i == 0 {
                out.push(Block::text(""));
            }
            out.push(b);
            i += n;
        } else {
            out.push(Block::new(BlockKind::Text, md_inline(&tabs(lines[i]))));
            i += 1;
        }
    }
    out
}

fn normalize_markdown_lines(text: &str) -> std::borrow::Cow<'_, str> {
    if text.contains('\r') { text.replace("\r\n", "\n").replace('\r', "\n").into() } else { text.into() }
}

fn markdown_lines(text: &str) -> Vec<&str> {
    text.trim_end_matches('\n').split('\n').collect()
}

pub fn has_math(text: &str) -> bool {
    let text = normalize_markdown_lines(text);
    let lines = markdown_lines(&text);
    let mut in_fence = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some((open, n)) = in_fence {
            if closes_fence(line, open, n) {
                in_fence = None;
            }
            continue;
        }
        if let Some((open, n, _)) = fence(line) {
            in_fence = Some((open, n));
            continue;
        }
        let math = (line.trim_start().starts_with("$$") && display_math(&lines[i..]).is_some())
            || md_inline(&tabs(line)).runs.iter().any(|r| r.marks.inline.is_some());
        if math {
            return true;
        }
    }
    false
}

/// Runs of tabs become one space.
fn tabs(s: &str) -> String {
    if !s.contains('\t') { return s.to_string() }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c != '\t' {
            out.push(c);
        } else if !out.ends_with('\t') {
            out.push('\t');
        }
    }
    out.replace('\t', " ")
}

/// Rules switched off by the paste target (a list item doesn't re-detect its
/// own kind, a quote no quotes, a callout no code or dividers).
#[derive(Clone, Copy, Default)]
pub struct Off {
    pub bullet: bool,
    pub ordered: bool,
    pub todo: bool,
    pub quote: bool,
    pub quote_depth: u8,
    pub code_divider: bool,
    /// Importing a whole file: blank lines only separate blocks, and a line
    /// holding just `![alt](src)` is an image.
    pub file: bool,
    /// A Markdown file edited as itself: an image keeps its alt text (as its caption).
    pub alt: bool,
}

/// Opening `<details ...>` tag: returns `(is_open, remainder_after_open_tag)` if `line` opens one.
fn details_open_tag(line: &str) -> Option<(bool, &str)> {
    let t = line.trim_start();
    if !t.as_bytes().get(..8).is_some_and(|b| b.eq_ignore_ascii_case(b"<details")) { return None; }
    let next = *t.as_bytes().get(8)?;
    if next != b'>' && !next.is_ascii_whitespace() && next != b'/' { return None; }
    let close = t.find('>')?;
    let attrs = &t[8..close];
    let is_open = attrs.split(|c: char| c.is_ascii_whitespace() || c == '=').any(|w| w.eq_ignore_ascii_case("open"));
    Some((is_open, &t[close + 1..]))
}

fn contains_ci(haystack: &str, needle: &str) -> Option<usize> {
    haystack.to_ascii_lowercase().find(needle)
}

/// Multi-line `<details>…</details>` block (may contain blank lines and Markdown inside):
/// becomes a foldable text block with `<summary>` as header (`folded = !open`) and inner
/// content parsed as Markdown/HTML children.
fn parse_details(lines: &[&str], off: Off) -> Option<(Block, usize)> {
    let (is_open, first_rest) = details_open_tag(lines.first()?)?;
    let mut depth = 1usize;
    let mut end = None;
    let mut last_before = "";
    if let Some(pos) = contains_ci(first_rest, "</details>") {
        end = Some(0);
        last_before = &first_rest[..pos];
    } else {
        for (idx, line) in lines.iter().enumerate().skip(1) {
            if details_open_tag(line).is_some() { depth += 1; }
            if let Some(pos) = contains_ci(line, "</details>") {
                depth -= 1;
                if depth == 0 {
                    end = Some(idx);
                    last_before = &line[..pos];
                    break;
                }
            }
        }
    }
    let end = end?;
    let mut inner: Vec<&str> = vec![];
    if end == 0 {
        if !last_before.trim().is_empty() { inner.push(last_before); }
    } else {
        if !first_rest.trim().is_empty() { inner.push(first_rest); }
        inner.extend_from_slice(&lines[1..end]);
        if !last_before.trim().is_empty() { inner.push(last_before); }
    }
    let mut summary = RichText::plain("Details");
    let mut body_start = 0usize;
    while body_start < inner.len() && inner[body_start].trim().is_empty() { body_start += 1; }
    let mut body_lines: Vec<&str> = inner[body_start..].to_vec();
    if let Some(&first) = body_lines.first()
        && let Some(s_pos) = contains_ci(first, "<summary")
        && let Some(gt_rel) = first[s_pos..].find('>')
    {
        let after_open = &first[s_pos + gt_rel + 1..];
        let mut sum_html = String::new();
        let mut consumed = 0usize;
        if let Some(e_pos) = contains_ci(after_open, "</summary>") {
            sum_html.push_str(&after_open[..e_pos]);
            let rest = &after_open[e_pos + 10..];
            consumed = 1;
            body_lines.remove(0);
            if !rest.trim().is_empty() { body_lines.insert(0, rest); }
        } else {
            sum_html.push_str(after_open);
            let mut tail: Option<&str> = None;
            for (k, &line) in body_lines.iter().enumerate().skip(1) {
                sum_html.push('\n');
                if let Some(e_pos) = contains_ci(line, "</summary>") {
                    sum_html.push_str(&line[..e_pos]);
                    tail = Some(&line[e_pos + 10..]);
                    consumed = k + 1;
                    break;
                }
                sum_html.push_str(line);
            }
            if consumed > 0 {
                body_lines.drain(..consumed);
                if let Some(rest) = tail.filter(|r| !r.trim().is_empty()) {
                    body_lines.insert(0, rest);
                }
            }
        }
        if consumed > 0 {
            let parsed_sum = read_html(&sum_html, off);
            if let Some(first_b) = parsed_sum.into_iter().find(|b| !b.text.is_empty()) {
                summary = first_b.text;
            }
        }
    }
    while body_lines.first().is_some_and(|l| l.trim().is_empty()) { body_lines.remove(0); }
    while body_lines.last().is_some_and(|l| l.trim().is_empty()) { body_lines.pop(); }
    let min_ind = body_lines.iter().filter(|l| !l.trim().is_empty()).map(|l| indent_of(l)).min().unwrap_or(0);
    let dedented: Vec<&str> = body_lines.iter().map(|l| dedent(l, min_ind)).collect();
    let kids = if dedented.is_empty() { vec![] } else { md_blocks(&dedented, off, None) };
    let mut b = Block::new(BlockKind::Text, summary).with_children(kids);
    b.folded = !is_open && !b.children.is_empty();
    Some((b, end + 1))
}

fn indent_of(line: &str) -> usize {
    let mut n = 0;
    for c in line.chars() {
        match c {
            ' ' => n += 1,
            '\t' => n += 4 - n % 4,
            _ => break,
        }
    }
    n
}

/// `line` without its first `n` columns of indentation.
fn dedent(line: &str, n: usize) -> &str {
    let mut col = 0;
    for (i, c) in line.char_indices() {
        if col >= n {
            return &line[i..];
        }
        match c {
            ' ' => col += 1,
            '\t' => col += 4 - col % 4,
            _ => return &line[i..],
        }
    }
    ""
}

enum Marker {
    Bullet,
    Ordered(u32),
}

/// A list item line: (marker, content column, content).
fn list_item(line: &str) -> Option<(Marker, usize, &str)> {
    let ind = indent_of(line);
    let rest = line.trim_start_matches([' ', '\t']);
    let skip = line.len() - rest.len();
    // Full-width as typed with a Chinese input method: `－ ` / `＊ ` bullets, `1．` like `1。`.
    let (marker, mlen, tight) = if let Some(c) = rest.chars().next().filter(|c| matches!(c, '-' | '*' | '+' | '－' | '＊')) {
        (Marker::Bullet, c.len_utf8(), false)
    } else {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 || digits > 9 {
            return None;
        }
        let tail = &rest[digits..];
        let d = tail.chars().next().filter(|c| matches!(c, '.' | ')' | '。' | '．'))?;
        // `1。有序` needs no space, but `2024。` or `3．14` starts no list.
        let next = tail[d.len_utf8()..].chars().next();
        let tight = matches!(d, '。' | '．') && digits <= 2 && next.is_some_and(|c| !c.is_whitespace() && !c.is_ascii_digit());
        (Marker::Ordered(rest[..digits].parse().ok()?), digits + d.len_utf8(), tight)
    };
    let after = &rest[mlen..];
    let content = if tight { after } else { after.strip_prefix([' ', '\t'])? };
    // `***` / `- - -` style rules are dividers, not items.
    if divider(rest) {
        return None;
    }
    let _ = skip;
    Some((marker, ind + mlen + usize::from(!tight), content))
}

/// `---`, `***` or `___`, or four or five `-`, spaces anywhere. Asked of every line, so it
/// looks without building a string.
fn divider(line: &str) -> bool {
    let mut chars = line.trim().chars().filter(|c| *c != ' ');
    let Some(first) = chars.next() else { return false };
    if !matches!(first, '-' | '*' | '_') { return false }
    let mut n = 1;
    for c in chars {
        if c != first || n == 5 { return false }
        n += 1;
    }
    n == 3 || (first == '-' && n > 3)
}

fn fence(line: &str) -> Option<(char, usize, &str)> {
    let t = line.trim_start();
    let c = t.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let n = t.chars().take_while(|&x| x == c).count();
    (n >= 3).then(|| (c, n, t[n..].trim()))
}

fn closes_fence(line: &str, marker: char, width: usize) -> bool {
    fence(line).is_some_and(|(c, n, rest)| c == marker && n >= width && rest.is_empty())
}

fn display_math(lines: &[&str]) -> Option<(Block, usize)> {
    let first = lines.first()?.trim();
    if !first.starts_with("$$") {
        return None;
    }
    let single = first.len() > 4 && first.ends_with("$$");
    let (mut src, end) = if single {
        (first[2..first.len() - 2].to_string(), 1)
    } else {
        let first = first[2..].to_string();
        let end = lines.iter().skip(1).position(|l| {
            let l = l.trim();
            l == "$$" || (l.len() > 4 && l.ends_with("$$"))
        })? + 1;
        let mut parts = vec![first];
        parts.extend(lines[1..end].iter().map(|l| tabs(l)));
        let closing = lines[end - 1].trim();
        let last = if closing == "$$" { String::new() } else { closing.strip_suffix("$$").unwrap_or(closing).to_string() };
        *parts.last_mut().unwrap() = last;
        (parts.join("\n"), end + 1)
    };
    src = markdown_equation_source(src.trim());
    if src.is_empty() {
        return None;
    }
    let mut text = RichText::default();
    text.push(crate::editor::core::EQUATION, Marks { inline: Some(crate::docxml::to_inline(InlineKind::Equation(src.to_string()))), ..Marks::default() });
    let mut b = Block::new(BlockKind::Text, text);
    b.align = Align::Center;
    Some((b, end))
}

fn todo_prefix(s: &str) -> Option<(bool, &str)> {
    for (p, done) in [("[ ] ", false), ("[] ", false), ("【】 ", false), ("[x] ", true), ("[X] ", true), ("【x】 ", true)] {
        if let Some(r) = s.strip_prefix(p) {
            return Some((done, r));
        }
    }
    None
}

fn md_blocks(lines: &[&str], off: Off, mut spans: Option<&mut Vec<(usize, usize)>>) -> Vec<Block> {
    let mut out: Vec<Block> = vec![];
    let needs_parser = off.file
        && lines.iter().any(|line| {
            line.contains(['<', '[', '='])
                || line.trim() == "---"
                || line.starts_with("    ")
                || line.starts_with('\t')
                || line.trim_start().strip_prefix(':').is_some_and(|r| r.starts_with([' ', '\t']))
        })
        || !off.code_divider && lines.iter().any(|line| fence(line).is_some())
        || lines.iter().any(|line| line.contains('|'));
    let mut parsed = if needs_parser { commonmark_spans(lines, off).into_iter().peekable() } else { Vec::new().into_iter().peekable() };
    let mut i = 0;
    // Ordered items continue the previous item's numbering.
    let mut last_list = false;
    // Every block made by one fragment shares its original line range.
    let mut mark = (0, 0);
    loop {
        if let Some(s) = spans.as_deref_mut() { s.resize(out.len(), (mark.1, i.min(lines.len()))); }
        mark = (out.len(), i);
        if i >= lines.len() { break; }
        if off.file && let Some((b, n)) = parse_details(&lines[i..], off) {
            out.push(b);
            i += n;
            last_list = false;
            continue;
        }
        while parsed.peek().is_some_and(|(start, _, _)| *start < i) { parsed.next(); }
        if parsed.peek().is_some_and(|(start, _, _)| *start == i) {
            let (_, end, blocks) = parsed.next().unwrap();
            out.extend(blocks);
            i = end;
            last_list = false;
            continue;
        }
        let line = lines[i];
        // Blank lines are empty paragraphs (none before the first block).
        if line.trim().is_empty() {
            if !out.is_empty() && !off.file {
                out.push(Block::text(""));
            }
            last_list = false;
            i += 1;
            continue;
        }
        let ind = indent_of(line);
        let body = line.trim();
        // An empty paragraph, as Markdown files are written (`markdown::BLANK`).
        if body == crate::markdown::BLANK {
            out.push(Block::text(""));
            last_list = false;
            i += 1;
            continue;
        }
        if let Some((b, n)) = display_math(&lines[i..]) {
            out.push(b);
            i += n;
            last_list = false;
            continue;
        }
        // Fenced code (closed or running to the end).
        if let Some((fc, n, info)) = fence(line).filter(|_| !off.code_divider) {
            let mut code = vec![];
            let mut j = i + 1;
            while j < lines.len() {
                if closes_fence(lines[j], fc, n) {
                    break;
                }
                code.push(dedent(lines[j], ind));
                j += 1;
            }
            // A file's fence keeps its label as written when it names no language we know
            // (`dataview`, `query`, a plugin's): guessing one would rewrite it on the next save.
            let word = info.split_whitespace().next().unwrap_or("");
            let lang = if off.file { crate::lang::from_token(word) } else { crate::lang::resolve(word).to_string() };
            out.push(Block::new(BlockKind::Code { lang, caption: None, wrap: false, show_code: false }, RichText::plain(code.join("\n"))));
            i = j + 1;
            last_list = false;
            continue;
        }
        if let Some((marker, col, content)) = list_item(line).filter(|(m, _, c)| {
            let todo = todo_prefix(c).is_some();
            !(todo && off.todo || !todo && matches!(m, Marker::Bullet) && off.bullet || !todo && matches!(m, Marker::Ordered(_)) && off.ordered)
        }) {
            // The item's own lines: anything indented past its marker.
            let mut j = i + 1;
            let mut sub: Vec<&str> = vec![];
            while j < lines.len() {
                let l = lines[j];
                if l.trim().is_empty() {
                    // A blank line ends the item unless indented content follows.
                    if lines.get(j + 1).is_some_and(|n| !n.trim().is_empty() && indent_of(n) > ind) {
                        j += 1;
                        continue;
                    }
                    break;
                }
                if indent_of(l) <= ind {
                    break;
                }
                sub.push(l);
                j += 1;
            }
            // Set back by the least indented of them, not the marker's width: a child written four
            // spaces in (as the writer does, and Obsidian under `- `) is not words starting with spaces.
            let base = sub.iter().filter(|l| !l.trim().is_empty()).map(|l| indent_of(l)).min().unwrap_or(col).min(col.max(4));
            let sub: Vec<&str> = sub.into_iter().map(|l| dedent(l, base)).collect();
            let (kind, text) = match todo_prefix(content) {
                Some((done, rest)) => (BlockKind::Todo { done }, rest),
                None => match marker {
                    Marker::Bullet => (BlockKind::Bullet, content),
                    Marker::Ordered(n) => {
                        let after = matches!(out.last().map(|b| &b.kind), Some(BlockKind::Ordered { .. }));
                        let cont = last_list && after;
                        // A list set apart from the one before it starts again, at 1 too: left
                        // to count on, it would go on from the other (`3.` written back).
                        (BlockKind::Ordered { seq: (!cont && (n != 1 || after)).then_some(n) }, content)
                    }
                },
            };
            out.push(Block::new(kind, md_inline(text.trim())).with_children(md_blocks(&sub, off, None)));
            last_list = true;
            i = j;
            continue;
        }
        last_list = false;
        if let Some((done, rest)) = todo_prefix(body).filter(|_| !off.todo) {
            out.push(Block::new(BlockKind::Todo { done }, md_inline(rest.trim())));
            i += 1;
            continue;
        }
        // `＃` as typed with a Chinese input method counts too.
        let hashes = body.chars().take_while(|&c| c == '#' || c == '＃').count();
        let hlen: usize = body.chars().take(hashes).map(char::len_utf8).sum();
        // A file's headings go to six levels, as anywhere Markdown is read: `####### x` is words there.
        if (1..=if off.file { 6 } else { 9 }).contains(&hashes) && body[hlen..].starts_with([' ', '\t']) {
            let t = body[hlen..].trim().trim_end_matches(['#', '＃']).trim_end();
            out.push(Block::new(BlockKind::Heading { level: hashes as u8, seq_auto: false }, md_inline(t)));
            i += 1;
            continue;
        }
        if divider(body) && !off.code_divider {
            out.push(Block::new(BlockKind::Divider, RichText::default()));
            i += 1;
            continue;
        }
        if quote_line(body).is_some() && !off.quote && off.quote_depth < 8 {
            let mut sub = vec![];
            while i < lines.len() {
                let Some(r) = quote_line(lines[i].trim()) else {
                    // In a file, a line going on from a quote's words without `>` is still the quote's (CommonMark's lazy line).
                    let l = lines[i];
                    let lazy = off.file && sub.last().is_some_and(|s: &&str| !s.trim().is_empty()) && !l.trim().is_empty() && list_item(l).is_none()
                        && fence(l).is_none() && !divider(l) && !l.trim_start().starts_with(['#', '|']) && indent_of(l) < 4;
                    if !lazy { break }
                    sub.push(l.trim());
                    i += 1;
                    continue;
                };
                sub.push(r);
                i += 1;
            }
            // In a Markdown file edited as itself too: the callout keeps its `[!type]` (`md`) to be written back.
            if let Some(b) = md_callout(&sub, off) { out.push(b); continue; }
            let kids = md_blocks(&sub, Off { quote_depth: off.quote_depth + 1, ..off }, None);
            if !kids.is_empty() {
                out.push(Block::new(BlockKind::Quote, RichText::default()).with_children(kids));
            }
            continue;
        }
        if let Some((t, n)) = pipe_table(&lines[i..]) {
            out.push(t);
            i += n;
            continue;
        }
        if off.file && let Some((a, src)) = image_line(body) {
            let (a, width) = alt_width(a);
            let alt = md_inline(a).text;
            let caption = (off.alt && !alt.is_empty()).then_some(alt);
            let mut b = Block::new(
                BlockKind::Image { src_kind: "src".into(), src: src.into(), width, height: None, caption, link: None, crop: None },
                RichText::default(),
            );
            b.align = crate::model::Align::Center;
            out.push(b);
            i += 1;
            continue;
        }
        // Leading spaces stay literal.
        out.push(Block::new(BlockKind::Text, md_inline(&tabs(line.trim_end()))));
        i += 1;
    }
    out
}

/// `![alt](src "title")` filling the whole line: its alt and src.
fn image_line(s: &str) -> Option<(&str, &str)> {
    let rest = s.strip_prefix("![")?;
    let (alt, tail) = rest.split_once("](")?;
    let inner = tail.strip_suffix(')')?;
    let src = inner.split_once([' ', '\t']).map_or(inner, |(a, _)| a);
    let src = src.trim_start_matches('<').trim_end_matches('>');
    (!src.is_empty() && !inner.contains(')')).then_some((alt, src))
}

/// Obsidian's `![alt|300](…)` / `![alt|300x200](…)`: the alt without its size, and the width.
pub fn alt_width(alt: &str) -> (&str, Option<f32>) {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let Some((a, size)) = alt.rsplit_once('|') else { return (alt, None) };
    let (w, h) = size.split_once('x').map_or((size, None), |(w, h)| (w, Some(h)));
    if !digits(w) || h.is_some_and(|h| !digits(h)) { return (alt, None) }
    (a.trim_end(), w.parse::<f32>().ok().filter(|w| *w > 0.))
}

/// `<img src="…" alt="…" width="…">` filling the whole line, as GitHub
/// READMEs and some editors write a picture: its alt, src and width in px
/// CommonMark supplies source ranges for HTML, indented code, Setext headings
/// and links and pictures that need the entire file's reference definitions.
fn commonmark_spans(lines: &[&str], off: Off) -> Vec<(usize, usize, Vec<Block>)> {
    use pulldown_cmark::{CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd, html};
    let source = lines.join("\n");
    let starts: Vec<_> = std::iter::once(0).chain(source.match_indices('\n').map(|(i, _)| i + 1)).collect();
    let line_start = |byte| starts.partition_point(|&start| start <= byte) - 1;
    let mut fragments = vec![];
    let row_seq = std::rc::Rc::new(std::cell::Cell::new(0));
    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_MATH | Options::ENABLE_WIKILINKS | Options::ENABLE_DEFINITION_LIST;
    let parser = Parser::new_ext(&source, options);
    let mut events = parser.into_offset_iter();
    while let Some((event, span)) = events.next() {
        match event {
            Event::Start(Tag::HtmlBlock) => {
                let start = line_start(span.start);
                if off.file && source[starts[start]..span.start].trim().is_empty() {
                    fragments.push((start, line_start(span.end - 1) + 1, read_html_with_seq(&source[span], off, row_seq.clone())));
                }
                for (event, _) in events.by_ref() {
                    if event == Event::End(TagEnd::HtmlBlock) { break; }
                }
            }
            Event::Start(Tag::CodeBlock(kind)) if !off.code_divider => {
                let start = line_start(span.start);
                let end = line_start(span.end - 1) + 1;
                let mut code = String::new();
                for (event, _) in events.by_ref() {
                    match event {
                        Event::End(TagEnd::CodeBlock) => break,
                        Event::Text(text) => code.push_str(&text),
                        _ => {}
                    }
                }
                if (off.file || matches!(kind, CodeBlockKind::Fenced(_)))
                    && source[starts[start]..span.start].trim().is_empty()
                {
                    let info = match kind {
                        CodeBlockKind::Indented => "",
                        CodeBlockKind::Fenced(ref info) => info.split_whitespace().next().unwrap_or(""),
                    };
                    let lang = if off.file { crate::lang::from_token(info) } else { crate::lang::resolve(info).to_string() };
                    let code = code.strip_suffix('\n').unwrap_or(&code);
                    let block = Block::new(BlockKind::Code { lang, caption: None, wrap: false, show_code: false }, RichText::plain(code));
                    fragments.push((start, end, vec![block]));
                }
            }
            Event::Start(Tag::Table(alignments)) => {
                let start = line_start(span.start);
                let end = line_start(span.end - 1) + 1;
                let aligns: Vec<Align> = alignments
                    .iter()
                    .map(|a| match a {
                        pulldown_cmark::Alignment::Center => Align::Center,
                        pulldown_cmark::Alignment::Right => Align::Right,
                        pulldown_cmark::Alignment::Left | pulldown_cmark::Alignment::None => Align::Left,
                    })
                    .collect();
                let ncols = aligns.len();
                let mut rows: Vec<Vec<TableCell>> = vec![];
                let mut row: Vec<TableCell> = vec![];
                for (event, range) in events.by_ref() {
                    match event {
                        Event::End(TagEnd::Table) => break,
                        Event::Start(Tag::TableHead | Tag::TableRow) => row.clear(),
                        Event::End(TagEnd::TableHead | TagEnd::TableRow) if !row.is_empty() => {
                            rows.push(std::mem::take(&mut row));
                        }
                        Event::Start(Tag::TableCell) => {
                            let col = row.len();
                            let raw = source[range].trim();
                            let cell_text = if raw.contains("\\|") {
                                std::borrow::Cow::Owned(raw.replace("\\|", "|"))
                            } else {
                                std::borrow::Cow::Borrowed(raw)
                            };
                            let mut b = Block::new(BlockKind::Text, md_inline(&cell_text));
                            b.align = aligns.get(col).copied().unwrap_or(Align::Left);
                            row.push(TableCell { blocks: vec![b], ..TableCell::empty() });
                        }
                        _ => {}
                    }
                }
                if ncols > 0
                    && !rows.is_empty()
                    && source[starts[start]..span.start].trim().is_empty()
                    && lines[start..end].iter().all(|l| l.contains('|'))
                {
                    let col_widths = pipe_table_widths(&rows, ncols);
                    let mut t = Table { col_widths, header_rows: 1, header_col: false, caption: None, rows };
                    t.repair();
                    fragments.push((start, end, vec![Block::new(BlockKind::Table(t), RichText::default())]));
                }
            }
            Event::Start(Tag::DefinitionList) if off.file => {
                let start = line_start(span.start);
                let end = line_start(span.end.saturating_sub(1)) + 1;
                let top = source[starts[start]..span.start].trim().is_empty();
                let mut depth = 1usize;
                let mut title_depth = 0usize;
                let mut wiki_image = false;
                let mut rendered = vec![Event::Start(Tag::DefinitionList)];
                for (mut event, range) in events.by_ref() {
                    match &event {
                        Event::Start(Tag::DefinitionList) => depth += 1,
                        Event::End(TagEnd::DefinitionList) => {
                            depth -= 1;
                            if depth == 0 { break; }
                        }
                        Event::Start(Tag::DefinitionListTitle) => title_depth += 1,
                        Event::End(TagEnd::DefinitionListTitle) => title_depth = title_depth.saturating_sub(1),
                        _ => {}
                    }
                    if wiki_image {
                        if event == Event::End(TagEnd::Image) { wiki_image = false; }
                        continue;
                    }
                    let raw = &source[range];
                    match &mut event {
                        Event::SoftBreak if title_depth > 0 => event = Event::HardBreak,
                        Event::Start(Tag::Link { link_type: LinkType::WikiLink { .. }, .. }) => {
                            if let Some(inside) = raw.strip_prefix("[[").and_then(|s| s.strip_suffix("]]")) {
                                event = Event::InlineHtml(format!("<a href=\"quiet-wiki:{}\">", crate::clip_html::esc(inside)).into());
                            }
                        }
                        Event::InlineMath(math) | Event::DisplayMath(math) => {
                            let currency = raw.starts_with('$') && !raw.starts_with("$$") && numeric_currency(math);
                            event = if currency { Event::Text(raw.into()) } else {
                                Event::InlineHtml(format!("<span data-quiet-math=\"{}\"></span>", crate::clip_html::esc(math)).into())
                            };
                        }
                        Event::FootnoteReference(id) => {
                            event = Event::InlineHtml(format!("<span data-quiet-footnote=\"{}\"></span>", crate::clip_html::esc(id)).into());
                        }
                        Event::Start(Tag::Image { link_type: LinkType::WikiLink { .. }, .. }) => {
                            wiki_image = true;
                            event = Event::Text(raw.into());
                        }
                        _ => {}
                    }
                    rendered.push(event);
                }
                if top {
                    rendered.push(Event::End(TagEnd::DefinitionList));
                    let mut fragment = String::new();
                    html::push_html(&mut fragment, rendered.into_iter());
                    fragments.push((start, end, read_html_with_seq(&fragment, off, row_seq.clone())));
                }
            }
            Event::Start(tag @ (Tag::Paragraph | Tag::Heading { .. })) if off.file => {
                let start = line_start(span.start);
                let end = line_start(span.end - 1) + 1;
                let top = source[starts[start]..span.start].trim().is_empty();
                let closing = tag.to_end();
                let setext = matches!(tag, Tag::Heading { .. }) && !source[span.clone()].trim_start().starts_with('#');
                let mut needs_events = setext;
                let mut linked_image = false;
                let mut wiki_image = false;
                let mut link = false;
                let mut rendered = vec![Event::Start(tag)];
                for (mut event, range) in events.by_ref() {
                    if event == Event::End(closing) { break; }
                    if wiki_image {
                        if event == Event::End(TagEnd::Image) { wiki_image = false; }
                        continue;
                    }
                    let raw = &source[range];
                    match &mut event {
                        Event::InlineHtml(html) => needs_events |= !["<br>", "<br/>", "<br />", "<u>", "</u>"].iter().any(|t| html.eq_ignore_ascii_case(t)),
                        Event::Start(Tag::Link { link_type, .. }) => {
                            link = true;
                            if matches!(link_type, LinkType::WikiLink { .. }) {
                                if let Some(inside) = raw.strip_prefix("[[").and_then(|s| s.strip_suffix("]]")) {
                                    event = Event::InlineHtml(format!("<a href=\"quiet-wiki:{}\">", crate::clip_html::esc(inside)).into());
                                }
                            } else { needs_events |= !matches!(link_type, LinkType::Inline); }
                        }
                        Event::InlineMath(math) | Event::DisplayMath(math) => {
                            let currency = raw.starts_with('$') && !raw.starts_with("$$") && numeric_currency(math);
                            event = if currency { Event::Text(raw.into()) } else {
                                Event::InlineHtml(format!("<span data-quiet-math=\"{}\"></span>", crate::clip_html::esc(math)).into())
                            };
                        }
                        Event::FootnoteReference(id) => {
                            event = Event::InlineHtml(format!("<span data-quiet-footnote=\"{}\"></span>", crate::clip_html::esc(id)).into());
                        }
                        Event::End(TagEnd::Link) => link = false,
                        Event::Start(Tag::Image { link_type: LinkType::WikiLink { .. }, .. }) => {
                            // The library resolves Obsidian embeds after parsing, with its vault paths and width rules.
                            wiki_image = true;
                            event = Event::Text(raw.into());
                        }
                        Event::Start(Tag::Image { link_type, .. }) => {
                            linked_image |= link;
                            needs_events |= !matches!(link_type, pulldown_cmark::LinkType::Inline);
                        }
                        _ => {}
                    }
                    rendered.push(event);
                }
                if top && (needs_events || linked_image) {
                    rendered.push(Event::End(closing));
                    let mut fragment = String::new();
                    html::push_html(&mut fragment, rendered.into_iter());
                    fragments.push((start, end, read_html_with_seq(&fragment, off, row_seq.clone())));
                }
            }
            _ => {}
        }
    }
    fragments
}

/// A quote that is really a callout: GitHub's / Obsidian's `[!NOTE] Title`
/// first line, or the `💡 text` our own Markdown export writes. Unknown
/// `[!TYPE]`s still become a callout, with 💡. The type as written and its
/// folding sign (`+` / `-`) are kept (`md`), the title is a bold first paragraph.
fn md_callout(lines: &[&str], off: Off) -> Option<Block> {
    let first = lines.first()?.trim_start();
    let (emoji, hue, title, rest, md) = if let Some(r) = first.strip_prefix("[!") {
        let (ty, after) = r.split_once(']')?;
        // Ending in `-` it could not be told from a folding sign when written back.
        if ty.is_empty() || ty.ends_with('-') || !ty.chars().all(|c| c.is_ascii_alphabetic() || c == '-') { return None; }
        let (emoji, hue) = match ty.to_ascii_lowercase().as_str() {
            "note" | "info" | "todo" => ("ℹ️", "blue"),
            "abstract" | "summary" | "tldr" | "example" => ("📝", "purple"),
            "tip" | "hint" => ("💡", "green"),
            "success" | "check" | "done" => ("✅", "green"),
            "important" => ("❗", "purple"),
            "question" | "help" | "faq" => ("❓", "yellow"),
            "warning" | "attention" => ("⚠️", "yellow"),
            "caution" | "danger" | "error" | "failure" | "fail" | "missing" | "bug" => ("🚫", "red"),
            "quote" | "cite" => ("💬", "gray"),
            _ => ("💡", "orange"),
        };
        let fold = after.chars().next().filter(|c| matches!(c, '+' | '-'));
        let title = after[fold.map_or(0, char::len_utf8)..].trim();
        (emoji.to_string(), hue, (!title.is_empty()).then(|| title.to_string()), lines[1..].to_vec(), Some(format!("{ty}{}", fold.map(String::from).unwrap_or_default())))
    } else {
        // Our export: `> 💡 body`, first line only. Colours aren't exported: a new callout's.
        let (e, body) = first.split_once(' ')?;
        if !crate::emoji::is_emoji(e) { return None; }
        let mut rest = lines.to_vec();
        rest[0] = body;
        (e.to_string(), "orange", None, rest, None)
    };
    let mut kids = md_blocks(&rest, Off { quote_depth: off.quote_depth + 1, ..off }, None);
    if let Some(t) = title {
        let mut t = md_inline(&t);
        let n = t.len();
        t.update_marks(0..n, |m| m.bold = true);
        kids.insert(0, Block::new(BlockKind::Text, t));
    }
    if kids.is_empty() { kids.push(Block::text("")); }
    let kind = BlockKind::Callout { emoji, bg: Some(ColorName(format!("light-{hue}"))), border: Some(ColorName(hue.into())), text_color: None, md };
    Some(Block::new(kind, RichText::default()).with_children(kids))
}

fn quote_line(s: &str) -> Option<&str> {
    if s == ">" {
        return Some("");
    }
    if let Some(r) = s.strip_prefix(['>', '\u{ff1e}']) {
        return Some(r.strip_prefix(' ').unwrap_or(r));
    }
    s.strip_prefix("》 ")
}

fn table_cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix(['|', '\u{ff5c}']).unwrap_or(t);
    let t = t.strip_suffix(['|', '\u{ff5c}']).filter(|x| !x.ends_with('\\')).unwrap_or(t);
    let mut cells = vec![];
    let mut cur = String::new();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') || chars.peek() == Some(&'\u{ff5c}') => {
                cur.push('|');
                chars.next();
            }
            '|' | '\u{ff5c}' => cells.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(c),
        }
    }
    cells.push(cur.trim().to_string());
    cells
}

/// GFM pipe table at the start of `lines`: (table, lines used).
fn pipe_table(lines: &[&str]) -> Option<(Block, usize)> {
    let head = lines.first()?;
    let sep = lines.get(1)?;
    if !head.contains(['|', '\u{ff5c}']) {
        return None;
    }
    let seps = table_cells(sep);
    let ok = |c: &String| {
        let c = c.trim_matches([':', '\u{ff1a}']);
        !c.is_empty() && c.chars().all(|x| x == '-' || x == '\u{ff0d}')
    };
    if !seps.iter().all(ok) || !sep.contains(['-', '\u{ff0d}']) {
        return None;
    }
    let header = table_cells(head);
    let ncols = header.len();
    if ncols != seps.len() {
        return None;
    }
    let aligns: Vec<Align> = seps
        .iter()
        .map(|c| match (c.starts_with([':', '\u{ff1a}']), c.ends_with([':', '\u{ff1a}'])) {
            (true, true) => Align::Center,
            (false, true) => Align::Right,
            _ => Align::Left,
        })
        .collect();
    let mut n = 2;
    let mut rows = vec![header];
    while let Some(l) = lines.get(n) {
        if l.trim().is_empty() || !l.contains(['|', '\u{ff5c}']) {
            break;
        }
        rows.push(table_cells(l));
        n += 1;
    }
    let rows: Vec<Vec<TableCell>> = rows
        .into_iter()
        .map(|r| {
            (0..ncols)
                .map(|c| {
                    let mut b = Block::new(BlockKind::Text, md_inline(r.get(c).map_or("", String::as_str)));
                    b.align = aligns[c];
                    TableCell { blocks: vec![b], ..TableCell::empty() }
                })
                .collect()
        })
        .collect();
    let col_widths = pipe_table_widths(&rows, ncols);
    let mut t = Table { col_widths, header_rows: 1, header_col: false, caption: None, rows };
    t.repair();
    Some((Block::new(BlockKind::Table(t), RichText::default()), n))
}

/// Initial Markdown widths; saved DocxXML widths and manual resizing stay intact.
pub(crate) fn pipe_table_widths(rows: &[Vec<TableCell>], ncols: usize) -> Vec<f32> {
    use unicode_width::UnicodeWidthStr;
    let mut widths = vec![Table::MIN_WIDTH; ncols];
    for row in rows {
        for (c, cell) in row.iter().enumerate() {
            for b in &cell.blocks {
                let text = b.text.plain_text();
                let units = text.lines().map(UnicodeWidthStr::width).max().unwrap_or(0);
                // Approximate body text plus cell padding; prose wraps at 480px.
                widths[c] = widths[c].max((units as f32 * 8. + 24.).clamp(Table::MIN_WIDTH, 480.));
            }
        }
    }
    // Fit an ordinary text column when possible. Wide tables still scroll,
    // with at least the default width per column available on average.
    let total: f32 = widths.iter().sum();
    let budget = 720f32.max(ncols as f32 * Table::DEFAULT_WIDTH);
    if total > budget {
        let min = ncols as f32 * Table::MIN_WIDTH;
        let scale = (budget - min) / (total - min);
        widths.iter_mut().for_each(|w| *w = (Table::MIN_WIDTH + (*w - Table::MIN_WIDTH) * scale).floor());
    }
    widths
}

fn is_boundary(c: Option<char>) -> bool {
    c.is_none_or(|c| c.is_whitespace() || "，。；：！？、）】》”’".contains(c))
}

fn math_boundary(c: Option<char>) -> bool {
    c.is_none_or(|c| c.is_whitespace() || c.is_ascii_punctuation() || "，。；：！？、（）【】《》“”‘’".contains(c))
}

pub fn markdown_equation_source(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < src.len() {
        if bytes[i] == b'\\' && bytes.get(i + 1) == Some(&b'\\') && bytes.get(i + 2).is_some_and(u8::is_ascii_alphabetic) {
            out.push('\\');
            i += 2;
        } else {
            let c = src[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

pub fn is_numeric_math(src: &str) -> bool {
    src.contains('\\') || src.contains('=') || src.contains('+') || src.contains('/') || src.contains("×") || src.contains("÷")
}

fn numeric_currency(src: &str) -> bool {
    src.starts_with(|c: char| c.is_ascii_digit()) && !is_numeric_math(src)
}

fn wiki_label(inside: &str) -> Option<&str> {
    let (target, label) = inside.split_once('|').unwrap_or((inside, inside));
    (!target.trim().is_empty() && !label.is_empty()).then_some(label)
}

/// Inline Markdown: code spans, equations, links, bare URLs and the emphasis
/// rules of the live shortcuts (`~x~` is underline), and paired `<u>…</u>`
/// (how Markdown export writes underline; no other HTML). Paste turns escapes,
/// images and `<…>` autolinks off.
/// A numeric character reference at the start of `s` (`&#32;`, `&#xA0;`):
/// the character and the reference's length.
pub(crate) fn char_ref(s: &str) -> Option<(char, usize)> {
    let body = s.strip_prefix("&#")?;
    let (hex, digits) = match body.strip_prefix(['x', 'X']) { Some(h) => (true, h), None => (false, body) };
    let n = digits.bytes().take_while(|b| if hex { b.is_ascii_hexdigit() } else { b.is_ascii_digit() }).count();
    if n == 0 || n > if hex { 6 } else { 7 } || digits.as_bytes().get(n) != Some(&b';') { return None; }
    let ch = char::from_u32(u32::from_str_radix(&digits[..n], if hex { 16 } else { 10 }).ok()?).filter(|&c| c != '\0')?;
    Some((ch, s.len() - digits.len() + n + 1))
}

pub fn md_inline(s: &str) -> RichText {
    // The compatibility reader still handles full-width markup and literal
    // whitespace rules which differ from a CommonMark paragraph.
    if s.contains(['【', '＊', '\n']) {
        return legacy_md_inline(s);
    }
    if !s.contains(['*', '_', '`', '[', '\\', '&', '$', '~', '<']) && !s.contains("://") && !s.contains("www.") {
        return RichText::plain(s);
    }
    commonmark_inline(s).unwrap_or_else(|| legacy_md_inline(s))
}

fn bare_url_at(rest: &str, prev: Option<char>) -> Option<(&str, String)> {
    let c = rest.chars().next()?;
    if !matches!(c, 'h' | 'w') || prev.is_some_and(char::is_alphanumeric) {
        return None;
    }
    let l = rest.get(..8).unwrap_or(rest).to_ascii_lowercase();
    if !(l.starts_with("https://") || l.starts_with("http://") || l.starts_with("www.")) {
        return None;
    }
    let end = rest.find(|c: char| c.is_whitespace() || "<>\"'`".contains(c) || !c.is_ascii()).unwrap_or(rest.len());
    let url = rest[..end].trim_end_matches(|c: char| ".,;:!?)]}*_~".contains(c));
    let host = url.split_once("://").map_or(url, |(_, host)| host);
    if host.len() <= 3 || !host.contains('.') {
        return None;
    }
    let href = if l.starts_with("www.") { format!("https://{url}") } else { url.to_string() };
    Some((url, href))
}

fn push_text_with_bare_urls(out: &mut RichText, text: &str, marks: Marks) {
    if marks.link.is_some() || !text.contains("://") && !text.contains("www.") {
        out.push(text, marks);
        return;
    }
    let mut prev = out.text.chars().next_back();
    let mut start = 0;
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        if let Some((url, href)) = bare_url_at(rest, prev) {
            if i > start {
                out.push(&text[start..i], marks.clone());
            }
            out.push(url, Marks { link: Some(href), ..marks.clone() });
            i += url.len();
            start = i;
            prev = url.chars().next_back();
            continue;
        }
        let c = rest.chars().next().unwrap();
        prev = Some(c);
        i += c.len_utf8();
    }
    if start < text.len() {
        out.push(&text[start..], marks);
    }
}

fn commonmark_inline(s: &str) -> Option<RichText> {
    use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};
    // Parse as inline content even when the text starts with a delimiter
    // with a different meaning at the beginning of a Markdown block.
    let leading = s.len() - s.trim_start_matches([' ', '\t']).len();
    let tail = s.trim_end_matches([' ', '\t']);
    if leading >= tail.len() { return Some(RichText::plain(s)); }
    let source = format!("x {}", &tail[leading..]);
    let options = Options::ENABLE_MATH | Options::ENABLE_WIKILINKS | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_OLD_FOOTNOTES;
    let mut events = Parser::new_ext(&source, options).into_offset_iter();
    if events.next()?.0 != Event::Start(Tag::Paragraph) { return None; }
    let compatibility_links = s.contains(['$', '~', '<']) || s.contains("[[") || s.contains("![")
        || s.contains("://") || s.contains("www.");
    let mut out = RichText::plain(&s[..leading]);
    let mut stack = vec![Marks::default()];
    let mut literal_end = None;
    let mut underline = 0;
    for (event, range) in events {
        if let Some((end, span_end)) = literal_end {
            if event == Event::End(end) && range.end == span_end { literal_end = None; }
            continue;
        }
        let raw = &source[range.clone()];
        let mut marks = stack.last()?.clone();
        marks.underline |= underline > 0;
        match event {
            Event::Start(Tag::Link { link_type: LinkType::WikiLink { .. }, .. }) => {
                let inside = raw.strip_prefix("[[")?.strip_suffix("]]")?;
                let label = wiki_label(inside)?;
                out.push(label, Marks { link: Some(format!("quiet-wiki:{inside}")), ..marks });
                literal_end = Some((TagEnd::Link, range.end));
            }
            Event::Start(Tag::Image { dest_url, link_type, .. }) => {
                if matches!(link_type, LinkType::WikiLink { .. }) || inline_link_allowed(&dest_url) {
                    out.push(raw, marks);
                    literal_end = Some((TagEnd::Image, range.end));
                } else { return None; }
            }
            Event::Start(tag) => {
                let mut m = stack.last()?.clone();
                match tag {
                    Tag::Emphasis => m.italic = true,
                    Tag::Strong => m.bold = true,
                    Tag::Strikethrough => {
                        if raw.starts_with("~~") && raw.ends_with("~~") {
                            m.strike = true;
                        } else if FILE.with(|f| f.get()) {
                            return None;
                        } else {
                            let before = source.get(2..range.start)?.chars().next_back();
                            let after = source[range.end..].chars().next();
                            if !is_boundary(before) || !is_boundary(after) { return None; }
                            m.underline = true;
                        }
                    }
                    Tag::Link { dest_url, link_type, .. } => {
                        if compatibility_links && (!matches!(link_type, LinkType::Inline)
                            || raw.starts_with("[](") || !inline_link_allowed(&dest_url)) {
                            return None;
                        }
                        m.link = Some(dest_url.into_string());
                    }
                    _ => return None,
                }
                stack.push(m);
            }
            Event::End(TagEnd::Paragraph) => {}
            Event::End(_) => { stack.pop(); }
            Event::Text(text) => {
                // The prefix forces inline parsing and isn't part of the document.
                let text = if range.start == 0 { text.strip_prefix("x ")? } else { &text };
                // Keep the legacy behavior for math and Wiki delimiters the parser didn't recognize.
                if raw.contains(['$', '~']) || raw.contains("[[") {
                    return None;
                }
                push_text_with_bare_urls(&mut out, text, marks);
            }
            Event::FootnoteReference(id) => {
                let def = leading == 0 && range.start == 2 && source[range.end..].starts_with(':');
                let bang = source[2..range.start].ends_with('!');
                let valid = footnote_ref(raw).is_some_and(|(parsed, len)| parsed == id.as_ref() && len == raw.len());
                if !def && !bang && valid && !source[range.end..].starts_with('(') {
                    out.push(crate::editor::core::EQUATION, Marks {
                        inline: Some(crate::docxml::to_inline(InlineKind::Footnote(id.into_string()))),
                        ..marks
                    });
                } else {
                    out.push(raw, marks);
                }
            }
            Event::InlineHtml(tag) if ["<br>", "<br/>", "<br />"].iter().any(|br| tag.eq_ignore_ascii_case(br)) => out.push("\n", marks),
            Event::InlineHtml(tag) if tag.as_ref() == "<u>" => {
                find_u_close(&source[range.end..]).filter(|&end| end > 0)?;
                underline += 1;
            }
            Event::InlineHtml(tag) if tag.as_ref() == "</u>" && underline > 0 => underline -= 1,
            Event::InlineHtml(_) => return None,
            Event::InlineMath(_) | Event::DisplayMath(_) => {
                let delim = if raw.starts_with("$$") { "$$" } else { "$" };
                let inner = raw.strip_prefix(delim)?.strip_suffix(delim)?;
                let before = source[..range.start].chars().next_back();
                let after = source[range.end..].chars().next();
                if !math_boundary(before) || !math_boundary(after) || after == Some('$')
                    || inner.starts_with([' ', '$']) || inner.trim().is_empty()
                {
                    return None;
                }
                if delim == "$" && numeric_currency(inner) {
                    out.push(raw, marks);
                } else {
                    out.push(crate::editor::core::EQUATION, Marks {
                        inline: Some(crate::docxml::to_inline(InlineKind::Equation(markdown_equation_source(inner)))),
                        ..marks
                    });
                }
            }
            Event::Code(text) => out.push(&text, Marks { code: true, ..marks }),
            _ => return None,
        }
    }
    if underline != 0 || literal_end.is_some() { return None; }
    out.push(&s[tail.len()..], Marks::default());
    Some(out)
}

fn legacy_md_inline(s: &str) -> RichText {
    let spans = commonmark_standard_spans(s);
    let mut out = RichText::default();
    let mut plain = String::new();
    let flush = |plain: &mut String, out: &mut RichText| {
        if !plain.is_empty() {
            out.push(plain, Marks::default());
            plain.clear();
        }
    };
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let c = rest.chars().next().unwrap();
        let prev = s[..i].chars().next_back();
        // `\*`, `\_`, `\<` …: the character itself (CommonMark), which is how
        // Markdown export writes them.
        if c == '\\' && let Some(next) = rest[1..].chars().next().filter(char::is_ascii_punctuation) {
            plain.push(next);
            i += 1 + next.len_utf8();
            continue;
        }
        // `<br>`, a line break inside the block, and `&#32;`, a character
        // (a space a line would lose), as Markdown files are written.
        if c == '<' && let Some(t) = ["<br>", "<br/>", "<br />"].into_iter().find(|t| rest.get(..t.len()).is_some_and(|r| r.eq_ignore_ascii_case(t))) {
            plain.push('\n');
            i += t.len();
            continue;
        }
        if c == '&' && let Some((ch, n)) = char_ref(rest) {
            plain.push(ch);
            i += n;
            continue;
        }
        // Code span.
        if c == '`' {
            let n = rest.bytes().take_while(|&b| b == b'`').count();
            let delim = &rest[..n];
            if let Some(&(end, 0)) = spans.get(&i) {
                let inner = &s[i + n..end - n];
                let inner = if inner.len() > 2 && inner.starts_with(' ') && inner.ends_with(' ') { &inner[1..inner.len() - 1] } else { inner };
                if !inner.is_empty() {
                    flush(&mut plain, &mut out);
                    out.push(inner, Marks { code: true, ..Marks::default() });
                    i = end;
                    continue;
                }
            }
            plain.push_str(delim);
            i += n;
            continue;
        }
        // Equations: `$$x$$` and `$x$` with whitespace/line boundaries.
        if c == '$' && math_boundary(prev) {
            let mut done = false;
            for delim in ["$$", "$"] {
                if !rest.starts_with(delim) || rest[delim.len()..].starts_with('$') {
                    continue;
                }
                let body = &rest[delim.len()..];
                let Some(end) = body.find(delim) else { continue };
                let inner = &body[..end];
                let after = body[end + delim.len()..].chars().next();
                // A lone number after `$` is money; operators make it math.
                let digit = delim == "$" && numeric_currency(inner);
                if digit || inner.trim().is_empty() || inner.starts_with(' ') || !math_boundary(after) || after == Some('$') {
                    continue;
                }
                flush(&mut plain, &mut out);
                out.push(crate::editor::core::EQUATION, Marks { inline: Some(crate::docxml::to_inline(InlineKind::Equation(markdown_equation_source(inner)))), ..Marks::default() });
                i += delim.len() * 2 + end;
                done = true;
                break;
            }
            if done {
                continue;
            }
        }
        if let Some(body) = rest.strip_prefix("![[") && let Some((inner, _)) = body.split_once("]]")
            && !inner.contains(['[', ']', '\n']) {
            let end = inner.len() + 5;
            plain.push_str(&rest[..end]);
            i += end;
            continue;
        }
        // `[^id]`: a footnote reference; `[^id]:` opening the block is its definition, text.
        if c == '[' && prev != Some('!') && let Some((id, n)) = footnote_ref(rest) && !(i == 0 && rest[n..].starts_with(':')) && !rest[n..].starts_with('(') {
            flush(&mut plain, &mut out);
            out.push(crate::editor::core::EQUATION, Marks { inline: Some(crate::docxml::to_inline(InlineKind::Footnote(id.to_string()))), ..Marks::default() });
            i += n;
            continue;
        }
        if c == '[' && prev != Some('!') && let Some((inside, _)) = rest.strip_prefix("[[").and_then(|s| s.split_once("]]"))
            && !inside.contains(['[', ']', '\n']) && let Some(label) = wiki_label(inside) {
            flush(&mut plain, &mut out);
            out.push(label, Marks { link: Some(format!("quiet-wiki:{inside}")), ..Default::default() });
            i += inside.len() + 4;
            continue;
        }
        // Links `[text](url)`.
        if c == '!' && rest.starts_with("![") && let Some((_, _, used)) = link_at(&rest[1..]) {
            plain.push_str(&rest[..used + 1]);
            i += used + 1;
            continue;
        }
        let link = match c {
            '[' => link_at(rest),
            '【' => cjk_link_at(rest),
            _ => None,
        };
        if let Some((label, url, used)) = link {
            flush(&mut plain, &mut out);
            let mut t = md_inline(label);
            if t.is_empty() {
                t = RichText::plain(url);
            }
            let len = t.len();
            t.update_marks(0..len, |m| m.link = Some(url.to_string()));
            out.append(&t);
            i += used;
            continue;
        }
        // Bare URLs (they get links when drawn).
        if let Some((url, href)) = bare_url_at(rest, prev) {
            flush(&mut plain, &mut out);
            out.push(url, Marks { link: Some(href), ..Marks::default() });
            i += url.len();
            continue;
        }
        if let Some(body) = rest.strip_prefix("<u>") && let Some(end) = find_u_close(body).filter(|&e| e > 0) {
            flush(&mut plain, &mut out);
            let mut t = md_inline(&body[..end]);
            let len = t.len();
            t.update_marks(0..len, |m| m.underline = true);
            out.append(&t);
            i += 3 + end + 4;
            continue;
        }
        // `＊强调＊` / `＊＊加粗＊＊`: only a closed pair is emphasis; a lone `＊` stays itself.
        if c == '＊' {
            let n = rest.chars().take_while(|&x| x == '＊').count();
            let run = &rest[..n * 3];
            if n <= 3 && let Some(end) = find_wide_run(&rest[run.len()..], run) {
                let inner = &rest[run.len()..run.len() + end];
                if !inner.starts_with(char::is_whitespace) && !inner.ends_with(char::is_whitespace) {
                    flush(&mut plain, &mut out);
                    let mut t = md_inline(inner);
                    let len = t.len();
                    t.update_marks(0..len, |m| { m.bold |= n != 1; m.italic |= n != 2; });
                    out.append(&t);
                    i += run.len() * 2 + end;
                    continue;
                }
            }
            plain.push_str(run);
            i += run.len();
            continue;
        }
        if matches!(c, '*' | '_' | '~') {
            let n = rest.bytes().take_while(|&b| b == c as u8).count();
            let underline = c == '~' && n == 1 && !FILE.with(|f| f.get());
            let span = if underline {
                find_underline_close(&rest[1..]).map(|end| (i + end + 2, 1))
            } else if c == '~' && n == 1 {
                None
            } else {
                spans.get(&i).copied().filter(|&(_, width)| width != 0)
            };
            let bounded = c == '_' || underline;
            if let Some((end, width)) = span
                && (!bounded || is_boundary(prev))
                && (!bounded || is_boundary(s[end..].chars().next()))
            {
                let inner = &s[i + width..end - width];
                if !inner.starts_with(char::is_whitespace) && !inner.ends_with(char::is_whitespace) {
                    flush(&mut plain, &mut out);
                    let mut t = md_inline(inner);
                    let len = t.len();
                    t.update_marks(0..len, |m| {
                        m.underline |= underline;
                        m.strike |= c == '~' && !underline;
                        m.bold |= c != '~' && width > 1;
                        m.italic |= c != '~' && width != 2;
                    });
                    out.append(&t);
                    i = end;
                    continue;
                }
            }
            plain.push_str(&rest[..n]);
            i += n;
            continue;
        }
        plain.push(c);
        i += c.len_utf8();
    }
    flush(&mut plain, &mut out);
    out
}

fn inline_link_allowed(url: &str) -> bool {
    link_ok(url) || relative_link(url) || url.starts_with("www.")
}

/// Standard inline ranges from the library. Width zero denotes a code span.
fn commonmark_standard_spans(s: &str) -> rustc_hash::FxHashMap<usize, (usize, usize)> {
    use pulldown_cmark::{Event, Options, Parser, Tag};
    if !s.contains(['`', '*', '_', '~']) { return Default::default(); }
    let source = format!("x {s}");
    Parser::new_ext(&source, Options::ENABLE_STRIKETHROUGH).into_offset_iter().filter_map(|(event, span)| {
        if !matches!(event, Event::Code(_) | Event::Start(Tag::Emphasis | Tag::Strong | Tag::Strikethrough)) { return None; }
        let start = span.start.checked_sub(2)?;
        let end = span.end - 2;
        let raw = &s[start..end];
        let marker = *raw.as_bytes().first()?;
        let leading = raw.bytes().take_while(|&b| b == marker).count();
        let trailing = raw.bytes().rev().take_while(|&b| b == marker).count();
        let width = match event {
            Event::Code(_) if marker == b'`' && leading == trailing && raw.len() > 2 * leading => 0,
            Event::Start(Tag::Emphasis | Tag::Strong) if matches!(marker, b'*' | b'_') && leading == 3 && trailing == 3 && raw.len() > 6 => 3,
            Event::Start(Tag::Emphasis) if matches!(marker, b'*' | b'_') && trailing >= 1 => 1,
            Event::Start(Tag::Strong) if matches!(marker, b'*' | b'_') && leading >= 2 && trailing >= 2 => 2,
            Event::Start(Tag::Strikethrough) if marker == b'~' && leading == 2 && trailing == 2 => 2,
            _ => return None,
        };
        Some((start, (end, width)))
    }).collect()
}

/// `[^id]` at the start of `s`: the id and the bytes used. An id is what
/// Obsidian and GFM take: no spaces or brackets.
pub fn footnote_ref(s: &str) -> Option<(&str, usize)> {
    let body = s.strip_prefix("[^")?;
    let end = body.find(']')?;
    let id = &body[..end];
    (!id.is_empty() && !id.contains(|c: char| c.is_whitespace() || matches!(c, '[' | '^' | '\\'))).then_some((id, end + 3))
}

/// A footnote's definition line `[^id]: text`: its id.
pub fn footnote_def(s: &str) -> Option<&str> {
    footnote_ref(s).filter(|(_, n)| s[*n..].starts_with(':')).map(|(id, _)| id)
}

/// Offset of the `</u>` closing an opened `<u>`: nested pairs count, escapes
/// and code spans are skipped (a tag inside code is text).
fn find_u_close(s: &str) -> Option<usize> {
    let spans = commonmark_standard_spans(s);
    let mut depth = 0;
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if rest.starts_with('\\') && rest[1..].starts_with(|c: char| c.is_ascii_punctuation()) { i += 2; continue; }
        if rest.starts_with('`') {
            let n = rest.bytes().take_while(|&b| b == b'`').count();
            i = spans.get(&i).map_or(i + n, |&(end, _)| end);
            continue;
        }
        if rest.starts_with("<u>") { depth += 1; i += 3; continue; }
        if rest.starts_with("</u>") {
            if depth == 0 { return Some(i); }
            depth -= 1;
            i += 4;
            continue;
        }
        i += rest.chars().next().unwrap().len_utf8();
    }
    None
}

/// Find a closing run of full-width stars outside longer runs.
fn find_wide_run(s: &str, delim: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(k) = s[from..].find(delim) {
        let at = from + k;
        if at > 0 && !s[..at].ends_with('＊') && !s[at + delim.len()..].starts_with('＊') { return Some(at); }
        from = at + delim.len();
    }
    None
}

/// Find a closing single tilde for Quiet's underline syntax.
fn find_underline_close(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    s.match_indices('~').map(|(i, _)| i).find(|&i| {
        i > 0 && bytes[i - 1] != b'~' && bytes.get(i + 1) != Some(&b'~')
    })
}

/// `[label](url "title")` at the start of `s`: (label, url, bytes used).
fn link_at(s: &str) -> Option<(&str, &str, usize)> {
    let b = s.as_bytes();
    if b.first() != Some(&b'[') {
        return None;
    }
    let mut depth = 0;
    let mut close = None;
    for (k, &c) in b.iter().enumerate() {
        match c {
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(k);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close?;
    let rest = &s[close + 1..];
    let inner = rest.strip_prefix('(')?;
    let end = inner.find(')')?;
    let target = inner[..end].trim();
    let url = if let Some(inner) = target.strip_prefix('<').and_then(|s| s.split_once('>')) { inner.0 } else { target.split_whitespace().next().unwrap_or("").trim_matches(['<', '>']) };
    if !inline_link_allowed(url) {
        return None;
    }
    Some((&s[1..close], url, close + 1 + 1 + end + 1))
}

/// `【label】(url)` or `【label】（url）` at the start of `s`.
fn cjk_link_at(s: &str) -> Option<(&str, &str, usize)> {
    let (label, tail) = s.strip_prefix('\u{3010}')?.split_once('\u{3011}')?;
    let (inner, close_ch) = tail
        .strip_prefix('(')
        .map(|inner| (inner, ')'))
        .or_else(|| tail.strip_prefix('\u{ff08}').map(|inner| (inner, '\u{ff09}')))?;
    let end = inner.find(close_ch)?;
    let url = inner[..end].trim();
    let used = s.len() - inner.len() + end + close_ch.len_utf8();
    (!url.is_empty() && (link_ok(url) || url.starts_with("www."))).then_some((label, url, used))
}

#[cfg(test)]
mod tests {
    use super::html_to_blocks;

    #[test]
    fn divider_as_before() {
        // The rule `divider` had when it built a string per line.
        let old = |line: &str| {
            let t: String = line.trim().chars().filter(|c| *c != ' ').collect();
            matches!(t.as_str(), "---" | "***" | "___") || (t.len() > 3 && t.len() < 6 && t.chars().all(|c| c == '-'))
        };
        for line in ["---", "***", "___", "----", "-----", "------", "- - -", " * * * ", "__", "--", "-", "", "  ", "****", "____",
                     "-*-", "--- x", "—", "-\t--", "\t---\t", "- -- --", "──", "***_", "_ _ _ _"] {
            assert_eq!(super::divider(line), old(line), "{line:?}");
        }
        assert!(crate::emoji::is_emoji("💡") && !crate::emoji::is_emoji("x") && !crate::emoji::is_emoji(""));
    }
    use crate::docxml;
    use crate::model::{Document, RichText};

    fn xml(html: &str) -> String {
        docxml::serialize(&Document { blocks: html_to_blocks(html), ..Default::default() })
    }

    #[test]
    fn blocks_and_marks() {
        let x = xml(
            "<meta charset='utf-8'><h2>Title</h2><p>a <b>bold</b> and <a href=\"https://x.y/\">link</a></p>\
             <ul><li>one<ul><li>sub</li></ul></li><li><input type=checkbox checked> done</li></ul>\
             <ol start=3><li>three</li></ol><blockquote><p>q</p></blockquote><hr><pre><code class=\"language-rust\">fn x() {}\n</code></pre>",
        );
        assert!(x.contains("<h2>Title</h2>"), "{x}");
        assert!(x.contains("<p>a <b>bold</b> and <a href=\"https://x.y/\">link</a></p>"), "{x}");
        assert!(x.contains("<li>one"), "{x}");
        assert!(x.contains("sub"), "{x}");
        assert!(x.contains("<checkbox done=\"true\">done</checkbox>"), "{x}");
        assert!(x.contains("<li seq=\"3\">three</li>"), "{x}");
        assert!(x.contains("<blockquote>"), "{x}");
        assert!(x.contains("<hr/>"), "{x}");
        assert!(x.contains("lang=\"rust\""), "{x}");
        assert!(x.contains("<code>fn x() {}</code></pre>"), "{x}");
    }

    #[test]
    fn feishu_todo_and_callout() {
        let x = xml("<ul class=\"list-done1\"><li data-list=\"done\"><div>t</div></li></ul>\
             <div class=\"zoneType-calloutBlock\"><div class=\"callout-container\" data-emoji-id=\"chestnut\">\
             <div class=\"callout-block\" style=\"background-color:rgb(255,245,235);border-color:rgb(254,212,164);\"><div>c</div></div></div></div>");
        assert!(x.contains("<checkbox done=\"true\">t</checkbox>"), "{x}");
        assert!(x.contains("<callout emoji=\"🌰\" background-color=\"light-orange\" border-color=\"orange\">"), "{x}");
    }

    #[test]
    fn google_docs_wrapper_is_not_bold() {
        let x = xml("<b style=\"font-weight:normal;\" id=\"docs-internal-guid-1\"><p dir=\"ltr\"><span style=\"font-weight:700\">B</span><span> plain</span></p></b>");
        assert!(x.contains("<p><b>B</b> plain</p>"), "{x}");
    }

    #[test]
    fn whitespace_and_breaks() {
        let x = xml("<div>\n  line one <br>\n  line   two\n</div><p></p><div>x</div>");
        assert!(x.contains("<p>line one</p>\n<p>line two</p>\n<p></p>\n<p>x</p>"), "{x}");
    }

    #[test]
    fn markdown_callouts() {
        let md = |s: &str| docxml::serialize(&Document { blocks: super::markdown_to_blocks(s, Default::default()), ..Default::default() });
        let x = md("> [!WARNING]\n> Pass a pointer.\n");
        assert!(x.contains("<callout emoji=\"⚠️\" background-color=\"light-yellow\" border-color=\"yellow\" md-type=\"WARNING\">\n  <p>Pass a pointer.</p>\n</callout>"), "{x}");
        let x = md("> [!tip]- Folded title\n> body\n");
        assert!(x.contains("emoji=\"💡\"") && x.contains("<p><b>Folded title</b></p>\n  <p>body</p>"), "{x}");
        // What our own export writes comes back a callout.
        let x = md("> 🌰 nut\n");
        assert!(x.contains("<callout emoji=\"🌰\"") && x.contains("<p>nut</p>"), "{x}");
        // Plain quotes, and `[!x]` that is not a marker, stay quotes.
        for q in ["> just a quote\n", "> [!] x\n", "> [!a b] x\n", "> [!x-] x\n", "> :) hi\n"] { assert!(md(q).contains("<blockquote>"), "{q}: {}", md(q)); }
        // A Markdown file edited as itself too, its type kept to be written back.
        let off = super::Off { file: true, alt: true, ..Default::default() };
        let x = docxml::serialize(&Document { blocks: super::markdown_to_blocks("> [!NOTE]+\n> x\n", off), ..Default::default() });
        assert!(x.contains("md-type=\"NOTE+\""), "{x}");
    }

    #[test]
    fn markdown() {
        let x = docxml::serialize(&Document {
            title: RichText::default(),
            blocks: super::markdown_to_blocks(
                "# H1\n\nSome **bold** and *it* and ~u~ and `c` [l](https://a.b/c)\n- a\n  - b\n- [x] t\n3. three\n4. four\n> q\n\n---\n```rust\nfn main() {}\n```\n| A | B |\n|---|:-:|\n| 1 | 2 |\n",
                Default::default(),
            ),
            ..Default::default()
        });
        assert!(x.contains("<h1>H1</h1>"), "{x}");
        assert!(x.contains("<b>bold</b>"), "{x}");
        assert!(x.contains("<em>it</em>"), "{x}");
        assert!(x.contains("<u>u</u>"), "{x}");
        assert!(x.contains("<code>c</code>"), "{x}");
        assert!(x.contains("<a href=\"https://a.b/c\">l</a>"), "{x}");
        assert!(x.contains("<li>a"), "{x}");
        assert!(x.contains("<checkbox done=\"true\">t</checkbox>"), "{x}");
        assert!(x.contains("<li seq=\"3\">three</li>"), "{x}");
        assert!(x.contains("<li>four</li>"), "{x}");
        assert!(x.contains("<blockquote>"), "{x}");
        assert!(x.contains("<hr/>"), "{x}");
        assert!(x.contains("fn main() {}"), "{x}");
        assert!(x.contains("<table"), "{x}");
    }

    #[test]
    fn markdown_underline_tags() {
        let under = |s: &str| { let t = super::md_inline(s); t.spans().filter(|(_, m)| m.underline).map(|(r, _)| t.text[r].to_string()).collect::<Vec<_>>().join("|") };
        assert_eq!(under("a <u>b</u> c"), "b");
        assert_eq!(under("<u>a <u>b</u> c</u>"), "a b c");
        assert_eq!(under("<u>a `</u>` b</u>"), "a |</u>| b");
        // Unpaired, empty, escaped or other tags stay text.
        for s in ["a <u>b", "b</u> c", "<u></u>", "\\<u>b\\</u>", "<U>b</U>", "<b>x</b>", "`<u>b</u>`"] {
            assert_eq!(under(s), "", "{s}");
        }
        assert_eq!(super::md_inline("a <u>b").text, "a <u>b");
        assert_eq!(super::md_inline("\\<u>b\\</u>").text, "<u>b</u>");
        // Opening a Markdown file and pasting read it the same.
        for off in [super::Off::default(), super::Off { file: true, ..Default::default() }] {
            let b = super::markdown_to_blocks("# <u>t</u>\n\n- <u>x</u>\n", off);
            assert!(b.iter().all(|b| b.text.spans().all(|(_, m)| m.underline)), "{b:?}");
        }
    }

    #[test]
    fn markdown_display_math() {
        for (src, equation) in [
            ("$$V = I R$$", "V = I R"),
            ("$$\nV &= I R \\\\\nQ_c &= 2I\n$$", "V &= I R \\\\\nQ_c &= 2I"),
        ] {
            let blocks = super::markdown_to_blocks(src, Default::default());
            assert_eq!(blocks.len(), 1, "{src}: {blocks:?}");
            assert_eq!(blocks[0].text.text, crate::editor::core::EQUATION);
            let inline = blocks[0].text.spans().next().unwrap().1.inline.clone().unwrap();
            assert_eq!(inline.equation().unwrap(), equation);
        }
    }

    #[test]
    fn detects_math() {
        assert!(super::has_math("$$\nx\n$$"));
        assert!(super::has_math("$$x$$"));
        assert!(super::has_math("存储。$1{,}000 / 30 = 33{,}000{,}000$。"));
        assert!(!super::has_math("$$\nx"));
        assert!(!super::has_math("costs $5"));
        assert!(!super::has_math("```\n$1 / 2 = 3$\n```"));
    }

    #[test]
    fn math_detection_ignores_unclosed_fences() {
        assert!(super::has_math("```rust\n$1 / 2 = 3$\n```\n$1 / 2 = 3$"));
        assert!(!super::has_math("```math\n$1 / 2 = 3$\n```math"));
    }

    #[test]
    fn markdown_math_from_chat_latex() {
        let t = super::md_inline("存储。$10 亿页 \\\\times 500k = 500 TB$。");
        let equations: Vec<_> = t.spans().filter_map(|(_, m)| m.inline.as_ref().and_then(|i| i.equation().map(str::to_string))).collect();
        assert_eq!(equations, vec!["10 亿页 \\times 500k = 500 TB"]);
    }

    #[test]
    fn emphasis_after_chinese_punctuation() {
        let t = super::md_inline("中文，_强调_，后续");
        assert_eq!(t.text, "中文，强调，后续");
        assert!(t.spans().any(|(_, m)| m.italic), "{t:?}");
    }

    #[test]
    fn math_delimiters_and_latex_line_breaks() {
        let t = super::md_inline("Total: $x / 2$; tax($7$) not math, matrix $a \\\\ b$ is.");
        let equations: Vec<_> = t.spans().filter_map(|(_, m)| m.inline.as_ref().and_then(|i| i.equation().map(str::to_string))).collect();
        assert_eq!(equations, vec!["x / 2", "a \\\\ b"]);
    }

    #[test]
    fn commonmark_inline_handles_math_wiki_and_standard_marks_together() {
        let t = super::commonmark_inline("**use $x / 2$ and [[Page#Section|the alias]]**; tax($7$).").unwrap();
        assert_eq!(t.text, format!("use {} and the alias; tax($7$).", crate::editor::core::EQUATION));
        assert!(t.spans().any(|(_, m)| m.bold && m.inline.as_ref().and_then(|i| i.equation()) == Some("x / 2")));
        assert!(t.spans().any(|(r, m)| m.bold && m.link.as_deref() == Some("quiet-wiki:Page#Section|the alias") && &t.text[r] == "the alias"));
    }

    #[test]
    fn commonmark_inline_handles_footnotes_entities_and_bare_urls() {
        let t = super::commonmark_inline("See **https://example.com/a_b**[^note-1] and &#32;www.example.org.").unwrap();
        assert_eq!(t.text, format!("See https://example.com/a_b{} and  www.example.org.", crate::editor::core::EQUATION));
        assert!(t.spans().any(|(r, m)| m.bold && m.link.as_deref() == Some("https://example.com/a_b") && &t.text[r] == "https://example.com/a_b"));
        assert!(t.spans().any(|(_, m)| m.inline.as_ref().and_then(|i| i.footnote()) == Some("note-1")));
        assert!(t.spans().any(|(r, m)| m.link.as_deref() == Some("https://www.example.org") && &t.text[r] == "www.example.org"));
        let def = super::commonmark_inline("[^note-1]: Body *em*").unwrap();
        assert_eq!(def.text, "[^note-1]: Body em");
        assert!(def.spans().all(|(_, m)| m.inline.is_none()));
        assert!(def.spans().any(|(r, m)| m.italic && &def.text[r] == "em"));
    }

    #[test]
    fn commonmark_table_spans_keep_alignment_and_escaped_pipes() {
        let lines = ["| Name | Value |", "| :--- | ---: |", "| a\\|b | **10** |", "", "after"];
        let spans = super::commonmark_spans(&lines, super::Off::default());
        let [(start, end, blocks)] = spans.as_slice() else { panic!("wrong table spans: {spans:?}") };
        assert_eq!((*start, *end), (0, 3));
        let crate::model::BlockKind::Table(t) = &blocks[0].kind else { panic!("expected table") };
        assert_eq!(t.rows.len(), 2);
        assert_eq!(t.rows[1][0].blocks[0].text.text, "a|b");
        assert_eq!(t.rows[1][1].blocks[0].align, crate::model::Align::Right);
        assert!(t.rows[1][1].blocks[0].text.spans().any(|(r, m)| m.bold && &t.rows[1][1].blocks[0].text.text[r] == "10"));
    }

    #[test]
    fn commonmark_code_fence_keeps_source_lines_and_literal_markup() {
        let off = super::Off { file: true, ..Default::default() };
        let lines = ["```rust", "  [[wiki]]", "  $x$ <u>x</u>", "```", "after"];
        let spans = super::commonmark_spans(&lines, off);
        let [(start, end, blocks)] = spans.as_slice() else { panic!("wrong code spans: {spans:?}") };
        assert_eq!((*start, *end), (0, 4));
        assert_eq!(blocks[0].text.text, "  [[wiki]]\n  $x$ <u>x</u>");
        assert!(matches!(&blocks[0].kind, crate::model::BlockKind::Code { lang, .. } if lang == &crate::lang::resolve("rust").to_string()));
    }

    #[test]
    fn commonmark_inline_keeps_quiet_markup_with_standard_links_and_code() {
        let t = super::commonmark_inline("**<u>one</u> two** [link](https://x.y)<br>`<u>code</u>` ![[file.png]]").unwrap();
        assert_eq!(t.text, "one two link\n<u>code</u> ![[file.png]]");
        assert!(t.spans().any(|(r, m)| m.underline && m.bold && &t.text[r] == "one"));
        assert!(t.spans().any(|(r, m)| !m.underline && m.bold && &t.text[r] == " two"));
        assert!(t.spans().any(|(r, m)| m.code && !m.underline && &t.text[r] == "<u>code</u>"));
    }

    #[test]
    fn full_width_markup_can_contain_standard_nested_emphasis() {
        let t = super::md_inline("＊＊bold *italic*＊＊ and **outer ＊inner＊** and `＊literal＊`");
        assert_eq!(t.text, "bold italic and outer inner and ＊literal＊");
        for word in ["italic", "inner"] {
            assert!(t.spans().any(|(r, m)| m.bold && m.italic && &t.text[r] == word));
        }
        assert!(t.spans().any(|(r, m)| m.code && &t.text[r] == "＊literal＊"));
    }

    #[test]
    fn markdown_html_images() {
        use crate::model::BlockKind;
        let off = super::Off { file: true, alt: true, ..Default::default() };
        let img = |line: &str| match super::markdown_to_blocks(line, off).as_slice() {
            [b] => match &b.kind { BlockKind::Image { src, width, caption, .. } => Some((src.clone(), *width, caption.clone())), _ => None },
            _ => None,
        };
        assert_eq!(img(r#"<img src="https://file.oss/image.png" alt="" width="auto" height="auto" >"#), Some(("https://file.oss/image.png".into(), None, None)));
        assert_eq!(img(r#"<IMG SRC='img/a b.png' alt="Cat" width="300" />"#), Some(("img/a b.png".into(), Some(300.), Some("Cat".into()))));
        assert_eq!(img(r#"<img src="a.png" style="width: 120px" height="50%">"#), Some(("a.png".into(), Some(120.), None)));
        assert_eq!(img(r#"<img src="https://x.y/a.png?a=1&amp;b=2">"#).map(|i| i.0), Some("https://x.y/a.png?a=1&b=2".into()));
        // Anything else on the line, or no src: not a picture.
        for line in [r#"<img src="a.png"> and text"#, r#"<img alt="x">"#, r#"<img src="">"#, "<imgx src=\"a.png\">", r#"<img src="a.png"><img src="b.png">"#] {
            assert_eq!(img(line), None, "{line}");
        }
        // Pasting keeps it as text, as with `![](…)`.
        assert!(matches!(super::markdown_to_blocks(r#"<img src="a.png">"#, super::Off::default())[0].kind, BlockKind::Text));
    }

    #[test]
    fn commonmark_spans_and_inline_events() {
        use crate::model::BlockKind;
        let off = super::Off { file: true, ..Default::default() };
        let source = "Setext title\n============\n\nRead [the reference][manual] and <em>HTML</em> with $x$, [^note], and [[Page|wiki]].\n\n    <p>literal code</p>\n\n[manual]: https://example.com/manual\n\n[^note]: A footnote.";
        let blocks = super::markdown_to_blocks(source, off);
        assert!(matches!(blocks[0].kind, BlockKind::Heading { level: 1, .. }));
        assert!(blocks[1].text.text.starts_with("Read the reference and HTML with"));
        assert!(blocks[1].text.runs.iter().any(|r| r.marks.link.as_deref() == Some("quiet-wiki:Page|wiki")));
        assert!(blocks[1].text.runs.iter().any(|r| matches!(r.marks.inline.as_ref().map(|i| &i.kind), Some(crate::model::InlineKind::Equation(s)) if s == "x")));
        assert!(blocks[1].text.runs.iter().any(|r| r.marks.inline.as_ref().and_then(|i| i.footnote()) == Some("note")));
        assert!(blocks[1].text.runs.iter().any(|r| r.marks.link.as_deref() == Some("https://example.com/manual")));
        assert!(blocks[1].text.runs.iter().any(|r| r.marks.italic));
        assert!(matches!(blocks[2].kind, BlockKind::Code { .. }));
        assert_eq!(blocks[2].text.text, "<p>literal code</p>");
        let rich = super::md_inline("**bold and *nested*** &amp; `code`");
        assert_eq!(rich.text, "bold and nested & code");
        assert!(rich.runs.iter().any(|r| r.marks.bold && r.marks.italic));
    }

    #[test]
    fn markdown_html_badge_strip_drops_per_badge_captions() {
        let off = super::Off { file: true, alt: true, ..Default::default() };
        let blocks = super::markdown_to_blocks(
            "<p align=\"center\">\n  <img src=\"https://img.shields.io/badge/a-1-blue\" alt=\"One\">\n  <img src=\"https://img.shields.io/badge/b-2-orange\" alt=\"Two\">\n</p>\n\n<p align=\"center\">\n  <img src=\"docs/images/a.svg\" height=\"56\" alt=\"A\">\n  <img src=\"docs/images/b.svg\" height=\"56\" alt=\"B\">\n</p>",
            off,
        );
        assert_eq!(blocks.len(), 4);
        assert!(blocks.iter().all(|b| matches!(&b.kind, crate::model::BlockKind::Image { caption: None, .. })));
        assert!(blocks[0].inline_row.is_some());
        assert_eq!(blocks[0].inline_row, blocks[1].inline_row);
        assert!(blocks[2].inline_row.is_some());
        assert_eq!(blocks[2].inline_row, blocks[3].inline_row);
        assert_ne!(blocks[0].inline_row, blocks[2].inline_row);
    }

    #[test]
    fn markdown_picture_keeps_dark_mode_source() {
        let off = super::Off { file: true, alt: true, ..Default::default() };
        let blocks = super::markdown_to_blocks(
            "<a href=\"https://www.star-history.com/#s1dashu/quiet-md&type=date\">\n  <picture>\n    <source media=\"(prefers-color-scheme: dark)\" srcset=\"https://api.star-history.com/svg?repos=s1dashu/quiet-md&type=date&theme=dark\" />\n    <img alt=\"Star History Chart\" src=\"https://api.star-history.com/svg?repos=s1dashu/quiet-md&type=date\" />\n  </picture>\n</a>",
            off,
        );
        assert_eq!(blocks.len(), 1);
        assert!(matches!(
            &blocks[0].kind,
            crate::model::BlockKind::Image { src, link: Some(_), .. }
                if src == "https://api.star-history.com/svg?repos=s1dashu/quiet-md&type=date"
        ));
        assert_eq!(
            blocks[0].dark_src.as_deref(),
            Some("https://api.star-history.com/svg?repos=s1dashu/quiet-md&type=date&theme=dark")
        );
    }

    #[test]
    fn markdown_embedded_html_heading() {
        let off = super::Off { file: true, ..Default::default() };
        let blocks = super::markdown_to_blocks("<h1>Heading</h1>\n\n<p align=\"center\"><b>Bold</b></p>", off);
        assert_eq!(blocks.len(), 2);
        assert!(matches!(blocks[0].kind, crate::model::BlockKind::Heading { level: 1, .. }));
        assert_eq!(blocks[0].text.text, "Heading");
        assert_eq!(blocks[1].text.text, "Bold");
        assert!(blocks[1].text.runs.iter().any(|r| r.marks.bold));
    }

    #[test]
    fn markdown_literals() {
        let t = super::md_inline("a_b_c snake_case_name ** x** costs $5 and $6");
        assert!(t.runs.iter().all(|r| !r.marks.bold && !r.marks.italic), "{:?}", t);
    }

    fn markdown_table(text: &str) -> crate::model::Table {
        let mut blocks = super::markdown_to_blocks(text, super::Off::default());
        let crate::model::BlockKind::Table(t) = blocks.remove(0).kind else { panic!("expected table") };
        t
    }

    #[test]
    fn markdown_table_widths_follow_content() {
        let t = markdown_table("| ID | Status | Description |\n| --: | :--: | --- |\n| 1 | OK | A longer description should get more room than a short identifier or status. |\n| 2 | Done | Short |\n");
        assert!(t.col_widths[0] < t.col_widths[1], "{:?}", t.col_widths);
        assert!(t.col_widths[1] < 200. && t.col_widths[2] > 200., "{:?}", t.col_widths);
        assert!(t.col_widths.iter().sum::<f32>() <= 720.);
        assert_eq!(t.header_rows, 1);
        assert_eq!(t.rows[1][0].blocks[0].align, crate::model::Align::Right);
        assert_eq!(t.rows[1][1].blocks[0].align, crate::model::Align::Center);
        assert_eq!(t.rows[1][2].blocks[0].text.text, "A longer description should get more room than a short identifier or status.");
        let doc = Document { blocks: vec![crate::model::Block::new(crate::model::BlockKind::Table(t), RichText::default())], ..Default::default() };
        let saved = docxml::serialize(&doc);
        assert_eq!(docxml::serialize(&docxml::parse(&saved).unwrap()), saved);
    }

    #[test]
    fn markdown_table_widths_use_visible_unicode_text() {
        let t = markdown_table("| aaaaaa | 中文内容测试 |\n| --- | --- |\n| aaaaaa | 中文内容测试 |\n");
        assert!(t.col_widths[1] > t.col_widths[0], "{:?}", t.col_widths);
        let plain = markdown_table("| Label | Label |\n| --- | --- |\n| Resume | Resume |\n");
        let styled = markdown_table(&format!("| Label | Label |\n| --- | --- |\n| **Resume** | [Resume](https://example.com/{}) |\n", "long-path/".repeat(100)));
        assert_eq!(styled.col_widths, plain.col_widths);
        let accents = markdown_table("| éééééé | e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301} |\n| --- | --- |\n");
        assert_eq!(accents.col_widths[0], accents.col_widths[1]);
        let emoji = markdown_table("| 😀😀😀😀 | 👨‍👩‍👧‍👦👨‍👩‍👧‍👦👨‍👩‍👧‍👦👨‍👩‍👧‍👦 |\n| --- | --- |\n");
        assert_eq!(emoji.col_widths[0], emoji.col_widths[1]);
    }

    #[test]
    fn markdown_table_widths_are_bounded() {
        use crate::model::Table;
        let empty = markdown_table("| | |\n| --- | --- |\n| |\n");
        assert_eq!(empty.col_widths, vec![Table::MIN_WIDTH; 2]);
        assert_eq!(empty.rows[1].len(), 2);
        let long = "description ".repeat(1000);
        let t = markdown_table(&format!("| x |\n| --- |\n| {long} |\n"));
        assert!(t.col_widths[0] > 200. && t.col_widths[0] <= 480.);
        for n in [3, 20] {
            let head = vec!["x"; n].join("|");
            let sep = vec!["---"; n].join("|");
            let body = vec![long.as_str(); n].join("|");
            let t = markdown_table(&format!("|{head}|\n|{sep}|\n|{body}|\n"));
            assert!(t.col_widths.iter().all(|w| w.is_finite() && *w >= Table::MIN_WIDTH && *w <= 480.));
            assert!(t.col_widths.iter().sum::<f32>() <= 720f32.max(n as f32 * Table::DEFAULT_WIDTH));
        }
    }

    #[test]
    fn markdown_chinese_punctuation() {
        let src = "＃ 一级标题\n－ 无序列表\n1．有序列表\n＞ 引用\n｜列一｜列二｜\n｜：－：｜：－：｜\n\
                   中文，＊强调＊，后续\n＊＊加粗＊＊\n【链接】（https://example.com）\n＊ 项目";
        let blocks = super::markdown_to_blocks(src, Default::default());
        let kind = |i: usize| &blocks[i].kind;
        assert!(matches!(kind(0), crate::model::BlockKind::Heading { level: 1, .. }), "{blocks:?}");
        assert!(matches!(kind(1), crate::model::BlockKind::Bullet), "{blocks:?}");
        assert!(matches!(kind(2), crate::model::BlockKind::Ordered { .. }), "{blocks:?}");
        assert!(matches!(kind(3), crate::model::BlockKind::Quote), "{blocks:?}");
        assert!(matches!(kind(4), crate::model::BlockKind::Table(_)), "{blocks:?}");
        assert!(matches!(kind(5), crate::model::BlockKind::Text), "{blocks:?}");
        let text = |i: usize| blocks[i].text.text.as_str();
        assert_eq!(text(5), "中文，强调，后续");
        assert_eq!(text(6), "加粗");
        assert!(blocks[7].text.runs.iter().any(|r| r.marks.link.is_some()), "{:?}", blocks[7].text);
        assert!(matches!(kind(8), crate::model::BlockKind::Bullet), "{blocks:?}");
    }

    #[test]
    fn markdown_chinese_punctuation_literals() {
        let blocks = super::markdown_to_blocks("——破折号\n——\n《书名》【正文】（注释）", Default::default());
        assert_eq!(blocks[0].text.text, "——破折号");
        assert!(matches!(blocks[1].kind, crate::model::BlockKind::Text), "{blocks:?}");
        assert_eq!(blocks[2].text.text, "《书名》【正文】（注释）");

        let code = super::markdown_to_blocks("```\n＃ ＊x＊ ｜【a】（b）｜\n```\n`＃ ＊x＊ 【a】（b）`", Default::default());
        assert!(matches!(code[0].kind, crate::model::BlockKind::Code { .. }), "{code:?}");
        assert_eq!(code[0].text.text, "＃ ＊x＊ ｜【a】（b）｜");
        assert_eq!(code[1].text.text, "＃ ＊x＊ 【a】（b）");
        assert!(code[1].text.runs[0].marks.code, "{:?}", code[1].text.runs[0]);

        // Full-width characters that aren't syntax are kept as typed.
        let prose = super::markdown_to_blocks("价格＊2\n选项一｜选项二\n2024。今天\n3．14 是圆周率\n—— 鲁迅\n＃标题没有空格", Default::default());
        let texts: Vec<&str> = prose.iter().map(|b| b.text.text.as_str()).collect();
        assert_eq!(texts, ["价格＊2", "选项一｜选项二", "2024。今天", "3．14 是圆周率", "—— 鲁迅", "＃标题没有空格"], "{prose:?}");
        assert!(prose.iter().all(|b| matches!(b.kind, crate::model::BlockKind::Text)), "{prose:?}");

        let escaped = super::md_inline("\\＊不是");
        assert_eq!(escaped.text, "\\＊不是", "{escaped:?}");
    }

    #[test]
    fn word_fragment() {
        // Word for Windows' CF_HTML fragment: lists are paragraphs with
        // `mso-list`, the marker in a `mso-list:Ignore` span.
        let x = xml("<h1><span lang=EN-US>Heading one<o:p></o:p></span></h1>\
            <p class=MsoNormal><b><span lang=EN-US>bold</span></b><span lang=EN-US> and <i>italic</i> <u>under</u><o:p></o:p></span></p>\
            <p class=MsoListParagraphCxSpFirst style='margin-left:18.0pt;text-indent:-18.0pt;mso-list:l0 level1 lfo1'><![if !supportLists]><span lang=EN-US style='font-family:Symbol'><span style='mso-list:Ignore'>·<span style='font:7.0pt \"Times New Roman\"'>&nbsp;&nbsp;&nbsp;&nbsp; </span></span></span><![endif]><span lang=EN-US>One<o:p></o:p></span></p>\
            <p class=MsoListParagraphCxSpLast style='margin-left:54.0pt;text-indent:-18.0pt;mso-list:l0 level2 lfo1'><![if !supportLists]><span style='font-family:\"Courier New\"'><span style='mso-list:Ignore'>o<span style='font:7.0pt \"Times New Roman\"'>&nbsp;&nbsp; </span></span></span><![endif]><span lang=EN-US>Sub<o:p></o:p></span></p>\
            <p class=MsoListParagraph style='text-indent:-18.0pt;mso-list:l1 level1 lfo2'><!--[if !supportLists]--><span lang=EN-US><span style='mso-list:Ignore'>1.<span>&nbsp;&nbsp; </span></span></span><!--[endif]--><span>第一项<o:p></o:p></span></p>\
            <p class=MsoListParagraph style='text-indent:-18.0pt;mso-list:l1 level1 lfo2'><![if !supportLists]><span><span style='mso-list:Ignore'>2.<span>&nbsp;&nbsp; </span></span></span><![endif]><span>Second<o:p></o:p></span></p>\
            <table class=MsoTableGrid border=1><tr><td><p class=MsoNormal><span lang=EN-US>a<o:p></o:p></span></p></td><td><p class=MsoNormal><b>b</b></p></td></tr></table>");
        assert!(x.contains("<h1>Heading one</h1>"), "{x}");
        assert!(x.contains("<p><b>bold</b> and <em>italic</em> <u>under</u></p>"), "{x}");
        assert!(x.contains("<ul>\n  <li>One\n    <ul>\n      <li>Sub</li>\n    </ul>\n  </li>\n</ul>"), "{x}");
        assert!(x.contains("<ol>\n  <li>第一项</li>\n  <li>Second</li>\n</ol>"), "{x}");
        assert!(x.contains("<td><p><b>b</b></p></td>"), "{x}");
        assert!(!x.contains('·'), "{x}");
    }

    #[test]
    fn browser_fragment() {
        // Chrome's fragment of a web page: inline styles, no semantic marks.
        let x = xml("<h2 style=\"color: rgb(31, 35, 40); font-family: -apple-system;\">安装</h2>\
            <p style=\"margin: 0px;\"><span style=\"font-weight: 700;\">粗</span>和<span style=\"font-style: italic;\">斜</span>，\
            <a href=\"https://example.com/a\" style=\"color: blue;\">链接</a>与<code style=\"font-size: 85%;\">npm i</code></p>\
            <ul style=\"padding-left: 2em;\"><li style=\"margin-top: 0.25em;\">甲</li><li>乙<ul><li>丙</li></ul></li></ul>\
            <div class=\"highlight\"><pre><span class=\"pl-k\">let</span> x = 1;</pre></div>");
        assert!(x.contains("<h2>安装</h2>"), "{x}");
        assert!(x.contains("<b>粗</b>和<em>斜</em>，<a href=\"https://example.com/a\">链接</a>与<code>npm i</code>"), "{x}");
        assert!(x.contains("<li>乙\n    <ul>\n      <li>丙</li>"), "{x}");
        assert!(x.contains("let x = 1;"), "{x}");
    }

    #[test]
    fn tables() {
        let x = xml("<table><tr><th>a</th><th>b</th></tr><tr><td colspan=2>c</td></tr></table>");
        assert!(x.contains("<table"), "{x}");
        assert!(x.contains("colspan=\"2\""), "{x}");
    }

    #[test]
    fn html_and_markdown_definition_lists() {
        // HTML <dl>/<dt>/<dd>: bold term with indented definition child
        let html_blocks = super::read_html("<dl><dt>HTML Term</dt><dd>HTML Definition</dd></dl>", super::Off::default());
        assert_eq!(html_blocks.len(), 1, "{html_blocks:?}");
        assert_eq!(html_blocks[0].text.text, "HTML Term");
        assert!(!html_blocks[0].text.runs.is_empty() && html_blocks[0].text.runs.iter().all(|r| r.marks.bold), "{:?}", html_blocks[0].text);
        assert_eq!(html_blocks[0].children.len(), 1);
        assert_eq!(html_blocks[0].children[0].text.text, "HTML Definition");
        assert!(html_blocks[0].children[0].text.runs.iter().all(|r| !r.marks.bold));

        // Markdown definition list extension (Term + `: Definition` with continuation line)
        let md = "Term 1\n: Definition for term 1\n\nTerm 2\n: Definition for term 2\n  Continued on another line\n";
        let md_blocks = super::markdown_to_blocks(md, super::Off { file: true, ..Default::default() });
        assert_eq!(md_blocks.len(), 2, "{md_blocks:?}");
        assert_eq!(md_blocks[0].text.text, "Term 1");
        assert!(!md_blocks[0].text.runs.is_empty() && md_blocks[0].text.runs.iter().all(|r| r.marks.bold));
        assert_eq!(md_blocks[0].children.len(), 1);
        assert_eq!(md_blocks[0].children[0].text.text, "Definition for term 1");
        assert_eq!(md_blocks[1].text.text, "Term 2");
        assert!(!md_blocks[1].text.runs.is_empty() && md_blocks[1].text.runs.iter().all(|r| r.marks.bold));
        assert_eq!(md_blocks[1].children.len(), 1);
        assert_eq!(md_blocks[1].children[0].text.text, "Definition for term 2 Continued on another line");
    }

    #[test]
    fn github_html_sub_sup_details_comments_and_nested_quotes() {
        let off = super::Off { file: true, ..Default::default() };

        // HTML <sub> and <sup> become real Script inline objects, not parenthesized text.
        let sub_sup = super::markdown_to_blocks("H<sub>2</sub>O and E = mc<sup>2</sup>\n", off);
        assert_eq!(sub_sup.len(), 1);
        assert!(!sub_sup[0].text.text.contains("(2)"), "{:?}", sub_sup[0].text);
        let scripts: Vec<(bool, &str)> = sub_sup[0].text.runs.iter().filter_map(|r| r.marks.inline.as_ref().and_then(|i| i.script())).collect();
        assert_eq!(scripts, [(false, "2"), (true, "2")]);

        // Nested blockquotes (> >) nest as child BlockKind::Quote.
        let quotes = super::markdown_to_blocks("> Outer\n>\n> > Nested blockquote.\n", off);
        assert_eq!(quotes.len(), 1);
        assert_eq!(quotes[0].kind, crate::model::BlockKind::Quote);
        assert!(quotes[0].children.iter().any(|c| c.kind == crate::model::BlockKind::Quote && c.children.first().is_some_and(|n| n.text.text == "Nested blockquote.")), "{quotes:?}");

        // Collapsible <details>: collapsed by default, expanded with `open`, inner Markdown list parsed, no leaked </details>.
        let details = super::markdown_to_blocks("<details>\n  <summary>Click to expand</summary>\n\n  - One\n  - Two\n</details>\n", off);
        assert_eq!(details.len(), 1, "{details:?}");
        assert_eq!(details[0].text.text, "Click to expand");
        assert!(details[0].folded);
        assert_eq!(details[0].children.len(), 2);
        assert_eq!(details[0].children[0].kind, crate::model::BlockKind::Bullet);
        assert_eq!(details[0].children[0].text.text, "One");
        let open_details = super::markdown_to_blocks("<details open>\n  <summary>Open</summary>\n  Body\n</details>\n", off);
        assert_eq!(open_details.len(), 1);
        assert!(!open_details[0].folded);

        // Multi-line HTML comment is hidden instead of leaking raw text.
        let comment = super::markdown_to_blocks("Before\n\n<!--\n  Author: DevTester\n-->\n\nAfter\n", off);
        let texts: Vec<&str> = comment.iter().map(|b| b.text.text.as_str()).collect();
        assert_eq!(texts, ["Before", "After"], "{comment:?}");

        // Embedded <iframe> becomes a clickable card with title and normalized YouTube watch link.
        let iframe = super::markdown_to_blocks(
            "<iframe width=\"560\" height=\"315\" src=\"https://www.youtube.com/embed/dQw4w9WgXcQ\" title=\"YouTube video player\"></iframe>\n",
            off,
        );
        assert_eq!(iframe.len(), 1, "{iframe:?}");
        assert!(matches!(iframe[0].kind, crate::model::BlockKind::Callout { .. }));
        assert_eq!(iframe[0].children[0].text.text, "YouTube video player");
        assert_eq!(iframe[0].children[1].text.text, "https://www.youtube.com/watch?v=dQw4w9WgXcQ");
        assert_eq!(iframe[0].children[0].text.runs[0].marks.link.as_deref(), Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ"));
    }
}
