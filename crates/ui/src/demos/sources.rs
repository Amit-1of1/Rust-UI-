use crate::components::sources::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { display: "flex", flex_direction: "column", gap: "1rem", max_width: "40rem",
            p { margin: "0",
                "Dioxus 0.7 is the current stable release"
                Citation { number: 1, sources: "demo-sources", title: "Dioxus releases" }
                ", and the W3C design tokens format reached its first stable version in 2025"
                Citation { number: 2, sources: "demo-sources", title: "Design Tokens Community Group" }
                "."
            }
            Sources { id: "demo-sources",
                Source {
                    number: 1,
                    title: "Releases · DioxusLabs/dioxus",
                    href: "https://github.com/DioxusLabs/dioxus/releases",
                    site: "github.com",
                }
                Source {
                    number: 2,
                    title: "Design Tokens Community Group",
                    href: "https://www.designtokens.org/",
                    site: "designtokens.org",
                    "First stable version 2025.10 now available."
                }
            }
        }
    }
}
