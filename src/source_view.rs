//! Markdown 源码视图: inspect (and for `.md` files, edit) the document's raw
//! Markdown in place using a dedicated single-block monospace `Editor`.
//!
//! Leaving source view (or pressing ⌘S / Ctrl+S) writes edits directly to the
//! `.md` file on disk and adopts them back into the live document via
//! `Store::refresh_external` + `Workspace::adopt_external`.

use crate::app::Workspace;
use crate::design::{Button, ButtonSize};
use crate::editor::core::{Pos, Selection};
use crate::editor::view::{Editor, EditorEvent};
use crate::model::{Block, BlockKind, Document, RichText};
use crate::theme::Theme;
use crate::ui::ToastKind;
use gpui::{prelude::FluentBuilder, *};

actions!(workspace, [ToggleSource]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("cmd-e", ToggleSource, None)]);
}

const BANNER_H: f32 = 40.;

pub struct SourceView {
    pub id: String,
    pub editor: Entity<Editor>,
    /// The source text as last loaded or saved, so unchanged views touch nothing.
    pub initial: String,
    /// True when backed by a writable `.md` file on disk (and not in 阅读模式).
    pub editable: bool,
    pub wrap: bool,
    _sub: Subscription,
}

/// Normalize UTF-8 BOM and CRLF line endings for in-editor display.
fn normalize_source(raw: &str) -> String {
    raw.strip_prefix('\u{feff}').unwrap_or(raw).replace("\r\n", "\n")
}

/// Extract the full plain source text from a single-code-block source editor.
fn extract_source(doc: &Document) -> String {
    let mut out = String::new();
    for (i, b) in doc.blocks.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&b.text.text);
    }
    out
}

impl Workspace {
    /// True when the active document supports switching to Markdown 源码视图.
    pub(crate) fn can_source_view(&self, cx: &App) -> bool {
        self.view == crate::app::View::Doc
            && self.current.is_some()
            && self.history.is_none()
            && self.editor.as_ref().is_some_and(|e| {
                let e = e.read(cx);
                !e.table_file && !e.board_file && !e.board_open()
            })
    }

