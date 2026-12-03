//! The window's parts for the keyboard: the sidebar, the header and the page. F6 and ⇧F6 take the
//! focus to the next or previous part (VS Code's Focus Next Part, the browsers' F6), to its first
//! control, for the sidebar its tree's cursor (`tree_keys`), for a document its caret; Esc in the sidebar or the header goes back to the
//! document. Tab then walks the part's controls. Neither key reaches into the page's own: the editor
//! keeps its Tab, Esc and Vim keys, F6 is the only key taken there. See docs/design/FOCUS.md.
use crate::app::{View, Workspace};
use gpui::*;

actions!(workspace, [FocusNextPart, FocusPrevPart]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("f6", FocusNextPart, None), KeyBinding::new("shift-f6", FocusPrevPart, None)]);
}

/// The parts' focus handles, on their containers (`part`).
pub struct Parts { pub sidebar: FocusHandle, pub header: FocusHandle, pub page: FocusHandle }
impl Parts { pub fn new(cx: &mut App) -> Self { Parts { sidebar: cx.focus_handle(), header: cx.focus_handle(), page: cx.focus_handle() } } }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part { Sidebar, Header, Page }

/// The part after (or before) `at` among those shown, round the end; from none, the first (last).
pub fn next_part(shown: &[Part], at: Option<Part>, forward: bool) -> Option<Part> {
    crate::design::focus::pick(shown, at.as_ref(), forward).map(|i| shown[i])
}

/// A part's container: its focus handle, never taken by a click (a press on its blank space does what
/// the window's does: the caret stays in the document, else the window has the keys).
pub fn part<E: InteractiveElement>(e: E, handle: &FocusHandle, root: &FocusHandle) -> E {
    let root = root.clone();
    e.track_focus(handle).on_mouse_down(MouseButton::Left, move |_, window, cx| {
        if window.default_prevented() { return }
        // the window's own press: it takes the keys unless a page has the caret (`Workspace::render`)
        let typing = window.context_stack().iter().any(|c| c.contains("Editor"));
        if !typing { window.focus(&root, cx); }
        window.prevent_default();
    })
}

impl Workspace {
    fn parts_shown(&self) -> Vec<Part> {
        let mut v = vec![];
        if self.sidebar_open && !self.focus_mode.on() { v.push(Part::Sidebar); }
        if self.view == View::Doc && !self.focus_mode.on() { v.push(Part::Header); }
        v.push(Part::Page);
        v
    }

    /// The part the keys are in.
    fn part_at(&self, window: &Window, cx: &App) -> Option<Part> {
        let p = &self.parts;
        if p.header.contains_focused(window, cx) { Some(Part::Header) }
        // the window's own keys are the sidebar's (its tree, `tree_keys`)
        else if p.sidebar.contains_focused(window, cx) || (self.focus.is_focused(window) && self.parts_shown().contains(&Part::Sidebar)) { Some(Part::Sidebar) }
        else if p.page.contains_focused(window, cx) || self.editor.as_ref().is_some_and(|e| e.read(cx).focus.contains_focused(window, cx)) { Some(Part::Page) }
        else { None }
    }

    /// F6 / ⇧F6.
    pub(crate) fn focus_part(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(to) = next_part(&self.parts_shown(), self.part_at(window, cx), forward) else { return };
        self.enter_part(to, window, cx);
    }

    fn enter_part(&mut self, to: Part, window: &mut Window, cx: &mut Context<Self>) {
        let handle = match to { Part::Sidebar => self.parts.sidebar.clone(), Part::Header => self.parts.header.clone(), Part::Page => self.parts.page.clone() };
        // a document's part is its caret, where it was
        if to == Part::Page && self.view == View::Doc && let Some(ed) = &self.editor {
            let f = ed.read(cx).focus.clone();
            window.focus(&f, cx);
            return;
        }
        // the sidebar's part is its tree, the cursor on the open page's row
        if to == Part::Sidebar && self.enter_tree(window, cx) { return }
        // a folder's page: its items (`page_keys`)
        if to == Part::Page && self.view != View::Doc && self.page_nav.handle.is_rendered(window) {
            window.focus(&self.page_nav.handle, cx);
            crate::design::focus::show(window);
            cx.notify();
            return;
        }
        let first = crate::design::focus::stops(Some(&handle), window).into_iter().next();
        match first {
            Some(f) => { window.focus(&f, cx); crate::design::focus::show(window); }
            // nothing to Tab to there: the window's keys (the sidebar's rows)
            None => window.focus(&self.focus, cx),
        }
        cx.notify();
    }

    /// Esc in the sidebar or the header: back to the document's caret. False when it isn't for here.
    pub(crate) fn escape_to_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.view != View::Doc || self.editor.is_none() { return false }
        let at = self.part_at(window, cx);
        if !matches!(at, Some(Part::Sidebar | Part::Header)) { return false }
        self.enter_part(Part::Page, window, cx);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Part::*, next_part};

    #[test]
    fn f6_goes_round_the_parts_shown() {
        let all = [Sidebar, Header, Page];
        assert_eq!(next_part(&all, Some(Page), true), Some(Sidebar));
        assert_eq!(next_part(&all, Some(Sidebar), true), Some(Header));
        assert_eq!(next_part(&all, Some(Sidebar), false), Some(Page));
        assert_eq!(next_part(&all, None, true), Some(Sidebar), "from the window's own keys: the first");
        assert_eq!(next_part(&[Page], Some(Page), true), Some(Page), "focus mode: the page alone");
        assert_eq!(next_part(&[Sidebar, Page], Some(Page), true), Some(Sidebar), "a folder's page has no header part");
    }
}
