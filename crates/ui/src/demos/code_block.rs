use crate::components::code_block::*;
use dioxus::prelude::*;

const SOURCE: &str = r#"use atoll::prelude::*;

#[component]
fn Greeting(name: String) -> Element {
    rsx! { Button { "Hello, {name}" } }
}"#;

const PATCH: &str = r#"@@ -12,7 +12,7 @@ fn parse(s: &str) -> Option<Date> {
     let mut parts = s.split('-');
     let year = parts.next()?.parse().ok()?;
-    let month = parts.next()?.parse().ok()?;
+    let month = parts.next()?.parse().ok().filter(|m| (1..=12).contains(m))?;
     let day = parts.next()?.parse().ok()?;
     Date::new(year, month, day)
 }"#;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { display: "flex", flex_direction: "column", gap: "1rem", max_width: "40rem",
            CodeBlock {
                title: "src/greeting.rs",
                language: "rust",
                code: SOURCE,
                line_numbers: true,
                highlight: vec![5],
            }
            CodeBlock {
                title: "src/date.rs",
                language: "diff",
                code: PATCH,
                diff: true,
            }
            CodeBlock { language: "sh", code: "cargo run -p atoll-cli -- add code_block", compact: true }
        }
    }
}
