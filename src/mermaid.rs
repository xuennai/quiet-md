//! Mermaid diagrams (#23). A code block whose language is Mermaid shows its
//! diagram unless switched to its code (`show_code`, saved as `view="code"`).
//! pele-rs (vendor/pele-rs: pure Rust, following Obsidian's Pele 1.13, no
//! dependencies) parses, lays out and writes the SVG on a background thread,
//! coloured from the Theme tokens and in the interface font; text is measured
//! by GPUI's SVG renderer, the resvg that then draws it (`img()`), so labels
//! fit their boxes. A diagram that runs across turns to run down when the
//! text column is too narrow for it. Nothing goes over the network; every
//! platform draws. Results are kept in memory by source, look and width.

use gpui::*;
use rustc_hash::FxHashMap;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::Arc;

/// The code block language (`lang::LANGS`) drawn as a diagram.
pub const LANG: &str = "Mermaid";
/// The renderer: part of the cache key, so an upgrade draws anew.
const VERSION: &str = "pele-rs 0.6.0 06674734";
/// Cached diagrams before the oldest half is dropped.
const MEMORY: usize = 256;
/// Label size in points (Pele's own default is 16; the old renderer drew 14).
const FONT_SIZE: f64 = 14.;
/// The text column's width is rounded down to this step before it reaches
/// the layout, so a window being resized doesn't draw at every pixel.
const WIDTH_STEP: f32 = 40.;

/// A drawn diagram: the SVG at twice its size (so the 1× rasterization GPUI
/// gives an SVG `Image` is sharp on Retina) and its size in points.
#[derive(Clone)]
pub struct Diagram {
    pub image: Arc<Image>,
    pub size: (f32, f32),
}

/// What a block shows: the diagram, or while drawing / after an error, the
/// last diagram that block drew (if any).
#[derive(Clone)]
pub enum Look {
    Ready(Diagram),
    Pending(Option<Diagram>),
    Failed(String, Option<Diagram>),
}

/// How diagrams look now, made on the main thread (the Theme tokens follow
/// its light / dark state): Pele's colours written out as plain values
/// (resvg reads no CSS variables) and the fonts resvg finds.
#[derive(Clone, PartialEq, Debug)]
pub struct Style {
    pub palette: pele_rs::Palette,
    pub font: String,
    pub mono: String,
}

impl Style {
    /// What the cache key takes from the look.
    fn config(&self) -> String {
        let p = &self.palette;
        let mut s = format!("{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}", p.bg, p.fg, p.muted, p.line, p.surface, p.surface_alt, p.border, p.accent, p.critical, self.font, self.mono, FONT_SIZE);
        for c in &p.series { s.push('|'); s.push_str(c); }
        s
    }
}

/// What one drawing asks for besides the source.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Frame {
    /// The text column's width in points, rounded down to `WIDTH_STEP`.
    pub width: f32,
    /// Today, 00:00 UTC, in ms since 1970 (a gantt chart's today marker):
    /// fixed for the day so the same note draws the same.
    pub today: f64,
}

impl Frame {
    pub fn new(width: f32) -> Frame {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.);
        Frame { width: (width / WIDTH_STEP).floor().max(1.) * WIDTH_STEP, today: (ms / 86_400_000.).floor() * 86_400_000. }
    }
}

/// The cache key of `source` drawn with `style` in `frame`.
pub fn key(source: &str, style: &Style, frame: Frame) -> u64 {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for part in [VERSION.as_bytes(), style.config().as_bytes(), &frame.width.to_bits().to_le_bytes(), &frame.today.to_bits().to_le_bytes(), source.as_bytes()] {
        h.update(part);
        h.update([0]);
    }
    u64::from_le_bytes(h.finalize()[..8].try_into().unwrap())
}

