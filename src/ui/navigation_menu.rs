use dioxus::prelude::*;

#[component]
pub fn NavigationMenu() -> Element {
    rsx! {
        div {
        }
        div { class: "bg-warm-cream border-r border-groove-gray",
            nav { class: "flex shrink-0 gap-4 md:w-44 md:flex-col p-4",
                NavigationMenuEntry { title: "Library", icon: "library_books", link: "/" }
                NavigationMenuEntry { title: "Add album", icon: "add_circle", link: "/" }
                NavigationMenuEntry { title: "Labels", icon: "sell", link: "/" }
            }
        }
    }
}

#[component]
fn NavigationMenuEntry(title: &'static str, icon: &'static str, link: &'static str) -> Element {
    rsx! {
        a { class: "flex items-center text-record-black gap-2", href: link,
            span { class: "material-symbols-rounded", {icon} }
            span { {title} }
        }
    }
}
