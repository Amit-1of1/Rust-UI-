# Content-Security-Policy

Many companies serve their apps with a Content-Security-Policy (CSP) header. The strict ones
leave out `'unsafe-eval'`, which forbids turning a string into code. This page says what an
Atoll web app needs today and what is being done about it.

## What works today

Atoll web apps need this much in `script-src`:

```
script-src 'self' 'wasm-unsafe-eval' 'unsafe-eval'
```

`'wasm-unsafe-eval'` lets the browser compile the app's WebAssembly. `'unsafe-eval'` is still
needed because some components run small scripts through Dioxus's `document::eval`, which builds
a `Function` from a string.

## What breaks without `'unsafe-eval'`

Measured on 2026-12-25 with the gallery (release build, Chromium): the app stops while it loads.
Two things combine:

1. **Dioxus aborts on a blocked script.** `document::eval` on the web calls
   `Function::new_with_args`, and when the CSP blocks it the error aborts the whole wasm module
   instead of coming back as an `EvalError`. `document::Title` uses `eval` too. A fix is on the
   `claude/project-thread-tljef9` branch of the Amit-1of1/dioxus fork (commit `c864648`); it is
   not used yet, because a `[patch]` of `dioxus-web` only reaches apps inside this repository and
   pulls in a second copy of every Dioxus crate. It is drafted for upstream instead.
2. **Components that still use `eval`.** The kit's own components now call the browser directly
   on the web (sidebar, carousel, form focus, one-time code fields, theme customizer; see
   `crates/ui/src/dom.rs`) and use `eval` only in desktop webviews. The primitives fork still has
   14 `eval` calls: the focus trap of dialogs, alert dialogs and popovers, outside-click and
   Escape listeners, exit animations, pointer tracking, the virtual list, avatar, checkbox,
   context menu and drag-and-drop list.

## The plan

- Replace the primitives' `eval` calls with `web-sys` calls on the web, keeping `eval` for
  desktop webviews.
- Add a CI check that loads every app under `script-src 'self' 'wasm-unsafe-eval'` and fails on
  any CSP violation or page error.
- Send the Dioxus fix upstream, so a blocked script can never take an app down.

Until then, keep `'unsafe-eval'` in the policy. The rest of a strict policy works as usual:
no inline `<script>` is needed, and the kit loads nothing from other hosts. `style-src` needs
`'unsafe-inline'`, because components set `style` attributes (sizes, positions, CSS variables).
The policy used for the measurement above was:

```
default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline';
img-src 'self' data:; font-src 'self' data:
```
