use yew::prelude::*;
use yew_router::prelude::*;
use crate::app::Route;
use crate::types::{NoteSummary, format_updated_at};

#[cfg(target_arch = "wasm32")]
use {
    crate::auth::storage,
    crate::api::client::list_notes,
    wasm_bindgen_futures::spawn_local,
};

#[function_component(NotesListPage)]
pub fn notes_list_page() -> Html {
    let notes = use_state(Vec::<NoteSummary>::new);
    let loading = use_state(|| true);
    let error = use_state(|| Option::<String>::None);
    let navigator = use_navigator().unwrap();

    {
        let notes = notes.clone();
        let loading = loading.clone();
        let error = error.clone();
        let navigator = navigator.clone();

        use_effect_with((), move |_| {
            #[cfg(target_arch = "wasm32")]
            {
                if storage::get_token().is_none() {
                    navigator.push(&Route::Login);
                } else {
                    spawn_local(async move {
                        match list_notes().await {
                            Ok(list) => notes.set(list),
                            Err(msg) => error.set(Some(msg)),
                        }
                        loading.set(false);
                    });
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                loading.set(false);
                let _ = (notes, error, navigator);
            }
            || ()
        });
    }

    let on_sign_out = {
        let navigator = navigator.clone();
        Callback::from(move |_: MouseEvent| {
            #[cfg(target_arch = "wasm32")]
            storage::clear_token();
            navigator.push(&Route::Login);
        })
    };

    html! {
        <div class="min-h-screen bg-gray-50">
            <header class="bg-white border-b border-gray-200 px-4 py-3 flex items-center justify-between">
                <h1 class="text-lg font-bold text-gray-900">{ "openclaw-demo" }</h1>
                <button
                    onclick={on_sign_out}
                    class="text-sm text-gray-600 hover:text-gray-900 transition-colors"
                >
                    { "Sign out" }
                </button>
            </header>

            <main class="max-w-2xl mx-auto px-4 py-6">
                <div class="flex items-center justify-between mb-6">
                    <h2 class="text-xl font-semibold text-gray-800">{ "My Notes" }</h2>
                    <Link<Route> to={Route::NoteNew}>
                        <span class="bg-blue-600 hover:bg-blue-700 text-white text-sm font-medium rounded-lg px-4 py-2 cursor-pointer transition-colors">
                            { "+ New Note" }
                        </span>
                    </Link<Route>>
                </div>

                if *loading {
                    <div class="text-center text-gray-500 py-12">{ "Loading…" }</div>
                } else if let Some(err) = (*error).as_ref() {
                    <div class="text-center text-red-600 py-12">{ err }</div>
                } else if notes.is_empty() {
                    <div class="text-center text-gray-400 py-12">
                        <p>{ "No notes yet." }</p>
                        <p class="text-sm mt-1">{ "Click \"+ New Note\" to create your first one." }</p>
                    </div>
                } else {
                    <ul class="flex flex-col gap-3">
                        { for notes.iter().map(|note| {
                            let id = note.id.clone();
                            let title = if note.title.is_empty() {
                                "(untitled)".to_string()
                            } else {
                                note.title.clone()
                            };
                            let updated = format_updated_at(&note.updated_at);
                            html! {
                                <li key={id.clone()}>
                                    <Link<Route> to={Route::NoteEdit { id: id.clone() }}>
                                        <div class="bg-white rounded-xl border border-gray-200 px-4 py-3 hover:shadow-md transition-shadow cursor-pointer flex items-center justify-between">
                                            <span class="font-medium text-gray-900 truncate">{ title }</span>
                                            <span class="text-xs text-gray-400 ml-4 shrink-0">{ updated }</span>
                                        </div>
                                    </Link<Route>>
                                </li>
                            }
                        }) }
                    </ul>
                }
            </main>
        </div>
    }
}
