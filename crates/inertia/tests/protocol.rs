//! The wire format, checked without a browser.

use inertia::protocol::*;
use serde_json::json;

fn page(component: &str, props: serde_json::Value) -> Page {
    Page {
        component: component.into(),
        props,
        url: "/posts".into(),
        version: Some("abc".into()),
        ..Page::default()
    }
}

#[test]
fn a_visit_sends_the_inertia_headers_and_the_asset_version() {
    let req = build_request(
        &page("Posts/Index", json!({})),
        "/posts/2",
        &VisitOptions::default(),
        Some("tok"),
    );
    assert_eq!(req.method, Method::Get);
    assert_eq!(req.url, "/posts/2");
    assert_eq!(req.header("x-inertia"), Some("true"));
    assert_eq!(req.header("X-Inertia-Version"), Some("abc"));
    assert_eq!(req.header("X-XSRF-TOKEN"), Some("tok"));
    assert_eq!(req.header("X-Inertia-Partial-Data"), None);
    assert!(req.body.is_none());
}

#[test]
fn get_data_becomes_the_query_string_and_post_data_a_json_body() {
    let current = page("Posts/Index", json!({}));
    let get = VisitOptions {
        data: Some(json!({"q": "a b&c", "tags": ["x", "y"], "skip": null})),
        ..VisitOptions::default()
    };
    assert_eq!(
        build_request(&current, "/posts?page=2#top", &get, None).url,
        "/posts?page=2&q=a%20b%26c&tags[]=x&tags[]=y#top"
    );

    let post = VisitOptions {
        method: Method::Post,
        data: Some(json!({"title": "Hi"})),
        ..VisitOptions::default()
    };
    let req = build_request(&current, "/posts", &post, None);
    assert_eq!(req.body.as_deref(), Some(r#"{"title":"Hi"}"#));
    assert_eq!(req.header("content-type"), Some("application/json"));
}

#[test]
fn a_partial_reload_names_the_component_and_props() {
    let req = build_request(
        &page("Dashboard", json!({})),
        "/dashboard",
        &VisitOptions::reload_only(&["stats", "teams"]),
        None,
    );
    assert_eq!(req.header("X-Inertia-Partial-Component"), Some("Dashboard"));
    assert_eq!(req.header("X-Inertia-Partial-Data"), Some("stats,teams"));
}

#[test]
fn replies_are_classified() {
    let ok = Response {
        status: 200,
        headers: vec![("x-inertia".into(), "true".into())],
        body: r#"{"component":"Home","props":{"a":1},"url":"/","version":"v"}"#.into(),
    };
    assert!(matches!(classify(ok), Outcome::Page(p) if p.component == "Home"));

    let stale = Response {
        status: 409,
        headers: vec![("X-Inertia-Location".into(), "/login".into())],
        body: String::new(),
    };
    assert_eq!(classify(stale), Outcome::Location("/login".into()));

    let html = Response {
        status: 500,
        headers: vec![],
        body: "<h1>Oops</h1>".into(),
    };
    assert!(matches!(
        classify(html),
        Outcome::NotInertia { status: 500, .. }
    ));

    let broken = Response {
        status: 200,
        headers: vec![("X-Inertia".into(), "true".into())],
        body: "nope".into(),
    };
    assert!(matches!(classify(broken), Outcome::Invalid(_)));
}

#[test]
fn a_partial_reload_keeps_the_props_it_did_not_ask_for() {
    let current = page("Dashboard", json!({"user": "ada", "stats": 1}));
    let next = page("Dashboard", json!({"stats": 2}));
    let merged = merge(&current, next, &VisitOptions::reload_only(&["stats"]));
    assert_eq!(merged.props, json!({"user": "ada", "stats": 2}));
}

#[test]
fn a_full_visit_replaces_props_and_a_new_component_never_merges() {
    let current = page("Dashboard", json!({"user": "ada", "stats": 1}));
    let merged = merge(
        &current,
        page("Dashboard", json!({"stats": 2})),
        &VisitOptions::default(),
    );
    assert_eq!(merged.props, json!({"stats": 2}));
    let mut other = page("Settings", json!({"items": [3]}));
    other.merge_props = vec!["items".into()];
    let current = page("Dashboard", json!({"items": [1, 2]}));
    assert_eq!(
        merge(&current, other, &VisitOptions::default()).props,
        json!({"items": [3]})
    );
}

#[test]
fn merge_props_append_unless_reset() {
    let current = page("Feed", json!({"posts": [1, 2]}));
    let mut next = page("Feed", json!({"posts": [3]}));
    next.merge_props = vec!["posts".into()];
    let opts = VisitOptions::reload_only(&["posts"]);
    assert_eq!(
        merge(&current, next.clone(), &opts).props,
        json!({"posts": [1, 2, 3]})
    );
    let reset = VisitOptions {
        reset: vec!["posts".into()],
        ..opts
    };
    assert_eq!(merge(&current, next, &reset).props, json!({"posts": [3]}));
}

#[test]
fn errors_read_strings_and_arrays() {
    let p = page(
        "Auth/Login",
        json!({"errors": {"email": "Required.", "password": ["Too short.", "x"]}}),
    );
    let errors = p.errors();
    assert_eq!(errors["email"], "Required.");
    assert_eq!(errors["password"], "Too short.");
}

#[test]
fn the_xsrf_cookie_is_found_and_decoded() {
    assert_eq!(
        xsrf_from_cookie("a=1; XSRF-TOKEN=ab%3Dcd; b=2").as_deref(),
        Some("ab=cd")
    );
    assert_eq!(xsrf_from_cookie("a=1"), None);
}

#[test]
fn the_first_page_is_read_from_either_html_form() {
    let div = r#"<div id="app" data-page="{&quot;component&quot;:&quot;Home&quot;,&quot;props&quot;:{&quot;name&quot;:&quot;A &amp; B&quot;},&quot;url&quot;:&quot;/&quot;,&quot;version&quot;:null}"></div>"#;
    let p = page_from_html(div).unwrap();
    assert_eq!(
        (p.component.as_str(), p.props["name"].as_str()),
        ("Home", Some("A & B"))
    );

    let script = r#"<script data-page="app" type="application/json">{"component":"Home","props":{},"url":"/x","version":"1"}</script><div id="app"></div>"#;
    assert_eq!(page_from_html(script).unwrap().url, "/x");
}

#[test]
fn deferred_and_merge_props_round_trip_in_camel_case() {
    let json = r#"{"component":"D","props":{},"url":"/","version":"1","mergeProps":["a"],"deferredProps":{"default":["stats"]}}"#;
    let p: Page = serde_json::from_str(json).unwrap();
    assert_eq!(p.merge_props, vec!["a"]);
    assert_eq!(p.deferred_props["default"], vec!["stats"]);
    let back = serde_json::to_value(&p).unwrap();
    assert_eq!(back["deferredProps"]["default"][0], "stats");
}
