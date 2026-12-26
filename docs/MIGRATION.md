# Migration notes

Upgrade steps for each breaking change in the [CHANGELOG](../CHANGELOG.md), newest first. Changes up to the first release, `0.1.0`, are grouped by the pull request that made the change. If you copied components (`atoll add`), run `atoll diff` to see which of your files the change touches, then re-copy with `atoll add --force <name>` or apply the change by hand.

What counts as breaking, and how deprecations work, is in [VERSIONING.md](VERSIONING.md).

Notes for changes merged since the last fold are in `changes/*.migration.md` ([changes/README.md](../changes/README.md)).

## Unreleased

## 0.1.0 - 2026-12-26

### `UiStrings` has new fields (PR #119)

**Who:** code that builds `UiStrings` with a struct literal that lists every field and has no `..`. Strings built with `..UiStrings::default()` or from `UiStrings::locale` (what docs/STABILITY.md asks for) are not affected.

**Before:** `UiStrings` ended at `try_again`.

**After:** `UiStrings` also has `copy_code`, `copied`, `sources` and `source_number`.

**What to do:** add `..UiStrings::default()` (or `..Default::default()`) to the literal, or fill in the new fields.

### `DataColumn` and `UiStrings` have new fields (PR #96)

**Who:** code that builds a `DataColumn` or a `UiStrings` with a struct literal and no `..Default::default()`/`..DataColumn::new(..)`. Code using `DataColumn::new(..)` and its builder methods, or `UiStrings { .., ..UiStrings::default() }`, is not affected.

**Before:** `DataColumn { header, sortable, numeric }`.

**After:** `DataColumn` also has `hidden`, `hideable`, `width` and `min_width`; `UiStrings` also has `columns`, `export_csv` and `resize_column`.

**What to do:** build columns with `DataColumn::new("Name").sortable()`, or add `..DataColumn::new("")` to the literal; give a full `UiStrings` literal the three new strings.

### `ComboboxProps` and `UiStrings` have new fields (PR #92)

**Who:** code that builds `ComboboxProps` or `UiStrings` with a struct literal that lists every field and has no `..`. Components written in `rsx!` (`Combobox { ... }`) and strings built with `..UiStrings::default()` (what docs/STABILITY.md asks for) are not affected.

**Before:** `ComboboxProps` ended at `list_aria_label`; `UiStrings` ended at `increase`.

**After:** `ComboboxProps` has `list_busy` and `announcement`; `UiStrings` has `loading_results`, `loading_more`, `load_more`, `one_result`, `result_count`, `results_failed` and `try_again`.

**What to do:** add `..UiStrings::default()` (or `..Default::default()`) to the literal, or fill in the new fields.

### `Progress` has its own props (#86)

**Who:** code that names `ui::progress::ProgressProps` or builds it by hand (the `rsx!` form `Progress { value, max, aria_label }` is unchanged).

**Before:** `Progress(props: dioxus_primitives::progress::ProgressProps)`.

**After:** `Progress(props: ui::progress::ProgressProps)`, the same `value`, `max` and attributes plus `label`, `show_value` and `size`. Children are still ignored.

**What to do:** import `ui::progress::ProgressProps` instead of the primitive's, if you name it.

### `Tooltip` has its own props and a hover delay (#86)

**Who:** code that names `ui::tooltip::TooltipProps`, or tests that hover a tooltip and expect it at once.

**Before:** `Tooltip(props: dioxus_primitives::tooltip::TooltipProps)`, open as soon as the pointer arrives.

**After:** `Tooltip(props: ui::tooltip::TooltipProps)` with the same props plus `delay_ms` (400). Hover opens it after the delay; focus still opens it at once.

**What to do:** import the kit's `TooltipProps` if you name it; set `delay_ms: 0` to keep the old timing.

### `IconNode` has a new `Fill` variant (PR #85)

**Who:** code that matches on `ui::icons::IconNode` exhaustively (a custom icon renderer or exporter). Code that only draws icons is not affected.

**Before:** `IconNode` had seven variants, `Path` to `Polygon`.

**After:** an eighth, `IconNode::Fill { d }`, a path filled with `currentColor` and no stroke, used by Atoll icons for solid shapes.