    pub(crate) fn toggle_source_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.source_view.is_some() {
            self.close_source_view(true, Some(window), cx);
        } else {
            self.open_source_view(window, cx);
        }
    }

    pub(crate) fn open_source_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_source_view(cx) {
            return;
        }
        let (Some(id), Some(ed)) = (self.current.clone(), self.editor.clone()) else { return };
        self.doc_menu = false;
        self.doc_sub = None;
        self.flush(cx);

        let is_md = ed.read(cx).markdown;
        let page_width = ed.read(cx).page_width;
        let path = self.store.file_path(&id);
        let text = if is_md
            && let Some(p) = &path
            && let Ok(raw) = fdl_core::vfs::read_to_string(p)
        {
            normalize_source(&raw)
        } else {
            let front = if is_md { self.store.front_matter_of(&id) } else { String::new() };
            let doc = &ed.read(cx).core.doc;
            fdl_core::markdown::write_file(doc, &front, path.as_deref().and_then(|p| p.parent()))
        };
        let editable = is_md && !self.reading() && path.is_some();

        let block = Block::new(
            BlockKind::Code { lang: "Markdown".into(), caption: None, wrap: true, show_code: true },
            RichText::plain(&text),
        );
        let block_id = block.id;
        let src_doc = Document { blocks: vec![block], ..Default::default() };

        let source_ed = cx.new(|cx| {
            let mut e = Editor::new(src_doc, 0, page_width, window, cx);
            e.source_mode = true;
            e.core.sel = Selection::caret(Pos::new(block_id, 0));
            if !editable {
                e.set_read_only(true, cx);
            }
            e
        });
        let focus = source_ed.read(cx).focus.clone();
        let sub = cx.subscribe_in(&source_ed, window, |this, _, ev: &EditorEvent, _, cx| {
            if matches!(ev, EditorEvent::Save) {
                if this.save_source_view(cx) {
                    this.show_toast(crate::settings::tr("已保存", "Saved"), cx);
                }
            } else if matches!(ev, EditorEvent::Changed) {
                cx.notify();
            }
        });

        self.source_view = Some(SourceView { id, editor: source_ed, initial: text, editable, wrap: true, _sub: sub });
        window.focus(&focus, cx);
        cx.notify();
    }

    /// Persist source edits to disk and adopt them back into the live editor.
    pub(crate) fn save_source_view(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((id, editable, initial, text)) = self.source_view.as_ref().map(|sv| {
            (sv.id.clone(), sv.editable, sv.initial.clone(), extract_source(&sv.editor.read(cx).core.doc))
        }) else {
            return true;
        };
        if !editable || text == initial {
            return true;
        }
        let Some(path) = self.store.file_path(&id) else {
            return false;
        };
        if let Err(e) = fdl_core::vfs::write(&path, text.as_bytes()) {
            self.show_toast_with(
                crate::design::Toast::new(ToastKind::Error, crate::settings::tr("保存源码失败", "Saving source failed"))
                    .description(crate::settings::diagnostic(&e.to_string())),
                cx,
            );
            return false;
        }
        if let Some(sv) = &mut self.source_view {
            sv.initial = text;
        }
        if let Ok(Some(doc)) = self.store.with(Some(&id), |s| s.refresh_external(&id)) {
            self.adopt_external(&id, doc, cx);
        }
        cx.notify();
        true
    }

    /// Leave Markdown 源码视图; when `apply` is true, edits are saved back first.
    pub(crate) fn close_source_view(&mut self, apply: bool, window: Option<&mut Window>, cx: &mut Context<Self>) {
        if self.source_view.is_none() {
            return;
        }
        if apply && !self.save_source_view(cx) {
            return;
        }
        self.source_view = None;
        if let Some(window) = window
            && let Some(ed) = &self.editor
        {
            let focus = ed.read(cx).focus.clone();
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    fn toggle_source_wrap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sv) = &mut self.source_view else { return };
        sv.wrap = !sv.wrap;
        let wrap = sv.wrap;
        sv.editor.update(cx, |e, cx| {
            if let Some(b) = e.core.doc.blocks.first_mut()
                && let BlockKind::Code { wrap: ref mut w, .. } = b.kind
            {
                *w = wrap;
            }
            e.changed_preserving_viewport(window, cx);
        });
        cx.notify();
    }

    /// Mode bar above the source editor: status badge, wrap toggle, copy and exit.
    pub(crate) fn render_source_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let sv = self.source_view.as_ref()?;
        let text = extract_source(&sv.editor.read(cx).core.doc);
        let dirty = sv.editable && text != sv.initial;
        let wrap = sv.wrap;
        let hint = if dirty {
            crate::settings::tr("已修改 · 切回预览或按保存生效", "Modified · applies on exit or save")
        } else if sv.editable {
            crate::settings::tr("可编辑 · 切回预览后自动生效", "Editable · applies when returning to preview")
        } else {
            crate::settings::tr("只读源码预览", "Read-only source preview")
        };
        let copy_text = text;
        Some(
            div()
                .id("source-banner")
                .flex_none()
                .h(px(BANNER_H))
                .px(px(16.))
                .flex()
                .items_center()
                .gap(px(10.))
                .bg(Theme::fill_hover())
                .border_b_1()
                .border_color(Theme::line_divider())
                .child(crate::design::icon("code", 14., Theme::icon()))
                .child(div().flex_none().text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(Theme::text()).child(crate::settings::tr("Markdown 源码", "Markdown Source")))
                .child(div().flex_none().text_size(px(11.)).text_color(Theme::text_caption()).child(hint))
                .child(div().flex_1())
                .child(
                    Button::ghost("source-wrap")
                        .sized(ButtonSize::Tool)
                        .selected(wrap)
                        .label(crate::settings::tr("自动换行", "Wrap"))
                        .on_click(cx.listener(|w, _, window, cx| w.toggle_source_wrap(window, cx))),
                )
                .child(
                    Button::outline("source-copy")
                        .sized(ButtonSize::Tool)
                        .icon("copy")
                        .label(crate::settings::tr("复制", "Copy"))
                        .on_click(cx.listener(move |w, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy_text.clone()));
                            w.show_toast(crate::settings::text("已复制为 Markdown"), cx);
                        })),
                )
                .when(dirty, |d| {
                    d.child(
                        Button::outline("source-discard")
                            .sized(ButtonSize::Tool)
                            .label(crate::settings::tr("放弃更改", "Discard"))
                            .on_click(cx.listener(|w, _, window, cx| w.close_source_view(false, Some(window), cx))),
                    )
                })
                .child(
                    Button::primary("source-done")
                        .sized(ButtonSize::Tool)
                        .label(if dirty { crate::settings::tr("保存并返回", "Save & preview") } else { crate::settings::tr("返回预览", "Back to preview") })
                        .on_click(cx.listener(|w, _, window, cx| w.close_source_view(true, Some(window), cx))),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{extract_source, normalize_source};
    use crate::model::{Block, BlockKind, Document, RichText};

    #[test]
    fn normalize_source_strips_bom_and_crlf() {
        assert_eq!(normalize_source("\u{feff}# Title\r\n\r\nHello\r\n"), "# Title\n\nHello\n");
        assert_eq!(normalize_source("plain\nline"), "plain\nline");
    }

    #[test]
    fn extract_source_joins_blocks() {
        let doc = Document {
            blocks: vec![
                Block::new(BlockKind::Code { lang: "Markdown".into(), caption: None, wrap: true, show_code: true }, RichText::plain("# Hi\n\nBody")),
            ],
            ..Default::default()
        };
        assert_eq!(extract_source(&doc), "# Hi\n\nBody");
    }
}
