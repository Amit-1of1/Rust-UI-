# Code block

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
