//! Read Laravel for Rust `#[model]` structs and write the admin's server side for them.
//!
//! [`read_models`] turns a model file into [`Resource`]s; [`handlers`] writes the handler
//! module for one (list with search, sort and pages; edit; update; delete) and [`routes`] the
//! lines that mount them under `/admin`.
//!
//! The generated server code follows the Laravel for Rust docs (models, routing, Inertia) and
//! is not compiled here: Laravel for Rust is in beta and not on crates.io. Check it in an app.

use crate::schema::{humanize, plural, table_name, Field, FieldKind, Resource};
use syn::{Attribute, Fields, GenericArgument, Item, PathArguments, Type};

/// Every `#[model]` struct in a Rust source file.
pub fn read_models(source: &str) -> Result<Vec<Resource>, String> {
    let file = syn::parse_file(source).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for item in file.items {
        let Item::Struct(s) = item else { continue };
        let Some(model_attr) = s.attrs.iter().find(|a| last_ident(a) == "model") else {
            continue;
        };
        let model = s.ident.to_string();
        let mut table = table_name(&model);
        let _ = model_attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("table") {
                let lit: syn::LitStr = meta.value()?.parse()?;
                table = lit.value();
            } else if meta.input.peek(syn::Token![=]) {
                let _: syn::Expr = meta.value()?.parse()?;
            }
            Ok(())
        });
        let Fields::Named(named) = &s.fields else {
            continue;
        };
        let mut key = None;
        let mut fields = Vec::new();
        for f in &named.named {
            let name = f.ident.as_ref().map(|i| i.to_string()).unwrap_or_default();
            let is_key = f.attrs.iter().any(|a| last_ident(a) == "key");
            if is_key {
                key = Some(name.clone());
            }
            let column = f
                .attrs
                .iter()
                .find(|a| last_ident(a) == "column")
                .and_then(|a| a.parse_args::<syn::LitStr>().ok())
                .map(|l| l.value())
                .unwrap_or_else(|| name.clone());
            let (kind, nullable) = kind_of(&name, &f.ty);
            let relation = f.attrs.iter().any(|a| {
                matches!(
                    last_ident(a).as_str(),
                    "belongs_to" | "has_many" | "has_one"
                )
            });
            let kind = if relation && !matches!(kind, FieldKind::Relation { .. }) {
                FieldKind::Relation {
                    model: type_name(&f.ty),
                }
            } else {
                kind
            };
            let read_only = is_key
                || name == "id"
                || name == "created_at"
                || name == "updated_at"
                || matches!(kind, FieldKind::Relation { .. });
            fields.push(Field {
                label: humanize(&name),
                name,
                column,
                kind,
                nullable,
                has_default: f.attrs.iter().any(|a| last_ident(a) == "default"),
                read_only,
            });
        }
        let label = humanize(&model);
        out.push(Resource {
            plural: plural(&label),
            label,
            key: key.unwrap_or_else(|| "id".into()),
            model,
            table,
            fields,
        });
    }
    Ok(out)
}

fn last_ident(attr: &Attribute) -> String {
    attr.path()
        .segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_default()
}

fn type_name(ty: &Type) -> String {
    match ty {
        Type::Path(p) => {
            let last = p.path.segments.last();
            match last.map(|s| &s.arguments) {
                Some(PathArguments::AngleBracketed(args)) => args
                    .args
                    .iter()
                    .find_map(|a| match a {
                        GenericArgument::Type(t) => Some(type_name(t)),
                        _ => None,
                    })
                    .unwrap_or_default(),
                _ => last.map(|s| s.ident.to_string()).unwrap_or_default(),
            }
        }
        _ => String::new(),
    }
}

fn kind_of(name: &str, ty: &Type) -> (FieldKind, bool) {
    let Type::Path(p) = ty else {
        return (FieldKind::Json, false);
    };
    let Some(seg) = p.path.segments.last() else {
        return (FieldKind::Json, false);
    };
    let ident = seg.ident.to_string();
    if ident == "Option" {
        if let PathArguments::AngleBracketed(args) = &seg.arguments {
            if let Some(GenericArgument::Type(inner)) = args.args.first() {
                return (kind_of(name, inner).0, true);
            }
        }
    }
    let kind = match ident.as_str() {
        "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "isize" | "usize" => {
            FieldKind::Integer
        }
        "f32" | "f64" | "Decimal" => FieldKind::Decimal,
        "String" if matches!(name, "body" | "description" | "bio" | "content" | "notes") => {
            FieldKind::LongText
        }
        "String" => FieldKind::Text,
        "bool" => FieldKind::Bool,
        "Date" => FieldKind::Date,
        "Timestamp" | "DateTime" => FieldKind::Timestamp,
        "Uuid" => FieldKind::Uuid,
        "BelongsTo" | "HasMany" | "HasOne" => FieldKind::Relation {
            model: type_name(ty),
        },
        _ => FieldKind::Json,
    };
    (kind, false)
}