/// Pele's root carries its size as `width` / `height` plus a responsive
/// `max-width:100%;height:auto` style; here it is sized at twice that and
/// names its fonts as an attribute too (usvg resolves the root's own
/// `font-family` from it when the style's shorthand confuses it).
fn doubled(svg: &str, (w, h): (f64, f64), font: &str) -> Option<String> {
    let start = svg.find("<svg")?;
    let end = start + svg[start..].find('>')?;
    let root = &svg[start..end];
    let attr = |name: &str| -> Option<(usize, usize)> {
        let i = root.find(&format!(" {name}=\""))?;
        let close = i + name.len() + 3 + root[i + name.len() + 3..].find('"')?;
        Some((i, close + 1))
    };
    let mut cut: Vec<(usize, usize)> = ["width", "height", "font-family"].iter().filter_map(|n| attr(n)).collect();
    cut.sort();
    let mut out = String::with_capacity(svg.len() + 80);
    out.push_str(&svg[..start]);
    let mut at = 0;
    for (a, b) in cut {
        out.push_str(&root[at..a]);
        at = b;
    }
    let root = &root[at..];
    out.push_str(root.strip_suffix('/').unwrap_or(root));
    out.push_str(&format!(" width=\"{}\" height=\"{}\" font-family=\"{}\"", 2. * w, 2. * h, font.replace('&', "&amp;").replace('"', "&quot;")));
    if root.ends_with('/') { out.push('/'); }
    out.push_str(&svg[end..]);
    Some(out)
}

/// `c` as an opaque `#rrggbb`, laid over `under` when translucent.
fn hex(c: Hsla, under: Hsla) -> String {
    let (c, u) = (Rgba::from(c), Rgba::from(under));
    let ch = |x: f32, y: f32| ((x * c.a + y * (1. - c.a)).clamp(0., 1.) * 255.).round() as u8;
    format!("#{:02x}{:02x}{:02x}", ch(c.r, u.r), ch(c.g, u.g), ch(c.b, u.b))
}

/// A font list resvg finds: the interface font (the platform's own sans is
/// a name only the system text stack knows) and a CJK sans for fallback.
fn font() -> String {
    let ui = crate::theme::ui_family();
    let own = if cfg!(target_os = "macos") { "\"Helvetica Neue\", \"PingFang SC\"" } else if cfg!(target_os = "windows") { "\"Segoe UI\", \"Microsoft YaHei\"" } else { "\"Noto Sans\", \"Noto Sans CJK SC\"" };
    if ui == crate::theme::SYSTEM_FONT || ui.starts_with('.') { format!("{own}, sans-serif") } else { format!("\"{}\", {own}, sans-serif", ui.replace('"', "")) }
}

fn mono() -> String {
    let own = if cfg!(target_os = "macos") { "Menlo, \"PingFang SC\"" } else if cfg!(target_os = "windows") { "Consolas, \"Microsoft YaHei\"" } else { "\"Noto Sans Mono\", \"Noto Sans CJK SC\"" };
    format!("{own}, monospace")
}

pub fn style() -> Style {
    use crate::theme::Theme;
    let page = Theme::code_bg();
    let x = |c: Hsla| hex(c, page);
    let accent = Theme::primary();
    let caption = x(Theme::text_caption());
    // Series colours (pie slices, git branches, mindmap and timeline
    // sections, journey sections, chart bars): the callout swatches, whose
    // text Pele picks black or white for from the colour itself.
    let hues = ["blue", "green", "orange", "purple", "red", "yellow", "gray", "blue"];
    let series = hues.map(|h| x(crate::theme::callout_border(h).unwrap_or(accent)));
    Style {
        palette: pele_rs::Palette {
            bg: x(page),
            fg: x(Theme::text()),
            muted: caption.clone(),
            line: caption,
            surface: x(accent.opacity(0.08)),
            surface_alt: x(Theme::bg_overlay()),
            border: x(accent.opacity(0.5)),
            accent: x(accent),
            critical: x(Theme::danger()),
            series,
        },
        font: font(),
        mono: mono(),
    }
}

enum Done {
    Ready(Diagram),
    Failed(String),
}

