//! Inertia client for Dioxus: the pages of a [Laravel for Rust] app, or any server that speaks
//! the [Inertia protocol], written in Rust with Atoll instead of React.
//!
//! The server renders `inertia::render("Dashboard", props! { .. })`. [`InertiaApp`] reads that
//! first page from the HTML, renders the component registered under `"Dashboard"` with
//! [`pages!`], and turns [`Link`]s and [`use_form`] submits into Inertia visits.
//!
//! - [`protocol`]: the wire format as pure functions (requests, replies, partial reloads).
//! - [`Inertia`]: the client, from [`use_inertia`]: `visit`, `get`, `post`, `reload`.
//! - [`use_page_props`], [`use_prop`], [`use_form`], [`Link`].
//!
//! Setup with Laravel for Rust: `docs/LARAVEL_RUST.md`.
//!
//! # Stability
//!
//! Experimental: may change in any release (docs/STABILITY.md). Laravel for Rust is itself in
//! beta.
//!
//! [Laravel for Rust]: https://laravel.com/rust/docs/inertia
//! [Inertia protocol]: https://inertiajs.com/the-protocol

pub mod browser;
pub mod protocol;
pub mod transport;

pub use protocol::{Method, Page, VisitOptions};
pub use transport::Transport;

#[doc(hidden)]
pub use dioxus as __dioxus;

use dioxus::prelude::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::rc::Rc;

/// Maps a component name from the server to a Dioxus component. Build it with [`pages!`].
#[derive(Clone, Copy)]
pub struct Pages(fn(&str) -> Element);

impl Pages {
    pub fn new(resolve: fn(&str) -> Element) -> Self {
        Self(resolve)
    }
}

impl PartialEq for Pages {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// Register page components by the name the server renders:
///
/// ```ignore
/// pages! { "Auth/Login" => Login, "Dashboard" => Dashboard }
/// ```
///
/// An unknown name renders [`MissingPage`].
#[macro_export]
macro_rules! pages {
    ($($name:literal => $comp:ident),* $(,)?) => {
        $crate::Pages::new(|name: &str| -> $crate::__dioxus::prelude::Element {
            use $crate::__dioxus::prelude::*;
            match name {
                $($name => rsx! { $comp {} },)*
                other => rsx! { $crate::MissingPage { name: other.to_string() } },
            }
        })
    };
}

/// A transport shared by the app, compared by identity.
#[derive(Clone)]
pub struct SharedTransport(pub Rc<dyn Transport>);

impl SharedTransport {
    pub fn new(transport: impl Transport + 'static) -> Self {
        Self(Rc::new(transport))
    }
}

impl PartialEq for SharedTransport {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct NoTransport;

#[cfg(not(target_arch = "wasm32"))]
impl Transport for NoTransport {
    fn send(
        &self,
        _: protocol::Request,
    ) -> transport::BoxFuture<Result<protocol::Response, String>> {
        Box::pin(async { Err("no transport: pass one to InertiaApp off the web".to_string()) })
    }
}

fn default_transport() -> Rc<dyn Transport> {
    #[cfg(target_arch = "wasm32")]
    {
        Rc::new(transport::FetchTransport)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Rc::new(NoTransport)
    }
}

/// The Inertia client. `Copy`; get it with [`use_inertia`].
#[derive(Clone, Copy)]
pub struct Inertia {
    page: Signal<Page>,
    processing: Signal<bool>,
    error: Signal<Option<String>>,
    /// Bumped when a visit should remount the page component (same component, new page,
    /// state not preserved).
    mount: Signal<u64>,
    transport: CopyValue<Rc<dyn Transport>>,
}

impl Inertia {
    /// The current page. Reading it subscribes the caller.
    pub fn page(&self) -> Page {
        self.page.read().clone()
    }

    /// True while a visit is in flight.
    pub fn processing(&self) -> bool {
        *self.processing.read()
    }

    /// Why the last visit failed (network error, non-Inertia reply), if it did.
    pub fn error(&self) -> Option<String> {
        self.error.read().clone()
    }

    /// Start a visit in the background.
    pub fn visit(&self, url: impl Into<String>, opts: VisitOptions) {
        let this = *self;
        let url = url.into();
        spawn(async move {
            let _ = this.visit_async(url, opts).await;
        });
    }

