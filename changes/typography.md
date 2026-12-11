### Added

- **ui:** Type sets, Atoll's own typography: `data-type="tideline|beacon|current"` swaps fonts, type scale, weights and tracking without touching colours, so any set goes with any look. Tideline (Inter with optical sizes, tight display tracking, today's sizes) is the default scale; Beacon (Atkinson Hyperlegible Next and Mono, 16 px text, nothing under 13 px, 1.6 line height) is the most legible; Current (Mona Sans, wide heavy headings) is for sites and docs. Rust: `TYPE_SETS`, `TYPE_SET_INFO`, `TypeSetPicker` (shown in `ThemeCustomizer`), `Theme::type_set`/`set_type_set`, saved by `PersistTheme` as `type=`. New tokens `--font-features`, `--tracking-display`, `--tracking-caption`, `--heading-stretch`, `--leading`, `--numeric-data` (tabular figures in tables). Specs in docs/TYPOGRAPHY.md.

### Changed

- **ui:** Inter now ships as its optical-size file (72 KB instead of 48 KB), so large headings get Inter Display shapes; default heading tracking is -0.011em (was -0.015em), display text -0.022em; Inter's single-storey `a` and round quotes (`cv11`, `ss03`) are on in the default look. `FontFace` has a new `stretch` field.