**What to do:** add an arm for `IconNode::Fill { d }` (draw `<path d fill="currentColor" stroke="none">`), or a `_` arm.

### The default look is Lagoon, not black and white (PR #83)

**Who:** apps that render `ThemeStyles {}` (or copied `theme.css`) and liked the old neutral look, or that relied on the default accent being black.

**Before:** buttons and checked controls were near-black (white in dark mode), the page was pure white or black, text used the app's font or Inter, and corners were 8 px.

**After:** the accent is lagoon teal, the greys follow Reshaped's steps (dark mode is a warm near-black `#0c0b09` page with brighter text, and coloured buttons keep white labels in both modes), Inter loads from the kit, corners are 10 px on cards and 6 px on controls, and menus, popovers and dialogs carry a soft shadow.

**What to do:**
- To keep the old look, pick the `classic` preset: `ThemeStyles { preset: "classic" }`, or `data-preset="classic"` on `<html>` in your `index.html`.
- To keep your own font, set `--font-sans` and `--font-heading` on `:root` in your stylesheet, or `ThemeStyles { fonts: false }` to skip the kit's font files.
- To keep 8 px corners, set `--radius: 0.5rem` on `:root` (or `use_theme().set_radius(8)`).
- Copy users: re-copy `theme.css` with `atoll init` first (the components now read the new tokens such as `--radius-medium`, `--z-index-overlay` and `--font-size-body-2`), then `atoll add --force` the components you copied.

### Renamed to Atoll (PR #68)

**Who:** every app that used the kit under its old name.

**Before:**

```toml
ui = { git = "https://github.com/Amit-1of1/Rust-UI-", rev = "...", package = "rust-ui-kit" }
```

```sh
rust-ui add dialog
```

**After:**

```toml
ui = { git = "https://github.com/Amit-1of1/Rust-UI-", rev = "...", package = "atoll-ui" }
```

```sh
cargo install --git https://github.com/Amit-1of1/Rust-UI- atoll-cli --locked
atoll add dialog
```

**What to do:**
- `Cargo.toml`: `package = "rust-ui-kit"` becomes `package = "atoll-ui"`; `rust-ui-motion` becomes `atoll-motion`; a copied component's `dioxus-primitives`/`rust-ui-primitives` line becomes `atoll-primitives` (see the next section). Your `use ui::...` lines stay.
- The CLI: `cargo uninstall rust-ui-cli`, then install `atoll-cli`. Every command keeps its name and flags: `rust-ui add` is `atoll add`.
- Copied components: rename `rust-ui-lock.json` to `atoll-lock.json` and `.rust-ui/` to `.atoll/` (`git mv` both) so `atoll update` finds them. Environment: `RUST_UI_SOURCE` is `ATOLL_SOURCE`.
- Agents: `atoll skill` installs the skill into `.claude/skills/atoll/`; delete `.claude/skills/rust-ui/`. In `.mcp.json`, rename the `rust-ui` server to `atoll` and its command to `atoll mcp`.
- Nothing in your CSS changes: the `rui-` ids and `data-rui-scope` kept their names.

### Copied components ask for `atoll-primitives` (PR #62)

**Who:** apps that copied components with `dx components add` or `atoll add` before this change. Apps that depend on `atoll-ui` need to do nothing.

**Before** (your `Cargo.toml`):

```toml
dioxus-primitives = { git = "https://github.com/Amit-1of1/dioxus-components", rev = "5b21f56..." }
```

**After:**

```toml
atoll-primitives = { git = "https://github.com/Amit-1of1/dioxus-components", rev = "4deb6720d1a71c369817a9e1f6ec6ae3d9134a4b" }
```

**What to do:** replace the line. Copying a newer component adds the new one, and both crates provide `dioxus_primitives`, so Cargo refuses to build with both. Keep the `features` you had. Your code doesn't change: the library is still `dioxus_primitives`. Once `atoll-primitives` is on crates.io, `atoll-primitives = "0.1"` replaces the git line.

### Dialogs need a `title`; icon-only buttons are `IconButton`; avatar images need `alt` (PR #48)

