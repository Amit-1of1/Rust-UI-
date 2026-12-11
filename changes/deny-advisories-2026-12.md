### Security

- `cargo deny` failed on new RustSec advisories and yanked crates; the lock file now uses cookie 0.18.3 (RUSTSEC-2026-0594), serde_json 1.0.157, url 2.5.9 (with form_urlencoded 1.2.3), and replaces the yanked owned_ttf_parser (with ab_glyph 0.2.33, which builds against it), pin-project-lite and serde 1.0.229 releases.