#[derive(Default)]
struct State {
    done: FxHashMap<u64, Done>,
    /// Insertion order of `done`, to drop the oldest.
    order: VecDeque<u64>,
    /// The last diagram each block drew, kept while a new one draws or fails.
    last: FxHashMap<u64, Diagram>,
    /// The key each block is drawing now: typing asks again per keystroke,
    /// a newer source only starts once the one in flight is back.
    drawing: FxHashMap<u64, u64>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Changes whenever a drawing finishes: rows with diagrams measure again.
pub fn generation() -> u64 { GENERATION.load(std::sync::atomic::Ordering::Relaxed) }

impl State {
    fn insert(&mut self, key: u64, d: Done) {
        if self.done.insert(key, d).is_none() {
            self.order.push_back(key);
        }
        while self.order.len() > MEMORY {
            for k in self.order.drain(..MEMORY / 2) {
                self.done.remove(&k);
            }
        }
    }
}

/// What block `block` (its id) shows for `source` in the current theme and
/// a text column `width` points wide; starts drawing it in the background
/// when nothing is known yet.
pub fn look(block: u64, source: &str, width: f32, cx: &mut App) -> Look {
    let style = style();
    let frame = Frame::new(width);
    let key = key(source, &style, frame);
    let start = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let last = s.last.get(&block).cloned();
        match s.done.get(&key) {
            Some(Done::Ready(d)) => {
                let d = d.clone();
                s.last.insert(block, d.clone());
                return Err(Look::Ready(d));
            }
            Some(Done::Failed(m)) => return Err(Look::Failed(m.clone(), last)),
            None => {}
        }
        // One drawing per block at a time; the row asks again when it lands.
        if s.drawing.contains_key(&block) {
            return Err(Look::Pending(last));
        }
        s.drawing.insert(block, key);
        Ok(last)
    });
    match start {
        Err(look) => look,
        Ok(last) => {
            let (source, renderer) = (source.to_string(), cx.svg_renderer());
            let task = cx.background_executor().spawn(async move { draw(&source, &style, frame, &renderer) });
            cx.spawn(async move |cx| {
                let done = match task.await {
                    Ok(d) => Done::Ready(d),
                    Err(m) => Done::Failed(m),
                };
                STATE.with(|s| {
                    let mut s = s.borrow_mut();
                    s.drawing.remove(&block);
                    if let Done::Ready(d) = &done {
                        s.last.insert(block, d.clone());
                    }
                    s.insert(key, done);
                });
                GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                cx.update(|cx| cx.refresh_windows());
            })
            .detach();
            Look::Pending(last)
        }
    }
}

/// Text measured per diagram, in bytes, before it gives up (a pasted novel).
const TEXT_BUDGET: usize = 1 << 20;

/// Pele's text measured by the resvg that draws it, in the same fonts.
struct Measurer {
    renderer: SvgRenderer,
    font: String,
    mono: String,
    spent: std::rc::Rc<std::cell::Cell<usize>>,
}

impl pele_rs::TextMeasurer for Measurer {
    fn width(&self, text: &str, size: f64, style: pele_rs::Style) -> f64 {
        use pele_rs::Style as S;
        let spent = self.spent.get() + 64 + text.len();
        self.spent.set(spent);
        if spent > TEXT_BUDGET || text.is_empty() { return 0.; }
        let font = SvgTextFont {
            family: if style.has(S::MONO) { &self.mono } else { &self.font },
            size: size as f32,
            weight: if style.has(S::BOLD) { "bold" } else { "normal" },
            style: if style.has(S::ITALIC) { "italic" } else { "normal" },
        };
        self.renderer.measure_text_width(text, &font).map(f64::from).unwrap_or(0.)
    }
}

/// `source` as a diagram (any thread).
pub fn draw(source: &str, style: &Style, frame: Frame, renderer: &SvgRenderer) -> Result<Diagram, String> {
    let spent = std::rc::Rc::new(std::cell::Cell::new(0));
    let measurer = pele_rs::CachingMeasurer::new(Measurer { renderer: renderer.clone(), font: style.font.clone(), mono: style.mono.clone(), spent: spent.clone() }, 4096);
    let options = pele_rs::RenderOptions {
        font_family: Some(style.font.clone()),
        font_family_mono: Some(style.mono.clone()),
        font_size: Some(FONT_SIZE),
        max_width: Some(frame.width as f64),
        // Links would open nothing (the picture is an image); no images
        // are fetched either.
        links: false,
        images: false,
        now: Some(frame.today),
        palette: Some(style.palette.clone()),
        config: Some(series_config(&style.palette.series)),
        measurer: Some(Box::new(measurer)),
        ..Default::default()
    };
    let r = pele_rs::render(source, &options).map_err(message)?;
    if spent.get() > TEXT_BUDGET { return Err(crate::settings::tr("图表文字太多", "The diagram has too much text").into()); }
    let no_size = || crate::settings::tr("图表没有尺寸", "The diagram has no size").to_string();
    if !(r.width.is_finite() && r.height.is_finite() && r.width > 0. && r.height > 0.) { return Err(no_size()); }
    let svg = doubled(&r.svg, (r.width, r.height), &style.font).ok_or_else(no_size)?;
    Ok(Diagram { image: Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes())), size: (r.width as f32, r.height as f32) })
}

