use super::render;
use dioxus::prelude::*;
use ui::prelude::*;

#[test]
fn markdown_renders_blocks_as_elements() {
    let html = render(|| {
        rsx! {
            Markdown {
                text: "# Title\n\nSome **bold** and `code`.\n\n- one\n- two\n\n3. three\n\n```rust\nlet x = 1;\n```\n\n| a | b |\n|---|--:|\n| 1 | 2 |\n\n> quote\n\n---",
            }
        }
    });
    for part in [
        "<h3",
        "Title</h3>",
        "<strong>bold</strong>",
        "code</code>",
        "<ul",
        "<ol",
        "start=\"3\"",
        "data-slot=\"code-block\"",
        "data-language=\"rust\"",
        "<th",
        "scope=\"col\"",
        "data-align=\"end\"",
        "<blockquote",
        "<hr",
    ] {
        assert!(html.contains(part), "missing {part} in {html}");
    }
}

#[test]
fn markdown_never_renders_html_or_unsafe_links() {
    let html = render(|| {
        rsx! {
            Markdown {
                text: "<img src=x onerror=alert(1)> [click](javascript:alert(1)) [ok](https://example.com)",
            }
        }
    });
    assert!(!html.contains("<img"), "{html}");
    assert!(html.contains("&#60;img"), "{html}");
    assert!(!html.contains("javascript:"), "{html}");
    assert!(html.contains("click"), "the unsafe link's text stays: {html}");
    assert!(html.contains("href=\"https://example.com\""), "{html}");
    assert!(html.contains("rel=\"noopener noreferrer nofollow\""), "{html}");
}

#[test]
fn markdown_heading_level_shifts_headings() {
    let html = render(|| rsx! { Markdown { text: "# One\n## Two\n###### Six", heading_level: 2 } });
    assert!(html.contains("<h2"), "{html}");
    assert!(html.contains("<h3"), "{html}");
    assert!(html.contains("<h6"), "clamped at 6: {html}");
}

#[test]
fn markdown_headings_are_relative_to_the_biggest() {
    let html = render(|| rsx! { Markdown { text: "### Plan\n#### Step" } });
    assert!(html.contains("<h3") && html.contains("<h4"), "{html}");
    assert!(!html.contains("<h5"), "{html}");
}

#[test]
fn markdown_streaming_shows_caret_and_open_code() {
    let html = render(|| rsx! { Markdown { text: "Run:\n```sh\ncargo te", streaming: true } });
    assert!(html.contains("aria-busy=true") || html.contains("aria-busy=\"true\""), "{html}");
    assert!(html.contains("data-streaming=\"true\""), "{html}");
    assert!(html.contains("cargo te"), "{html}");
    assert!(html.contains("data-slot=\"code-block\""), "{html}");
}

#[test]
fn markdown_diff_fence_becomes_a_diff() {
    let html = render(|| rsx! { Markdown { text: "```diff\n-a\n+b\n```" } });
    assert!(html.contains("<ins") && html.contains("<del"), "{html}");
}
