//! How a visit reaches the server. The browser uses `fetch`; tests and non-web targets pass
//! their own [`Transport`].

use crate::protocol::{Request, Response};
use std::future::Future;
use std::pin::Pin;

/// A boxed, not-`Send` future (the browser is single-threaded).
pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T>>>;

/// Sends a visit's request and returns the reply after redirects have been followed.
pub trait Transport {
    fn send(&self, request: Request) -> BoxFuture<Result<Response, String>>;
}

/// The browser's `fetch`, same-origin credentials, redirects followed (a `303` after a form
/// post becomes the `GET` of the next page, with the Inertia headers kept).
#[cfg(target_arch = "wasm32")]
pub struct FetchTransport;

#[cfg(target_arch = "wasm32")]
impl Transport for FetchTransport {
    fn send(&self, request: Request) -> BoxFuture<Result<Response, String>> {
        Box::pin(async move { fetch(request).await })
    }
}

#[cfg(target_arch = "wasm32")]
async fn fetch(request: Request) -> Result<Response, String> {
    use wasm_bindgen::JsCast;
    let err = |e: wasm_bindgen::JsValue| format!("{e:?}");

    let init = web_sys::RequestInit::new();
    init.set_method(request.method.as_str());
    init.set_credentials(web_sys::RequestCredentials::SameOrigin);
    init.set_redirect(web_sys::RequestRedirect::Follow);
    if let Some(body) = &request.body {
        init.set_body(&wasm_bindgen::JsValue::from_str(body));
    }
    let headers = web_sys::Headers::new().map_err(err)?;
    for (name, value) in &request.headers {
        headers.set(name, value).map_err(err)?;
    }
    init.set_headers(&headers);
    let req = web_sys::Request::new_with_str_and_init(&request.url, &init).map_err(err)?;
    let window = web_sys::window().ok_or("no window")?;
    let value = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&req))
        .await
        .map_err(err)?;
    let response: web_sys::Response = value.dyn_into().map_err(err)?;
    let mut out_headers = Vec::new();
    for name in ["X-Inertia", "X-Inertia-Location", "Content-Type"] {
        if let Ok(Some(v)) = response.headers().get(name) {
            out_headers.push((name.to_string(), v));
        }
    }
    let text = wasm_bindgen_futures::JsFuture::from(response.text().map_err(err)?)
        .await
        .map_err(err)?;
    Ok(Response {
        status: response.status(),
        headers: out_headers,
        body: text.as_string().unwrap_or_default(),
    })
}
