### Added

- **web:** Atoll web apps load and work under a strict Content-Security-Policy, one without `'unsafe-eval'` (`script-src 'self' 'wasm-unsafe-eval'`). The policy and what each directive is for are in docs/SECURITY_POLICY.md. `tests/e2e/csp.mjs` serves all six apps with that policy, fails on any violation or page error, and checks that dialogs, alert dialogs and popovers still trap focus and close on Escape and outside clicks.

### Changed

- **primitives:** every page script (focus traps, Escape and outside-click listeners, exit animations, pointer tracking, virtual list, avatar, checkbox, context menu, drag-and-drop list) runs from one ES module on the web instead of through `document::eval`. Desktop webviews run the same scripts through `eval` as before. Pinned `atoll-primitives` `893b42f`.
- **ui:** on the web, `ThemeStyles` makes `document::eval` safe under a strict policy: where the page forbids it, a call returns `EvalError::Unsupported` instead of aborting the app, and `document::Title` sets the title without `eval`.
- **docs app:** follows the URL hash and moves focus to the page heading without `eval`.