    pub fn get(&self, url: impl Into<String>) {
        self.visit(url, VisitOptions::default());
    }

    pub fn post(&self, url: impl Into<String>, data: Value) {
        self.visit(
            url,
            VisitOptions {
                method: Method::Post,
                data: Some(data),
                ..VisitOptions::default()
            },
        );
    }

    /// Partial reload of the current URL: only the named props are fetched.
    pub fn reload(&self, only: &[&str]) {
        let url = self.page.peek().url.clone();
        self.visit(url, VisitOptions::reload_only(only));
    }

    /// Run a visit and apply its result. Errors are also stored in [`Inertia::error`].
    pub async fn visit_async(&self, url: String, opts: VisitOptions) -> Result<(), String> {
        let mut this = *self;
        let current = this.page.peek().clone();
        let request =
            protocol::build_request(&current, &url, &opts, browser::xsrf_token().as_deref());
        this.processing.set(true);
        let transport = this.transport.peek().clone();
        let result = transport.send(request).await;
        this.processing.set(false);
        let response = match result {
            Ok(r) => r,
            Err(e) => {
                this.error.set(Some(e.clone()));
                return Err(e);
            }
        };
        match protocol::classify(response) {
            protocol::Outcome::Page(next) => {
                this.error.set(None);
                let latest = this.page.peek().clone();
                let next = protocol::merge(&latest, next, &opts);
                if next.component == latest.component && !opts.preserve_state {
                    *this.mount.write() += 1;
                }
                browser::save_history(&next, opts.replace);
                let deferred = next.deferred_props.clone();
                let page_url = next.url.clone();
                this.page.set(next);
                for props in deferred.into_values() {
                    let only: Vec<&str> = props.iter().map(String::as_str).collect();
                    this.visit(page_url.clone(), VisitOptions::reload_only(&only));
                }
                Ok(())
            }
            protocol::Outcome::Location(location) => {
                browser::hard_navigate(&location);
                Ok(())
            }
            protocol::Outcome::NotInertia { status, .. } => {
                let message = format!("the server answered {status} without an Inertia page");
                if opts.method == Method::Get && status < 400 {
                    browser::hard_navigate(&url);
                }
                this.error.set(Some(message.clone()));
                Err(message)
            }
            protocol::Outcome::Invalid(message) => {
                this.error.set(Some(message.clone()));
                Err(message)
            }
        }
    }
}

/// The client provided by [`InertiaApp`].
pub fn use_inertia() -> Inertia {
    use_context::<Inertia>()
}

/// The current page (component, props, URL). Re-renders the caller on every visit.
pub fn use_page() -> Page {
    use_inertia().page()
}

/// The page's props as `T`. Use it in a page component: `let props = use_page_props::<P>()?;`
pub fn use_page_props<T: DeserializeOwned>() -> Result<T, serde_json::Error> {
    let inertia = use_inertia();
    let page = inertia.page.read();
    T::deserialize(&page.props)
}

/// One prop as `T`, such as a shared `auth` prop. `None` when absent or of another shape.
pub fn use_prop<T: DeserializeOwned>(name: &str) -> Option<T> {
    let inertia = use_inertia();
    let page = inertia.page.read();
    page.props.get(name).and_then(|v| T::deserialize(v).ok())
}

/// The root of an Inertia app: renders the page the server chose.
///
/// On the web `initial` and `transport` can be left out: the first page comes from the HTML
/// and visits use `fetch`. Tests and other targets pass both.
#[component]
pub fn InertiaApp(
    pages: Pages,
    #[props(default)] initial: Option<Page>,
    #[props(default)] transport: Option<SharedTransport>,
) -> Element {
    let inertia = use_context_provider(|| Inertia {
        page: Signal::new(
            initial
                .clone()
                .or_else(browser::initial_page)
                .unwrap_or_default(),
        ),
        processing: Signal::new(false),
        error: Signal::new(None),
        mount: Signal::new(0),
        transport: CopyValue::new(
            transport
                .clone()
                .map(|t| t.0)
                .unwrap_or_else(default_transport),
        ),
    });
    use_hook(move || {
        let page = inertia.page.peek().clone();
        browser::save_history(&page, true);
        let mut signal = inertia.page;
        let mut mount = inertia.mount;
        browser::on_history_pop(move |page| {
            *mount.write() += 1;
            signal.set(page);
        });
        for props in page.deferred_props.into_values() {
            let only: Vec<&str> = props.iter().map(String::as_str).collect();
            inertia.visit(page.url.clone(), VisitOptions::reload_only(&only));
        }
    });
    let name = inertia.page.read().component.clone();
    let mount = *inertia.mount.read();
    rsx! {
        for key in std::iter::once(mount) {
            PageSlot { key: "{key}", name: name.clone(), pages }
        }
    }
}

#[component]
fn PageSlot(name: String, pages: Pages) -> Element {
    (pages.0)(&name)
}

/// Shown when the server names a component that [`pages!`] does not list.
#[component]
pub fn MissingPage(name: String) -> Element {
    rsx! {
        main { role: "alert", "data-inertia-missing": "{name}",
            p { "No page component is registered for \"{name}\"." }
        }
    }
}

/// A link that makes an Inertia visit instead of a full page load. Modifier-clicks (new tab,
/// new window) are left to the browser. A non-GET `method` renders a `button`, since it
/// changes something.
#[component]
pub fn Link(
    #[props(into)] href: String,
    #[props(default)] method: Method,
    #[props(default)] data: Option<Value>,
    #[props(default)] replace: bool,
    #[props(default)] preserve_state: bool,
    #[props(into, default)] class: Option<String>,
    children: Element,
) -> Element {
    let inertia = use_inertia();
    let opts = VisitOptions {
        method,
        data: data.clone(),
        replace,
        preserve_state,
        ..VisitOptions::default()
    };
    if method != Method::Get {
        let href = href.clone();
        let opts = opts.clone();
        return rsx! {
            button {
                r#type: "button",
                class,
                "data-inertia-link": "{href}",
                onclick: move |_| inertia.visit(href.clone(), opts.clone()),
                {children}
            }
        };
    }
    let target = href.clone();
    rsx! {
        a {
            href: "{href}",
            class,
            onclick: move |evt: MouseEvent| {
                let m = evt.modifiers();
                if m.ctrl() || m.meta() || m.shift() || m.alt() {
                    return;
                }
                evt.prevent_default();
                inertia.visit(target.clone(), opts.clone());
            },
            {children}
        }
    }
}

/// A form bound to Inertia: `data` holds the fields, `errors` comes from the server's
/// `errors` prop after a failed submit (Laravel redirects back with them).
pub struct InertiaForm<T: 'static> {
    pub data: Signal<T>,
    inertia: Inertia,
}

impl<T: 'static> Clone for InertiaForm<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: 'static> Copy for InertiaForm<T> {}

impl<T: Serialize + 'static> InertiaForm<T> {
    /// Field name to message.
    pub fn errors(&self) -> BTreeMap<String, String> {
        self.inertia.page.read().errors()
    }

    pub fn error(&self, field: &str) -> Option<String> {
        self.errors().remove(field)
    }

    pub fn processing(&self) -> bool {
        self.inertia.processing()
    }

    /// Send the fields. State is kept, so a failed submit shows errors without clearing them.
    pub fn submit(&self, method: Method, url: impl Into<String>) {
        let data = serde_json::to_value(&*self.data.peek()).ok();
        self.inertia.visit(
            url,
            VisitOptions {
                method,
                data,
                preserve_state: true,
                ..VisitOptions::default()
            },
        );
    }

    pub fn post(&self, url: impl Into<String>) {
        self.submit(Method::Post, url);
    }

    pub fn put(&self, url: impl Into<String>) {
        self.submit(Method::Put, url);
    }

    pub fn delete(&self, url: impl Into<String>) {
        self.submit(Method::Delete, url);
    }
}

/// A form whose fields start as `init()`.
pub fn use_form<T: Serialize + 'static>(init: impl FnOnce() -> T) -> InertiaForm<T> {
    let inertia = use_inertia();
    let data = use_signal(init);
    InertiaForm { data, inertia }
}
