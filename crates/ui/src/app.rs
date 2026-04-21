use yew::prelude::*;
use yew_router::prelude::*;

use crate::pages::{LoginPage, NotFoundPage, NoteEditorPage, NotesListPage};

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Login,
    #[at("/notes")]
    Notes,
    #[at("/notes/new")]
    NoteNew,
    #[at("/notes/:id")]
    NoteEdit { id: String },
    #[not_found]
    #[at("/404")]
    NotFound,
}

fn switch(route: Route) -> Html {
    match route {
        Route::Login => html! { <LoginPage /> },
        Route::Notes => html! { <NotesListPage /> },
        Route::NoteNew => html! { <NoteEditorPage id={None::<String>} /> },
        Route::NoteEdit { id } => html! { <NoteEditorPage id={Some(id)} /> },
        Route::NotFound => html! { <NotFoundPage /> },
    }
}

#[function_component(App)]
pub fn app() -> Html {
    html! {
        <BrowserRouter>
            <Switch<Route> render={switch} />
        </BrowserRouter>
    }
}
