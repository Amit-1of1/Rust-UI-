//! The client end to end against a fake server: first render, a visit, a form error.

use dioxus::prelude::*;
use futures::FutureExt;
use inertia::protocol::{Request, Response};
use inertia::transport::BoxFuture;
use inertia::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Answers every request with the next canned page and remembers what it was sent.
#[derive(Default)]
struct Fake {
    replies: RefCell<Vec<String>>,
    seen: RefCell<Vec<Request>>,
}

#[derive(Default, Clone)]
struct FakeServer(Rc<Fake>);

impl Transport for FakeServer {
    fn send(&self, request: Request) -> BoxFuture<Result<Response, String>> {
        self.0.seen.borrow_mut().push(request);
        let body = self.0.replies.borrow_mut().remove(0);
        Box::pin(async move {
            Ok(Response {
                status: 200,
                headers: vec![("X-Inertia".into(), "true".into())],
                body,
            })
        })
    }
}

#[derive(serde::Deserialize)]
struct HomeProps {
    name: String,
}

#[component]
fn Home() -> Element {
    let props = use_page_props::<HomeProps>()?;
    let inertia = use_inertia();
    // Visit once on mount, as a click on a Link would.
    use_hook(move || inertia.get("/about"));
    rsx! { h1 { "Hello {props.name}" } inertia::Link { href: "/about", "About" } }
}

#[derive(serde::Serialize)]
struct Login {
    email: String,
}

#[component]
fn About() -> Element {
    let form = use_form(|| Login {
        email: String::new(),
    });
    use_hook(move || form.post("/login"));
    rsx! {
        h1 { "About" }
        if let Some(e) = form.error("email") { p { class: "error", "{e}" } }
    }
}

fn app(server: FakeServer) -> VirtualDom {
    let first = Page {
        component: "Home".into(),
        props: serde_json::json!({"name": "Ada"}),
        url: "/".into(),
        version: Some("v1".into()),
        ..Page::default()
    };
    #[component]
    fn Root(first: Page, transport: SharedTransport) -> Element {
        rsx! { InertiaApp { pages: pages! { "Home" => Home, "About" => About }, initial: first, transport } }
    }
    VirtualDom::new_with_props(
        Root,
        RootProps {
            first,
            transport: SharedTransport::new(server),
        },
    )
}

fn settle(dom: &mut VirtualDom) {
    for _ in 0..8 {
        let _ = dom.wait_for_work().now_or_never();
        dom.render_immediate(&mut dioxus_core::NoOpMutations);
    }
}

#[test]
fn renders_the_first_page_then_follows_a_visit_and_shows_form_errors() {
    let server = FakeServer::default();
    server.0.replies.borrow_mut().push(
        r#"{"component":"About","props":{"errors":{}},"url":"/about","version":"v1"}"#.into(),
    );
    server.0.replies.borrow_mut().push(r#"{"component":"About","props":{"errors":{"email":"The email field is required."}},"url":"/about","version":"v1"}"#.into());

    let mut dom = app(server.clone());
    dom.rebuild_in_place();
    assert!(dioxus_ssr::render(&dom).contains("Hello Ada"));

    settle(&mut dom);
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("<h1>About</h1>"), "{html}");
    assert!(html.contains("The email field is required."), "{html}");

    let seen = server.0.seen.borrow();
    assert_eq!(seen[0].url, "/about");
    assert_eq!(seen[0].header("X-Inertia-Version"), Some("v1"));
    assert_eq!(seen[1].method, Method::Post);
    assert_eq!(seen[1].body.as_deref(), Some(r#"{"email":""}"#));
}

#[test]
fn an_unknown_component_renders_the_missing_page_notice() {
    #[component]
    fn Root() -> Element {
        let first = Page {
            component: "Nope".into(),
            url: "/".into(),
            ..Page::default()
        };
        rsx! { InertiaApp { pages: pages! { "Home" => Home }, initial: first } }
    }
    let mut dom = VirtualDom::new(Root);
    dom.rebuild_in_place();
    assert!(dioxus_ssr::render(&dom).contains("data-inertia-missing=\"Nope\""));
}