**Who:** apps that use `Dialog`, `Sheet`, `Drawer`, `AlertDialog`, `ButtonSize::Icon*`, `AvatarImage` or `ImageAvatar`.

**Before:** the title was a child (`DialogTitle { "Edit profile" }`, inside `SheetHeader` for sheets) and could be forgotten; the dialog was then announced as just "dialog". Icon-only buttons were `Button { size: ButtonSize::Icon, aria_label: "Close", .. }`, and `aria_label` was optional. `alt` on avatar images defaulted to `""`.

**After:** leaving any of these out is a compile error that names the field ("Missing required field title", "label" or "alt").

```rust
Dialog { open: open(), title: "Edit profile", description: "Changes save when you close it.",
    // content
}
Sheet { open: open(), title: "Edit profile", /* SheetHeader is rendered for you */ }
IconButton { label: "Close", variant: ButtonVariant::Ghost, size: IconButtonSize::Sm,
    X { "aria-hidden": "true" }
}
ImageAvatar { src: "/ada.png", alt: "Ada Lovelace", "AL" }
```

**What to do:**
- Move each `DialogTitle` / `SheetTitle` / `DrawerTitle` / `AlertDialogTitle` text into the root's `title`. A one-line `*Description` can move into `description`; keep a `*Description` child for links or formatting (not both). A `SheetHeader` that only held the title and description can go: the sheet renders its own header.
- A title that was visually hidden (`class: "sr-only"`) becomes `hide_title: true`. A title with markup other than text has to become text; put the rest in the content.
- Replace `Button { size: ButtonSize::Icon, aria_label: "Close", .. }` with `IconButton { label: "Close", .. }`, and `ButtonSize::IconXs` / `IconSm` / `IconLg` with `IconButtonSize::Xs` / `Sm` / `Lg`.
- Add `alt` to every `AvatarImage` and `ImageAvatar`: the person's name, or `""` when the name is shown beside the avatar.
- Copy users: `atoll add --force dialog sheet drawer alert_dialog button avatar`, and also `command`, `sidebar` and `number_field` if you copied them (they use the new props).

### Toasts are not dialogs; unnamed avatars are decorative (PR #40)

**Who:** tests or CSS that find toasts by `role="alertdialog"`; apps with avatars that have no name; code that names `dioxus_primitives::select::SelectProps` for the kit's `Select`.

**Before:** every toast was `role="alertdialog"` with `aria-modal="false"`, and its content a `role="alert"`. `Avatar` was `role="img"` with no name unless you passed `aria-label`, which axe reports (`role-img-alt`). The kit's `Select` took dioxus-primitives' `SelectProps<T>`.

**After:**
- A toast is `role="group"`, named by its title and still focusable (F6). Its content is `role="status"` for info and success toasts and `role="alert"` for errors and warnings (primitives fork `5b21f56`).
- `Avatar` takes a `label`. Without `label`, `aria-label` or `aria-labelledby` it renders `aria-hidden="true"`. `ImageAvatar` uses its `alt` as the name when there is no `label`.
- `Select` takes the kit's own `SelectProps<T>`: the same props plus `selected`.

**What to do:**
- Tests: find a toast by its text or `getByRole("status")` / `getByRole("alert")`; `getByRole("alertdialog")` now only matches real alert dialogs.
- Avatars: pass `label: "Ada Lovelace"` where the avatar is the only place the name appears; leave it out where the name is shown beside it.
- `Select`: nothing, unless you built its props by hand; use `ui::prelude::SelectProps`.
- Copy users: `atoll add --force toast avatar select`, and bump `dioxus-primitives` to the fork commit in `Cargo.toml`.

### Icons are generated in the kit (PR #35)

**Who:** apps that use `ui::icons`, name `dioxus_icons` directly, or match icon markup in tests or CSS.

**Before:** `ui::icons` re-exported `dioxus-icons` 0.1.0 (Lucide 1.14.0). Icons rendered exactly the attributes you passed.

