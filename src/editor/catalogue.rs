//! 文档目录: the heading outline at the top left of the page, and the page
//! margins that make room for it.

use super::core::TITLE;
use super::render::{TOP, flattens, visible_with_gaps};
use super::view::{Editor, EditorEvent};
use crate::model::*;
use crate::feishu_theme::{self as theme, Theme};
use crate::editor_ui::{TipExt, TipSide, icon, ui_text};
use gpui::{prelude::FluentBuilder, *};
use std::cell::Cell;
use std::rc::Rc;

/// PAGE_MAIN_PADDING: the page's minimum side margin.
const PAD: f32 = 66.;
/// Kept between an outline in the margin and the text: the block handle (42 wide) fits in it.
const GAP: f32 = 52.;
/// CATALOGUE_MAX_UNFOLD_WIDTH: the widest outline; longer headings end in an ellipsis.
const UNFOLD: f32 = 236.5;
/// The narrowest outline (the 展开目录 button and a short heading).
const CAT_MIN: f32 = 88.;
/// The measured width is rounded up to this step, so typing in a heading seldom changes the layout.
const CAT_STEP: f32 = 20.;
/// EDITOR_MIN_EXTRUDING_WIDTH: the narrowest full-width text column beside a pinned catalogue.
const EDITOR_MIN: f32 = 520.;
/// RESPONSE_MAX.
const RESPONSE_MAX: f32 = 265.;
/// Catalogue padding-top; the pin row (PIN_HEIGHT 40) sits below it.
const CAT_TOP: f32 = 54.;
const PIN_H: f32 = 40.;
/// Item height: a 22px line plus 8px padding-bottom.
const ROW_H: f32 = 30.;
/// Indent per level.
const INDENT: f32 = 14.;
/// A heading this close below the viewport top already counts as current.
const ACTIVE_LINE: f32 = 90.;
/// The floating outline's inset from the pane's left edge.
const FLOAT_X: f32 = 8.;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum CatMode {
    /// No headings: no catalogue at all.
    #[default]
    None,
    /// The list is shown in the left margin, this wide.
    Pinned(f32),
    /// Only the 展开目录 button.
    Unpinned,
    /// The margin can't hold the opened list: it floats over the text as a glass panel (飞书's narrow outline).
    Forced,
}

/// Side margins of the text column and the catalogue state for one pane width.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PageLayout {
    pub ml: f32,
    pub mr: f32,
    /// Width of the text column.
    pub content: f32,
    pub cat: CatMode,
}

/// `cat`: the outline's measured width, `None` when there's none to show.
/// A centred column never moves for the outline: the outline sits in the
/// left margin when it fits there and floats over the text otherwise. A
/// full-width column (no `max`) narrows for it while it stays readable.
pub fn page_layout(o: f32, max: Option<f32>, cat: Option<f32>, pinned: bool) -> PageLayout {
    let centered = |cat| {
        let m = max.map_or(PAD, |w| ((o - w) / 2.).max(PAD));
        PageLayout { ml: m, mr: m, content: o - 2. * m, cat }
    };
    let Some(w) = cat else { return centered(CatMode::None) };
    if !pinned {
        return centered(CatMode::Unpinned);
    }
    let c = centered(CatMode::Pinned(w));
    match max {
        None if o - w - GAP - PAD >= EDITOR_MIN => PageLayout { ml: w + GAP, mr: PAD, content: o - w - GAP - PAD, cat: CatMode::Pinned(w) },
        Some(_) if c.ml >= w + GAP => c,
        _ => centered(CatMode::Forced),
    }
}

/// An outline `w` wide (rows whole), clamped and rounded up to a step.
fn cat_width(w: f32) -> f32 {
    ((w / CAT_STEP).ceil() * CAT_STEP).clamp(CAT_MIN, UNFOLD)
}

