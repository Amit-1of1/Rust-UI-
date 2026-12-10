# atoll-admin (preview)

Admin screens for a Laravel for Rust app, generated from its `#[model]` structs and drawn with
Atoll through `atoll-inertia`. Design and roadmap: `docs/ADMIN.md`.

```sh
cargo run -p atoll-admin --features scaffold --example scaffold -- src/models/post.rs
```

prints the handler module and the route lines for every model in the file. Register the
screens next to your pages: `"admin/Index" => AdminIndex, "admin/Form" => AdminForm`.
