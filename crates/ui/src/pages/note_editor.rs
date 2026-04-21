use yew::prelude::*;
use yew_router::prelude::*;
use crate::app::Route;

#[cfg(target_arch = "wasm32")]
use {
    crate::auth::storage,
    crate::api::client::{create_note, delete_note, get_note, update_note},
    crate::types::NotePayload,
    wasm_bindgen_futures::spawn_local,
};

/// Render markdown to an HTML string using pulldown-cmark.
pub fn render_markdown(md: &str) -> String {
    use pulldown_cmark::{html, Options, Parser};
    let opts = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES;
    let parser = Parser::new_ext(md, opts);
    let mut out = String::new();
    html::push_html(&mut out, parser);
    out
}

#[derive(Properties, PartialEq)]
pub struct NoteEditorProps {
    pub id: Option<String>,
}

#[function_component(NoteEditorPage)]
pub fn note_editor_page(props: &NoteEditorProps) -> Html {
    let is_new = props.id.is_none();

    let title = use_state(String::new);
    let body = use_state(String::new);
    let loading = use_state(|| !is_new);
    let saving = use_state(|| false);
    let saved_msg = use_state(|| false);
    let error = use_state(|| Option::<String>::None);
    let show_preview = use_state(|| false);
    let navigator = use_navigator().unwrap();

    {
        let title = title.clone();
        let body = body.clone();
        let loading = loading.clone();
        let error = error.clone();
        let navigator = navigator.clone();
        let note_id = props.id.clone();

        use_effect_with(props.id.clone(), move |_| {
            #[cfg(target_arch = "wasm32")]
            {
                if storage::get_token().is_none() {
                    navigator.push(&Route::Login);
                    return || ();
                }
                if let Some(id) = note_id {
                    spawn_local(async move {
                        match get_note(&id).await {
                            Ok(note) => {
                                title.set(note.title);
                                body.set(note.body);
                            }
                            Err(msg) => error.set(Some(msg)),
                        }
                        loading.set(false);
                    });
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                loading.set(false);
                let _ = (title, body, error, navigator, note_id);
            }
            || ()
        });
    }

    let on_title_input = {
        let title = title.clone();
        Callback::from(move |e: InputEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                use web_sys::HtmlInputElement;
                use wasm_bindgen::JsCast;
                if let Some(input) = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                    title.set(input.value());
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = e;
        })
    };

    let on_body_input = {
        let body = body.clone();
        Callback::from(move |e: InputEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                use web_sys::HtmlTextAreaElement;
                use wasm_bindgen::JsCast;
                if let Some(ta) = e.target().and_then(|t| t.dyn_into::<HtmlTextAreaElement>().ok()) {
                    body.set(ta.value());
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = e;
        })
    };

    let on_save = {
        let title = title.clone();
        let body = body.clone();
        let saving = saving.clone();
        let saved_msg = saved_msg.clone();
        let error = error.clone();
        let navigator = navigator.clone();
        let note_id = props.id.clone();

        Callback::from(move |_: MouseEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                let title_val = (*title).clone();
                let body_val = (*body).clone();
                let saving = saving.clone();
                let saved_msg = saved_msg.clone();
                let error = error.clone();
                let navigator = navigator.clone();
                let note_id = note_id.clone();

                saving.set(true);
                error.set(None);
                spawn_local(async move {
                    let payload = NotePayload { title: title_val, body: body_val };
                    let result = if let Some(id) = note_id {
                        update_note(&id, &payload).await
                    } else {
                        match create_note(&payload).await {
                            Ok(note) => {
                                navigator.push(&Route::NoteEdit { id: note.id.clone() });
                                Ok(note)
                            }
                            Err(e) => Err(e),
                        }
                    };
                    match result {
                        Ok(_) => saved_msg.set(true),
                        Err(msg) => error.set(Some(msg)),
                    }
                    saving.set(false);
                });
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = (&title, &body, &saving, &saved_msg, &error, &navigator, &note_id);
        })
    };

    let on_delete = {
        let navigator = navigator.clone();
        let note_id = props.id.clone();
        let error = error.clone();

        Callback::from(move |_: MouseEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                use web_sys::window;
                let confirmed = window()
                    .and_then(|w| w.confirm_with_message("Delete this note?").ok())
                    .unwrap_or(false);
                if confirmed {
                    if let Some(id) = note_id.clone() {
                        let navigator = navigator.clone();
                        let error = error.clone();
                        spawn_local(async move {
                            match delete_note(&id).await {
                                Ok(_) => navigator.push(&Route::Notes),
                                Err(msg) => error.set(Some(msg)),
                            }
                        });
                    }
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = (&navigator, &note_id, &error);
        })
    };

    let toggle_preview = {
        let show_preview = show_preview.clone();
        Callback::from(move |_: MouseEvent| {
            show_preview.set(!*show_preview);
        })
    };

    let preview_html = render_markdown(&body);

    if *loading {
        return html! {
            <div class="min-h-screen bg-gray-50 flex items-center justify-center text-gray-500">
                { "Loading…" }
            </div>
        };
    }

    html! {
        <div class="min-h-screen bg-gray-50 flex flex-col">
            <header class="bg-white border-b border-gray-200 px-4 py-3 flex items-center gap-3">
                <Link<Route> to={Route::Notes}>
                    <span class="text-sm text-blue-600 hover:text-blue-800 cursor-pointer">{ "← Back" }</span>
                </Link<Route>>
                <span class="text-gray-300">{ "|" }</span>
                <h1 class="text-base font-semibold text-gray-800 flex-1 truncate">
                    { if (*title).is_empty() { "(untitled)".to_string() } else { (*title).clone() } }
                </h1>
                <div class="flex items-center gap-2">
                    if let Some(err) = (*error).as_ref() {
                        <span class="text-xs text-red-600">{ err }</span>
                    }
                    if *saved_msg {
                        <span class="text-xs text-green-600 font-medium">{ "Saved" }</span>
                    }
                    if !is_new {
                        <button
                            onclick={on_delete}
                            class="text-sm text-red-500 hover:text-red-700 transition-colors"
                        >
                            { "Delete" }
                        </button>
                    }
                    <button
                        onclick={on_save}
                        disabled={*saving}
                        class="bg-blue-600 hover:bg-blue-700 disabled:bg-blue-400 text-white text-sm font-medium rounded-lg px-4 py-1.5 transition-colors"
                    >
                        { if *saving { "Saving…" } else { "Save" } }
                    </button>
                </div>
            </header>

            <div class="bg-white border-b border-gray-200 flex md:hidden">
                <button
                    onclick={toggle_preview.clone()}
                    class={classes!(
                        "flex-1", "py-2", "text-sm", "font-medium", "transition-colors",
                        if !*show_preview { "text-blue-600 border-b-2 border-blue-600" } else { "text-gray-500" }
                    )}
                >
                    { "Edit" }
                </button>
                <button
                    onclick={toggle_preview}
                    class={classes!(
                        "flex-1", "py-2", "text-sm", "font-medium", "transition-colors",
                        if *show_preview { "text-blue-600 border-b-2 border-blue-600" } else { "text-gray-500" }
                    )}
                >
                    { "Preview" }
                </button>
            </div>

            <div class="flex-1 flex overflow-hidden">
                <div class={classes!(
                    "flex", "flex-col", "flex-1",
                    if *show_preview { "hidden md:flex" } else { "flex" }
                )}>
                    <input
                        type="text"
                        placeholder="Title"
                        value={(*title).clone()}
                        oninput={on_title_input}
                        class="w-full border-b border-gray-200 px-4 py-3 text-lg font-semibold focus:outline-none bg-white"
                    />
                    <textarea
                        placeholder="Write your note in markdown…"
                        value={(*body).clone()}
                        oninput={on_body_input}
                        class="flex-1 w-full px-4 py-3 font-mono text-sm resize-none focus:outline-none bg-white"
                    />
                </div>

                <div class={classes!(
                    "flex-1", "border-l", "border-gray-200", "bg-white", "overflow-auto",
                    "px-6", "py-4", "prose", "prose-sm", "max-w-none",
                    if *show_preview { "block md:block" } else { "hidden md:block" }
                )}>
                    { Html::from_html_unchecked(AttrValue::from(preview_html)) }
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_heading_renders() {
        let out = render_markdown("# Hello");
        assert!(out.contains("<h1>"));
        assert!(out.contains("Hello"));
    }

    #[test]
    fn markdown_bold_renders() {
        let out = render_markdown("**bold**");
        assert!(out.contains("<strong>"));
    }

    #[test]
    fn markdown_empty() {
        let out = render_markdown("");
        assert!(out.is_empty());
    }

    #[test]
    fn markdown_table_renders() {
        let out = render_markdown("| a | b |\n|---|---|\n| 1 | 2 |");
        assert!(out.contains("<table>"));
    }
}
