use yew::prelude::*;
use yew_router::prelude::*;
use crate::app::Route;

#[function_component(NotFoundPage)]
pub fn not_found_page() -> Html {
    html! {
        <div class="min-h-screen bg-gray-50 flex items-center justify-center flex-col gap-4">
            <h1 class="text-4xl font-bold text-gray-300">{ "404" }</h1>
            <p class="text-gray-500">{ "Page not found." }</p>
            <Link<Route> to={Route::Login}>
                <span class="text-blue-600 hover:underline cursor-pointer">{ "Go home" }</span>
            </Link<Route>>
        </div>
    }
}
