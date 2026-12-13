use dioxus::prelude::*;
use crate::ui::{album_search::AlbumSearch, labels::Labels, library::Library, navigation_menu::NavigationMenu};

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