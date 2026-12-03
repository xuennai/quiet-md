//! Code block syntax colouring backed by `syntect` + `two-face` (Sublime Text
//! grammars with the pure-Rust `fancy-regex` engine), mapped onto the active
//! Quiet editor theme tokens (or VS Code Dark+ / Light+ inside Markdown source
//! view). Unknown languages (and Plain Text) stay uncoloured.

use crate::theme::c;
use gpui::Hsla;
use std::ops::Range;
use std::sync::OnceLock;
use two_face::re_exports::syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxReference, SyntaxSet};
use two_face::re_exports::syntect::util::LinesWithEndings;

/// A coloured range; `true` = italic (comments).
pub type Span = (Range<usize>, Hsla, bool);

/// Skip syntect on huge blobs or minified single lines so typing never stalls.
const MAX_HIGHLIGHT_BYTES: usize = 256 * 1024;
const MAX_LINE_BYTES: usize = 4096;

#[derive(Clone, Copy, PartialEq)]
enum Tok {
    Comment,
    Keyword,
    Literal,
    String,
    Number,
    Type,
    Title,
    Tag,
    Attr,
}

thread_local! {
    /// When true (Markdown source view), code & HTML highlighters use the VS Code Dark+ / Light+ palette.
    static VSCODE_PALETTE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn rgb_hex(v: u32) -> Hsla {
    gpui::rgb(v).into()
}

fn vscode_tok_color(t: Tok) -> Hsla {
    let dark = crate::theme::dark();
    rgb_hex(match (dark, t) {
        (true, Tok::Comment) => 0x6a9955,
        (true, Tok::Keyword | Tok::Literal | Tok::Tag) => 0x569cd6,
        (true, Tok::String) => 0xce9178,
        (true, Tok::Number) => 0xb5cea8,
        (true, Tok::Title) => 0xdcdcaa,
        (true, Tok::Type) => 0x4ec9b0,
        (true, Tok::Attr) => 0x9cdcfe,
        (false, Tok::Comment) => 0x008000,
        (false, Tok::Keyword | Tok::Literal) => 0x0000ff,
        (false, Tok::Tag) => 0x800000,
        (false, Tok::String) => 0xa31515,
        (false, Tok::Number) => 0x098658,
        (false, Tok::Title) => 0x795e26,
        (false, Tok::Type) => 0x267f99,
        (false, Tok::Attr) => 0xe50000,
    })
}

fn vscode_md_style(t: fdl_core::markdown::MdToken) -> (Hsla, bool) {
    use fdl_core::markdown::MdToken::*;
    let dark = crate::theme::dark();
    let (hex, italic) = match (dark, t) {
        (true, Heading | Bold) => (0x569cd6, false),
        (true, Italic) => (0x9cdcfe, true),
        (true, Strike | Fence | Punct | Rule | TablePipe | FrontMatterPunct) => (0x808080, false),
        (true, InlineCode | FrontMatterValue) => (0xce9178, false),
        (true, FenceLang | LinkText | Footnote) => (0x4ec9b0, false),
        (true, Quote) => (0x6a9955, true),
        (true, Alert) => (0xc586c0, false),
        (true, ListMarker) => (0x6796e6, false),
        (true, LinkUrl | FrontMatterKey) => (0x9cdcfe, false),
        (true, Math) => (0xdcdcaa, false),
        (false, Heading | Fence) => (0x800000, false),
        (false, Bold) => (0x000080, false),
        (false, Italic) => (0x001080, true),
        (false, Strike | Punct | Rule | TablePipe | FrontMatterPunct) => (0x6e7781, false),
        (false, InlineCode | FrontMatterValue) => (0xa31515, false),
        (false, FenceLang | Footnote) => (0x267f99, false),
        (false, Quote) => (0x008000, true),
        (false, Alert) => (0xaf00db, false),
        (false, ListMarker | LinkText | FrontMatterKey) => (0x0451a5, false),
        (false, LinkUrl) => (0x0000ff, false),
        (false, Math) => (0x795e26, false),
    };
    (rgb_hex(hex), italic)
}

/// The theme's `.token.*` colours (the light code palette by default), or VS Code Dark+ / Light+
/// while colouring Markdown source and its embedded HTML / fenced code blocks.
fn color(t: Tok) -> Hsla {
    if VSCODE_PALETTE.with(|p| p.get()) {
        return vscode_tok_color(t);
    }
    let key = match t {
        Tok::Comment => "syntax.comment",
        Tok::Keyword => "syntax.keyword",
        Tok::Tag => "syntax.tag",
        Tok::Literal => "syntax.literal",
        Tok::Number => "syntax.number",
        Tok::String => "syntax.string",
        Tok::Type => "syntax.type",
        Tok::Attr => "syntax.attr",
        Tok::Title => "syntax.function",
    };
    crate::editor_theme::style().color(key).unwrap_or_else(|| c(0x8d9096))
}

fn syntax_set() -> &'static SyntaxSet {
    static SET: OnceLock<SyntaxSet> = OnceLock::new();
    SET.get_or_init(two_face::syntax::extra_newlines)
}