/// The series colours once more as Mermaid's theme variables: only for
/// colours named there does Pele pick black or white text from the colour
/// (pie slices, timeline sections, git branch labels).
fn series_config(series: &[String; 8]) -> String {
    let mut vars = serde_json::Map::new();
    for (i, c) in series.iter().enumerate() {
        vars.insert(format!("pie{}", i + 1), c.as_str().into());
        vars.insert(format!("git{i}"), c.as_str().into());
        vars.insert(format!("cScale{i}"), c.as_str().into());
    }
    vars.insert("xyChart".into(), serde_json::json!({ "plotColorPalette": series.join(",") }));
    serde_json::json!({ "themeVariables": vars }).to_string()
}

/// A Pele error as the block shows it: where (line:column), what, and the line with a
/// caret under the spot.
fn message(e: pele_rs::Error) -> String {
    // The first line is all an unknown type has to point at.
    let what = match e.code {
        pele_rs::ErrorCode::Unsupported if e.kind.is_some() => return crate::settings::tr("暂不支持这种图表", "This kind of diagram isn't supported yet").to_string(),
        pele_rs::ErrorCode::Unsupported => return crate::settings::tr("不是 Mermaid 图表", "Not a Mermaid diagram").to_string(),
        _ => e.message.clone(),
    };
    let mut m = if e.line > 0 { format!("{}:{}: {what}", e.line, e.column) } else { what };
    if !e.snippet.is_empty() {
        m.push('\n');
        m.push_str(&e.snippet);
    }
    m
}

#[cfg(test)]
mod tests {
    // Not `super::*`: that brings in gpui's own `test` attribute.
    use super::{Frame, doubled, key};

    fn renderer() -> gpui::SvgRenderer { gpui::SvgRenderer::new(std::sync::Arc::new(crate::assets::Assets)) }
    fn frame() -> Frame { Frame { width: 680., today: 1_780_000_000_000. } }

    #[test]
    fn keys_follow_source_look_and_frame() {
        let (light, dark) = (crate::theme::with_dark(false, super::style), crate::theme::with_dark(true, super::style));
        let src = "flowchart LR\n  A --> B";
        let f = frame();
        assert_eq!(key(src, &light, f), key(src, &light, f));
        assert_ne!(key(src, &light, f), key(src, &dark, f), "light and dark draw differently");
        assert_ne!(key(src, &light, f), key("flowchart LR\n  A --> C", &light, f));
        assert_ne!(key(src, &light, f), key(src, &light, Frame { width: 400., ..f }), "a narrower column may lay out anew");
        assert_ne!(key(src, &light, f), key(src, &light, Frame { today: f.today + 86_400_000., ..f }), "gantt's today moves");
        // Widths within one step share a drawing; days share theirs.
        assert_eq!(Frame::new(681.).width, Frame::new(719.).width);
        assert_eq!(Frame::new(681.).width, 680.);
        assert_eq!(Frame::new(3.).width, 40.);
        assert_eq!(Frame::new(500.).today % 86_400_000., 0.);
    }

    #[test]
    fn roots_are_sized_at_twice_their_size() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" class="pele" viewBox="0 0 180.5 87" width="180.5" height="87" style="max-width:100%"><g/></svg>"#;
        let d = doubled(svg, (180.5, 87.), "\"Helvetica Neue\", sans-serif").unwrap();
        assert_eq!(d, r#"<svg xmlns="http://www.w3.org/2000/svg" class="pele" viewBox="0 0 180.5 87" style="max-width:100%" width="361" height="174" font-family="&quot;Helvetica Neue&quot;, sans-serif"><g/></svg>"#);
        assert_eq!(doubled("not svg", (1., 1.), "x"), None);
    }

