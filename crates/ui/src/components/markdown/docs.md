# Markdown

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
