//! The skeleton end to end: a model file becomes a schema, handlers, and screens that render.

#[cfg(feature = "scaffold")]
use admin::{FieldKind, Resource};

#[cfg(feature = "scaffold")]
const POST: &str = r#"
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use crate::models::User;

#[model]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub body: Option<String>,
    #[default]
    pub votes: i64,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model(table = "people", route_key = "slug")]
pub struct Person {
    #[key]
    pub uuid: laravel::str::Uuid,
    #[column("is_admin")]
    pub admin: bool,
}

pub struct NotAModel { pub x: i32 }
"#;

#[cfg(feature = "scaffold")]
fn models() -> Vec<Resource> {
    admin::scaffold::read_models(POST).unwrap()
}

#[cfg(feature = "scaffold")]
#[test]
fn models_become_resources() {
    let rs = models();
    assert_eq!(rs.len(), 2);
    let post = &rs[0];
    assert_eq!(
        (post.table.as_str(), post.plural.as_str(), post.key.as_str()),
        ("posts", "Posts", "id")
    );
    let f = |n: &str| post.fields.iter().find(|f| f.name == n).unwrap();
    assert_eq!(f("body").kind, FieldKind::LongText);
    assert!(f("body").nullable);
    assert!(f("votes").has_default);
    assert_eq!(f("published_at").kind, FieldKind::Timestamp);
    assert_eq!(
        f("user").kind,
        FieldKind::Relation {
            model: "User".into()
        }
    );
    assert!(f("id").read_only && f("created_at").read_only && f("user").read_only);
    let editable: Vec<_> = post.editable().map(|f| f.name.as_str()).collect();
    assert_eq!(
        editable,
        ["user_id", "title", "body", "votes", "published_at"]
    );

    let person = &rs[1];
    assert_eq!(
        (person.table.as_str(), person.key.as_str()),
        ("people", "uuid")
    );
    assert_eq!(person.fields[1].column, "is_admin");
    assert_eq!(person.fields[0].kind, FieldKind::Uuid);
}

#[cfg(feature = "scaffold")]
#[test]
fn handlers_and_routes_are_written() {
    let rs = models();
    let code = admin::scaffold::handlers(&rs[0]);
    assert!(code.contains("pub async fn index("));
    assert!(code.contains("rows.filter(Post::title.contains(q))"));
    assert!(code.contains("#[validate(required)]\n    pub title: String,"));
    assert!(code.contains("pub votes: Option<i64>,"));
    assert!(code.contains("\"admin/Index\""));
    // The embedded schema is the one the screens read.
    let start = code.find("r##\"").unwrap() + 4;
    let end = code.find("\"##").unwrap();
    let back: Resource = serde_json::from_str(&code[start..end]).unwrap();
    assert_eq!(back, rs[0]);
    let routes = admin::scaffold::routes(&rs);
    assert!(routes.contains("route.put(\"/posts/{post}\", admin::posts::update);"));
}

#[test]
fn naming_helpers() {
    use admin::schema::*;
    assert_eq!(table_name("BlogPost"), "blog_posts");
    assert_eq!(table_name("Category"), "categories");
    assert_eq!(table_name("Box"), "boxes");
    assert_eq!(humanize("published_at"), "Published at");
}

#[cfg(feature = "ui")]
mod screens {
    use dioxus::prelude::*;
    use inertia::{InertiaApp, Page};

    fn render(component: &str, props: serde_json::Value) -> String {
        #[component]
        fn Root(first: Page) -> Element {
            rsx! { InertiaApp { pages: inertia::pages! { "admin/Index" => AdminIndex, "admin/Form" => AdminForm }, initial: first } }
        }
        use admin::{AdminForm, AdminIndex};
        let first = Page {
            component: component.into(),
            props,
            url: "/admin/posts".into(),
            ..Page::default()
        };
        let mut dom = VirtualDom::new_with_props(Root, RootProps { first });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    fn resource() -> serde_json::Value {
        serde_json::json!({
            "model": "Post", "table": "posts", "label": "Post", "plural": "Posts", "key": "id",
            "fields": [
                {"name": "id", "column": "id", "label": "Id", "kind": {"type": "integer"}, "nullable": false, "has_default": false, "read_only": true},
                {"name": "title", "column": "title", "label": "Title", "kind": {"type": "text"}, "nullable": false, "has_default": false, "read_only": false},
                {"name": "draft", "column": "draft", "label": "Draft", "kind": {"type": "bool"}, "nullable": false, "has_default": true, "read_only": false}
            ]
        })
    }

    #[test]
    fn the_index_lists_rows_from_a_paginator() {
        let html = render(
            "admin/Index",
            serde_json::json!({
                "resource": resource(),
                "rows": {"data": [{"id": 7, "title": "Hello", "draft": true}], "total": 41},
            }),
        );
        assert!(html.contains("<h1>Posts</h1>"), "{html}");
        assert!(html.contains("Hello") && html.contains("Yes"), "{html}");
        assert!(html.contains("/admin/posts/7/edit"), "{html}");
        assert!(html.contains("Posts (41)"), "{html}");
    }

    #[test]
    fn the_form_shows_values_and_server_errors() {
        let html = render(
            "admin/Form",
            serde_json::json!({
                "resource": resource(),
                "record": {"id": 7, "title": "Hello", "draft": false},
                "action": "/admin/posts/7",
                "errors": {"title": "The title field is required."},
            }),
        );
        assert!(html.contains("Edit post"), "{html}");
        assert!(html.contains("value=\"Hello\""), "{html}");
        assert!(html.contains("The title field is required."), "{html}");
        assert!(!html.contains("admin-id"), "the key is not editable");
        assert!(html.contains("Delete"));
    }
}
