### `UiStrings` has new fields (PR #119)

**Who:** code that builds `UiStrings` with a struct literal that lists every field and has no `..`. Strings built with `..UiStrings::default()` or from `UiStrings::locale` (what docs/STABILITY.md asks for) are not affected.

**Before:** `UiStrings` ended at `try_again`.

**After:** `UiStrings` also has `copy_code`, `copied`, `sources` and `source_number`.

**What to do:** add `..UiStrings::default()` (or `..Default::default()`) to the literal, or fill in the new fields.
