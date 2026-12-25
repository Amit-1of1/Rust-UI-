//! Direct browser calls for the few places the kit touches the page outside Dioxus.
//!
//! On web builds these call the DOM through `web-sys`. They used to go through
//! `document::eval`, which turns a string into code and so is blocked on pages whose
//! Content-Security-Policy leaves out `'unsafe-eval'` (docs/SECURITY_POLICY.md). Each helper
//! returns `false` where there is no browser DOM to call (desktop webviews, native,
//! the server), and the caller then falls back to `eval` or to a Dioxus element handle.

#[cfg(all(target_arch = "wasm32", feature = "web"))]
mod imp {
    use wasm_bindgen::JsCast;

    fn element(id: &str) -> Option<web_sys::HtmlElement> {
        web_sys::window()?
            .document()?
            .get_element_by_id(id)?
            .dyn_into::<web_sys::HtmlElement>()
            .ok()
    }

    pub fn focus(id: &str) -> bool {
        if let Some(el) = element(id) {
            let _ = el.focus();
        }
        true
    }

    pub fn select(id: &str) -> bool {
        if let Some(input) =
            element(id).and_then(|el| el.dyn_into::<web_sys::HtmlInputElement>().ok())
        {
            input.select();
        }
        true
    }

    pub fn set_root_attr(name: &str, value: &str) -> bool {
        let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        else {
            return true;
        };
        let _ = if value.is_empty() {
            root.remove_attribute(name)
        } else {
            root.set_attribute(name, value)
        };
        true
    }

    pub fn set_root_style(property: &str, value: Option<&str>) -> bool {
        let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            return true;
        };
        let style = root.style();
        let _ = match value {
            Some(value) => style.set_property(property, value),
            None => style.remove_property(property).map(|_| ()),
        };
        true
    }

    /// Scroll a carousel track by 90% of its width, towards the end in reading direction,
    /// smoothly unless the user asked for reduced motion.
    pub fn scroll_track(id: &str, direction: f64) -> bool {
        let Some(window) = web_sys::window() else {
            return true;
        };
        let Some(track) = element(id) else {
            return true;
        };
        let reduce = window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches());
        let rtl = window
            .get_computed_style(&track)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("direction").ok())
            .is_some_and(|d| d == "rtl");
        let options = web_sys::ScrollToOptions::new();
        options.set_left(
            if rtl { -1.0 } else { 1.0 } * direction * f64::from(track.client_width()) * 0.9,
        );
        options.set_behavior(if reduce {
            web_sys::ScrollBehavior::Auto
        } else {
            web_sys::ScrollBehavior::Smooth
        });
        track.scroll_by_with_scroll_to_options(&options);
        true
    }
}

#[cfg(not(all(target_arch = "wasm32", feature = "web")))]
mod imp {
    pub fn focus(_: &str) -> bool {
        false
    }
    pub fn select(_: &str) -> bool {
        false
    }
    pub fn set_root_attr(_: &str, _: &str) -> bool {
        false
    }
    pub fn set_root_style(_: &str, _: Option<&str>) -> bool {
        false
    }
    pub fn scroll_track(_: &str, _: f64) -> bool {
        false
    }
}

pub(crate) use imp::*;