struct Scopes {
    comment: Scope,
    string: Scope,
    storage_string: Scope,
    meta_mapping_key: Scope,
    meta_interpolation: Scope,
    constant_numeric: Scope,
    constant_lang: Scope,
    constant_char: Scope,
    constant_other: Scope,
    entity_tag: Scope,
    entity_attr: Scope,
    entity_fn: Scope,
    entity_section: Scope,
    entity_type: Scope,
    entity_struct: Scope,
    entity_enum: Scope,
    entity_trait: Scope,
    entity_class: Scope,
    entity_interface: Scope,
    entity_inherited: Scope,
    support_fn: Scope,
    support_macro: Scope,
    support_type: Scope,
    support_type_prop: Scope,
    support_class: Scope,
    support_const: Scope,
    variable_fn: Scope,
    variable_lang: Scope,
    storage_type: Scope,
    storage_type_kw: [Scope; 11],
    keyword_op: Scope,
    keyword_op_word: Scope,
    keyword_decl: Scope,
    keyword: Scope,
    storage: Scope,
    markup_inserted: Scope,
    markup_deleted: Scope,
    markup_changed: Scope,
    meta_diff_range: Scope,
    meta_diff_header: Scope,
}

fn scopes() -> &'static Scopes {
    static SCOPES: OnceLock<Scopes> = OnceLock::new();
    SCOPES.get_or_init(|| {
        let s = |name: &str| Scope::new(name).expect("valid static scope");
        Scopes {
            comment: s("comment"),
            string: s("string"),
            storage_string: s("storage.type.string"),
            meta_mapping_key: s("meta.mapping.key"),
            meta_interpolation: s("meta.interpolation"),
            constant_numeric: s("constant.numeric"),
            constant_lang: s("constant.language"),
            constant_char: s("constant.character"),
            constant_other: s("constant.other"),
            entity_tag: s("entity.name.tag"),
            entity_attr: s("entity.other.attribute-name"),
            entity_fn: s("entity.name.function"),
            entity_section: s("entity.name.section"),
            entity_type: s("entity.name.type"),
            entity_struct: s("entity.name.struct"),
            entity_enum: s("entity.name.enum"),
            entity_trait: s("entity.name.trait"),
            entity_class: s("entity.name.class"),
            entity_interface: s("entity.name.interface"),
            entity_inherited: s("entity.other.inherited-class"),
            support_fn: s("support.function"),
            support_macro: s("support.macro"),
            support_type: s("support.type"),
            support_type_prop: s("support.type.property-name"),
            support_class: s("support.class"),
            support_const: s("support.constant"),
            variable_fn: s("variable.function"),
            variable_lang: s("variable.language"),
            storage_type: s("storage.type"),
            storage_type_kw: [
                s("storage.type.function"),
                s("storage.type.class"),
                s("storage.type.struct"),
                s("storage.type.enum"),
                s("storage.type.trait"),
                s("storage.type.impl"),
                s("storage.type.interface"),
                s("storage.type.var"),
                s("storage.type.let"),
                s("storage.type.const"),
                s("storage.type.def"),
            ],
            keyword_op: s("keyword.operator"),
            keyword_op_word: s("keyword.operator.word"),
            keyword_decl: s("keyword.declaration"),
            keyword: s("keyword"),
            storage: s("storage"),
            markup_inserted: s("markup.inserted"),
            markup_deleted: s("markup.deleted"),
            markup_changed: s("markup.changed"),
            meta_diff_range: s("meta.diff.range"),
            meta_diff_header: s("meta.diff.header"),
        }
    })
}

