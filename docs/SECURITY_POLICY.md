# Content-Security-Policy

Many companies serve their apps with a Content-Security-Policy (CSP) header. The strict ones
leave out `'unsafe-eval'`, which forbids turning a string into code. Atoll web apps work under
such a policy.

## The policy

This is the policy the browser checks use (`tests/e2e/csp.mjs`), and it is a good start for
your own:

```
default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline';
img-src 'self' data:; font-src 'self' data:; connect-src 'self'; object-src 'none';
base-uri 'self'
```

- `script-src 'self' 'wasm-unsafe-eval'`: the app's JavaScript comes from your own server, and
  `'wasm-unsafe-eval'` lets the browser compile its WebAssembly. No `'unsafe-eval'` and no
  inline `<script>` is needed: `dx` loads the app with `<script type="module" src=...>`.
- `style-src 'unsafe-inline'`: components set `style` attributes (sizes, positions, CSS
  variables), which a policy without it blocks.
- `img-src` and `font-src` `data:`: some icons and the presets' fonts are inlined as `data:`
  URLs.
- Add your API's origin to `connect-src` and any image host to `img-src`. The kit itself loads
  nothing from other hosts.

## How it works

Dioxus's `document::eval` turns a string into a `Function`. A strict policy forbids that, and
because Dioxus does not catch the error, one blocked call used to stop the whole app while it
loaded. Three changes make the kit independent of it on the web:

1. **The primitives** (Amit-1of1/dioxus-components, `atoll-primitives`) keep their page scripts
   (focus traps, Escape and outside-click listeners, exit animations, pointer tracking, the
   virtual list, avatar, checkbox, context menu and drag-and-drop list) in one file,
   `primitives/src/js/scripts.js`. On the web wasm-bindgen imports it as an ES module, served
   next to the app, so `script-src 'self'` covers it. Desktop webviews still run the same
   scripts through `eval`.
2. **The kit's components** call the browser directly through `web-sys` on the web (sidebar,
   carousel, form focus, one-time code fields, theme customizer; `crates/ui/src/dom.rs`) and use
   `eval` only in desktop webviews. This needs the kit's `web` feature, which `atoll create`
   turns on.
3. **A safety net** in `ThemeStyles` (`crates/ui/src/strict_csp.rs`): `document::Title` sets the
   title without `eval`, and if your own code or another crate still calls `document::eval`
   on a page that forbids it, the call returns `EvalError::Unsupported`, as it does on a
   renderer without scripts, instead of stopping the app. The browser logs one CSP violation
   for the first such call, and the overlays fall back to the same keyboard handling they use
   on native.

## Your own code

Prefer `web-sys` (or a wasm-bindgen `module = "/src/....js"` import) over `document::eval` on
the web. Code that must use `eval` should handle its `Err`, which is what it gets under a strict
policy.

## Checked by

`tests/e2e/csp.mjs` (part of `scripts/e2e.sh`, on Chromium, Firefox and WebKit in CI) serves
the gallery, site, docs, dashboard, booking and showcase apps with the policy above. It fails on
any CSP violation, any page error or an app that never renders, and first checks that the policy
is really in force (an inline script added by the check must be blocked). On the gallery it
opens a dialog, an alert dialog and a popover and checks the focus trap, Escape and outside
click. Built against the previous primitives (`c73bb60`), it reports the blocked `eval`.
