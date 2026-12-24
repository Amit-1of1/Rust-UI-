//! The few browser calls the client needs. Off the web they do nothing, so the same app code
//! compiles for native tests.

use crate::protocol::Page;

/// The page the server put in the HTML (`#app[data-page]` or `script[data-page="app"]`).
pub fn initial_page() -> Option<Page> {
    #[cfg(target_arch = "wasm32")]
    {
        let document = web_sys::window()?.document()?;
        if let Ok(Some(script)) = document.query_selector("script[data-page=\"app\"]") {
            if let Some(text) = script.text_content() {
                return serde_json::from_str(&text).ok();
            }
        }
        let el = document.query_selector("[data-page]").ok()??;
        let json = el.get_attribute("data-page")?;
        serde_json::from_str(&json).ok()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// The decoded `XSRF-TOKEN` cookie, if any.
pub fn xsrf_token() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let doc: web_sys::HtmlDocument = web_sys::window()?.document()?.dyn_into().ok()?;
        crate::protocol::xsrf_from_cookie(&doc.cookie().ok()?)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Record `page` in the history: a new entry, or in place of the current one.
pub fn save_history(page: &Page, replace: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(history) = web_sys::window().and_then(|w| w.history().ok()) else {
            return;
        };
        let Ok(text) = serde_json::to_string(page) else {
            return;
        };
        let state = js_sys::JSON::parse(&text).unwrap_or(wasm_bindgen::JsValue::NULL);
        let _ = if replace {
            history.replace_state_with_url(&state, "", Some(&page.url))
        } else {
            history.push_state_with_url(&state, "", Some(&page.url))
        };
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (page, replace);
}

/// A full page load, for `409` replies and non-Inertia pages.
pub fn hard_navigate(url: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_href(url);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = url;
}

/// Call `on_page` with the saved page when the reader goes back or forward.
pub fn on_history_pop(on_page: impl FnMut(Page) + 'static) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::prelude::*;
        use wasm_bindgen::JsCast;
        let mut on_page = on_page;
        let closure = Closure::<dyn FnMut(web_sys::PopStateEvent)>::new(
            move |event: web_sys::PopStateEvent| {
                let state = event.state();
                if state.is_null() || state.is_undefined() {
                    return;
                }
                let text = js_sys::JSON::stringify(&state)
                    .ok()
                    .and_then(|s| s.as_string())
                    .unwrap_or_default();
                if let Ok(page) = serde_json::from_str::<Page>(&text) {
                    on_page(page);
                }
            },
        );
        if let Some(window) = web_sys::window() {
            let _ = window
                .add_event_listener_with_callback("popstate", closure.as_ref().unchecked_ref());
        }
        // Lives as long as the app (one listener, added once by `InertiaApp`).
        closure.forget();
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = on_page;
}