/// One catalogue row.
#[derive(Clone, Debug)]
pub struct CatEntry {
    pub id: BlockId,
    pub text: SharedString,
    /// 1 for the title and the top heading level present.
    pub level: usize,
    pub h1: bool,
    /// The page list item showing it (or the one hiding it).
    pub item: usize,
}

/// The title plus every heading outside tables and callouts, in page order.
/// Levels are ranks among the heading levels present, so a document of h2
/// and h4 indents only once.
pub fn entries(doc: &Document) -> Vec<CatEntry> {
    fn walk(list: &[Block], item: &mut usize, shown: bool, raw: &mut Vec<(BlockId, String, u8, usize)>) {
        if list.is_empty() {
            return;
        }
        let mut visible = vec![false; list.len()];
        if shown {
            visible_with_gaps(list, TOP).into_iter().for_each(|(i, _)| visible[i] = true);
        }
        for (i, b) in list.iter().enumerate() {
            let row = visible[i];
            if row {
                *item += 1;
            }
            if let BlockKind::Heading { level, .. } = b.kind {
                raw.push((b.id, b.text.text.clone(), level, *item));
            }
            match b.kind {
                BlockKind::Table(_) | BlockKind::Callout { .. } => {}
                _ => walk(&b.children, item, row && flattens(b), raw),
            }
        }
    }
    let mut raw = vec![];
    walk(&doc.blocks, &mut 0, true, &mut raw);
    if raw.is_empty() {
        return vec![];
    }
    // Numbered headings read "1.2 Title".
    let orders = super::core::heading_orders(&doc.blocks);
    for r in &mut raw {
        if let Some(o) = orders.get(&r.0) {
            r.1 = format!("{o} {}", r.1);
        }
    }
    let mut levels: Vec<u8> = raw.iter().map(|r| r.2).collect();
    levels.sort();
    levels.dedup();
    let title = crate::settings::display_title(&doc.title.text);
    // The 文档图标 leads the title entry.
    let title = match &doc.icon {
        Some(icon) => format!("{icon} {title}"),
        None => title.to_string(),
    };
    let mut out = vec![CatEntry { id: TITLE, text: title.into(), level: 1, h1: false, item: 0 }];
    out.extend(raw.into_iter().map(|(id, text, l, item)| CatEntry {
        id,
        text: text.replace('\n', " ").into(),
        level: levels.iter().position(|x| *x == l).unwrap_or(0) + 1,
        h1: l == 1,
        item,
    }));
    out
}

thread_local! {
    /// Last pane size any editor was laid out at, so a newly opened document
    /// gets its margins right on the first frame.
    static PANE: Cell<Size<Pixels>> = const { Cell::new(size(px(1012.), px(736.))) };
}

impl Editor {
    /// The text column's max width: a theme sets 标准 (max-width); 较宽 / 全宽 stay.
    pub(super) fn column_max(&self) -> Option<f32> {
        match self.page_width {
            crate::store::PageWidth::Standard => Some(crate::editor_theme::style().num("page.width")),
            w => w.max(),
        }
    }

    /// Pane size for this frame's layout (last frame's list viewport).
    pub(super) fn pane_size(&self) -> Size<Pixels> {
        let v = self.list.viewport_bounds().size;
        if v.width > px(0.) {
            PANE.with(|p| p.set(v));
            v
        } else {
            PANE.with(|p| p.get())
        }
    }

    /// Width of the text column.
    pub(super) fn content_width(&self) -> f32 {
        self.layout.content
    }

    /// How far a wide page-level table may reach past the text column on
    /// each side: to the page's minimum margin, as in Feishu, but not over
    /// a pinned catalogue (nor nearer to it than that margin).
    pub(super) fn bleed(&self) -> (f32, f32) {
        let l = match self.layout.cat {
            CatMode::Pinned(u) => self.layout.ml - PAD - u.min(RESPONSE_MAX),
            _ => self.layout.ml - PAD,
        };
        (l.max(0.), (self.layout.mr - PAD).max(0.))
    }

