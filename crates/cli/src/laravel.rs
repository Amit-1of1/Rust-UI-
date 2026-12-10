//! `atoll laravel`: put a `dx build --release --platform web` build of an Atoll + Inertia app
//! (crate `atoll-inertia`) into a Laravel for Rust app, in place of its Vite + React bundle.
//!
//! - The build's files (wasm, JS glue, CSS, fonts) are copied into the app's `public/`.
//! - Its `index.html` becomes the Inertia root view, `resources/views/app.html`: Laravel's
//!   `{{ inertia_head }}` goes at the end of `<head>` and `{{ inertia }}` (the element that
//!   carries the first page) at the start of `<body>`. The Dioxus app still mounts on its own
//!   `#main`, and `InertiaApp` reads the page from `{{ inertia }}`.
//!
//! An existing root view that is not ours is kept as `app.html.before-atoll`.

use std::fs;
use std::path::{Path, PathBuf};

/// Marks a root view this command wrote.
pub const MARKER: &str = "<!-- atoll laravel: generated from the dx build; rerun to update -->";

/// What [`export`] did.
#[derive(Debug, Default, PartialEq)]
pub struct Report {
    pub files_copied: usize,
    pub root_view: PathBuf,
    pub backup: Option<PathBuf>,
}

/// The Inertia root view made from dx's `index.html`.
pub fn root_view(index_html: &str) -> Result<String, String> {
    for token in ["{{", "{%", "{#"] {
        if index_html.contains(token) {
            return Err(format!(
                "index.html contains `{token}`, which Laravel's template engine would read as \
                 its own syntax; remove it from the page template"
            ));
        }
    }
    let head_end = index_html
        .find("</head>")
        .ok_or("index.html has no </head>")?;
    let mut out = String::with_capacity(index_html.len() + 128);
    out.push_str(&index_html[..head_end]);
    out.push_str("    {{ inertia_head }}\n");
    let rest = &index_html[head_end..];
    let body_start = rest.find("<body").ok_or("index.html has no <body>")?;
    let body_open_end = body_start + rest[body_start..].find('>').ok_or("unclosed <body")? + 1;
    out.push_str(&rest[..body_open_end]);
    out.push_str("\n    ");
    out.push_str(MARKER);
    out.push_str("\n    {{ inertia }}");
    out.push_str(&rest[body_open_end..]);
    Ok(out)
}

/// Copy the build in `public` into the Laravel app at `app` and write its root view.
pub fn export(public: &Path, app: &Path) -> Result<Report, String> {
    let index = fs::read_to_string(public.join("index.html")).map_err(|e| {
        format!(
            "{}: {e}; pass the build's public folder",
            public.join("index.html").display()
        )
    })?;
    if !app.join("Cargo.toml").is_file() || !app.join("resources").is_dir() {
        return Err(format!(
            "{} does not look like a Laravel for Rust app (no Cargo.toml and resources/)",
            app.display()
        ));
    }
    let view = root_view(&index)?;
    let mut report = Report {
        files_copied: copy_tree(public, &app.join("public"), true)?,
        ..Report::default()
    };
    let views = app.join("resources/views");
    fs::create_dir_all(&views).map_err(|e| e.to_string())?;
    let target = views.join("app.html");
    if let Ok(existing) = fs::read_to_string(&target) {
        if !existing.contains(MARKER) {
            let backup = views.join("app.html.before-atoll");
            fs::write(&backup, existing).map_err(|e| e.to_string())?;
            report.backup = Some(backup);
        }
    }
    fs::write(&target, view).map_err(|e| e.to_string())?;
    report.root_view = target;
    Ok(report)
}

fn copy_tree(from: &Path, to: &Path, top: bool) -> Result<usize, String> {
    fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let mut n = 0;
    for entry in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = entry.file_name();
        if top && name == "index.html" {
            continue;
        }
        if path.is_dir() {
            n += copy_tree(&path, &to.join(&name), false)?;
        } else {
            fs::copy(&path, to.join(&name)).map_err(|e| format!("{}: {e}", path.display()))?;
            n += 1;
        }
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DX_INDEX: &str = r#"<!DOCTYPE html>
<html>
<head>
    <title>app</title>
    <link rel="stylesheet" href="/assets/atoll-bundle-1a2b.css" data-atoll-bundle="a.css">
</head>
<body>
    <div id="main"></div>
    <script type="module">import init from "/assets/app.js"; init("/assets/app_bg.wasm");</script>
</body>
</html>"#;

    #[test]
    fn the_root_view_gets_the_inertia_head_and_page_element() {
        let view = root_view(DX_INDEX).unwrap();
        let head = view.find("{{ inertia_head }}").unwrap();
        assert!(head < view.find("</head>").unwrap());
        assert!(head > view.find("atoll-bundle").unwrap());
        let page = view.find("{{ inertia }}").unwrap();
        assert!(page > view.find("<body>").unwrap() && page < view.find("id=\"main\"").unwrap());
        assert!(view.contains(MARKER));
    }

    #[test]
    fn template_syntax_in_the_page_is_refused() {
        assert!(root_view("<head></head><body>{{ x }}</body>").is_err());
    }

    #[test]
    fn export_copies_the_build_and_keeps_a_react_root_view() {
        let dir = std::env::temp_dir().join(format!("atoll-laravel-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let public = dir.join("public-build");
        let app = dir.join("app");
        fs::create_dir_all(public.join("assets")).unwrap();
        fs::write(public.join("index.html"), DX_INDEX).unwrap();
        fs::write(public.join("assets/app_bg.wasm"), b"wasm").unwrap();
        fs::create_dir_all(app.join("resources/views")).unwrap();
        fs::write(app.join("Cargo.toml"), "[package]").unwrap();
        fs::write(app.join("resources/views/app.html"), "{{ vite(..) }}").unwrap();

        let report = export(&public, &app).unwrap();
        assert_eq!(report.files_copied, 1);
        assert!(app.join("public/assets/app_bg.wasm").is_file());
        assert!(!app.join("public/index.html").exists());
        assert_eq!(
            fs::read_to_string(report.backup.unwrap()).unwrap(),
            "{{ vite(..) }}"
        );
        // A second run overwrites our own view and makes no new backup.
        let again = export(&public, &app).unwrap();
        assert!(again.backup.is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
