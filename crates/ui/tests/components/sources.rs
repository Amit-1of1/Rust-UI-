use super::render;
use dioxus::prelude::*;
use ui::prelude::*;

#[test]
fn sources_list_names_itself_and_numbers_entries() {
    let html = render(|| {
        rsx! {
            Sources { id: "s",
                Source { number: 1, title: "Docs", href: "https://docs.rs", site: "docs.rs" }
                Source { number: 2, title: "Local", href: "javascript:alert(1)", "A note" }
            }
        }
    });
    assert!(html.contains("<section"), "{html}");
    assert!(html.contains("aria-labelledby=\"s-label\""), "{html}");
    assert!(html.contains(">Sources<"), "{html}");
    assert!(html.contains("id=\"s-1\"") && html.contains("id=\"s-2\""), "{html}");
    assert!(html.contains("href=\"https://docs.rs\""), "{html}");
    assert!(!html.contains("javascript:"), "unsafe address shown as text only: {html}");
    assert!(html.contains("A note"), "{html}");
}

#[test]
fn citation_links_to_its_source_with_a_name() {
    let html = render(|| rsx! { Citation { number: 2, sources: "s", title: "Docs" } });
    assert!(html.contains("<sup"), "{html}");
    assert!(html.contains("href=\"#s-2\""), "{html}");
    assert!(html.contains("aria-label=\"Source 2: Docs\""), "{html}");
}

#[test]
fn citation_can_link_straight_to_a_page() {
    let html = render(|| rsx! { Citation { number: 1, href: "https://example.com" } });
    assert!(html.contains("href=\"https://example.com\""), "{html}");
    assert!(html.contains("aria-label=\"Source 1\""), "{html}");
}
