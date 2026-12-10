//! The admin screens, as Inertia pages: register them next to your own pages with
//! `"admin/Index" => AdminIndex, "admin/Form" => AdminForm` in `inertia::pages!`.

use crate::schema::{Field, FieldKind, Resource};
use dioxus::prelude::*;
use inertia::{use_form, use_inertia, use_page_props, Link, Method, VisitOptions};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use ui::components::button::Button;
use ui::components::data_table::{DataColumn, DataTable, TableQuery};
use ui::components::field::{Field as FieldBox, FieldLabel};
use ui::components::input::Input;
use ui::components::textarea::Textarea;

/// Rows per page; the generated `index` handler pages by the same number.
pub const PAGE_SIZE: usize = 25;

#[derive(Deserialize)]
struct IndexProps {
    resource: Resource,
    /// An array of records, or a paginator `{ data: [..], total }`.
    rows: Value,
}

/// The records and the total count, from either shape of `rows`.
pub fn split_rows(rows: &Value) -> (Vec<Map<String, Value>>, usize) {
    let (list, total) = match rows {
        Value::Array(items) => (items.clone(), items.len()),
        Value::Object(o) => {
            let items = o
                .get("data")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let total = o
                .get("total")
                .and_then(Value::as_u64)
                .map(|t| t as usize)
                .unwrap_or(items.len());
            (items, total)
        }
        _ => (Vec::new(), 0),
    };
    let records = list
        .into_iter()
        .filter_map(|v| v.as_object().cloned())
        .collect();
    (records, total)
}

/// How a value reads in a table cell.
pub fn cell_text(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => (if *b { "Yes" } else { "No" }).to_string(),
        Some(other) => other.to_string(),
    }
}

/// The list of one model: search box, pages, and a link to edit each row.
#[component]
pub fn AdminIndex() -> Element {
    let props = use_page_props::<IndexProps>()?;
    let inertia = use_inertia();
    let resource = props.resource;
    let (records, total) = split_rows(&props.rows);
    let fields: Vec<Field> = resource.columns().cloned().collect();
    let columns: Vec<DataColumn> = fields
        .iter()
        .map(|f| {
            let c = DataColumn::new(f.label.clone());
            if matches!(f.kind, FieldKind::Integer | FieldKind::Decimal) {
                c.numeric()
            } else {
                c
            }
        })
        .collect();
    let rows: Vec<Vec<String>> = records
        .iter()
        .map(|r| fields.iter().map(|f| cell_text(r.get(&f.name))).collect())
        .collect();
    let keys: Vec<String> = records
        .iter()
        .map(|r| cell_text(r.get(&resource.key)))
        .collect();
    let key_col = fields.iter().position(|f| f.name == resource.key);
    let path = resource.path();
    let edit_base = path.clone();
    rsx! {
        main { "data-admin": "index",
            h1 { "{resource.plural}" }
            DataTable {
                columns,
                rows: rows.clone(),
                caption: format!("{} ({total})", resource.plural),
                page_size: PAGE_SIZE,
                total_rows: Some(total),
                loading: inertia.processing(),
                on_query_change: move |q: TableQuery| {
                    inertia.visit(path.clone(), VisitOptions {
                        data: Some(json!({ "q": q.query, "page": q.page + 1 })),
                        replace: true,
                        preserve_state: true,
                        ..VisitOptions::default()
                    })
                },
                render_cell: move |(row, col): (usize, usize)| {
                    let text = rows.get(row).and_then(|r| r.get(col)).cloned().unwrap_or_default();
                    if Some(col) == key_col {
                        let key = keys.get(row).cloned().unwrap_or_default();
                        rsx! { Link { href: format!("{edit_base}/{key}/edit"), "{text}" } }
                    } else {
                        rsx! { "{text}" }
                    }
                },
            }
        }
    }
}

