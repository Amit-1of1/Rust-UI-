//! Documentation site for the Atoll kit: one page per component (live demo plus its
//! `docs.md`) and the install and theming guides. The page list and the demos come from
//! `generated.rs`, which `atoll registry` writes, so a component can't be left out.

#[rustfmt::skip] // generated, one entry per line
mod generated;
mod examples;
mod landing;
mod port_page;
mod pricing;
mod theme_builder;

use dioxus::prelude::*;
use futures_util::StreamExt;
use generated::{demo, Entry, ENTRIES};
use ui::prelude::*;

const DOCS_CSS: Asset = asset!("/assets/docs.css");
const LANDING_CSS: Asset = asset!("/assets/landing.css");
const TOOLS_CSS: Asset = asset!("/assets/tools.css");

/// The guides: (slug, nav title, file in docs/, its text).
const GUIDES: &[(&str, &str, &str, &str)] = &[
    (
        "start",
        "Getting started",
        "GETTING_STARTED.md",
        include_str!("../../../docs/GETTING_STARTED.md"),
    ),
    (
        "install",
        "Installing components",
        "INSTALL.md",
        include_str!("../../../docs/INSTALL.md"),
    ),
    (
        "theming",
        "Theming",
        "THEMING.md",
        include_str!("../../../docs/THEMING.md"),
    ),
    (
        "brand",
        "Brand and looks",
        "BRAND.md",
        include_str!("../../../docs/BRAND.md"),
    ),
    (
        "foundations",
        "Foundations",
        "FOUNDATIONS.md",
        include_str!("../../../docs/FOUNDATIONS.md"),
    ),
    (
        "composition",
        "Composing components",
        "COMPOSITION.md",
        include_str!("../../../docs/COMPOSITION.md"),
    ),
    (
        "anatomy",
        "Component anatomy",
        "ANATOMY.md",
        include_str!("../../../docs/ANATOMY.md"),
    ),
    (
        "best-practices",
        "Best practices",
        "BEST_PRACTICES.md",
        include_str!("../../../docs/BEST_PRACTICES.md"),
    ),
    (
        "principles",
        "Principles",
        "PRINCIPLES.md",
        include_str!("../../../docs/PRINCIPLES.md"),
    ),
    (
        "support",
        "Browser and OS support",
        "SUPPORT_MATRIX.md",
        include_str!("../../../docs/SUPPORT_MATRIX.md"),
    ),
    (
        "local-libraries",
        "Your own components",
        "LOCAL_LIBRARIES.md",
        include_str!("../../../docs/LOCAL_LIBRARIES.md"),
    ),
    (
        "roadmap",
        "Roadmap",
        "ROADMAP.md",
        include_str!("../../../docs/ROADMAP.md"),
    ),
    (
        "checklist",
        "Core components checklist",
        "CHECKLIST.md",
        include_str!("../../../docs/CHECKLIST.md"),
    ),
    (
        "hard-questions",
        "Hard questions",
        "HARD_QUESTIONS.md",
        include_str!("../../../docs/HARD_QUESTIONS.md"),
    ),
];

/// Where links in a guide that point at other repository files go: a guide's own page when
/// there is one, otherwise the file on GitHub.
const REPO_BLOB: &str = "https://github.com/Amit-1of1/Rust-UI-/blob/main/";

fn main() {
    dioxus::launch(App);
}

/// A link in a guide (a file in `docs/`), as the docs site should point it: another guide's
/// page, or the file on GitHub. Absolute URLs and in-page anchors are kept.
fn guide_link(dest: &str) -> String {
    if dest.starts_with('#') || dest.contains("://") || dest.starts_with("mailto:") {
        return dest.to_string();
    }
    let (path, anchor) = dest.split_once('#').map_or((dest, ""), |(p, a)| (p, a));
    let path = path.trim_start_matches("./");
    if let Some((slug, _, _, _)) = GUIDES.iter().find(|(_, _, file, _)| *file == path) {
        return format!("#{slug}");
    }
    let repo_path = match path.strip_prefix("../") {
        Some(root) => root.to_string(),
        None => format!("docs/{path}"),
    };
    if anchor.is_empty() {
        format!("{REPO_BLOB}{repo_path}")
    } else {
        format!("{REPO_BLOB}{repo_path}#{anchor}")
    }
}