    /// Recomputes the outline and the page margins for this frame.
    pub(super) fn update_catalogue(&mut self, window: &mut Window) {
        if self.cat_generation != Some(self.core.generation) {
            self.cat_generation = Some(self.core.generation);
            self.cat_entries = Rc::new(entries(&self.core.doc));
        }
        let key = (self.core.generation, theme::ui_family());
        if self.cat_width.0 != Some(key) {
            self.cat_width = (Some(key), self.measure_catalogue(window));
        }
        let o = f32::from(self.pane_size().width);
        // 外观 › 文档大纲 off, or 专注模式: as a document without headings, no outline and no button
        let shown = !crate::settings::prefs().hide_outline && !self.focus_mode && !self.cat_entries.is_empty();
        self.layout = page_layout(o, self.column_max(), shown.then_some(self.cat_width.1), self.cat_pinned);
    }

    /// The outline's width with every row whole (semibold, as the current row
    /// is drawn), between `CAT_MIN` and `UNFOLD`, rounded up to `CAT_STEP`.
    fn measure_catalogue(&self, window: &mut Window) -> f32 {
        let mut style = window.text_style();
        style.font_family = theme::ui_family().into();
        style.font_weight = FontWeight::SEMIBOLD;
        let widest = self.cat_entries.iter().map(|e| {
            let size = if e.id == TITLE { 14. } else { 13. };
            let runs = crate::editor_ui::ui_runs(&e.text, &TextStyle { font_size: px(size).into(), ..style.clone() }, &[], style.color);
            INDENT * (e.level - 1) as f32 + f32::from(window.text_system().shape_line(e.text.clone(), px(size), &runs, None).width)
        }).fold(0., f32::max);
        // the 4 inset, the 16 fold arrow, the list's 11 trailing, and 2 to spare the ellipsis
        cat_width(widest + 33.)
    }

    /// Scroll-spy: the last heading at most 90px below the viewport top. A
    /// caret move without scrolling selects the heading above the caret.
    /// Runs at paint time, once this frame's block bounds are known; returns
    /// whether the active row changed.
    pub(super) fn update_active(&mut self) -> bool {
        let before = self.cat_active;
        self.spy();
        self.cat_active != before
    }

    fn spy(&mut self) {
        let top = self.list.logical_scroll_top();
        let scroll = (top.item_ix, f32::from(top.offset_in_item).to_bits());
        let head = self.core.sel.head.block;
        let entries = self.cat_entries.clone();
        if entries.is_empty() {
            self.cat_active = None;
            return;
        }
        let scrolled = self.cat_seen.0 != scroll;
        let moved = self.cat_seen.1 != head;
        self.cat_seen = (scroll, head);
        // A clicked entry stays active through its jump (even when the page
        // can't scroll it up to the top).
        if let Some(id) = self.cat_jump
            && entries.iter().any(|e| e.id == id)
            && !moved
        {
            if self.reveal.is_none() {
                self.cat_jump = None;
            }
            return;
        }
        self.cat_jump = None;
        if moved && !scrolled {
            let at = self.item_of_block(head);
            self.cat_active = entries.iter().rev().find(|e| e.item <= at).map(|e| e.id);
        } else if scrolled || self.cat_active.is_none_or(|id| !entries.iter().any(|e| e.id == id)) {
            let view = self.list.viewport_bounds();
            let bounds = self.block_bounds.borrow();
            self.cat_active = entries
                .iter()
                .rev()
                .find(|e| {
                    e.id == TITLE
                        || e.item < top.item_ix
                        || bounds.get(&e.id).is_some_and(|b| b.top() - view.top() <= px(ACTIVE_LINE))
                })
                .map(|e| e.id);
        }
    }

    fn item_of_block(&self, id: BlockId) -> usize {
        self.item_of(id).unwrap_or(0)
    }

    pub(super) fn set_cat_pinned(&mut self, pinned: bool, cx: &mut Context<Self>) {
        self.cat_pinned = pinned;
        cx.emit(EditorEvent::Catalogue(pinned));
        cx.notify();
    }

