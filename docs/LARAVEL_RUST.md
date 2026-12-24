# Atoll with Laravel for Rust

[Laravel for Rust](https://laravel.com/rust/docs/installation) (beta) runs the server side of an
app: routes, sign-in, the database, mail, queues. Its pages are rendered through
[Inertia](https://inertiajs.com/the-protocol), and the starter writes them in React. With
`atoll-inertia` you write them in Rust with Atoll instead, and the whole app is Rust.

Nothing changes on the server: handlers still return `inertia::render("Dashboard", props!{..})`,
validation errors still come back as the `errors` prop, `inertia::flash` and redirects work as
before.

## How it fits

```
browser                                   Laravel for Rust
-------                                   ----------------
first load  ─── GET /dashboard ─────────▶ root view (app.html) with {{ inertia }}
InertiaApp reads the page from the HTML, renders the component registered as "Dashboard"
Link / form ─── X-Inertia: true ────────▶ handler -> inertia::render(..) as JSON
InertiaApp swaps the page; partial reloads keep the props they did not ask for
```

## Set up

1. Make the frontend crate next to the server, e.g. `frontend/` (its own `[workspace]`):

   ```toml
   [dependencies]
   dioxus = { version = "0.7.10", features = ["web"] }
   ui = { package = "atoll-ui", git = "https://github.com/Amit-1of1/Rust-UI-", features = ["web"] }
   inertia = { package = "atoll-inertia", git = "https://github.com/Amit-1of1/Rust-UI-" }
   serde = { version = "1", features = ["derive"] }
   ```

2. Register a component for every name the server renders:

   ```rust
   use dioxus::prelude::*;
   use inertia::{pages, use_form, use_page_props, InertiaApp};

   fn main() {
       dioxus::launch(|| rsx! {
           ui::ThemeStyles {}
           InertiaApp { pages: pages! { "Posts/Index" => PostsIndex, "Posts/Create" => PostsCreate } }
       });
   }

   #[derive(serde::Deserialize)]
   struct Post { id: i64, title: String }
   #[derive(serde::Deserialize)]
   struct IndexProps { posts: Vec<Post> }

   #[component]
   fn PostsIndex() -> Element {
       let props = use_page_props::<IndexProps>()?;
       rsx! {
           for post in props.posts {
               inertia::Link { key: "{post.id}", href: format!("/posts/{}", post.id), "{post.title}" }
           }
       }
   }

   #[derive(serde::Serialize, Default)]
   struct NewPost { title: String, body: String }

   #[component]
   fn PostsCreate() -> Element {
       let mut form = use_form(NewPost::default);
       rsx! {
           form { onsubmit: move |e| { e.prevent_default(); form.post("/posts"); },
               input { value: "{form.data.read().title}", oninput: move |e| form.data.write().title = e.value() }
               if let Some(e) = form.error("title") { p { role: "alert", "{e}" } }
               button { disabled: form.processing(), "Save" }
           }
       }
   }
   ```

   `inertia::Link` clashes with the router's `Link` when `dioxus/router` is on: write the path.

3. Build and copy it into the Laravel app:

   ```sh
   cd frontend
   dx build --release --platform web
   atoll postbuild target/dx/frontend/release/web/public
   atoll laravel target/dx/frontend/release/web/public ..
   ```

   `atoll laravel` copies the build into the app's `public/` and writes
   `resources/views/app.html` from dx's `index.html`, adding `{{ inertia_head }}` and
   `{{ inertia }}`. The React root view is kept as `app.html.before-atoll`.

4. Version the assets so open tabs reload after a deploy (there is no Vite manifest now):

   ```rust
   impl inertia::Middleware for HandleInertiaRequests {
       fn version(&self) -> Option<String> {
           Some(env!("CARGO_PKG_VERSION").to_owned())
       }
   }
   ```

5. Keep `INERTIA_SSR` off: the pages render in the browser. (Server rendering with
   `dioxus-ssr` is on the roadmap below.)

## What the client does

| Inertia feature | Status |
| --- | --- |
| First page from `data-page` (div or the 2.1+ `<script>`) | yes |
| Visits with `X-Inertia`, `X-Inertia-Version`, `X-XSRF-TOKEN` | yes |
| GET data as query string, other methods as JSON | yes |
| `409` + `X-Inertia-Location` (new assets, `inertia::location`) | full reload |
| Partial reloads (`only`, `except`, `reset`), `mergeProps` | yes |
| Deferred props (loaded per group after the page) | yes |
| History (push, replace, back/forward) | yes |
| Validation errors (`errors` prop), error bags header | yes |
| Remount on a new visit, `preserve_state` to keep it | yes |
| Encrypted history, prefetching, polling, file uploads | not yet |
| Server-side rendering | not yet |

Tests: `crates/inertia/tests/protocol.rs` (the wire format) and `tests/client.rs` (render, visit
and a failed form against a fake server, no browser).

## Roadmap

- `atoll laravel new`: start an app with the Atoll frontend in place of React.
- Server rendering through `dioxus-ssr`, so the first paint does not wait for the wasm.
- A paid starter (sign-in, dashboard, settings) and the admin panel (docs/ADMIN.md).

Laravel for Rust is in beta (0.x) and may change under us; the protocol layer is small on
purpose so that is cheap to follow.