/// A guide's Markdown to HTML, with its links pointed at the docs site or GitHub.
fn guide_markdown(source: &str) -> String {
    render(source, true)
}

/// Markdown to HTML. The input is this repository's own docs, never user text.
fn markdown(source: &str) -> String {
    render(source, false)
}

fn render(source: &str, guide: bool) -> String {
    // The page supplies its own <h1>.
    let body = match source.strip_prefix("# ") {
        Some(rest) => rest.split_once('\n').map_or("", |(_, tail)| tail),
        None => source,
    };
    let mut html = String::new();
    // Tables: the keyboard table generated from each component's contract.toml.
    let parser = pulldown_cmark::Parser::new_ext(body, pulldown_cmark::Options::ENABLE_TABLES).map(
        |event| match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) if guide => pulldown_cmark::Event::Start(pulldown_cmark::Tag::Link {
                link_type,
                dest_url: guide_link(&dest_url).into(),
                title,
                id,
            }),
            other => other,
        },
    );
    pulldown_cmark::html::push_html(&mut html, parser);
    // Code blocks can scroll sideways, so keyboard users must be able to focus them.
    html.replace("<pre>", "<pre tabindex=\"0\">")
}

#[component]
fn App() -> Element {
    let mut page = use_signal(String::new);
    // Keep `page` in step with the URL hash, so links, back and forward all work.
    use_effect(move || {
        spawn(async move {
            let mut hash = hash_changes();
            while let Some(value) = hash.next().await {
                page.set(value);
                // Land on the new page's heading so screen readers announce it.
                land_on_heading();
            }
        });
    });
    let mut filter = use_signal(String::new);
    rsx! {
        ThemeStyles {}
        PersistTheme {}
        document::Stylesheet { href: DOCS_CSS }
        document::Stylesheet { href: LANDING_CSS }
        document::Stylesheet { href: TOOLS_CSS }
        a { class: "docs-skip", href: "#page-title", "Skip to content" }
        Fragment {
            header { class: "docs-header",
                a { class: "docs-brand", href: "#",
                    AtollMark { size: 28 }
                    "Atoll"
                }
                span { class: "docs-tagline", "Accessible, animated components for Dioxus" }
                LookSelect {}
            }
            div { class: "docs-layout",
                nav { class: "docs-nav", "aria-label": "Documentation",
                    Label { html_for: "docs-filter", "Filter components" }
                    Input {
                        id: "docs-filter",
                        r#type: "search",
                        placeholder: "Filter components",
                        value: filter,
                        oninput: move |e: FormEvent| filter.set(e.value()),
                    }
                    h2 { class: "docs-nav-heading", "Guides" }
                    ul {
                        for (slug , title , _, _) in GUIDES {
                            li { key: "{slug}", NavLink { slug, title: *title, current: page() } }
                        }
                        li { NavLink { slug: "theme-builder", title: "Theme builder", current: page() } }
                        li { NavLink { slug: "examples", title: "Example apps", current: page() } }
                        li { NavLink { slug: "port", title: "From shadcn", current: page() } }
                        li { NavLink { slug: "pricing", title: "Pricing", current: page() } }
                    }
                    h2 { class: "docs-nav-heading", "Components" }
                    ul {
                        for entry in ENTRIES.iter().filter(|e| matches(e, &filter())) {
                            li { key: "{entry.name}",
                                NavLink { slug: entry.name, title: entry.title, current: page() }
                            }
                        }
                    }
                }
                main { class: "docs-main", Page { slug: page() } }
            }
        }
    }
}

fn matches(entry: &Entry, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || entry.title.to_lowercase().contains(&q) || entry.name.contains(&q)
}

#[component]
fn NavLink(slug: &'static str, title: &'static str, current: String) -> Element {
    let active = current == slug;
    rsx! {
        a {
            href: "#{slug}",
            "aria-current": if active { "page" },
            {title}
        }
    }
}

