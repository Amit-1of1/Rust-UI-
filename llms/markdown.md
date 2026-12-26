# Markdown

- Copy into your app: `atoll add markdown` or `dx components add markdown --git https://github.com/Amit-1of1/Rust-UI-` (also copies `chat`, `code_block`, `ui_strings`).
- Import: `use crate::components::markdown::*;` after copying, or `use ui::prelude::*;` with the `atoll-ui` crate.

A reply written in Markdown, the way language models write, shown as formatted text:
headings, paragraphs, bulleted and numbered lists, quotes, tables, rules, links, inline
code, bold, italic and strike-through. Fenced code becomes a [`CodeBlock`](code_block)
(a `diff` fence becomes a diff). Use it for an assistant's message inside a
[`ChatMessage`](chat), or for any text from outside the app.

```rust
ChatMessage { role: ChatRole::Assistant, author: "Atoll",
    Markdown { text: reply(), streaming: streaming() }
}
```

## Safe for untrusted text

It reads Markdown into a tree and renders elements; it never sets HTML. Tags in the text
(`<img onerror=...>`, `<script>`) are shown as text. Links keep only `http`, `https`,
`mailto` and in-app addresses (`/path`, `#id`, `?q`); a `javascript:` or `data:` link shows
its words without the link. Links get `rel="noopener noreferrer nofollow"`.

## Streaming

Pass everything received so far with `streaming: true`; it re-reads the whole text each time.
Half-written marks (`**bol`) stay plain until they close, a code fence shows as a code block
as soon as it opens, and a table appears once its `|---|` row arrives. While streaming, a
caret shows at the end and the block is `aria-busy`. The reader in `markdown::parse` is
public, with tests that every prefix of a reply parses.

## Supported Markdown

CommonMark's common parts plus GitHub tables and strike-through. Not supported: raw HTML
(shown as text), reference-style links, images (shown as their link), footnotes, task-list
checkboxes and setext (underlined) headings.

## Component Structure

```rust
Markdown { text, streaming }   // div aria-busy while streaming
//  h3..h6, p, ul/ol > li, blockquote, table (scrollable wrapper), hr, CodeBlock
```

## Accessibility

- Role and name: plain document elements, so headings, lists and tables are announced as
  such. The reply's biggest heading becomes `heading_level` (default 3), whether the model
  wrote `#` or `###`, so a reply sits under the page's own headings and levels never skip
  or pass 6. Table headers are `th scope="col"`.
- Inside a [`ChatLog`](chat), the finished reply is announced once, as plain text with its
  author, when `streaming` turns off (like `StreamingText`); fragments never are.
- Keyboard: links are ordinary links; a wide table scrolls in a focusable wrapper.
- Reduced motion: the streaming caret stops blinking.

## Source

Original to this repo: the reader is written from the CommonMark spec (no parser crate, so
no added download and no HTML output to sanitise).

## Stability

Experimental: new on 2026-12-24 (docs/STABILITY.md).

## API

```rust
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
) -> Element

/// One block of a reply.
pub enum Block {
    /// `#` to `######`; `level` is 1 to 6.
    Heading { level: u8, content: Vec<Inline> },
    Paragraph(Vec<Inline>),
    /// A fenced code block. `language` is the word after the fence (may be empty);
    /// `closed` is false while the closing fence hasn't arrived.
    Code {
        language: String,
        code: String,
        closed: bool,
    },
    /// A bulleted (`start` is `None`) or numbered list.
    List {
        start: Option<u64>,
        items: Vec<Vec<Block>>,
    },
    Quote(Vec<Block>),
    /// A pipe table: header cells, column alignments and body rows.
    Table {
        header: Vec<Vec<Inline>>,
        align: Vec<Align>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    /// `---`, `***` or `___` on a line of its own.
    Rule,
}

/// A table column's alignment, from its separator cell (`:--`, `:-:`, `--:`).
pub enum Align {
    #[default]
    None,
    Start,
    Center,
    End,
}

/// A run of text inside a block.
pub enum Inline {
    Text(String),
    Code(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Strike(Vec<Inline>),
    /// A link whose target passed [`safe_href`]. A link with an unsafe target is kept as its
    /// text only.
    Link {
        href: String,
        content: Vec<Inline>,
    },
    /// A hard line break (two spaces or a backslash at the end of a line).
    Break,
}

/// Parses a whole reply.
pub fn parse(text: &str) -> Vec<Block>

/// The link targets a reply may use: web pages, mail, and links within the app (`/path`,
/// `#anchor`, `?query`, `./relative`). Everything else (`javascript:`, `data:`, `file:`,
/// `vbscript:`, ...) is refused.
pub fn safe_href(href: &str) -> bool

/// Parses inline text: code spans, `**strong**`, `*emphasis*` / `_emphasis_`, `~~strike~~`,
/// `[links](https://...)`, `<https://autolinks>`, backslash escapes and hard breaks.
pub fn parse_inline(text: &str) -> Vec<Inline>

/// The plain text of some inlines (for accessible names and the copy of a heading).
pub fn plain_text(inlines: &[Inline]) -> String
```

## Example

```rust
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::markdown::*;
use dioxus::prelude::*;
use dioxus_sdk_time::sleep;
use std::time::Duration;

const REPLY: &str = r#"### Fixing the date parser

The test fails because `parse` accepts **month 13**. Two changes:

1. Reject months outside `1..=12`.
2. Add a test for the edge cases.

```rust
let month = parts.next()?.parse().ok().filter(|m| (1..=12).contains(m))?;
```

| Input | Before | After |
|:--|:-:|:-:|
| `2026-12-24` | ok | ok |
| `2026-13-01` | ok | *rejected* |

> Raw HTML like <b>this</b> and links like [this](javascript:alert(1)) stay harmless text.

See the [Rust docs](https://doc.rust-lang.org/std/primitive.str.html#method.parse) for `str::parse`."#;

/// A reply that streams in a few characters at a time, re-parsed after every piece. Nothing
/// leaves the page.
#[component]
pub fn Demo() -> Element {
    let mut text = use_signal(|| REPLY.to_string());
    let mut streaming = use_signal(|| false);
    let replay = move |_| {
        if streaming() {
            return;
        }
        text.set(String::new());
        streaming.set(true);
        spawn(async move {
            let chars: Vec<char> = REPLY.chars().collect();
            for chunk in chars.chunks(6) {
                sleep(Duration::from_millis(16)).await;
                text.write().extend(chunk);
            }
            streaming.set(false);
        });
    };
    rsx! {
        div { display: "flex", flex_direction: "column", gap: "1rem", max_width: "40rem",
            Markdown { text: text(), streaming: streaming() }
            div {
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    disabled: streaming(),
                    onclick: replay,
                    "Replay as a stream"
                }
            }
        }
    }
}
```
