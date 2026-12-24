use crate::components::hooks::use_unique_id;
use crate::components::ui_strings::{fill, use_ui_strings};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/sources/style.css")]
struct Styles;

/// The id prefix of the enclosing [`Sources`], so each [`Source`] gets `<prefix>-<number>`.
#[derive(Clone, PartialEq)]
struct SourcesId(String);

/// The pages an answer used, as a numbered list. Pair it with [`Citation`]s in the answer's
/// text: give the list an `id`, and each citation the same id as `sources` and the source's
/// number, so the citation jumps to its entry.
///
/// # Stability
///
/// Experimental: may change in any release (docs/STABILITY.md).
#[component]
pub fn Sources(
    /// The list's name, shown as its heading (default: "Sources" from the kit's strings).
    #[props(into)]
    label: Option<String>,
    /// The id that [`Citation::sources`] points at. Made up when left out.
    #[props(into)]
    id: Option<String>,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    /// [`Source`] entries, in number order.
    children: Element,
) -> Element {
    let made = use_unique_id("dx-sources");
    let id = id.unwrap_or(made);
    let label = label.unwrap_or_else(|| use_ui_strings().sources);
    let heading = format!("{id}-label");
    let provided = id.clone();
    use_context_provider(move || SourcesId(provided));
    rsx! {
        section {
            id: "{id}",
            aria_labelledby: "{heading}",
            "data-slot": "sources",
            ..merge_attributes(vec![attributes!(section { class: Styles::dx_sources }), attributes]),
            span { id: "{heading}", class: Styles::dx_sources_label, "{label}" }
            ol { class: Styles::dx_sources_list, {children} }
        }
    }
}

/// One entry of [`Sources`]: its number, title (a link when `href` is given), site and an
/// optional quote or note as children.
///
/// # Stability
///
/// Experimental: may change in any release (docs/STABILITY.md).
#[component]
pub fn Source(
    /// The number citations use for it (1, 2, ...).
    number: u32,
    #[props(into)]
    title: String,
    /// The page's address. Only `http(s)` addresses become links; anything else is shown as text.
    #[props(into)]
    href: Option<String>,
    /// The site's name or domain ("docs.rs").
    #[props(into)]
    site: Option<String>,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
    /// A quote or note from the page.
    children: Element,
) -> Element {
    let prefix = try_use_context::<SourcesId>().map(|s| s.0);
    let id = prefix.map(|p| format!("{p}-{number}"));
    let href = href.filter(|h| is_web_link(h));
    rsx! {
        li {
            id,
            value: "{number}",
            "data-slot": "source",
            ..merge_attributes(vec![attributes!(li { class: Styles::dx_source }), attributes]),
            span { class: Styles::dx_source_number, aria_hidden: "true", "{number}" }
            div { class: Styles::dx_source_body,
                if let Some(href) = href {
                    a {
                        class: Styles::dx_source_title,
                        href,
                        rel: "noopener noreferrer nofollow",
                        "{title}"
                    }
                } else {
                    span { class: Styles::dx_source_title, "{title}" }
                }
                if let Some(site) = site {
                    span { class: Styles::dx_source_site, "{site}" }
                }
                div { class: Styles::dx_source_note, {children} }
            }
        }
    }
}

/// A numbered citation in an answer's text: a small superscript link to its entry in a
/// [`Sources`] list (or straight to a page with `href`). Its accessible name is "Source 2"
/// (from the kit's strings), plus the title when given.
///
/// # Stability
///
/// Experimental: may change in any release (docs/STABILITY.md).
#[component]
pub fn Citation(
    number: u32,
    /// The [`Sources`] list's `id`; the citation links to `#<sources>-<number>`.
    #[props(into)]
    sources: Option<String>,
    /// Link straight to this address instead (http or https only).
    #[props(into)]
    href: Option<String>,
    /// The source's title, added to the accessible name and shown as a tooltip.
    #[props(into)]
    title: Option<String>,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let strings = use_ui_strings();
    let number_text = number.to_string();
    let mut name = fill(&strings.source_number, &[("number", &number_text)]);
    if let Some(title) = &title {
        name = format!("{name}: {title}");
    }
    let target = href
        .filter(|h| is_web_link(h))
        .or_else(|| sources.map(|s| format!("#{s}-{number}")));
    rsx! {
        sup {
            "data-slot": "citation",
            ..merge_attributes(vec![attributes!(sup { class: Styles::dx_citation }), attributes]),
            if let Some(target) = target {
                a {
                    class: Styles::dx_citation_link,
                    href: target,
                    aria_label: "{name}",
                    title: title.clone(),
                    "{number}"
                }
            } else {
                span { class: Styles::dx_citation_link, aria_label: "{name}", role: "note", "{number}" }
            }
        }
    }
}

fn is_web_link(href: &str) -> bool {
    let lower = href.trim().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}
