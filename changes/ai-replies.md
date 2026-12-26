### Breaking

- **ui:** `UiStrings` has new fields (`copy_code`, `copied`, `sources`, `source_number`), so code that builds it with a struct literal and no `..` must add them. `..UiStrings::default()` users are unaffected. (#119)

### Added

- **ui:** `Markdown`: shows a model's Markdown reply as formatted text, safe for untrusted text (never renders HTML, drops `javascript:` links) and made for streaming; the reader is public as `markdown::parse` (experimental). (#119)
- **ui:** `CodeBlock`: code, terminal output and diffs with a title, line numbers, highlighted lines and a copy button (experimental). (#119)
- **ui:** `Sources`, `Source` and `Citation`: the pages an answer used, with numbered citations that jump to them (experimental). (#119)
- **ui:** `use_message_author()` in `chat`, and `UiStrings` fields `copy_code`, `copied`, `sources` and `source_number` (all built-in translations filled in). (#119)
