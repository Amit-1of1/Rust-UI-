//! The Inertia protocol as plain data and pure functions: what a visit sends, how a reply is
//! read, and how a partial reload merges into the page the reader already has. No browser
//! needed, so all of it is tested natively (`tests/protocol.rs`).
//!
//! Protocol reference: <https://inertiajs.com/the-protocol>.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// The page object the server sends: in the first HTML response (`data-page`) and as the
/// JSON body of every Inertia reply.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    /// The name passed to `inertia::render`, such as `"Users/Show"`.
    pub component: String,
    #[serde(default)]
    pub props: Value,
    pub url: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub encrypt_history: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub clear_history: bool,
    /// Props to append to the reader's current value instead of replacing it ("load more").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merge_props: Vec<String>,
    /// Props left out of this reply, by group; the client asks for each group right after.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub deferred_props: BTreeMap<String, Vec<String>>,
}

impl Page {
    /// One prop by name, if the server sent it.
    pub fn prop(&self, name: &str) -> Option<&Value> {
        self.props.get(name)
    }

    /// Validation errors (`props.errors`), field name to first message. Laravel sends one
    /// message per field; an array is reduced to its first entry.
    pub fn errors(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        if let Some(Value::Object(map)) = self.props.get("errors") {
            for (field, message) in map {
                let text = match message {
                    Value::String(s) => s.clone(),
                    Value::Array(items) => items
                        .first()
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    other => other.to_string(),
                };
                out.insert(field.clone(), text);
            }
        }
        out
    }
}

/// HTTP method of a visit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Method {
    #[default]
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Patch => "PATCH",
            Method::Delete => "DELETE",
        }
    }
}

/// How a visit behaves. `Default` is a plain GET that pushes a history entry.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct VisitOptions {
    pub method: Method,
    /// Query parameters for GET, a JSON body for the other methods.
    pub data: Option<Value>,
    /// Partial reload: ask only for these props (same component only).
    pub only: Vec<String>,
    /// Partial reload: ask for every prop but these.
    pub except: Vec<String>,
    /// Props in `merge_props` to replace this time instead of appending to.
    pub reset: Vec<String>,
    /// Replace the current history entry instead of pushing one.
    pub replace: bool,
    /// Keep the page component mounted (and its local state) even when the URL changes.
    pub preserve_state: bool,
    /// Name the error bag (`X-Inertia-Error-Bag`), for pages with more than one form.
    pub error_bag: Option<String>,
    /// Extra request headers.
    pub headers: Vec<(String, String)>,
}

impl VisitOptions {
    pub fn method(method: Method) -> Self {
        Self {
            method,
            ..Self::default()
        }
    }

    /// A partial reload of the named props, keeping state and history as they are.
    pub fn reload_only(props: &[&str]) -> Self {
        Self {
            only: props.iter().map(|p| p.to_string()).collect(),
            replace: true,
            preserve_state: true,
            ..Self::default()
        }
    }
}

/// What a visit sends over HTTP.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    /// JSON text for non-GET visits.
    pub body: Option<String>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// What came back, as the transport saw it (after following redirects).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// What the client should do with a reply.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// An Inertia page: render it.
    Page(Page),
    /// `409` + `X-Inertia-Location`: the asset version changed or the server asked for a full
    /// page load (`inertia::location`). Load this URL the normal way.
    Location(String),
    /// Not an Inertia reply (a plain HTML error page, a proxy error, ...).
    NotInertia { status: u16, body: String },
    /// An Inertia header but a body that is not a page.
    Invalid(String),
}

/// Build the HTTP request for a visit from `current` to `url`.
///
/// `xsrf` is the decoded `XSRF-TOKEN` cookie, sent back as `X-XSRF-TOKEN` the way Inertia's
/// own client (axios) does, so Laravel's CSRF check passes.
pub fn build_request(
    current: &Page,
    url: &str,
    opts: &VisitOptions,
    xsrf: Option<&str>,
) -> Request {
    let mut headers: Vec<(String, String)> = vec![
        ("X-Inertia".into(), "true".into()),
        ("X-Requested-With".into(), "XMLHttpRequest".into()),
        ("Accept".into(), "text/html, application/xhtml+xml".into()),
    ];
    if let Some(version) = &current.version {
        headers.push(("X-Inertia-Version".into(), version.clone()));
    }
    let partial = !opts.only.is_empty() || !opts.except.is_empty();
    if partial {
        headers.push((
            "X-Inertia-Partial-Component".into(),
            current.component.clone(),
        ));
        if !opts.only.is_empty() {
            headers.push(("X-Inertia-Partial-Data".into(), opts.only.join(",")));
        }
        if !opts.except.is_empty() {
            headers.push(("X-Inertia-Partial-Except".into(), opts.except.join(",")));
        }
    }
    if !opts.reset.is_empty() {
        headers.push(("X-Inertia-Reset".into(), opts.reset.join(",")));
    }
    if let Some(bag) = &opts.error_bag {
        headers.push(("X-Inertia-Error-Bag".into(), bag.clone()));
    }
    if let Some(token) = xsrf {
        headers.push(("X-XSRF-TOKEN".into(), token.to_string()));
    }
    headers.extend(opts.headers.iter().cloned());

    let (url, body) = match (&opts.method, &opts.data) {
        (Method::Get, Some(data)) => (append_query(url, data), None),
        (Method::Get, None) => (url.to_string(), None),
        (_, data) => {
            headers.push(("Content-Type".into(), "application/json".into()));
            let body = data.clone().unwrap_or(Value::Object(Map::new()));
            (url.to_string(), Some(body.to_string()))
        }
    };
    Request {
        method: opts.method,
        url,
        headers,
        body,
    }
}

