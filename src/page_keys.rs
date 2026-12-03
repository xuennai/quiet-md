//! A folder page's cards (or rows) from the keyboard (WAI-ARIA's grid / listbox): the items are one
//! tab stop; a cursor item takes ← → (the grid), ↑ ↓ (a row of cards in the grid), Home End, ↩ or
//! Space to open it (in 批量管理, to check it), F2 to rename, ⇧F10 or the menu key for its menu. The
//! cursor follows the items' list, not the cards drawn (the page draws only what shows), and
//! scrolls the page to show its item. See docs/design/FOCUS.md.
use crate::app::{RowMenu, Workspace};
use gpui::*;
use std::cell::{Cell, RefCell};

/// The page's items for the keys: their focus, the cursor, and what the last frame laid out.
pub struct PageNav {
    pub handle: FocusHandle,
    pub cursor: Option<String>,
    /// Cards in a row (1 in the list), and the items in order, as drawn last.
    pub cols: Cell<usize>,
    pub ids: RefCell<Vec<String>>,
    /// The item with the ring this frame.
    pub lit: RefCell<Option<String>>,
}
impl PageNav {
    pub fn new(cx: &mut App) -> Self { PageNav { handle: cx.focus_handle().tab_stop(true), cursor: None, cols: Cell::new(1), ids: RefCell::new(vec![]), lit: RefCell::new(None) } }
}

/// Where `key` takes the cursor at `at` among `n` items `cols` to a row.
pub fn page_step(n: usize, cols: usize, at: Option<usize>, key: &str) -> Option<usize> {
    if n == 0 { return None }
    let cols = cols.max(1);
    let Some(i) = at.filter(|&i| i < n) else { return matches!(key, "left" | "right" | "up" | "down" | "home" | "end").then_some(if key == "end" { n - 1 } else { 0 }) };
    Some(match key {
        "right" if cols > 1 => (i + 1).min(n - 1),
        "left" if cols > 1 => i.saturating_sub(1),
        "down" => if i + cols < n { i + cols } else { i },
        "up" => i.checked_sub(cols).unwrap_or(i),
        "home" => 0,
        "end" => n - 1,
        "pagedown" => (i + cols * 4).min(n - 1),
        "pageup" => i.saturating_sub(cols * 4),
        _ => return None,
    })
}

impl Workspace {
    /// The page's items in their keys' box (`body`: the grid or the list).
    pub(crate) fn page_keys(&self, body: AnyElement, ids: Vec<String>, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        *self.page_nav.ids.borrow_mut() = ids;
        self.page_ring(window);
        // a click doesn't take the focus here (a part's: the window's keys stay as they were)
        crate::regions::part(div().id("page-items"), &self.page_nav.handle, &self.focus).flex_1().min_h_0().flex().flex_col().key_context("PageItems")
            .on_key_down(cx.listener(|w, ev: &KeyDownEvent, window, cx| if w.page_key(&ev.keystroke, window, cx) { cx.stop_propagation() }))
            .child(body).into_any_element()
    }

    /// The cursor's item: where it was, else the first.
    fn page_at(&self) -> Option<usize> {
        let ids = self.page_nav.ids.borrow();
        self.page_nav.cursor.as_ref().and_then(|c| ids.iter().position(|i| i == c)).or((!ids.is_empty()).then_some(0))
    }

    fn page_key(&mut self, k: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.page_nav.handle.is_focused(window) || self.rename.is_some() || self.row_menu.is_some() { return false }
        let m = &k.modifiers;
        let menu = (k.key == "f10" && m.shift && !m.platform && !m.control && !m.alt) || k.key == "menu";
        if !menu && m.modified() { return false }
        let ids = self.page_nav.ids.borrow().clone();
        let at = self.page_at();
        if let Some(i) = at {
            let id = ids[i].clone();
            match k.key.as_str() {
                "enter" | "space" => { self.card_click(&id, window, cx); if self.view == crate::app::View::Folder && self.batch.is_some() { window.focus(&self.page_nav.handle, cx); } cx.notify(); return true }
                "f2" => { self.start_rename(&id, window, cx); return true }
                _ if menu => {
                    let b = self.folder_page.folders.slots.borrow().get(&id).copied();
                    let pos = b.map_or(point(px(0.), px(0.)), |b| point(b.left() + px(16.), b.top() + px(16.)));
                    self.row_menu = Some(RowMenu { id, pos, corner: Anchor::TopLeft, sub: false, batch: false, from: None });
                    cx.notify();
                    return true;
                }
                _ => {}
            }
        }
        let cols = self.page_nav.cols.get();
        let Some(to) = page_step(ids.len(), cols, at, &k.key) else { return false };
        self.page_nav.cursor = Some(ids[to].clone());
        self.page_reveal(to / cols.max(1));
        crate::design::focus::show(window);
        cx.notify();
        true
    }

    /// Scrolls the page so row `row` (of cards, or the list's) shows.
    fn page_reveal(&self, row: usize) {
        let s = if self.folder_page.grid { &self.folder_page.folder_grid_scroll } else { &self.folder_page.folder_list_scroll };
        s.scroll_to_item(row, ScrollStrategy::Nearest);
    }

    /// The item the ring goes on this frame (`PageNav::lit`, read by `card_motion`).
    pub(crate) fn page_ring(&self, window: &Window) {
        let on = crate::design::focus::visible() && self.page_nav.handle.is_focused(window);
        *self.page_nav.lit.borrow_mut() = on.then(|| self.page_at().map(|i| self.page_nav.ids.borrow()[i].clone())).flatten();
    }
}

#[cfg(test)]
mod tests {
    use super::page_step;

    #[test]
    fn arrows_walk_the_grid() {
        // 7 cards, 3 to a row
        assert_eq!(page_step(7, 3, Some(1), "down"), Some(4));
        assert_eq!(page_step(7, 3, Some(4), "down"), Some(4), "no card under it: stays");
        assert_eq!(page_step(7, 3, Some(5), "up"), Some(2));
        assert_eq!(page_step(7, 3, Some(0), "up"), Some(0));
        assert_eq!(page_step(7, 3, Some(2), "right"), Some(3), "on to the next row");
        assert_eq!(page_step(7, 3, Some(6), "right"), Some(6));
        assert_eq!(page_step(7, 3, Some(3), "end"), Some(6));
        assert_eq!(page_step(7, 1, Some(3), "right"), None, "the list: ← → aren't its");
        assert_eq!(page_step(7, 1, Some(3), "down"), Some(4));
        assert_eq!(page_step(7, 3, None, "down"), Some(0));
        assert_eq!(page_step(0, 3, None, "down"), None);
    }
}
