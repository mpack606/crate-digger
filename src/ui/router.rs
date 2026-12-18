use dioxus::prelude::*;
use crate::ui::{views::album_search::AlbumSearch, views::labels::Labels, views::library::Library, components::navigation_menu::NavigationMenu};

#[derive(Routable, Clone, PartialEq, Copy)]
pub enum Route {
    #[layout(NavigationMenu)]

    #[route("/search")]
    AlbumSearch,

    #[route("/")]
    Library,

    #[route("/labels")]
    Labels,
}