fn classify_stack(stack: &[Scope]) -> Option<Tok> {
    let sc = scopes();
    for &scope in stack.iter().rev() {
        if sc.comment.is_prefix_of(scope) {
            return Some(Tok::Comment);
        }
        if sc.storage_string.is_prefix_of(scope) {
            return Some(Tok::String);
        }
        if sc.string.is_prefix_of(scope) {
            if stack.iter().any(|&outer| sc.meta_mapping_key.is_prefix_of(outer)) {
                return Some(Tok::Attr);
            }
            return Some(Tok::String);
        }
        if sc.meta_interpolation.is_prefix_of(scope) {
            return None;
        }
        if sc.constant_numeric.is_prefix_of(scope) {
            return Some(Tok::Number);
        }
        if sc.constant_lang.is_prefix_of(scope)
            || sc.constant_char.is_prefix_of(scope)
            || sc.constant_other.is_prefix_of(scope)
            || sc.support_const.is_prefix_of(scope)
        {
            return Some(Tok::Literal);
        }
        if sc.entity_tag.is_prefix_of(scope) {
            return Some(Tok::Tag);
        }
        if sc.entity_attr.is_prefix_of(scope) || sc.support_type_prop.is_prefix_of(scope) {
            return Some(Tok::Attr);
        }
        if sc.entity_fn.is_prefix_of(scope)
            || sc.entity_section.is_prefix_of(scope)
            || sc.variable_fn.is_prefix_of(scope)
            || sc.support_fn.is_prefix_of(scope)
            || sc.support_macro.is_prefix_of(scope)
        {
            return Some(Tok::Title);
        }
        if sc.entity_type.is_prefix_of(scope)
            || sc.entity_struct.is_prefix_of(scope)
            || sc.entity_enum.is_prefix_of(scope)
            || sc.entity_trait.is_prefix_of(scope)
            || sc.entity_class.is_prefix_of(scope)
            || sc.entity_interface.is_prefix_of(scope)
            || sc.entity_inherited.is_prefix_of(scope)
            || sc.support_type.is_prefix_of(scope)
            || sc.support_class.is_prefix_of(scope)
        {
            return Some(Tok::Type);
        }
        if sc.storage_type.is_prefix_of(scope) {
            if sc.storage_type_kw.iter().any(|k| k.is_prefix_of(scope))
                || stack.iter().any(|&s| sc.keyword_decl.is_prefix_of(s))
            {
                return Some(Tok::Keyword);
            }
            return Some(Tok::Type);
        }
        if sc.keyword_op_word.is_prefix_of(scope) {
            return Some(Tok::Keyword);
        }
        if sc.keyword_op.is_prefix_of(scope) {
            return None;
        }
        if sc.keyword.is_prefix_of(scope) || sc.storage.is_prefix_of(scope) || sc.variable_lang.is_prefix_of(scope) {
            return Some(Tok::Keyword);
        }
        if sc.markup_inserted.is_prefix_of(scope) {
            return Some(Tok::Title);
        }
        if sc.markup_deleted.is_prefix_of(scope) {
            return Some(Tok::Keyword);
        }
        if sc.markup_changed.is_prefix_of(scope)
            || sc.meta_diff_range.is_prefix_of(scope)
            || sc.meta_diff_header.is_prefix_of(scope)
        {
            return Some(Tok::Type);
        }
    }
    None
}

fn find_syntax<'a>(ss: &'a SyntaxSet, lang: &str) -> Option<&'a SyntaxReference> {
    let trimmed = lang.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("plain text")
        || trimmed.eq_ignore_ascii_case("plaintext")
        || trimmed.eq_ignore_ascii_case("text")
        || trimmed.eq_ignore_ascii_case("txt")
    {
        return None;
    }
    if trimmed.eq_ignore_ascii_case("shell") {
        return ss.find_syntax_by_token("sh");
    }
    if let Some(s) = ss.find_syntax_by_token(trimmed) {
        return Some(s);
    }
    if let Some((_, token, aliases)) = fdl_core::lang::LANGS.iter().find(|(name, _, _)| *name == trimmed) {
        if let Some(s) = ss.find_syntax_by_token(token) {
            return Some(s);
        }
        for alias in *aliases {
            if let Some(s) = ss.find_syntax_by_token(alias) {
                return Some(s);
            }
        }
    }
    None
}

