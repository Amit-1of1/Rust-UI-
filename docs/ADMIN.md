# Atoll Admin (preview)

An admin panel for Laravel for Rust apps, made from the app's own models and drawn with Atoll.
Laravel's best-selling add-ons are admin panels (Nova, paid; Filament, free with paid plugins),
and Laravel for Rust has none yet.

## The idea

```
src/models/post.rs  ──scaffold──▶  src/http/handlers/admin/posts.rs  (list, edit, update, delete)
   #[model] structs                 routes under /admin, behind Authenticate
                                     │ inertia::render("admin/Index" | "admin/Form", {resource, ..})
                                     ▼
                             AdminIndex / AdminForm (Atoll, in the browser)
```

1. **Schema** (`admin::schema`): a `Resource` per model: table, key, and a `Field` per column
   with a kind (integer, decimal, text, long text, bool, date, timestamp, uuid, relation, JSON),
   whether it may be empty, has a database default, or is read-only. Serializable: the server
   sends it with every admin page, so the screens need no code per model.
2. **Scaffold** (`admin::scaffold`, feature `scaffold`): reads `#[model]` structs with `syn`
   (`table = ..`, `#[key]`, `#[column]`, `#[default]`, `#[belongs_to]`, `Option<..>`) and writes
   one handler module per model plus the route lines. Generated code is the user's to edit,
   like Filament's resources.
3. **Screens** (`admin::screens`): `AdminIndex` is a server-paged `DataTable` (search and page
   go back to the server as an Inertia visit; the key column links to the edit page).
   `AdminForm` has an input per editable field, typed by kind, with server errors under each.

Try the scaffolder: `cargo run -p atoll-admin --features scaffold --example scaffold -- <model.rs>`.

## What the preview does and does not do

Done and tested (`crates/admin/tests/admin.rs`): reading models, the schema, generated handlers
and routes, both screens rendering from props, errors under fields.

Not yet:

- The generated handlers are written from the Laravel for Rust docs and not compiled (it is not
  on crates.io for our CI). First job once we have a Laravel app in CI.
- Create pages, sorting on the server, filters, relations as pickers (combobox of the related
  model), bulk actions, soft deletes.
- An `atoll admin` command that writes the files in place (today: the example prints them).

## Free and Pro

- **Free (this crate):** schema, scaffold, list + edit screens. Enough to be useful and to be
  the default answer to "how do I get an admin in Laravel for Rust".
- **Pro:** dashboards with charts and KPI widgets, relation pickers, filters and saved views,
  bulk actions, audit log, roles and permissions, import/export, themed login. These are where
  Nova and Filament's paid plugins earn.

## Next steps

1. Compile the generated handlers in a real `laravel new` app and fix what the docs left out.
2. Create pages and relation pickers.
3. `atoll admin` command, then the Pro widgets.