/// The handler module for one resource: `src/http/handlers/admin/<table>.rs`.
pub fn handlers(r: &Resource) -> String {
    let model = &r.model;
    let table = &r.table;
    let schema = serde_json::to_string(r).unwrap_or_default();
    let searchable: Vec<&Field> = r
        .fields
        .iter()
        .filter(|f| matches!(f.kind, FieldKind::Text))
        .collect();
    let search = match searchable.first() {
        Some(f) => format!(
            "    if let Some(q) = query.q.as_deref().filter(|q| !q.is_empty()) {{\n        \
             rows = rows.filter({model}::{}.contains(q));\n    }}\n",
            f.name
        ),
        None => String::new(),
    };
    let input_fields: String = r
        .editable()
        .map(|f| {
            let ty = rust_type(&f.kind);
            let ty = if f.nullable || f.has_default {
                format!("Option<{ty}>")
            } else {
                ty.to_string()
            };
            let rule = if f.nullable || f.has_default {
                ""
            } else {
                "    #[validate(required)]\n"
            };
            format!("{rule}    pub {}: {ty},\n", f.name)
        })
        .collect();
    format!(
        r###"// Generated by atoll-admin for `{model}`. Edit freely; rerunning the scaffolder
// overwrites this file. Screens: atoll_admin::pages() ("admin/Index", "admin/Form").
use laravel::inertia::{{self, Page, props}};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{model};

const RESOURCE: &str = r##"{schema}"##;

fn resource() -> serde_json::Value {{
    serde_json::from_str(RESOURCE).expect("valid schema")
}}

#[derive(Deserialize, Default)]
pub struct ListQuery {{
    q: Option<String>,
    page: Option<u64>,
}}

pub async fn index(Query(query): Query<ListQuery>) -> laravel::Result<Page> {{
    let mut rows = {model}::query();
{search}    let page = rows.paginate(25).await?;
    Ok(inertia::render(
        "admin/Index",
        props! {{
            resource => resource(),
            rows => &page,
            query => json!({{ "q": query.q, "page": query.page.unwrap_or(1) }}),
        }},
    ))
}}

pub async fn edit(record: {model}) -> Page {{
    inertia::render("admin/Form", props! {{
        resource => resource(),
        record => &record,
        action => format!("/admin/{table}/{{}}", record.{key}),
    }})
}}

#[laravel::input(fills = {model})]
#[validate(authenticated)]
pub struct {model}Input {{
{input_fields}}}

pub async fn update(mut record: {model}, Valid(input): Valid<{model}Input>) -> laravel::Result<Redirect> {{
    update!(record {{ ..input }}).await?;
    inertia::flash("toast", "{label} saved.")?;
    Ok(Redirect::back())
}}

pub async fn destroy(record: {model}) -> laravel::Result<Redirect> {{
    record.delete().await?;
    Ok(Redirect::to("/admin/{table}"))
}}
"###,
        key = r.key,
        label = r.label,
    )
}

fn rust_type(kind: &FieldKind) -> &'static str {
    match kind {
        FieldKind::Integer => "i64",
        FieldKind::Decimal => "laravel::numeric::Decimal",
        FieldKind::Bool => "bool",
        FieldKind::Date => "laravel::time::civil::Date",
        FieldKind::Timestamp => "laravel::time::Timestamp",
        FieldKind::Uuid => "laravel::str::Uuid",
        FieldKind::Json => "serde_json::Value",
        _ => "String",
    }
}

/// The route lines for `src/routes/web.rs`, inside the admin group.
pub fn routes(resources: &[Resource]) -> String {
    let mut out = String::from(
        "// Admin (atoll-admin). `use laravel::auth::Authenticate;` and the handler modules.\n\
         route.prefix(\"/admin\").middleware(Authenticate).group(|route| {\n",
    );
    for r in resources {
        let t = &r.table;
        let key = format!("{{{}}}", r.label.to_lowercase().replace(' ', "_"));
        out.push_str(&format!(
            "    route.get(\"/{t}\", admin::{t}::index);\n    \
             route.get(\"/{t}/{key}/edit\", admin::{t}::edit);\n    \
             route.put(\"/{t}/{key}\", admin::{t}::update);\n    \
             route.delete(\"/{t}/{key}\", admin::{t}::destroy);\n"
        ));
    }
    out.push_str("});\n");
    out
}
