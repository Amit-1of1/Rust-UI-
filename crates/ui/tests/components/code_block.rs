use super::render;
use dioxus::prelude::*;
use ui::prelude::*;

#[test]
fn code_block_shows_code_as_text_with_title_and_copy() {
    let html = render(|| {
        rsx! { CodeBlock { title: "main.rs", language: "rust", code: "fn main() {{}}\n<script>x</script>\n" } }
    });
    assert!(html.contains("role=\"group\""), "{html}");
    assert!(html.contains("aria-label=\"main.rs\""), "{html}");
    assert!(html.contains("data-language=\"rust\""), "{html}");
    assert!(html.contains("&#60;script&#62;"), "markup must stay text: {html}");
    assert!(!html.contains("<script>"), "{html}");
    assert!(html.contains("Copy code"), "{html}");
    assert!(html.contains("tabindex=\"0\""), "the scroll area must be focusable: {html}");
    // Trailing newline dropped: two lines, not three.
    assert_eq!(html.matches("dx-code-block-line").count(), 2, "{html}");
}

#[test]
fn code_block_numbers_and_highlights_lines() {
    let html = render(|| {
        rsx! { CodeBlock { code: "a\nb\nc", line_numbers: true, highlight: vec![11], start_line: 10, copy: false } }
    });
    for n in ["10", "11", "12"] {
        assert!(html.contains(&format!("aria-hidden=\"true\">{n}<")), "missing number {n}: {html}");
    }
    assert_eq!(html.matches("data-highlighted=\"true\"").count(), 1, "{html}");
    assert!(!html.contains("Copy code"), "{html}");
    assert!(!html.contains("role=\"group\""), "no name, no group: {html}");
}

#[test]
fn code_block_marks_diff_lines_with_ins_and_del() {
    let html = render(|| {
        rsx! { CodeBlock { code: "--- a\n+++ b\n@@ -1 +1 @@\n-old\n+new\n same", diff: true } }
    });
    assert_eq!(html.matches("<ins").count(), 1, "{html}");
    assert_eq!(html.matches("<del").count(), 1, "{html}");
    assert_eq!(html.matches("data-diff=\"header\"").count(), 3, "{html}");
    assert!(html.contains(">+new<") && html.contains(">-old<"), "the +/- stays visible: {html}");
}

#[test]
fn diff_line_kinds() {
    assert_eq!(DiffLine::of("+x"), DiffLine::Added);
    assert_eq!(DiffLine::of("-x"), DiffLine::Removed);
    assert_eq!(DiffLine::of("+++ b/x"), DiffLine::Header);
    assert_eq!(DiffLine::of("@@ -1 +1 @@"), DiffLine::Header);
    assert_eq!(DiffLine::of(" x"), DiffLine::Context);
    assert_eq!(DiffLine::of(""), DiffLine::Context);
}