/// Read a reply.
pub fn classify(response: Response) -> Outcome {
    if response.status == 409 {
        if let Some(location) = response.header("X-Inertia-Location") {
            return Outcome::Location(location.to_string());
        }
    }
    let is_inertia = response
        .header("X-Inertia")
        .is_some_and(|v| v.eq_ignore_ascii_case("true"));
    if !is_inertia {
        return Outcome::NotInertia {
            status: response.status,
            body: response.body,
        };
    }
    match serde_json::from_str::<Page>(&response.body) {
        Ok(page) => Outcome::Page(page),
        Err(err) => Outcome::Invalid(err.to_string()),
    }
}

/// The page to show after `next` arrives for a visit made with `opts` from `current`.
///
/// - A partial reload (`only`/`except`) of the same component keeps every prop the reply left
///   out.
/// - Props named in `merge_props` are appended (arrays) or shallow-merged (objects) into the
///   current value, unless the visit listed them in `reset` or the component changed.
pub fn merge(current: &Page, mut next: Page, opts: &VisitOptions) -> Page {
    let same = next.component == current.component;
    if !same {
        return next;
    }
    let partial = !opts.only.is_empty() || !opts.except.is_empty();
    let old = current.props.as_object().cloned().unwrap_or_default();
    let mut incoming = match std::mem::take(&mut next.props) {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    for name in &next.merge_props {
        if opts.reset.contains(name) {
            continue;
        }
        let (Some(before), Some(after)) = (old.get(name), incoming.get_mut(name)) else {
            continue;
        };
        match (before, after) {
            (Value::Array(a), Value::Array(b)) => {
                let mut joined = a.clone();
                joined.append(b);
                *b = joined;
            }
            (Value::Object(a), Value::Object(b)) => {
                let mut joined = a.clone();
                joined.append(b);
                *b = joined;
            }
            _ => {}
        }
    }
    let props = if partial {
        let mut base = old;
        for (k, v) in incoming {
            base.insert(k, v);
        }
        base
    } else {
        incoming
    };
    next.props = Value::Object(props);
    next
}

/// The `XSRF-TOKEN` cookie from `document.cookie`, URL-decoded.
pub fn xsrf_from_cookie(cookies: &str) -> Option<String> {
    cookies.split(';').find_map(|pair| {
        let (name, value) = pair.trim().split_once('=')?;
        (name == "XSRF-TOKEN").then(|| percent_decode(value))
    })
}

/// `url` with `data`'s top-level fields added as query parameters (arrays as `key[]`).
pub fn append_query(url: &str, data: &Value) -> String {
    let Some(map) = data.as_object() else {
        return url.to_string();
    };
    let mut pairs = Vec::new();
    for (key, value) in map {
        match value {
            Value::Null => {}
            Value::Array(items) => {
                for item in items {
                    pairs.push(format!("{}[]={}", encode(key), encode(&scalar(item))));
                }
            }
            other => pairs.push(format!("{}={}", encode(key), encode(&scalar(other)))),
        }
    }
    if pairs.is_empty() {
        return url.to_string();
    }
    let (path, fragment) = match url.split_once('#') {
        Some((p, f)) => (p, Some(f)),
        None => (url, None),
    };
    let sep = if path.contains('?') { '&' } else { '?' };
    let mut out = format!("{path}{sep}{}", pairs.join("&"));
    if let Some(f) = fragment {
        out.push('#');
        out.push_str(f);
    }
    out
}

fn scalar(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Bool(b) => (if *b { "1" } else { "0" }).to_string(),
        other => other.to_string(),
    }
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Some(b) = text
                .get(i + 1..i + 3)
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
            {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Read the first page from the HTML the server rendered. Handles both forms Inertia uses:
/// `<div id="app" data-page="{...}">` and, since Inertia 2.1,
/// `<script data-page="app" type="application/json">{...}</script>`. Only for tests and
/// server-side checks; in the browser [`crate::InertiaApp`] reads the live DOM.
pub fn page_from_html(html: &str) -> Option<Page> {
    if let Some(start) = html.find("data-page=\"app\"") {
        let rest = &html[start..];
        let open = rest.find('>')? + 1;
        let close = rest[open..].find("</script>")?;
        return serde_json::from_str(&rest[open..open + close]).ok();
    }
    let start = html.find("data-page=\"")? + "data-page=\"".len();
    let end = html[start..].find('"')?;
    serde_json::from_str(&html_unescape(&html[start..start + end])).ok()
}

fn html_unescape(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}
