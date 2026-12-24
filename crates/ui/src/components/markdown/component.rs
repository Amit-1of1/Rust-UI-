use super::parse::{parse, plain_text, Align, Block, Inline};
use crate::components::chat::{use_chat_announcer, use_message_author};
use crate::components::code_block::CodeBlock;
use crate::components::ui_strings::{fill, use_ui_strings};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};
use std::rc::Rc;

#[css_module("/src/components/markdown/style.css")]
struct Styles;

/// A reply written in Markdown (what language models write), shown as formatted text:
/// headings, paragraphs, lists, quotes, tables, links, and code in a [`CodeBlock`].
///
/// Safe for untrusted text: it never renders HTML from the reply (tags stay visible as
/// text) and only keeps links to web pages, mail and the app itself (`javascript:` and
/// similar links become plain text). Made for streaming: pass everything received so far
/// with `streaming: true`; half-written marks stay plain until they close, and an open code
/// fence shows as a code block straight away. Inside a [`ChatLog`](crate::components::chat::ChatLog)
/// the finished reply is announced once, like [`StreamingText`](crate::components::chat::StreamingText).
///
/// # Stability
///
/// Experimental: may change in any release (docs/STABILITY.md).
#[component]
pub fn Markdown(
    /// The Markdown text (everything received so far).
    #[props(into)]
    text: String,
    /// More text is still coming: shows a caret and marks the reply busy.
    #[props(default)]
    streaming: bool,
    /// The heading level the reply's top headings get (default 3, so a reply's headings sit
    /// under the page's own). Levels are relative: a reply whose biggest heading is `###`
    /// starts there too, so heading levels never skip. Deeper ones follow, up to 6.
    #[props(default = 3)]
    heading_level: u8,
    /// Announce the finished text inside a `ChatLog` (default).
    #[props(default = true)]
    announce: bool,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let blocks = use_memo(use_reactive!(|text| Rc::new(parse(&text))));
    let announcer = use_chat_announcer();
    let author = use_message_author();
    let template = use_ui_strings().message_from;
    let was_streaming = use_hook(|| Rc::new(std::cell::Cell::new(streaming)));
    use_effect(use_reactive!(|streaming| {
        let ended = was_streaming.replace(streaming) && !streaming;
        if !(ended && announce) {
            return;
        }
        let said = blocks_text(&blocks.peek());
        if said.trim().is_empty() {
            return;
        }
        if let Some(announcer) = announcer {
            let line = match &author {
                Some(author) => fill(&template, &[("author", author), ("text", &said)]),
                None => said,
            };
            announcer.announce(line);
        }
    }));

    let blocks = blocks.read().clone();
    // Shift so the reply's biggest heading lands on `heading_level`.
    let base = heading_level.clamp(1, 6) as i16 - top_heading(&blocks).unwrap_or(1) as i16 + 1;
    rsx! {
        div {
            "data-slot": "markdown",
            "data-streaming": streaming.then_some("true"),
            aria_busy: streaming.then_some("true"),
            ..merge_attributes(vec![attributes!(div { class: Styles::dx_markdown }), attributes]),
            for (index , block) in blocks.iter().enumerate() {
                BlockView { key: "{index}", block: block.clone(), base }
            }
            if streaming {
                span { class: Styles::dx_markdown_caret, aria_hidden: "true" }
            }
        }
    }
}

/// The biggest (lowest-numbered) heading level anywhere in the reply.
fn top_heading(blocks: &[Block]) -> Option<u8> {
    blocks
        .iter()
        .filter_map(|block| match block {
            Block::Heading { level, .. } => Some(*level),
            Block::List { items, .. } => items.iter().filter_map(|item| top_heading(item)).min(),
            Block::Quote(inner) => top_heading(inner),
            _ => None,
        })
        .min()
}

/// The reply's text without marks, one block per line, for the announcement.
fn blocks_text(blocks: &[Block]) -> String {
    let mut lines = Vec::new();
    for block in blocks {
        match block {
            Block::Heading { content, .. } | Block::Paragraph(content) => lines.push(plain_text(content)),
            Block::Code { code, .. } => lines.push(code.clone()),
            Block::List { items, .. } => {
                for item in items {
                    lines.push(blocks_text(item));
                }
            }
            Block::Quote(inner) => lines.push(blocks_text(inner)),
            Block::Table { header, rows, .. } => {
                let row = |cells: &Vec<Vec<Inline>>| cells.iter().map(|c| plain_text(c)).collect::<Vec<_>>().join(", ");
                lines.push(row(header));
                for cells in rows {
                    lines.push(row(cells));
                }
            }
            Block::Rule => {}
        }
    }
    lines.join("\n")
}

