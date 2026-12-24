# Typography

Atoll's type sets are its own typography: a pairing of openly licensed fonts plus Atoll's rules for scale, weights, tracking, line height and figures. A set is independent of the colours, so any set goes with any look (`data-preset`).

```html
<html data-type="beacon">
```

or in Rust: `use_theme().set_type_set("beacon")`, or `TypeSetPicker {}` (also in `ThemeCustomizer`). No attribute keeps the look's own fonts on Tideline's scale and tracking. A set on any element applies to that subtree.

All fonts ship with the kit under the SIL Open Font License 1.1 (`crates/ui/assets/fonts/`, licence beside each file) and are fetched only when a page uses them. 14 sets were designed; these three were chosen to build first.

| | Tideline (default) | Beacon | Current |
|---|---|---|---|
| For | Product UI, dense apps | Accessibility first: health, government, education | Brand: website, docs, marketing blocks |
| Text / headings | Inter (optical sizes) | Atkinson Hyperlegible Next | Mona Sans, headings at width 112% |
| Code | JetBrains Mono | Atkinson Hyperlegible Mono | JetBrains Mono |
| Default text (`body-2`) | 14 px | 16 px | 15 px |
| Heading weight | 650 | 700 | 750 |
| Display tracking | -0.022em | 0 | -0.03em |
| Title tracking | -0.011em | 0 | -0.01em |
| Caption tracking | +0.01em | +0.02em | 0 |
| Line height (running text) | 1.5 | 1.6 | 1.5 |
| Smallest size | 12 px | 13 px | 12 px |
| Features | `cv11` single-storey a, `ss03` round quotes | none (distinct 1 l I and 0 O by design) | none |

All sets use tabular figures in tables, `<time>` and `<output>` (`--numeric-data`).

## Scale (rem; line heights on the 4 px grid)

| Token | Tideline | Beacon | Current |
|---|---|---|---|
| display | 2.25 / 2.75 (≥768 px: 3 / 3.5) | 2.5 / 3 (3.25 / 3.75) | 2.875 / 3.25 (3.5 / 3.75) |
| title-1 | 1.875 / 2.25 (2.25 / 2.75) | 2.125 / 2.5 (2.5 / 3) | 2.25 / 2.75 (2.75 / 3) |
| title-2 | 1.5 / 2 (1.75 / 2.25) | 1.75 / 2.25 (2 / 2.5) | 1.875 / 2.25 (2.125 / 2.5) |
| title-3 | 1.25 / 1.75 | 1.5 / 2 | 1.5 / 2 |
| title-4 | 1.125 / 1.75 | 1.25 / 1.75 | 1.1875 / 1.75 |
| body-1 | 1 / 1.5 | 1.125 / 1.75 | 1.0625 / 1.75 |
| body-2 | 0.875 / 1.25 | 1 / 1.5 | 0.9375 / 1.5 |
| body-3 | 0.8125 / 1.25 | 0.875 / 1.25 | 0.8125 / 1.25 |
| caption-1 | 0.75 / 1 | 0.8125 / 1.25 | 0.75 / 1 |

## Tokens

`--font-sans`, `--font-heading`, `--font-mono`, `--font-features`, `--heading-weight`, `--heading-tracking`, `--tracking-display`, `--tracking-caption`, `--heading-stretch`, `--leading`, `--numeric-data`, plus the `--font-size-*` / `--line-height-*` scale in [FOUNDATIONS.md](FOUNDATIONS.md). `crates/ui/tests/theme.rs` checks that every set restates all of them, that its fonts ship, and that Beacon stays at 13 px or more.

To use a font of your own instead, see `atoll font` and `CustomFont` in [FOUNDATIONS.md](FOUNDATIONS.md).
