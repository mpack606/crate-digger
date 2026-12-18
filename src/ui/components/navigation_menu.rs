use dioxus::prelude::*;

use crate::ui::router::Route;

static ICON: Asset = asset!("/assets/crate-digger-icon-128.png");

#[component]
pub fn NavigationMenu() -> Element {
    let current_route = use_route::<Route>();

    rsx! {
        div { class: "bg-warm-cream border-r border-groove-gray",
            div { class: "flex items-center",
                img { class: "h-24 w-24", src: ICON }
                div { class: "font-bold leading-none text-2xl",
                    p { "Crate" }
                    p { "Digger" }
                }
            }
            nav { class: "flex shrink-0 gap-4 md:w-44 md:flex-col p-4",
                NavigationMenuEntry {
                    title: "Library",
                    icon: "library_books",
                    link: Route::Library,
                    current_route,
                }
                NavigationMenuEntry {
                    title: "Add album",
                    icon: "add_circle",
                    link: Route::AlbumSearch,
                    current_route,
                }
                NavigationMenuEntry {
                    title: "Labels",
                    icon: "sell",
                    link: Route::Labels,
                    current_route,
                }
            }
        }
        Outlet::<Route> {}
    }
}

#[component]
fn NavigationMenuEntry(title: &'static str, icon: &'static str, link: Route, current_route: Route) -> Element {
    let is_active = link == current_route;
    let mut link_style_class = "flex items-center text-record-black gap-2".to_string();
    if is_active {
        link_style_class = format!("{} bg-soft-orange", link_style_class);
    }
    rsx! {
        Link { class: link_style_class, to: link,
            span { class: "material-symbols-rounded", {icon} }
            span { {title} }
        }
    }
}
