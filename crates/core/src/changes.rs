//! Block-level changes between two versions, for tinting one of them in place.
//!
//! The line diff in `diff.rs` answers "what text changed"; this answers "which
//! blocks do I paint". Rows are the document's text-bearing blocks in reading
//! order, compared with an LCS the same way, so an inserted paragraph shifts
//! nothing and a rewritten one is one changed block, not a delete plus an add.
//! Ids are per parse, so marks always belong to the *newer* document passed in:
//! the export is `(new.id, …)`.

use crate::model::{Block, BlockId, BlockKind, Document};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Only in the newer version.
    Added,
    /// Same kind and position, different text.
    Changed,
}

struct Row {
    id: BlockId,
    /// Blocks of a different kind are never "the same block, edited".
    kind: u8,
    text: String,
}

fn kind_tag(k: &BlockKind) -> u8 {
    match k {
        BlockKind::Text => 0,
        BlockKind::Heading { .. } => 1,
        BlockKind::Bullet | BlockKind::Ordered { .. } | BlockKind::Todo { .. } => 2,
        BlockKind::Code { .. } => 3,
        _ => 4,
    }
}

fn rows(blocks: &[Block], out: &mut Vec<Row>) {
    for b in blocks {
        let text = b.text.plain_text();
        // Containers carry no text of their own; their children do the work.
        if !text.trim().is_empty() {
            out.push(Row { id: b.id, kind: kind_tag(&b.kind), text });
        }
        rows(&b.children, out);
    }
}

pub fn block_changes(old: &Document, new: &Document) -> Vec<(BlockId, Change)> {
    let (mut a, mut b) = (vec![], vec![]);
    rows(&old.blocks, &mut a);
    rows(&new.blocks, &mut b);
    let (n, m) = (a.len(), b.len());
    let a_keys: Vec<_> = a.iter().map(|r| (r.kind, r.text.as_str())).collect();
    let b_keys: Vec<_> = b.iter().map(|r| (r.kind, r.text.as_str())).collect();
    let mut out = vec![];
    let (mut old, mut new) = (0, 0);
    for (i, j) in crate::diff::equal_pairs(&a_keys, &b_keys).chain(std::iter::once((n, m))) {
        for (k, row) in b[new..j].iter().enumerate() {
            let paired = k < i - old && a[old + k].kind == row.kind;
            out.push((row.id, if paired { Change::Changed } else { Change::Added }));
        }
        (old, new) = (i + 1, j + 1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Block, BlockKind, RichText};

    fn doc(paras: &[(&str, &str)]) -> Document {
        let mut d = Document::default();
        d.blocks = paras
            .iter()
            .map(|(text, kind)| {
                let k = match *kind {
                    "h" => BlockKind::Heading { level: 1, seq_auto: false },
                    "c" => BlockKind::Code { lang: String::new(), caption: None, wrap: false, show_code: false },
                    _ => BlockKind::Text,
                };
                Block::new(k, RichText::plain(text.to_string()))
            })
            .collect();
        d
    }

    #[test]
    fn identical_documents_change_nothing() {
        let a = doc(&[("one", "p"), ("two", "p")]);
        let b = doc(&[("one", "p"), ("two", "p")]);
        assert!(block_changes(&a, &b).is_empty());
    }

    #[test]
    fn inserted_paragraphs_are_added() {
        let a = doc(&[("one", "p"), ("three", "p")]);
        let b = doc(&[("one", "p"), ("two", "p"), ("three", "p")]);
        let out = block_changes(&a, &b);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].1, Change::Added);
        assert_eq!(b.blocks[1].id, out[0].0);
    }

    #[test]
    fn rewritten_paragraphs_are_changed_not_replaced() {
        let a = doc(&[("one", "p"), ("two", "p")]);
        let b = doc(&[("one", "p"), ("TWO", "p")]);
        let out = block_changes(&a, &b);
        assert_eq!(out, vec![(b.blocks[1].id, Change::Changed)]);
    }

    #[test]
    fn a_different_kind_is_an_addition() {
        let a = doc(&[("one", "p")]);
        let b = doc(&[("one", "h")]);
        assert_eq!(block_changes(&a, &b), vec![(b.blocks[0].id, Change::Added)]);
    }

    #[test]
    fn nested_blocks_are_compared_too() {
        let mut a = doc(&[("", "p")]);
        a.blocks[0].children = vec![Block::new(BlockKind::Text, RichText::plain("inner"))];
        let mut b = doc(&[("", "p")]);
        b.blocks[0].children = vec![Block::new(BlockKind::Text, RichText::plain("INNER"))];
        let out = block_changes(&a, &b);
        assert_eq!(out, vec![(b.blocks[0].children[0].id, Change::Changed)]);
    }
}
