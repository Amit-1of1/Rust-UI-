//! Keep web apps alive under a Content-Security-Policy without `'unsafe-eval'`.
//!
//! Dioxus's `document::eval` builds a `Function` from a string. When the page's policy forbids
//! that, the browser throws, and because Dioxus does not catch the error the whole app stops
//! (docs/SECURITY_POLICY.md). The kit and its primitives no longer call `eval` on the web, but
//! an app's own code or another crate may. [`crate::css_bundle`]'s document wrapper asks
//! [`eval_allowed`] first and hands back a failed [`Eval`] when the policy says no, so that
//! code sees an ordinary `EvalError` and the app keeps running.

use dioxus::core::internal::generational_box::Owner;
use dioxus::document::{Eval, EvalError, Evaluator};
use std::cell::Cell;
use std::task::{Context, Poll};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// The `Function` constructor, with errors returned instead of thrown.
    #[wasm_bindgen(js_name = Function)]
    type ProbeFunction;

    #[wasm_bindgen(constructor, catch, js_class = "Function")]
    fn new_probe(body: &str) -> Result<ProbeFunction, JsValue>;
}

thread_local! {
    static ALLOWED: Cell<Option<bool>> = const { Cell::new(None) };
}

/// Whether the page lets scripts be built from strings. Checked once, on the first `eval`;
/// under a strict policy that check is the one place the browser reports a violation.
pub(crate) fn eval_allowed() -> bool {
    ALLOWED.with(|cell| {
        if let Some(allowed) = cell.get() {
            return allowed;
        }
        let allowed = ProbeFunction::new_probe("").is_ok();
        if !allowed {
            tracing::warn!(
                "document::eval is blocked by this page's Content-Security-Policy; \
                 calls to it return EvalError::Unsupported (docs/SECURITY_POLICY.md)"
            );
        }
        cell.set(Some(allowed));
        allowed
    })
}

/// An [`Eval`] that has already failed with [`EvalError::Unsupported`], as on a renderer
/// without scripts.
pub(crate) fn unsupported_eval() -> Eval {
    struct Unsupported;
    impl Evaluator for Unsupported {
        fn send(&self, _: serde_json::Value) -> Result<(), EvalError> {
            Err(EvalError::Unsupported)
        }
        fn poll_recv(&mut self, _: &mut Context<'_>) -> Poll<Result<serde_json::Value, EvalError>> {
            Poll::Ready(Err(EvalError::Unsupported))
        }
        fn poll_join(&mut self, _: &mut Context<'_>) -> Poll<Result<serde_json::Value, EvalError>> {
            Poll::Ready(Err(EvalError::Unsupported))
        }
    }
    thread_local! {
        // Lives as long as the page; holds one tiny box per blocked call.
        static OWNER: Owner = Owner::default();
    }
    OWNER.with(|owner| Eval::new(owner.insert(Box::new(Unsupported) as Box<dyn Evaluator>)))
}

/// Set `document.title` directly (Dioxus uses `eval` for it). `false` without a DOM.
pub(crate) fn set_title(title: &str) -> bool {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    document.set_title(title);
    true
}
