use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::markdown::*;
use dioxus::prelude::*;
use dioxus_sdk_time::sleep;
use std::time::Duration;

const REPLY: &str = r#"### Fixing the date parser

The test fails because `parse` accepts **month 13**. Two changes:

1. Reject months outside `1..=12`.
2. Add a test for the edge cases.

```rust
let month = parts.next()?.parse().ok().filter(|m| (1..=12).contains(m))?;
```

| Input | Before | After |
|:--|:-:|:-:|
| `2026-12-24` | ok | ok |
| `2026-13-01` | ok | *rejected* |

> Raw HTML like <b>this</b> and links like [this](javascript:alert(1)) stay harmless text.

See the [Rust docs](https://doc.rust-lang.org/std/primitive.str.html#method.parse) for `str::parse`."#;

/// A reply that streams in a few characters at a time, re-parsed after every piece. Nothing
/// leaves the page.
#[component]
pub fn Demo() -> Element {
    let mut text = use_signal(|| REPLY.to_string());
    let mut streaming = use_signal(|| false);
    let replay = move |_| {
        if streaming() {
            return;
        }
        text.set(String::new());
        streaming.set(true);
        spawn(async move {
            let chars: Vec<char> = REPLY.chars().collect();
            for chunk in chars.chunks(6) {
                sleep(Duration::from_millis(16)).await;
                text.write().extend(chunk);
            }
            streaming.set(false);
        });
    };
    rsx! {
        div { display: "flex", flex_direction: "column", gap: "1rem", max_width: "40rem",
            Markdown { text: text(), streaming: streaming() }
            div {
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    disabled: streaming(),
                    onclick: replay,
                    "Replay as a stream"
                }
            }
        }
    }
}
