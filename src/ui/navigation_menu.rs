use dioxus::prelude::*;

#[component]
pub fn NavigationMenu() -> Element {
    rsx! {
        div {
        }
        div {
            nav { class: "flex shrink-0 gap-4 text-record-black md:w-44 md:flex-col border-r border-groove-gray p-4 bg-warm-cream",
                a { class: "flex items-center gap-2", href: "/",
                    span { class: "material-symbols-rounded", "library_books" }
                    span { "Library" }
                }

                a { class: "flex items-center gap-2", href: "/",
                    span { class: "material-symbols-rounded", "add_circle" }
                    span { "Add album" }
                }

                a { class: "flex items-center gap-2", href: "/",
                    span { class: "material-symbols-rounded", "sell" }
                    span { "Labels" }
                }
            }
        }
    }
}