fn highlight_syntect(lang: &str, text: &str) -> Vec<Span> {
    if text.is_empty() || text.len() > MAX_HIGHLIGHT_BYTES {
        return vec![];
    }
    let ss = syntax_set();
    let Some(syntax) = find_syntax(ss, lang) else {
        return vec![];
    };
    let mut state = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut out: Vec<Span> = vec![];
    let mut line_start = 0usize;

    let mut emit = |range: Range<usize>, tok: Tok| {
        if range.start >= range.end {
            return;
        }
        let col = color(tok);
        let italic = tok == Tok::Comment;
        if let Some(last) = out.last_mut()
            && last.0.end == range.start
            && last.1 == col
            && last.2 == italic
        {
            last.0.end = range.end;
        } else {
            out.push((range, col, italic));
        }
    };

    for line in LinesWithEndings::from(text) {
        if line.len() <= MAX_LINE_BYTES
            && let Ok(ops) = state.parse_line(line, ss)
        {
            let content_len = line.trim_end_matches(['\r', '\n']).len();
            let mut pos = 0usize;
            for (at, op) in ops {
                let end = at.min(content_len);
                if end > pos
                    && let Some(tok) = classify_stack(stack.as_slice())
                {
                    emit(line_start + pos..line_start + end, tok);
                }
                if stack.apply(&op).is_err() {
                    break;
                }
                pos = at.min(line.len());
            }
            if content_len > pos
                && let Some(tok) = classify_stack(stack.as_slice())
            {
                emit(line_start + pos..line_start + content_len, tok);
            }
        }
        line_start += line.len();
    }
    out
}

pub fn spans(lang: &str, text: &str) -> Vec<Span> {
    if lang == "Markdown" {
        return markdown(text);
    }
    highlight_syntect(lang, text)
}