**After:** the kit generates every Lucide 1.57.0 icon itself. Every name `dioxus-icons` exported still exists (renamed icons keep their old name as an alias), and `Check { size: "1rem" }` still compiles. What changed:
- Icons without a `label` (or an `aria-label`) get `aria-hidden="true"`. With a `label` they are `role="img"`.
- Without a `size`, an icon gets `data-size="lg"` and follows `--icon-size-lg` (1.5rem, 24px by default).
- The `<svg>` carries `data-icon="<lucide name>"`, `data-stroke="theme"` (when you pass no `stroke_width`) and, on arrows, chevrons and the like, `data-mirror-rtl`, which mirrors it inside `dir="rtl"`.
- `IconSize` is an enum (`Xs`, `Sm`, `Md`, `Lg`, `Xl`, `Custom`); numbers and strings still convert into it.
- Some icons were redrawn upstream between Lucide 1.14 and 1.57 (for example `BadgeCheck`).
- `dioxus-icons` is no longer a dependency of the kit.

**What to do:**
- If an icon carries meaning on its own, give it `label: "..."` instead of relying on surrounding text. Remove `"aria-hidden": "true"` where you like; it is the default now (passing it is still fine).
- If your app imported `dioxus_icons` directly, import from `ui::icons` instead, or keep your own `dioxus-icons` dependency.
- If an icon should not mirror in right-to-left text, pass `mirror_rtl: false`.
- Copy users: `atoll add --force icons`, then drop `dioxus-icons` from your `Cargo.toml` if nothing else uses it.

### `class` adds to the kit's class (PR #30)

**Who:** apps that pass `class` to a styled component.

**Before:** most components spread your attributes after their own `class`, which rendered two `class` attributes. Only one survives, so either the kit's styling or your class was lost.

**After:** both apply on every renderer. `Button { class: "w-full", ... }` renders `class="dx-button … w-full"`.

**What to do:**
- If you passed `class` to *replace* the kit's look, that no longer works. Override the look with CSS that targets your class (it now sits next to the kit's), or set the theme tokens on a wrapper.
- If you worked around the lost class with a wrapper `div`, you can drop the wrapper.
- `RadioItem`, `NavbarItem` and `PopoverContent` take `class` as a named prop of the primitive; it is joined the same way.

### `Select` and `Combobox` put form attributes on the focusable control (PR #30)

**Who:** apps that pass `id`, `aria-describedby`, `aria-invalid`, `aria-required` (and for `Combobox`, `aria-labelledby`) to `Select` or `Combobox`, or that select those elements by id in CSS or tests.

**Before:** the attributes landed on the component's wrapper `div`, so `<label for>` pointed at a non-focusable element and screen readers didn't announce the error.