#[derive(Deserialize)]
struct FormProps {
    resource: Resource,
    #[serde(default)]
    record: Option<Map<String, Value>>,
    /// Where the form is sent: `PUT` when editing a record, `POST` for a new one.
    action: String,
}

/// The value an input holds, parsed for its field.
pub fn parse_input(field: &Field, text: &str) -> Value {
    if text.is_empty() && field.nullable {
        return Value::Null;
    }
    match field.kind {
        FieldKind::Integer => text.parse::<i64>().map(Value::from).unwrap_or(json!(text)),
        FieldKind::Decimal => text.parse::<f64>().map(Value::from).unwrap_or(json!(text)),
        FieldKind::Json => serde_json::from_str(text).unwrap_or(json!(text)),
        _ => json!(text),
    }
}

/// Edit one record: an input per editable field, server errors under each.
#[component]
pub fn AdminForm() -> Element {
    let props = use_page_props::<FormProps>()?;
    let editing = props.record.is_some();
    let record = props.record.clone().unwrap_or_default();
    let mut form = use_form(move || Value::Object(record));
    let errors = form.errors();
    let resource = props.resource;
    let action = props.action;
    let submit_to = action.clone();
    let title = if editing {
        format!("Edit {}", resource.label.to_lowercase())
    } else {
        format!("New {}", resource.label.to_lowercase())
    };
    let fields: Vec<Field> = resource.editable().cloned().collect();
    rsx! {
        main { "data-admin": "form",
            h1 { "{title}" }
            form {
                novalidate: true,
                onsubmit: move |e| {
                    e.prevent_default();
                    form.submit(if editing { Method::Put } else { Method::Post }, submit_to.clone());
                },
                for field in fields {
                    FieldRow {
                        key: "{field.name}",
                        error: errors.get(&field.name).cloned(),
                        value: form.data.read().get(&field.name).cloned().unwrap_or(Value::Null),
                        on_change: {
                            let name = field.name.clone();
                            move |v: Value| {
                                if let Value::Object(map) = &mut *form.data.write() {
                                    map.insert(name.clone(), v);
                                }
                            }
                        },
                        field,
                    }
                }
                div { style: "display:flex;gap:.5rem;margin-top:1rem",
                    Button { r#type: "submit", disabled: form.processing(), "Save" }
                    if editing {
                        Link { href: action, method: Method::Delete, class: "admin-delete", "Delete" }
                    }
                    Link { href: resource.path(), "Cancel" }
                }
            }
        }
    }
}

#[component]
fn FieldRow(
    field: Field,
    value: Value,
    error: Option<String>,
    on_change: Callback<Value>,
) -> Element {
    let id = format!("admin-{}", field.name);
    let err_id = format!("{id}-error");
    let text = match &value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    let input_field = field.clone();
    let describedby = error.as_ref().map(|_| err_id.clone());
    rsx! {
        FieldBox { invalid: error.is_some(),
            FieldLabel { html_for: id.clone(), "{field.label}" }
            match field.kind {
                FieldKind::Bool => rsx! {
                    input {
                        id: id.clone(),
                        r#type: "checkbox",
                        checked: value.as_bool().unwrap_or(false),
                        onchange: move |e: FormEvent| on_change.call(Value::Bool(e.checked())),
                    }
                },
                FieldKind::LongText | FieldKind::Json => rsx! {
                    Textarea {
                        id: id.clone(),
                        value: text,
                        "aria-describedby": describedby,
                        oninput: move |e: FormEvent| on_change.call(parse_input(&input_field, &e.value())),
                    }
                },
                _ => rsx! {
                    Input {
                        id: id.clone(),
                        r#type: field.kind.input_type(),
                        value: text,
                        required: !field.nullable && !field.has_default,
                        "aria-describedby": describedby,
                        oninput: move |e: FormEvent| on_change.call(parse_input(&input_field, &e.value())),
                    }
                },
            }
            if let Some(e) = error {
                p { id: err_id, role: "alert", class: "admin-error", "{e}" }
            }
        }
    }
}