    fn jump_to_heading(&mut self, id: BlockId, cx: &mut Context<Self>) {
        self.cat_active = Some(id);
        self.cat_jump = Some(id);
        if id == TITLE {
            self.list.scroll_to(ListOffset { item_ix: 0, offset_in_item: px(0.) });
        } else {
            self.core.unfold_to(id);
            if self.core.dirty {
                self.core.dirty = false;
                cx.emit(super::view::EditorEvent::Changed);
            }
            self.reveal = Some((super::render::Reveal::Block(id), 0));
        }
        cx.notify();
    }

    /// A `#heading` link: the outline's jump, with the caret at the heading.
    pub(super) fn go_to_heading(&mut self, id: BlockId, cx: &mut Context<Self>) {
        self.jump_to_heading(id, cx);
        self.core.sel = super::core::Selection::caret(super::core::Pos::new(id, 0));
    }

    pub(super) fn render_catalogue(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mode = self.layout.cat;
        if mode == CatMode::None {
            return None;
        }
        let floating = mode == CatMode::Forced;
        let pinned = self.cat_pinned;
        let pin = crate::design::Button::ghost(SharedString::from(format!("cat-pin-{pinned}")))
            .sized(crate::design::ButtonSize::Xs)
            .absolute()
            // where it is in the margin, as the panel floats out of it
            .left(px(if floating { 14. - FLOAT_X } else { 14. }))
            .top(px(10.))
            .child(icon(if pinned { "catalogue-collapse" } else { "catalogue-list" }, 16., crate::design::color::muted_foreground()))
            .tip_label(if pinned { crate::settings::text("收起目录") } else { crate::settings::text("展开目录") }.into(), TipSide::Above)
            .on_click(cx.listener(move |ed, _, _, cx| ed.set_cat_pinned(!pinned, cx)));

        let pane = self.pane_size();
        let list_w = match mode {
            CatMode::Pinned(u) => Some(u.min(RESPONSE_MAX) - 4.),
            CatMode::Forced => Some(self.cat_width.1.min(f32::from(pane.width) - 2. * FLOAT_X) - 4.),
            _ => None,
        };
        // Below the cover while it is in view.
        let top = CAT_TOP + self.core.doc.cover.as_ref().map_or(0., |_| {
            let at = self.list.logical_scroll_top();
            if at.item_ix == 0 { (super::cover::cover_height(window) - f32::from(at.offset_in_item)).max(0.) } else { 0. }
        });
        let body = list_w.map(|w| self.catalogue_list(w, f32::from(pane.height) - top - PIN_H - 40., window, cx));
        Some(
            div()
                .id("catalogue")
                .absolute()
                .left(px(if floating { FLOAT_X } else { 0. }))
                .top(px(top))
                .pl(px(4.))
                .pt(px(PIN_H))
                .block_mouse_except_scroll()
                .cursor(CursorStyle::Arrow)
                .when(list_w.is_none(), |d| d.w(px(42.)).h(px(PIN_H)).pt_0())
                // Glass over the text: the popover's face, translucent, with its ring and drop, so
                // the list reads as a layer above the page, not as text over text.
                .when(floating, |d| d.bg(crate::design::alpha(crate::design::color::popover(), 0.95)).rounded(px(crate::design::R)).shadow(crate::design::shadow::popover()))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(pin)
                .children(body)
                .into_any_element(),
        )
    }