**After:** they move to the trigger button (`Select`) or the text input (`Combobox`). Everything else (`class`, `style`, `data-*`) stays on the wrapper. (PR #23 already moved `aria-label` and `aria-labelledby` on `Select` to the trigger.)

**What to do:**
- Update CSS or test selectors that used `#your-id` to style or find the wrapper: target the wrapper by class instead, or treat `#your-id` as the button/input.
- To bind a select or combobox to a form, prefer the new `SelectField` / `ComboboxField` (experimental), which do this wiring for you:

  ```rust
  let form = use_form();
  let role = form.field(vec![required()]);
  rsx! {
      SelectField { field: role, label: "Role", options: vec!["Admin".into(), "Member".into()], placeholder: "Pick one" }
  }
  ```

### `FormField::reset` returns to the initial value (PR #30)

**Who:** apps using `form` (experimental) that call `reset()`.

**Before:** `reset()` always emptied the field.

**After:** it returns to the field's initial value: the one given to `form.field_with(initial, rules)`, or the last `field.load(value)`. Fields declared with `form.field(rules)` start empty, so they behave as before.

**What to do:** nothing, unless you call `load()` or `field_with()` and still want an empty field on reset: call `field.set("")` after `reset()`.

### `ui::demos` needs the `demos` feature (PR #30)

**Who:** apps that render the kit's demos (`ui::demos::button::Demo {}`).

**Before:** `ui::demos` was always compiled, so every app shipped demo code and demo CSS.

**After:** it exists only with the `demos` feature.

```toml
ui = { git = "https://github.com/Amit-1of1/Rust-UI-", rev = "<commit>", package = "atoll-ui", features = ["web", "demos"] }
```

`ui::demos` is internal ([STABILITY.md](STABILITY.md)); copy the demo into your app instead if you depend on it.

### `Sidebar` is a navigation landmark (PR #30)

**Who:** apps that wrap `Sidebar` in their own `nav`, or that give it a role.

**Before:** `Sidebar` rendered a plain container, so its links sat outside every landmark (axe `region`).

**After:** it renders `role="navigation"` with the name from `UiStrings::sidebar` (on small screens, the sheet's inner panel does too). `SidebarInset` renders `<main>`.

**What to do:**
- Remove your own `nav` (or `role="navigation"`) around `Sidebar`, or you get a navigation landmark nested in another.
- To name it differently, pass `aria_label: "Workspace"`; to make it something else, pass `role`.
- Don't put another `main` inside `SidebarInset`.

### Theme state is shared: `use_theme`, and `ThemeScope` on native (PR #27, PR #30)

**Who:** apps that render `ThemeCustomizer`, write `data-theme` / `data-accent` themselves, or run on dioxus-native.

**Before:** each `ThemeCustomizer` kept its own state and wrote `<html>` through a script. A header dark-mode switch that also wrote `data-theme` could disagree with it, and on native (no JavaScript) the customizer did nothing.

**After:** one shared state (`use_theme()`, experimental) holds mode, accent, density and radius. `ThemeCustomizer` and app code read and write it, and its setters write `<html>` and every `ThemeScope`.

**What to do:**
- Replace hand-written `data-theme` writes with the shared state, so the two never disagree:

  ```rust
  let theme = use_theme();
  rsx! {
      Switch {
          checked: theme.is_dark(),
          aria_label: "Dark mode",
          on_checked_change: move |dark| theme.set_mode(if dark { ThemeMode::Dark } else { ThemeMode::Light }),
      }
  }
  ```
- On dioxus-native, wrap the app in `ThemeScope { ... }` (it is `display: contents`, so layout doesn't change). Without it, theme changes have no effect there. On the web and desktop it is harmless.
- Two `ThemeCustomizer`s on one page now show the same choices.

### `overlay` component removed (PR #29)

**Who:** apps that used `ModalPortal` or `OverlayLayer`, or relied on `ThemeStyles` rendering the overlay layer with the `native` feature.

**Before:** with the kit's `native` feature, dialog, alert dialog, sheet and drawer moved into a window-sized `OverlayLayer` that `ThemeStyles` rendered, to work around `position: fixed` in Blitz.

**After:** the patched renderer (our Blitz fork) lays out `position: fixed` against the window, so the workaround, the `overlay` registry item and its prelude exports are gone. The `native` feature still exists and does nothing.

**What to do:**
- Delete `ModalPortal { ... }` wrappers (render the children directly) and any `OverlayLayer {}`.
- If you copied components, delete `components/overlay/` and its `mod` line, and re-copy `dialog`, `alert_dialog`, `sheet` and `drawer`.
- On native, use the renderer revisions this repo pins (`[patch.crates-io]` in the root `Cargo.toml`, see [FORKS.md](FORKS.md)); unpatched Blitz shows modals inside their parent again.

### Form focus on native: `FormField::mounted` (PR #29, not breaking)

On a failed submit the form focuses the first invalid field. `TextField`, `SelectField` and `ComboboxField` do this on every renderer. If you wire your own control to a `FormField`, pass `onmounted: move |e| field.mounted(e)` to it; without it focus still moves on the web, but not on native.

### Dark mode through `light-dark()` (PR #21, not breaking)

Colour tokens in `theme.css` are now `light-dark(light, dark)` pairs, and `data-theme` only sets `color-scheme`. Overrides written the old way (`var(--dark, X) var(--light, Y)`) keep working, because `--dark`/`--light` are still defined. For a new custom accent, regenerate it with `atoll theme --brand <hex>`, which now prints `light-dark()` pairs ([THEMING.md](THEMING.md)).

### Hooks and icons are registry items (PR #21, copy users only)

`ui::hooks` and `ui::icons` keep their paths for crate users. If you copied components, components now import `components::hooks` and `components::icons`: `atoll add <name>` brings them along; with an older copy, run `atoll add hooks icons` and fix the `use` lines `atoll diff` reports.
