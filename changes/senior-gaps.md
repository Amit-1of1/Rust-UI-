### Fixed

- **primitives:** opening and closing a `Dialog`, `AlertDialog`, `Popover` or `Sheet` no longer leaves a keyboard listener behind. Before, every open added one (600 opens left 580, and each Tab press ran them all). Pinned `atoll-primitives` `c73bb60`; `tests/e2e/leaks.mjs` fails if 40 open/close cycles leave listeners.
- **ui:** `use_hotkey` runs its action once per press. An action that reads the state it changes (a toggle) re-ran forever and froze the page.
- **ui:** two `SidebarProvider`s on one page no longer replace each other's window listeners.

### Changed

- **ui:** on the web, `Sidebar`, `Carousel`, `Form` focus-on-error, `InputOtp` and `ThemeCustomizer` call the browser directly instead of through `document::eval`, so they no longer need `'unsafe-eval'` in a Content-Security-Policy. Desktop webviews keep the script path. What still needs it is in docs/SECURITY_POLICY.md.
- **tooling:** `scripts/install-dx.sh` turns off `dx`'s usage telemetry (`ATOLL_KEEP_DX_TELEMETRY=1` keeps it), the e2e, Pages and Android workflows set `DX_TELEMETRY_ENABLED=false`, and the getting-started guide says how to turn it off.