    fn catalogue_list(&mut self, width: f32, max_h: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        // Catalogue-only folding: hide everything deeper below a folded row.
        let entries = self.cat_entries.clone();
        let mut rows: Vec<(CatEntry, bool)> = vec![];
        let mut hide_below: Option<usize> = None;
        for (i, e) in entries.iter().enumerate() {
            if let Some(l) = hide_below {
                if e.level > l {
                    continue;
                }
                hide_below = None;
            }
            let parent = e.id != TITLE && entries.get(i + 1).is_some_and(|n| n.level > e.level);
            if parent && self.cat_collapsed.contains(&e.id) {
                hide_below = Some(e.level);
            }
            rows.push((e.clone(), parent));
        }
        let active = self.cat_active;
        if active != self.cat_shown_active {
            self.cat_shown_active = active;
            if let Some(ix) = rows.iter().position(|(e, _)| Some(e.id) == active) {
                self.cat_scroll.scroll_to_item(ix, ScrollStrategy::Top);
            }
        }
        let collapsed = self.cat_collapsed.clone();
        let mut style = window.text_style();
        style.font_family = theme::ui_family().into();
        let entity = cx.entity();
        let n = rows.len();
        let rows = Rc::new(rows);
        let h = (n as f32 * ROW_H + 22.).min(max_h.max(ROW_H));
        let scrolls = n as f32 * ROW_H + 22. > h;
        // a list that scrolls runs out to the side, its rows `room_for` clear of the shared scrollbar's lane
        let text_w = if scrolls { width - crate::design::scroll::room_for(0.) } else { width - 11. };
        let list = uniform_list("catalogue-list", n, move |range, window, _| {
            range
                .map(|ix| {
                    let (e, parent) = &rows[ix];
                    let folded = collapsed.contains(&e.id);
                    let title = e.id == TITLE;
                    let size = if title { 14. } else { 13. };
                    let indent = INDENT * (e.level - 1) as f32;
                    let avail = text_w - indent - 16.;
                    let runs = crate::editor_ui::ui_runs(&e.text, &TextStyle { font_size: px(size).into(), ..style.clone() }, &[], style.color);
                    let full_w = window.text_system().shape_line(e.text.clone(), px(size), &runs, None).width;
                    // The outline: quiet secondary rows, the current one in full text colour.
                    let on = Some(e.id) == active;
                    let color = if on { Theme::text() } else { Theme::text_caption() };
                    let (id, ent, ent2) = (e.id, entity.clone(), entity.clone());
                    let group = SharedString::from(format!("cat-row-{ix}"));
                    let row = div()
                        .id(("cat-row", ix))
                        .group(group.clone())
                        .w(px(text_w))
                        .h(px(ROW_H))
                        .pb(px(8.))
                        .pl(px(indent))
                        .flex()
                        .cursor_pointer()
                        .child(
                            div()
                                .id(("cat-fold", ix))
                                .flex_none()
                                .w(px(16.))
                                .h(px(22.))
                                .px(px(3.))
                                .py(px(6.))
                                .when(*parent, |d| {
                                    d.child(
                                        div()
                                            .size(px(10.))
                                            .when(!folded, |d| d.opacity(0.).group_hover(group.clone(), |s| s.opacity(1.)))
                                            .child(
                                                icon(if folded { "triangle-right" } else { "triangle-down" }, 10., Theme::icon())
                                                    .hover(|s| s.text_color(Theme::text())),
                                            ),
                                    )
                                    .on_click(move |_, _, cx| {
                                        cx.stop_propagation();
                                        ent2.update(cx, |ed, cx| {
                                            if !ed.cat_collapsed.remove(&id) {
                                                ed.cat_collapsed.insert(id);
                                            }
                                            cx.notify();
                                        });
                                    })
                                }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .h(px(22.))
                                .text_size(px(size))
                                .line_height(px(22.))
                                .when(title || e.h1 || on, |d| d.font_weight(FontWeight::SEMIBOLD))
                                .text_color(color)
                                .hover(|s| s.text_color(Theme::text()))
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(ui_text(e.text.clone())),
                        )
                        .on_click(move |_, _, cx| ent.update(cx, |ed, cx| ed.jump_to_heading(id, cx)));
                    if f32::from(full_w) > avail { row.tip_label(e.text.to_string(), TipSide::Right) } else { row }
                })
                .collect()
        })
        .track_scroll(&self.cat_scroll)
        .w(px(if scrolls { width } else { width - 11. }))
        .h(px(h))
        // A list that scrolls ends 44 below its last row: GPUI 0.2's
        // uniform_list counted the bottom padding twice.
        .pb(px(if scrolls { 44. } else { 22. }));
        // A list that scrolls keeps the wheel: the page under it stays put.
        let handle = self.cat_scroll.0.borrow().base_handle.clone();
        div().relative().w(px(width)).when(scrolls, |d| d.on_scroll(|_, _, cx| cx.stop_propagation())).child(list).child(self.cat_bar.render(&handle)).into_any_element()
    }
}


#[cfg(test)]
mod tests {
    use super::{CAT_MIN, CatMode, PageLayout, UNFOLD, cat_width, page_layout};

