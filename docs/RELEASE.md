# Releasing Atoll

The plan for the first tag, `v0.1.0`, and the routine for every release after it. Version rules are in [VERSIONING.md](VERSIONING.md), the crates.io steps in [PUBLISHING.md](PUBLISHING.md).

## v0.1.0: the first release

**What it is.** The first version anyone can depend on by number. Everything listed as stable in [STABILITY.md](STABILITY.md) is covered by the semver promise from this tag on: a breaking change to it needs `0.2.0`, a CHANGELOG entry and a MIGRATION.md section. Experimental items ship too and stay free to change in any release, as their docs say.

**What ships.** Six crates at `0.1.0`, published in this order by `scripts/publish.sh --publish`: `atoll-attributes`, `atoll-primitives` (the fork), `atoll-form-derive`, `atoll-motion`, `atoll-ui`, `atoll-cli`. The tag `v0.1.0` on `main`, a GitHub release whose notes are the folded "0.1.0" CHANGELOG section, and the docs site and gallery on GitHub Pages.

**The release PR** (done in the PR that added this workflow, 2026-12-26): the changelog fragments folded into a `## 0.1.0` section of CHANGELOG.md and MIGRATION.md; `publish = false` removed from `crates/ui/Cargo.toml` (and added to `atoll-inertia`, which waits for a later minor while Laravel for Rust is in beta); the "nothing has been released" sentences pointed at `v0.1.0`; `scripts/publish.sh` (dry run) passes; and the **Release** workflow (`.github/workflows/release.yml`) added.

**Publishing** (owner, about 10 minutes of clicking, no terminal). Step by step in [the owner list below](#what-needs-the-owners-accounts):

1. Create a crates.io token and save it as the repository secret `CARGO_REGISTRY_TOKEN`.
2. Run Actions > **Release** > Run workflow, version `0.1.0`. It tags `main` as `v0.1.0`, publishes the six crates in order (waiting out crates.io's limit on new crates if it hits it), and creates the GitHub release from the CHANGELOG section. If it stops half way, run it again: published crates and an existing tag are reused.
3. Run "Docs and gallery on GitHub Pages" so the site shows the release.

Without Actions, the same from a terminal:

```sh
git checkout main && git pull
git tag -a v0.1.0 -m "Atoll 0.1.0" && git push origin v0.1.0
CARGO_REGISTRY_TOKEN=... scripts/publish.sh --publish
```

**The follow-up PR** (the day after): drop `git` and `rev` from the `dioxus-primitives` line in `Cargo.toml` and rerun `atoll registry`, so copied components ask for `atoll-primitives = "0.1"` from crates.io ([PUBLISHING.md](PUBLISHING.md#after-the-fork-crates-are-published)). Change the "until the first release" notes in GETTING_STARTED.md and the README quick start to the crates.io commands, and make `atoll create` without `--git` the documented default (it already is in the code).

**Check it worked** from a machine without this repository:

```sh
cargo install atoll-cli --locked
atoll create hello && cd hello && dx serve
```

## After v0.1.0

- **Patch releases** (`0.1.1`, ...) whenever fixes or new experimental API pile up, at most weekly. Same steps, without step 2 of the release PR.
- **`0.2.0`** collects breaking changes to stable items, at most one every six weeks; the previous minor gets security and accessibility fixes for three months from a `release/0.1` branch ([VERSIONING.md](VERSIONING.md#support-while-0x)).
- **`1.0`** when the stable API has gone three minor releases without a break, the kit is on the Dioxus line it will live on (0.8 is coming), and `atoll-primitives` is either upstream or settled as ours.
- **The fork crates** have their own version. Bump and publish `atoll-primitives` before the kit release that needs a new fork fix.

## What needs the owner's accounts

Everything else is done in pull requests. As of 2026-12-26 the repository and the `dioxus-components` fork are public, `main` is the default branch and Pages is on. What is left:

1. **Merge the release PR.**
2. **crates.io token.** Open https://crates.io, choose "Log in with GitHub", then open https://crates.io/settings/tokens/new. Name it `atoll release`, pick an expiry (30 days is plenty), tick the scopes **publish-new** and **publish-update**, and generate it. Copy the token (it is shown once). crates.io also asks for a verified email address before the first publish: https://crates.io/settings/profile.
3. **Save it in GitHub, not anywhere else.** Open https://github.com/Amit-1of1/Rust-UI-/settings/secrets/actions/new, name `CARGO_REGISTRY_TOKEN`, paste the token as the value, and press "Add secret". Never paste it into a chat or a file.
4. **Run the release.** Open https://github.com/Amit-1of1/Rust-UI-/actions/workflows/release.yml, press "Run workflow", keep branch `main` and version `0.1.0`, and press the green button. It takes 20 to 40 minutes. Publishing cannot be undone: a version on crates.io can be yanked (hidden from new users) but never deleted or replaced.
5. **Pages**: run "Docs and gallery on GitHub Pages" afterwards (https://github.com/Amit-1of1/Rust-UI-/actions/workflows/pages.yml).
6. **Fork branches** (optional housekeeping): fast-forward `rust-ui/primitives-9a75825` in `dioxus-components` to the pinned commit and `rust-ui/blitz-dom-0.2.4` in `blitz` to `a095949`. The pinned commits stay reachable either way.
7. **Domain** (optional, about 12 USD a year): register `atollui.dev` (backup `atollui.com`) and point it at Pages (Settings > Pages > Custom domain).
8. **Pro sales** (when Pro launches): the Polar account and the private `atoll-pro` repository ([docs/pro/README.md](pro/README.md)).
