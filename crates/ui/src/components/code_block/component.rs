use crate::components::hooks::use_copy_clipboard;
use crate::components::icons::{Check, Copy};
use crate::components::ui_strings::use_ui_strings;
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/code_block/style.css")]
struct Styles;

/// What a line of a diff does.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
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

impl DiffLine {
    /// Reads one line of a unified diff.
    pub fn of(line: &str) -> Self {
        if line.starts_with("+++") || line.starts_with("---") || line.starts_with("@@") || line.starts_with("diff ") {
            Self::Header
        } else if line.starts_with('+') {
            Self::Added
        } else if line.starts_with('-') {
            Self::Removed
        } else {
            Self::Context
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Removed => "removed",
            Self::Header => "header",
            Self::Context => "context",
        }
    }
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
) -> Element {
    let strings = use_ui_strings();
    let (copy_text, copied) = use_copy_clipboard();
    let code = code.trim_end_matches(['\n', '\r']).to_string();
    let lines: Vec<String> = code.split('\n').map(|l| l.trim_end_matches('\r').to_string()).collect();
    let label = title.clone().or_else(|| language.clone());
    let show_header = title.is_some() || language.is_some() || copy || actions.is_some();
    let copy_label = if copied() { strings.copied.clone() } else { strings.copy_code.clone() };
    let digits = (start_line + lines.len().saturating_sub(1)).to_string().len();

    rsx! {
        div {
            role: label.is_some().then_some("group"),
            aria_label: label.clone(),
            "data-slot": "code-block",
            "data-language": language.clone(),
            "data-compact": compact.then_some("true"),
            "data-wrap": wrap.then_some("true"),
            ..merge_attributes(vec![attributes!(div { class: Styles::dx_code_block }), attributes]),
            if show_header {
                div { class: Styles::dx_code_block_header,
                    if let Some(title) = &title {
                        span { class: Styles::dx_code_block_title, "{title}" }
                    }
                    if let Some(language) = &language {
                        span { class: Styles::dx_code_block_language, "{language}" }
                    }
                    span { class: Styles::dx_code_block_spacer }
                    {actions}
                    if copy {
                        button {
                            class: Styles::dx_code_block_copy,
                            r#type: "button",
                            "data-copied": copied().then_some("true"),
                            onclick: {
                                let code = code.clone();
                                move |_| copy_text.call(code.clone())
                            },
                            if copied() {
                                Check { size: "0.875rem" }
                            } else {
                                Copy { size: "0.875rem" }
                            }
                            span { aria_live: "polite", "{copy_label}" }
                        }
                    }
                }
            }
            pre {
                class: Styles::dx_code_block_pre,
                // Scrollable, so reachable by keyboard (WCAG 2.1.1).
                tabindex: "0",
                code {
                    class: Styles::dx_code_block_code,
                    style: "--dx-code-digits: {digits}",
                    for (index , line) in lines.iter().enumerate() {
                        CodeLine {
                            key: "{index}",
                            number: start_line + index,
                            text: line.clone(),
                            kind: if diff { DiffLine::of(line) } else { DiffLine::Context },
                            highlighted: highlight.contains(&(start_line + index)),
                            numbered: line_numbers,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CodeLine(number: usize, text: String, kind: DiffLine, highlighted: bool, numbered: bool) -> Element {
    let content = rsx! {
        if numbered {
            span { class: Styles::dx_code_block_number, aria_hidden: "true", "{number}" }
        }
        span { class: Styles::dx_code_block_text, "{text}" }
    };
    let data_kind = (kind != DiffLine::Context).then_some(kind.as_str());
    let data_highlighted = highlighted.then_some("true");
    match kind {
        DiffLine::Added => rsx! {
            ins { class: Styles::dx_code_block_line, "data-diff": data_kind, "data-highlighted": data_highlighted, {content} }
        },
        DiffLine::Removed => rsx! {
            del { class: Styles::dx_code_block_line, "data-diff": data_kind, "data-highlighted": data_highlighted, {content} }
        },
        _ => rsx! {
            span { class: Styles::dx_code_block_line, "data-diff": data_kind, "data-highlighted": data_highlighted, {content} }
        },
    }
}