#[component]
fn BlockView(block: Block, base: i16) -> Element {
    match block {
        Block::Heading { level, content } => {
            let level = (base + level as i16 - 1).clamp(1, 6);
            let class = Styles::dx_markdown_heading;
            let inner = rsx! { Inlines { content } };
            match level {
                1 => rsx! { h1 { class, "data-level": "1", {inner} } },
                2 => rsx! { h2 { class, "data-level": "2", {inner} } },
                3 => rsx! { h3 { class, "data-level": "3", {inner} } },
                4 => rsx! { h4 { class, "data-level": "4", {inner} } },
                5 => rsx! { h5 { class, "data-level": "5", {inner} } },
                _ => rsx! { h6 { class, "data-level": "6", {inner} } },
            }
        }
        Block::Paragraph(content) => rsx! {
            p { class: Styles::dx_markdown_paragraph, Inlines { content } }
        },
        Block::Code { language, code, .. } => rsx! {
            CodeBlock {
                class: Styles::dx_markdown_code,
                code,
                language: (!language.is_empty()).then_some(language.clone()),
                diff: language == "diff" || language == "patch",
            }
        },
        Block::List { start, items } => {
            let children = rsx! {
                for (index , item) in items.into_iter().enumerate() {
                    li { key: "{index}",
                        for (inner , block) in item.into_iter().enumerate() {
                            BlockView { key: "{inner}", block, base }
                        }
                    }
                }
            };
            match start {
                Some(start) => rsx! {
                    ol {
                        class: Styles::dx_markdown_list,
                        start: (start != 1).then(|| start.to_string()),
                        {children}
                    }
                },
                None => rsx! {
                    ul { class: Styles::dx_markdown_list, {children} }
                },
            }
        }
        Block::Quote(inner) => rsx! {
            blockquote { class: Styles::dx_markdown_quote,
                for (index , block) in inner.into_iter().enumerate() {
                    BlockView { key: "{index}", block, base }
                }
            }
        },
        Block::Table { header, align, rows } => rsx! {
            // Scrolls sideways when wide; focusable so the keyboard can scroll it.
            div { class: Styles::dx_markdown_table_wrap, tabindex: "0",
                table { class: Styles::dx_markdown_table,
                    thead {
                        tr {
                            for (index , cell) in header.into_iter().enumerate() {
                                th {
                                    key: "{index}",
                                    scope: "col",
                                    "data-align": align_attr(align.get(index).copied()),
                                    Inlines { content: cell }
                                }
                            }
                        }
                    }
                    tbody {
                        for (row_index , row) in rows.into_iter().enumerate() {
                            tr { key: "{row_index}",
                                for (index , cell) in row.into_iter().enumerate() {
                                    td {
                                        key: "{index}",
                                        "data-align": align_attr(align.get(index).copied()),
                                        Inlines { content: cell }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        Block::Rule => rsx! {
            hr { class: Styles::dx_markdown_rule }
        },
    }
}

fn align_attr(align: Option<Align>) -> Option<&'static str> {
    match align? {
        Align::None => None,
        Align::Start => Some("start"),
        Align::Center => Some("center"),
        Align::End => Some("end"),
    }
}

#[component]
fn Inlines(content: Vec<Inline>) -> Element {
    rsx! {
        for inline in content {
            InlineView { inline }
        }
    }
}

#[component]
fn InlineView(inline: Inline) -> Element {
    match inline {
        Inline::Text(text) => rsx! { "{text}" },
        Inline::Code(code) => rsx! {
            code { class: Styles::dx_markdown_inline_code, "{code}" }
        },
        Inline::Strong(content) => rsx! {
            strong { Inlines { content } }
        },
        Inline::Emphasis(content) => rsx! {
            em { Inlines { content } }
        },
        Inline::Strike(content) => rsx! {
            s { Inlines { content } }
        },
        Inline::Link { href, content } => rsx! {
            a {
                class: Styles::dx_markdown_link,
                href,
                rel: "noopener noreferrer nofollow",
                Inlines { content }
            }
        },
        Inline::Break => rsx! { br {} },
    }
}
