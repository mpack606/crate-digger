use dioxus::prelude::*;

use crate::{infrastructure::db::album_repository::get_saved_albums, ui::components::search_input_bar::SearchInputBar};

#[component]
pub fn Library() -> Element {
    let library_albums = use_resource(move || async move {
        get_saved_albums().await
    });

    rsx! {
        div { class: "min-w-0 flex-1 p",
            SearchInputBar {
                label: "My albums ",
                on_search: move |_ev| {
                    spawn(async move {});
                },
            }
            div {
                if let Some(albums) = &*library_albums.read() {
                    match albums {
                        Ok(albums) => rsx! {
                            for album in albums {
                                LibraryAlbumCard {
                                    album_name: album.name.clone(),
                                    artist: album.artist.clone(),
                                    image_url: album.image_url.clone(),
                                }
                            }
                        },
                        Err(err) => rsx! { "Failed to fetch response: {err}" },
                    }
                } else {
                    {"Loading..."}
                }
            }
        }
    }
}

#[component]
pub fn LibraryAlbumCard(album_name: String, artist: String, image_url: String) -> Element {
    rsx! {
        div { class: "flex items-center gap-4",
            img {
                src: image_url,
                class: "h-32 w-32 shrink-0 object-contain rounded-md",
            }
            div { class: "flex min-w-0 flex-col gap-1",
                p { class: "font-bold", {album_name} }
                p { {artist} }
                p { class: "text-groove-gray", "2025" }
            }
        }
    }
}
