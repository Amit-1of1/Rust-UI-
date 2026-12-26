# Code block

- Copy into your app: `atoll add code_block` or `dx components add code_block --git https://github.com/Amit-1of1/Rust-UI-` (also copies `hooks`, `icons`, `tool_call`, `ui_strings`).
- Import: `use crate::components::code_block::*;` after copying, or `use ui::prelude::*;` with the `atoll-ui` crate.

Code, terminal output, logs or a diff, in a scrollable block with an optional title, line
numbers, highlighted lines and a copy button. The text is shown exactly as given: nothing in
it is run or read as markup, so it is safe for a model's output. With `diff: true`, lines
starting with `+` and `-` are marked as added and removed. `compact` is the small size for
tool output inside a [`ToolCall`](tool_call).

```rust
CodeBlock { title: "src/main.rs", language: "rust", code: source, line_numbers: true, highlight: vec![3] }
CodeBlock { language: "diff", code: patch, diff: true }
CodeBlock { language: "sh", code: "cargo test", compact: true }
```

## Component Structure

```rust
CodeBlock {               // div role="group" named by title or language
    // header: title, language, `actions`, copy button
    // pre tabindex="0" > code > one line element per line
}
```

## Accessibility

- Role and name: a `group` named by `title` (or `language`) when one is given. The code is a
  `pre`/`code` with `tabindex="0"`, so the keyboard can reach and scroll a long block.
- Line numbers are `aria-hidden` and not selectable, so a copy or a screen reader gets only
  the code.
- Diff lines are `<ins>` and `<del>`, which some screen readers announce, and keep their `+`
  and `-`, so colour is never the only cue. Forced-colours mode outlines them instead.
- The copy button says "Copy code", then "Copied" in a polite live region (strings
  `copy_code`, `copied`). It works on the web (Clipboard API, secure context); on desktop and
  native it does nothing, and the text stays selectable.
- Keyboard: Tab to the copy button and to the code; arrow keys scroll it.
- Reduced motion: no motion.

Syntax colouring is not built in (it would add a large grammar crate to every app); the
`data-language` attribute is there for an app that adds its own.

## Source

Original to this repo. The feature list (title, line numbers, highlighted and diff lines,
copy) follows shadcn/ui's Code Block (MIT, October 2026); no code was copied.

## Stability

Experimental: new on 2026-12-24 (docs/STABILITY.md).

## API

```rust
/// What a line of a diff does.
pub enum DiffLine {
    /// A line starting with `+` (not the `+++` file header).
    Added,
    /// A line starting with `-` (not the `---` file header).
    Removed,
    /// A `@@ ... @@` hunk header or a `+++`/`---`/`diff` file header.
    Header,
    /// Unchanged context.
    Context,
}

/// Code, terminal output, logs or a diff, in a scrollable block with an optional title,
/// line numbers, highlighted lines and a copy button.
///
/// The text is shown as it is: nothing in it is run or read as markup. With `diff`, lines
/// starting with `+` and `-` are marked as added and removed (`<ins>`/`<del>`, so a screen
/// reader can say so, and the `+`/`-` stays visible, so colour is never the only cue).
///
/// # Stability
///
/// Experimental: may change in any release (docs/STABILITY.md).
#[component]
pub fn CodeBlock(
    /// The text to show. Trailing newlines are dropped.
    #[props(into)]
    code: String,
    /// The language, shown in the header ("rust", "sh") and set as `data-language`.
    #[props(into)]
    language: Option<String>,
    /// A header title, such as a file name. Also names the block for screen readers.
    #[props(into)]
    title: Option<String>,
    /// Show line numbers. They are not selected or copied with the code.
    #[props(default)]
    line_numbers: bool,
    /// Lines to highlight, counted from 1.
    #[props(default)]
    highlight: Vec<usize>,
    /// Treat the code as a unified diff.
    #[props(default)]
    diff: bool,
    /// Wrap long lines instead of scrolling sideways.
    #[props(default)]
    wrap: bool,
    /// Show the copy button (web only; elsewhere the text stays selectable).
    #[props(default = true)]
    copy: bool,
    /// Smaller type and padding, for tool output inside a [`ToolCall`](crate::components::tool_call::ToolCall).
    #[props(default)]
    compact: bool,
    /// The first line's number.
    #[props(default = 1)]
    start_line: usize,
    /// Buttons for the header, before the copy button.
    actions: Option<Element>,
    #[props(extends=GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element
```

## Example

```rust
use crate::components::code_block::*;
use dioxus::prelude::*;

const SOURCE: &str = r#"use atoll::prelude::*;

#[component]
fn Greeting(name: String) -> Element {
    rsx! { Button { "Hello, {name}" } }
}"#;

const PATCH: &str = r#"@@ -12,7 +12,7 @@ fn parse(s: &str) -> Option<Date> {
     let mut parts = s.split('-');
     let year = parts.next()?.parse().ok()?;
-    let month = parts.next()?.parse().ok()?;
+    let month = parts.next()?.parse().ok().filter(|m| (1..=12).contains(m))?;
     let day = parts.next()?.parse().ok()?;
     Date::new(year, month, day)
 }"#;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { display: "flex", flex_direction: "column", gap: "1rem", max_width: "40rem",
            CodeBlock {
                title: "src/greeting.rs",
                language: "rust",
                code: SOURCE,
                line_numbers: true,
                highlight: vec![5],
            }
            CodeBlock {
                title: "src/date.rs",
                language: "diff",
                code: PATCH,
                diff: true,
            }
            CodeBlock { language: "sh", code: "cargo run -p atoll-cli -- add code_block", compact: true }
        }
    }
}
```
