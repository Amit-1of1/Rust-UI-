# atoll-inertia

Build the pages of a [Laravel for Rust](https://laravel.com/rust/docs/inertia) app (or any
server that speaks the [Inertia](https://inertiajs.com/the-protocol) protocol) in Rust, with
Dioxus and Atoll, instead of React.

The server keeps doing what it does: `inertia::render("Dashboard", props! { .. })`. In the
browser, this crate reads the first page from the HTML, renders the Dioxus component with that
name, and turns links and forms into Inertia visits (`X-Inertia` requests that return JSON).

```rust
use dioxus::prelude::*;
use inertia::{pages, InertiaApp, Link, use_page_props};

fn main() {
    dioxus::launch(|| rsx! { InertiaApp { pages: pages! { "Home" => Home } } });
}

#[derive(serde::Deserialize)]
struct HomeProps { name: String }

#[component]
fn Home() -> Element {
    let props = use_page_props::<HomeProps>();
    rsx! { h1 { "Hello {props.name}" } Link { href: "/about", "About" } }
}
```

Setup for Laravel for Rust, the root view and the build steps: `docs/LARAVEL_RUST.md`.