/// The page for `slug`. The home page is in the main wasm file; every other page is
/// [`DocPage`], which with `wasm-split` (release builds, scripts/release-web.sh) is one lazy
/// wasm file. The 80 live demos, the props tables and the guides' renderer live there, so the
/// first screen doesn't download them. The home page fetches that file once it is up, so
/// the first click on a link doesn't wait for it.
#[component]
fn Page(slug: String) -> Element {
    if !is_doc_page(&slug) {
        return rsx! {
            landing::LandingPage {}
            div { hidden: true, "aria-hidden": "true",
                SuspenseBoundary { fallback: |_| rsx! {}, DocPage { slug: String::new() } }
            }
        };
    }
    rsx! {
        SuspenseBoundary {
            fallback: |_| rsx! {
                div { class: "docs-loading", Spinner { label: "Loading the page" } }
            },
            DocPage { slug }
        }
    }
}

/// Whether `slug` names a page other than the home page.
fn is_doc_page(slug: &str) -> bool {
    matches!(slug, "pricing" | "theme-builder" | "examples" | "port")
        || GUIDES.iter().any(|(s, _, _, _)| *s == slug)
        || ENTRIES.iter().any(|e| e.name == slug)
}

/// Every page but the home page. One lazy unit, not one per page: the splitter copies code
/// shared by several lazy parts into each of them (docs/GUARDRAILS.md, split builds). An
/// unknown slug renders nothing (the home page uses that to fetch this part early).
#[component(lazy)]
fn DocPage(slug: String) -> Element {
    match slug.as_str() {
        "pricing" => return rsx! { pricing::PricingPage {} },
        "theme-builder" => return rsx! { theme_builder::ThemeBuilderPage {} },
        "examples" => return rsx! { examples::ExamplesPage {} },
        "port" => return rsx! { port_page::PortPage {} },
        _ => {}
    }
    if let Some((_, title, _, source)) = GUIDES.iter().find(|(s, _, _, _)| *s == slug) {
        return rsx! {
            document::Title { "{title} - Atoll" }
            h1 { id: "page-title", tabindex: "-1", "{title}" }
            div { class: "docs-prose", dangerous_inner_html: guide_markdown(source) }
        };
    }
    let Some(entry) = ENTRIES.iter().find(|e| e.name == slug) else {
        return rsx! {};
    };
    rsx! {
        document::Title { "{entry.title} - Atoll" }
        h1 { id: "page-title", tabindex: "-1", "{entry.title}" }
        if entry.has_demo {
            section { "aria-labelledby": "preview-heading",
                h2 { id: "preview-heading", "Preview" }
                div { class: "docs-preview", {demo(entry.name)} }
            }
        }
        div { class: "docs-prose", dangerous_inner_html: markdown(entry.docs) }
        if !entry.props.is_empty() {
            div { class: "docs-prose", dangerous_inner_html: markdown(entry.props) }
        }
        if !entry.contract.is_empty() {
            div { class: "docs-prose", dangerous_inner_html: markdown(entry.contract) }
        }
    }
}

/// Atoll's mark: a ring of reef broken by channels, the lagoon inside it and one island
/// (docs/brand/atoll-mark.svg). Drawn in the theme's accent, so every look recolours it.
#[component]
pub fn AtollMark(size: u32) -> Element {
    rsx! {
        svg {
            class: "atoll-mark",
            width: "{size}",
            height: "{size}",
            view_box: "0 0 32 32",
            "aria-hidden": "true",
            circle { cx: "16", cy: "16", r: "8", style: "fill: var(--accent-color); opacity: 0.25;" }
            path {
                d: "M26.40 14.54A10.5 10.5 0 0 1 15.63 26.49 M9.25 24.04A10.5 10.5 0 0 1 6.56 11.40 M11.40 6.56A10.5 10.5 0 0 1 20.60 6.56",
                fill: "none",
                stroke_width: "4",
                stroke_linecap: "round",
                style: "stroke: var(--accent-color);",
            }
            circle { cx: "18.5", cy: "17.5", r: "2.75", fill: "#f97362" }
        }
    }
}

/// The header's look switcher: the theme presets, remembered between visits by
/// `PersistTheme` (and shared with the gallery when both are served from one place).
#[component]
fn LookSelect() -> Element {
    let theme = use_theme();
    rsx! {
        div { class: "docs-look",
            Label { html_for: "docs-look", "Look" }
            NativeSelect {
                id: "docs-look",
                value: theme.preset(),
                onchange: move |e: FormEvent| theme.set_preset(&e.value()),
                for info in PRESET_INFO {
                    NativeSelectOption { key: "{info.name}", value: info.name, "{info.name}" }
                }
            }
        }
    }
}