    /// One of each supported type: parsed, laid out, drawable by resvg, in both looks.
    #[test]
    fn every_type_draws() {
        let r = renderer();
        for (name, src) in SAMPLES {
            for dark in [false, true] {
                let style = crate::theme::with_dark(dark, super::style);
                let d = super::draw(src, &style, frame(), &r).unwrap_or_else(|e| panic!("{name}: {e}"));
                let svg = std::str::from_utf8(&d.image.bytes).unwrap();
                assert!(!svg.contains("var("), "{name}: resvg reads no CSS variables");
                assert!(!svg.contains("<foreignObject"), "{name}: resvg can't draw HTML labels");
                assert!(svg.contains(&style.palette.fg) || svg.contains(&style.palette.line), "{name}: Theme colours");
                assert!(d.size.0 > 20. && d.size.1 > 20., "{name}: {:?}", d.size);
                r.parse_svg(svg.as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"));
            }
        }
    }

    /// Every sample cut at each line and with a line dropped: an error or a
    /// drawing, never a panic (the app aborts on one).
    #[test]
    fn broken_sources_never_panic() {
        let r = renderer();
        let style = super::style();
        let noise = ["-->", "[", "{{", "%%{init: {}}%%", "\u{2028}", ":::", "\"", "((", "|x|", "end"];
        for (_, src) in SAMPLES {
            let lines: Vec<&str> = src.lines().collect();
            for n in 0..=lines.len() {
                let _ = super::draw(&lines[..n].join("\n"), &style, frame(), &r);
                let mut skip = lines.clone();
                if n < skip.len() { skip.remove(n); }
                let _ = super::draw(&skip.join("\n"), &style, frame(), &r);
                for z in noise {
                    let mut l = lines.clone();
                    l.insert(n.min(l.len()), z);
                    let _ = super::draw(&l.join("\n"), &style, frame(), &r);
                }
            }
        }
    }

    /// Colours come from the Theme tokens, so light and dark differ.
    #[test]
    fn styles_follow_the_theme() {
        let (light, dark) = (crate::theme::with_dark(false, super::style), crate::theme::with_dark(true, super::style));
        assert_ne!(light, dark);
        assert_ne!(light.palette.bg, dark.palette.bg);
        let r = renderer();
        let src = SAMPLES[0].1;
        let (a, b) = (super::draw(src, &light, frame(), &r).unwrap(), super::draw(src, &dark, frame(), &r).unwrap());
        assert_ne!(a.image.bytes, b.image.bytes);
        let svg = std::str::from_utf8(&b.image.bytes).unwrap();
        assert!(svg.contains(&dark.palette.fg), "dark text colour is written out");
    }

    /// A flowchart running across turns to run down in a narrow column.
    #[test]
    fn narrow_columns_turn_wide_flowcharts() {
        let r = renderer();
        let style = super::style();
        let src = "flowchart LR\n  A[One step] --> B[Another step] --> C[A third step] --> D[And the last step]";
        let wide = super::draw(src, &style, Frame { width: 1200., ..frame() }, &r).unwrap();
        let narrow = super::draw(src, &style, Frame { width: 320., ..frame() }, &r).unwrap();
        assert!(wide.size.0 > wide.size.1, "{:?}", wide.size);
        assert!(narrow.size.1 > narrow.size.0, "{:?}", narrow.size);
    }

    #[test]
    fn syntax_errors_say_where() {
        let r = renderer();
        let style = super::style();
        let e = super::draw("flowchart TD\n  A --> B[[[ oops\n", &style, frame(), &r).err().unwrap();
        assert!(e.starts_with("2:"), "{e}");
        assert!(e.contains('^'), "{e}");
        assert_eq!(super::draw("hello there", &style, frame(), &r).err().unwrap(), "Not a Mermaid diagram");
        assert_eq!(super::draw("sankey-beta\n  A,B,10", &style, frame(), &r).err().unwrap(), "This kind of diagram isn't supported yet");
        assert!(super::draw("sequenceDiagram\n  A->>", &style, frame(), &r).is_err());
    }

    /// `FDL_MERMAID_DUMP=<dir> cargo test --release mermaid::tests::dump -- --ignored`:
    /// every sample in both looks as PNG, drawn by resvg at 2× as `img()` does.
    #[test]
    #[ignore]
    fn dump() {
        let Some(dir) = std::env::var_os("FDL_MERMAID_DUMP") else { return };
        let dir = std::path::PathBuf::from(dir);
        let r = renderer();
        let mut opt = resvg::usvg::Options::default();
        opt.fontdb_mut().load_system_fonts();
        for dark in [false, true] {
            let style = crate::theme::with_dark(dark, super::style);
            for (i, (name, src)) in SAMPLES.iter().chain([("flow20", FLOW20)].iter()).enumerate() {
                let d = super::draw(src, &style, frame(), &r).unwrap();
                let tree = resvg::usvg::Tree::from_data(&d.image.bytes, &opt).unwrap();
                let sz = tree.size();
                let mut pm = resvg::tiny_skia::Pixmap::new(sz.width() as u32 + 48, sz.height() as u32 + 48).unwrap();
                let bg = gpui::Rgba::from(crate::theme::with_dark(dark, crate::theme::Theme::code_bg));
                pm.fill(resvg::tiny_skia::Color::from_rgba(bg.r, bg.g, bg.b, 1.).unwrap());
                resvg::render(&tree, resvg::tiny_skia::Transform::from_translate(24., 24.), &mut pm.as_mut());
                pm.save_png(dir.join(format!("{}-{i:02}-{name}.png", if dark { "dark" } else { "light" }))).unwrap();
            }
        }
    }

    /// `FDL_MERMAID_TIMES=1 cargo test --release mermaid::tests::timing -- --nocapture`
    #[test]
    fn timing() {
        let r = renderer();
        let style = super::style();
        let t = web_time::Instant::now();
        super::draw(FLOW20, &style, frame(), &r).unwrap();
        let first = t.elapsed();
        let t = web_time::Instant::now();
        for _ in 0..10 { super::draw(FLOW20, &style, frame(), &r).unwrap(); }
        let warm = t.elapsed() / 10;
        if std::env::var_os("FDL_MERMAID_TIMES").is_some() {
            println!("20-node flowchart: first {first:?}, then {warm:?}");
            for (name, src) in SAMPLES {
                let t = web_time::Instant::now();
                super::draw(src, &style, frame(), &r).unwrap();
                println!("{name}: {:?}", t.elapsed());
            }
        }
    }

    const FLOW20: &str = "flowchart TD
  A[开始] --> B{已登录?}
  B -- 是 --> C[读取文档库]
  B -- 否 --> D[登录页]
  D --> E[输入账号] --> F{校验}
  F -- 失败 --> D
  F -- 成功 --> C
  C --> G[加载侧栏]
  C --> H[加载最近文档]
  G --> I[(索引)]
  H --> I
  I --> J[渲染列表]
  J --> K{有更新?}
  K -- 有 --> L[同步]
  L --> M[合并冲突]
  M --> N[写回磁盘]
  K -- 无 --> O[空闲]
  N --> O
  O --> P((结束))
  E --> Q[忘记密码]
  Q --> R[发送邮件] --> S[重置] --> D
  J --> T[预览]";

    pub(super) const SAMPLES: &[(&str, &str)] = &[
        ("flowchart", "flowchart LR\n  A[开始] --> B{检查}\n  B -- 是 --> C[完成]\n  B -- 否 --> D[重试] --> B"),
        ("sequence", "sequenceDiagram\n  participant U as 用户\n  U->>App: 打开\n  alt 命中\n    App-->>U: 304\n  else\n    App-->>U: 200\n  end\n  Note over U,App: 同步\n  loop 每 30 秒\n    App->>App: 心跳\n  end"),
        ("class", "classDiagram\n  class Animal {\n    +String name\n    +eat() void\n  }\n  Animal <|-- Dog\n  Animal <|-- Cat"),
        ("state", "stateDiagram-v2\n  [*] --> Idle\n  Idle --> Running : start\n  Running --> Idle : stop\n  Running --> [*]"),
        ("er", "erDiagram\n  CUSTOMER ||--o{ ORDER : places\n  CUSTOMER {\n    string name\n  }"),
        ("gantt", "gantt\n  title 计划\n  dateFormat YYYY-MM-DD\n  section 开发\n  解析 :a1, 2026-01-01, 7d\n  布局 :after a1, 10d"),
        ("pie", "pie title 时间\n  \"写作\" : 45\n  \"阅读\" : 30\n  \"整理\" : 25"),
        ("mindmap", "mindmap\n  root((Quiet))\n    编辑\n      块\n    导出\n      PDF"),
        ("journey", "journey\n  title 写笔记\n  section 开始\n    打开应用: 5: 我\n    输入: 3: 我"),
        ("timeline", "timeline\n  title 历史\n  2024 : 原型\n  2025 : 公测 : 插件"),
        ("gitGraph", "gitGraph\n  commit\n  branch dev\n  commit\n  checkout main\n  merge dev"),
        ("quadrantChart", "quadrantChart\n  title Reach\n  x-axis Low --> High\n  y-axis Low --> High\n  A: [0.3, 0.6]\n  B: [0.45, 0.23]"),
        ("xychart", "xychart-beta\n  title \"Sales\"\n  x-axis [jan, feb, mar]\n  y-axis \"Revenue\" 0 --> 100\n  bar [30, 60, 90]\n  line [20, 50, 80]"),
    ];
}