fn markdown(text: &str) -> Vec<Span> {
    use fdl_core::markdown::MdHighlight;

    let prev = VSCODE_PALETTE.with(|p| p.replace(true));
    let mut out = vec![];
    for item in fdl_core::markdown::highlight_spans(text) {
        match item {
            MdHighlight::Token(r, tok) => {
                if r.start < r.end {
                    let (col, italic) = vscode_md_style(tok);
                    out.push((r, col, italic));
                }
            }
            MdHighlight::Html(r) => {
                if r.start < r.end {
                    for (sub, col, it) in highlight_syntect("HTML", &text[r.clone()]) {
                        out.push((r.start + sub.start..r.start + sub.end, col, it));
                    }
                }
            }
            MdHighlight::CodeBlock { range, lang } => {
                if range.start < range.end {
                    let resolved = fdl_core::lang::resolve(&lang);
                    let target = if resolved == fdl_core::lang::PLAIN { lang.as_str() } else { resolved };
                    let sub_spans = if !target.eq_ignore_ascii_case("markdown") && !target.eq_ignore_ascii_case("md") {
                        highlight_syntect(target, &text[range.clone()])
                    } else {
                        vec![]
                    };
                    if sub_spans.is_empty() {
                        let (col, italic) = vscode_md_style(fdl_core::markdown::MdToken::InlineCode);
                        out.push((range, col, italic));
                    } else {
                        for (sub, col, it) in sub_spans {
                            out.push((range.start + sub.start..range.start + sub.end, col, it));
                        }
                    }
                }
            }
        }
    }
    VSCODE_PALETTE.with(|p| p.set(prev));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(lang: &str, text: &str) -> Vec<(String, u32)> {
        spans(lang, text)
            .into_iter()
            .map(|(r, h, _)| {
                let rgb: gpui::Rgba = h.into();
                let v = ((rgb.r * 255.).round() as u32) << 16 | ((rgb.g * 255.).round() as u32) << 8 | (rgb.b * 255.).round() as u32;
                (text[r].to_string(), v)
            })
            .collect()
    }

    #[test]
    fn rust() {
        let k = kinds("Rust", "fn main() {\n    println!(\"hi\"); // x\n    let n: u8 = 3;\n}");
        assert!(k.iter().any(|(s, c)| s == "fn" && *c == 0xb2565c), "{k:?}");
        assert!(k.iter().any(|(s, c)| s == "main" && *c == 0x5f7e43), "{k:?}");
        assert!(k.iter().any(|(s, c)| s.starts_with("println") && *c == 0x5f7e43), "{k:?}");
        assert!(k.iter().any(|(s, c)| s == "\"hi\"" && *c == 0x89713a), "{k:?}");
        assert!(k.iter().any(|(s, c)| s == "// x" && *c == 0x8d9096), "{k:?}");
        assert!(k.iter().any(|(s, c)| s == "let" && *c == 0xb2565c), "{k:?}");
        assert!(k.iter().any(|(s, c)| s == "u8" && *c == 0x3878b1), "{k:?}");
        assert!(k.iter().any(|(s, c)| s == "3" && *c == 0x9759b3), "{k:?}");
    }

    #[test]
    fn markup_tags() {
        let k = kinds("HTML", "<a href=\"x\">t</a>");
        assert!(k.iter().any(|(s, c)| s == "a" && *c == 0xb2565c), "{k:?}");
        assert!(k.iter().any(|(s, c)| s == "href" && *c == 0x3878b1), "{k:?}");
        assert!(k.iter().any(|(s, c)| s == "\"x\"" && *c == 0x89713a), "{k:?}");
    }

    #[test]
    fn python_strings() {
        let k = kinds("Python", "x = f\"a{b}\"\ny = \"\"\"l1\nl2\"\"\"\n\"\"\"doc\"\"\"");
        assert!(k.iter().any(|(s, c)| s.contains("a") && *c == 0x89713a), "{k:?}");
        assert!(k.iter().any(|(s, c)| s.contains("l1") && *c == 0x89713a), "{k:?}");
        assert!(k.iter().any(|(s, c)| s.contains("l2") && *c == 0x89713a), "{k:?}");
        assert!(k.iter().any(|(s, c)| s.contains("doc") && *c == 0x8d9096), "{k:?}");
    }

    #[test]
    fn extra_languages_from_two_face() {
        let ts = kinds("TypeScript", "interface User { id: number; }\n");
        assert!(ts.iter().any(|(s, _)| s == "interface"), "{ts:?}");
        assert!(ts.iter().any(|(s, _)| s == "number"), "{ts:?}");
        let toml = kinds("TOML", "[package]\nname = \"quiet\"\n");
        assert!(toml.iter().any(|(s, _)| s.contains("quiet")), "{toml:?}");
    }

    #[test]
    fn plain_is_uncoloured() {
        assert!(spans("Plain Text", "fn main() {}").is_empty());
    }

    #[test]
    fn markdown_highlights_headings_tags_code_and_links() {
        let src = "---\ntitle: Demo\n---\n# Title\n- See **bold**, `code` and [link](https://example.com)\n> [!NOTE]\n> quoted\n\n<img src=\"a.png\">\n\n```rust\nlet x = 1;\n```\n";
        let k = kinds("Markdown", src);
        assert!(k.iter().any(|(s, _)| s == "title"), "{k:?}");
        assert!(k.iter().any(|(s, _)| s == "# Title"), "{k:?}");
        assert!(k.iter().any(|(s, _)| s == "bold"), "{k:?}");
        assert!(k.iter().any(|(s, _)| s == "`code`"), "{k:?}");
        assert!(k.iter().any(|(s, _)| s == "https://example.com"), "{k:?}");
        assert!(k.iter().any(|(s, _)| s == "[!NOTE]"), "{k:?}");
        assert!(k.iter().any(|(s, _)| s == "img"), "{k:?}");
        assert!(k.iter().any(|(s, _)| s == "src"), "{k:?}");
        assert!(k.iter().any(|(s, _)| s == "let"), "{k:?}");
        assert!(k.iter().any(|(s, _)| s == "1"), "{k:?}");
    }
}
