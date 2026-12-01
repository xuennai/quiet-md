//! Line-level diff between two document versions. DocxXML is turned into
//! plain text first, so the view compares what the reader sees rather than
//! markup; Markdown files are compared as written.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Same, Added, Removed }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub kind: Kind,
    pub text: String,
}

/// Beyond this many lines the preview is truncated.
const MAX_LINES: usize = 1200;

/// What a reader sees: block text in document order, one line per paragraph.
pub fn readable(text: &str, markdown: bool) -> String {
    if markdown { return text.to_string() }
    crate::docxml::parse(text).map_or_else(|_| text.to_string(), |d| d.plain_text())
}

fn split<'a>(body: &'a str, overflow: &'a str) -> Vec<&'a str> {
    let mut lines: Vec<_> = body.lines().take(MAX_LINES + 1).collect();
    if lines.len() > MAX_LINES { lines[MAX_LINES] = overflow; }
    lines
}

pub fn diff(old: &str, new: &str, markdown: bool) -> Vec<Line> {
    let overflow = format!("… 仅显示前 {MAX_LINES} 行 / only the first {MAX_LINES} lines");
    let (old, new) = (readable(old, markdown), readable(new, markdown));
    let (a, b) = (split(&old, &overflow), split(&new, &overflow));
    let mut out = Vec::with_capacity(a.len() + b.len());
    for op in similar::capture_diff_slices(similar::Algorithm::Myers, &a, &b) {
        let mut append = |lines: &[&str], kind| out.extend(lines.iter().map(|text| Line { kind, text: (*text).into() }));
        if matches!(op, similar::DiffOp::Equal { .. }) {
            append(&a[op.old_range()], Kind::Same);
        } else {
            append(&a[op.old_range()], Kind::Removed);
            append(&b[op.new_range()], Kind::Added);
        }
    }
    out
}

/// The ordered exact matches shared by history, sync and Markdown saving.
pub(crate) fn equal_pairs<T: Eq + std::hash::Hash>(old: &[T], new: &[T]) -> impl Iterator<Item = (usize, usize)> + use<T> {
    similar::capture_diff_slices(similar::Algorithm::Myers, old, new).into_iter()
        .filter(|op| matches!(op, similar::DiffOp::Equal { .. }))
        .flat_map(|op| op.old_range().zip(op.new_range()))
}

pub fn counts(lines: &[Line]) -> (usize, usize) {
    (
        lines.iter().filter(|l| l.kind == Kind::Added).count(),
        lines.iter().filter(|l| l.kind == Kind::Removed).count(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn added_removed_and_unchanged_lines() {
        let d = diff("one\ntwo\nthree", "one\nTWO\nthree\nfour", true);
        assert_eq!(counts(&d), (2, 1));
        assert_eq!(d[0], Line { kind: Kind::Same, text: "one".into() });
        assert_eq!(d[1], Line { kind: Kind::Removed, text: "two".into() });
        assert_eq!(d[2], Line { kind: Kind::Added, text: "TWO".into() });
        assert_eq!(d[3], Line { kind: Kind::Same, text: "three".into() });
        assert_eq!(d[4], Line { kind: Kind::Added, text: "four".into() });
    }

    #[test]
    fn identical_documents_have_no_changes() {
        let d = diff("<p>a</p>", "<p>a</p>", false);
        assert_eq!(counts(&d), (0, 0));
        assert!(d.iter().all(|l| l.kind == Kind::Same));
    }

    #[test]
    fn xml_markup_is_not_compared() {
        let a = "<title>x</title><p>first</p>";
        let b = "<title>x</title><p>second</p>";
        let d = diff(a, b, false);
        assert_eq!(counts(&d), (1, 1));
        assert!(d.iter().any(|l| l.text == "first" && l.kind == Kind::Removed));
        assert!(d.iter().any(|l| l.text == "second" && l.kind == Kind::Added));
    }

    #[test]
    fn long_documents_are_truncated() {
        let many = (0..MAX_LINES + 100).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
        let d = diff(&many, "", true);
        assert!(d.len() <= MAX_LINES + 1);
    }
}
