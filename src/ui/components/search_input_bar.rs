use dioxus::prelude::*;

#[component]
pub fn SearchInputBar(label: String, placeholder: String, on_search: EventHandler<MouseEvent>) -> Element {
    let mut query = use_signal(||String::new());

    rsx! {
        div { class: "border-b border-groove-gray p-4",
            p {
                label { class: "font-bold", {label} }
            }
            p {
                //todo add search icon
                //todo add 'x' to clear query
                input { r#type: "text", oninput: move |e| query.set(e.value()), "Search query..." }
                button {
                    // onclick: move |_| async move {
                    //     search_albums(&mut albums, &query).await;
                    //     search_loaded.set(true);
                    // },
                    onclick: move |ev| on_search.call(ev),
                    "Search"
                }
            }
        }
    }
}
