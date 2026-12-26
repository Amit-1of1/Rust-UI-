# Sources

- Copy into your app: `atoll add sources` or `dx components add sources --git https://github.com/Amit-1of1/Rust-UI-` (also copies `hooks`, `ui_strings`).
- Import: `use crate::components::sources::*;` after copying, or `use ui::prelude::*;` with the `atoll-ui` crate.

The pages an answer used, as a numbered list, and the citations that point to them.
`Sources` is the list, `Source` one entry (number, title, address, site and an optional
quote), and `Citation` the small superscript number in the answer's text. Give the list an
`id` and each citation the same id as `sources`: the citation then jumps to its entry, and
the entry is outlined while it is the page's target.

```rust
p { "Dioxus 0.7 is stable" Citation { number: 1, sources: "answer-1", title: "Dioxus releases" } "." }
Sources { id: "answer-1",
    Source { number: 1, title: "Releases", href: "https://github.com/DioxusLabs/dioxus/releases", site: "github.com" }
}
```

## Component Structure

```rust
Sources {            // section named by its heading
    Source { .. }    // li: number, title link, site, children
}
Citation { .. }      // sup > a href="#<sources>-<number>"
```

## Accessibility

- Role and name: `Sources` is a `section` named by its visible heading ("Sources", string
  `sources`) holding an ordered list; each entry's `value` is its number.
- A citation's name is "Source 2" (string `source_number`), plus the title when given, so a
  screen reader doesn't read a bare "2".
- Only `http` and `https` addresses become links; anything else is shown as text. Links get
  `rel="noopener noreferrer nofollow"`.
- Keyboard: citations and titles are ordinary links.
- Reduced motion: no motion.

## Source

Original to this repo. The idea follows the Sources and Inline Citation patterns in
shadcn/ui's AI Elements (MIT, October 2026); no code was copied.

## Stability

Experimental: new on 2026-12-24 (docs/STABILITY.md).

## API

```rust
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
) -> Element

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
) -> Element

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
) -> Element
```

## Example

```rust
use crate::components::sources::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { display: "flex", flex_direction: "column", gap: "1rem", max_width: "40rem",
            p { margin: "0",
                "Dioxus 0.7 is the current stable release"
                Citation { number: 1, sources: "demo-sources", title: "Dioxus releases" }
                ", and the W3C design tokens format reached its first stable version in 2025"
                Citation { number: 2, sources: "demo-sources", title: "Design Tokens Community Group" }
                "."
            }
            Sources { id: "demo-sources",
                Source {
                    number: 1,
                    title: "Releases · DioxusLabs/dioxus",
                    href: "https://github.com/DioxusLabs/dioxus/releases",
                    site: "github.com",
                }
                Source {
                    number: 2,
                    title: "Design Tokens Community Group",
                    href: "https://www.designtokens.org/",
                    site: "designtokens.org",
                    "First stable version 2025.10 now available."
                }
            }
        }
    }
}
```