    #[test]
    fn outline_fits_in_the_margin_without_moving_the_text() {
        // 标准 (820) in a wide pane: the margin holds a short outline, the column stays centred.
        let l = page_layout(1380., Some(820.), Some(140.), true);
        assert_eq!((l.ml, l.mr, l.cat), (280., 280., CatMode::Pinned(140.)));
        assert_eq!(page_layout(1380., Some(820.), Some(140.), false).ml, l.ml);
        // a long outline in the same pane floats instead of pushing the column
        let l = page_layout(1380., Some(820.), Some(236.5), true);
        assert_eq!((l.ml, l.mr, l.cat), (280., 280., CatMode::Forced));
    }

    #[test]
    fn narrow_panes_float_the_outline() {
        for o in [500., 800., 1000., 1150.] {
            let l = page_layout(o, Some(820.), Some(140.), true);
            assert_eq!(l.cat, CatMode::Forced, "{o}");
            assert_eq!(l, page_layout(o, Some(820.), Some(140.), false).with_cat(CatMode::Forced));
        }
    }

    #[test]
    fn the_column_never_jumps_while_resizing() {
        // A centred column's margins follow the pane alone, whatever the outline does.
        let mut o = 400.;
        while o < 2400. {
            for w in [CAT_MIN, 180., UNFOLD] {
                let (a, b) = (page_layout(o, Some(820.), Some(w), true), page_layout(o, Some(820.), None, true));
                assert_eq!((a.ml, a.mr), (b.ml, b.mr));
            }
            o += 0.5;
        }
    }

    #[test]
    fn scaled_displays_centre_the_column_with_a_fixed_outline() {
        // Windows at 125% / 150% / 175%: panes of fractional logical width. The column stays
        // centred and the outline keeps its own width, whatever share of the window that is.
        for scale in [1.25f32, 1.5, 1.75] {
            for phys in [1366., 1600., 1920., 2560., 3840.] {
                let o = phys / scale - 280.;
                for (max, w) in [(820., 140.), (1020., 236.5)] {
                    let l = page_layout(o, Some(max), Some(w), true);
                    assert!((l.ml - l.mr).abs() < 1e-3, "{scale} {phys}: {l:?}");
                    assert!(matches!(l.cat, CatMode::Pinned(x) if x == w) || l.cat == CatMode::Forced, "{scale} {phys}: {l:?}");
                }
            }
        }
    }

    #[test]
    fn full_width_narrows_for_the_outline_while_readable() {
        let l = page_layout(1200., None, Some(160.), true);
        assert_eq!((l.ml, l.mr, l.cat), (212., 66., CatMode::Pinned(160.)));
        assert_eq!(page_layout(700., None, Some(160.), true).cat, CatMode::Forced);
    }

    #[test]
    fn widths_round_up_within_bounds() {
        assert_eq!(cat_width(30.), CAT_MIN);
        assert_eq!(cat_width(90.), 100.);
        assert_eq!(cat_width(141.), 160.);
        assert_eq!(cat_width(400.), UNFOLD);
    }

    impl PageLayout {
        fn with_cat(self, cat: CatMode) -> Self { PageLayout { cat, ..self } }
    }
}