// The URL hash and the page heading, without `document::eval`, so the docs run under a strict
// Content-Security-Policy (docs/SECURITY_POLICY.md). Desktop builds still use `eval`.

/// The URL hash (without `#`) now and after every change.
#[cfg(target_arch = "wasm32")]
fn hash_changes() -> futures_channel::mpsc::UnboundedReceiver<String> {
    use wasm_bindgen::prelude::*;
    let (sender, receiver) = futures_channel::mpsc::unbounded();
    let window = web_sys::window().expect("the docs run in a browser");
    let send = move || {
        let hash = web_sys::window()
            .and_then(|w| w.location().hash().ok())
            .unwrap_or_default();
        let _ = sender.unbounded_send(hash.trim_start_matches('#').to_string());
    };
    // Lives as long as the page, like the listener it is.
    let listener = Closure::<dyn FnMut()>::new(send);
    let _ =
        window.add_event_listener_with_callback("hashchange", listener.as_ref().unchecked_ref());
    // The first value comes from a timer, after the first render settles, as the `eval` it
    // replaces did. Sent at once, the page rendered in the very first pass, and on a cached
    // reload the dialog's focus-trap script tag was never added (docs contract rows failed).
    let _ = window.set_timeout_with_callback(listener.as_ref().unchecked_ref());
    listener.forget();
    receiver
}

#[cfg(not(target_arch = "wasm32"))]
fn hash_changes() -> futures_channel::mpsc::UnboundedReceiver<String> {
    let (sender, receiver) = futures_channel::mpsc::unbounded();
    spawn(async move {
        let mut hash = document::eval(
            "const send = () => dioxus.send(location.hash.slice(1));
             window.addEventListener('hashchange', send);
             send();",
        );
        while let Ok(value) = hash.recv::<String>().await {
            if sender.unbounded_send(value).is_err() {
                break;
            }
        }
    });
    receiver
}

/// Scroll to the top and move focus to the page's heading. A page from the lazy part can take
/// a moment to arrive: wait for its heading, but give up if the reader has moved focus in the
/// meantime (typing in the filter, say).
#[cfg(target_arch = "wasm32")]
fn land_on_heading() {
    use wasm_bindgen::JsCast;
    fn sleep(ms: i32) -> wasm_bindgen_futures::JsFuture {
        let promise = js_sys::Promise::new(&mut |resolve, _| {
            if let Some(window) = web_sys::window() {
                let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
            }
        });
        wasm_bindgen_futures::JsFuture::from(promise)
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    window.scroll_to_with_x_and_y(0.0, 0.0);
    let Some(document) = window.document() else {
        return;
    };
    let from = document.active_element();
    spawn(async move {
        let _ = sleep(60).await;
        for _ in 0..100 {
            if document.active_element() != from {
                return;
            }
            if let Some(heading) = document
                .get_element_by_id("page-title")
                .and_then(|h| h.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let options = web_sys::FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = heading.focus_with_options(&options);
                return;
            }
            let _ = sleep(30).await;
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn land_on_heading() {
    let _ = document::eval(
        "window.scrollTo(0, 0);
         const from = document.activeElement;
         let tries = 0;
         const land = () => {
           if (document.activeElement !== from) return;
           const h = document.getElementById('page-title');
           if (h) h.focus({ preventScroll: true });
           else if (++tries < 100) setTimeout(land, 30);
         };
         setTimeout(land, 60);",
    );
}

#[cfg(test)]
mod tests {
    use super::guide_link;

    #[test]
    fn guide_links_go_to_pages_or_github() {
        assert_eq!(guide_link("COMPOSITION.md"), "#composition");
        assert_eq!(guide_link("ROADMAP.md#now"), "#roadmap");
        assert_eq!(
            guide_link("VERSIONING.md#support-while-0x"),
            "https://github.com/Amit-1of1/Rust-UI-/blob/main/docs/VERSIONING.md#support-while-0x"
        );
        assert_eq!(
            guide_link("../CONTRIBUTING.md"),
            "https://github.com/Amit-1of1/Rust-UI-/blob/main/CONTRIBUTING.md"
        );
        assert_eq!(guide_link("#theme-builder"), "#theme-builder");
        assert_eq!(
            guide_link("https://dioxuslabs.com"),
            "https://dioxuslabs.com"
        );
    }
}
