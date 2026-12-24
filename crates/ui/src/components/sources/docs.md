# Sources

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
