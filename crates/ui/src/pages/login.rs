use yew::prelude::*;
use yew_router::prelude::*;
use crate::app::Route;

#[cfg(target_arch = "wasm32")]
use {
    crate::auth::storage,
    crate::api::client::sign_in,
    wasm_bindgen_futures::spawn_local,
};

#[function_component(LoginPage)]
pub fn login_page() -> Html {
    let email = use_state(String::new);
    let password = use_state(String::new);
    let error = use_state(|| Option::<String>::None);
    let loading = use_state(|| false);
    let navigator = use_navigator().unwrap();

    #[cfg(target_arch = "wasm32")]
    {
        let navigator_check = navigator.clone();
        use_effect_with((), move |_| {
            if storage::get_token().is_some() {
                navigator_check.push(&Route::Notes);
            }
            || ()
        });
    }

    let on_email_input = {
        let email = email.clone();
        Callback::from(move |e: InputEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                use web_sys::HtmlInputElement;
                use wasm_bindgen::JsCast;
                if let Some(input) = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                    email.set(input.value());
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = e;
        })
    };

    let on_password_input = {
        let password = password.clone();
        Callback::from(move |e: InputEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                use web_sys::HtmlInputElement;
                use wasm_bindgen::JsCast;
                if let Some(input) = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) {
                    password.set(input.value());
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = e;
        })
    };

    let on_submit = {
        let email = email.clone();
        let password = password.clone();
        let error = error.clone();
        let loading = loading.clone();
        let navigator = navigator.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            #[cfg(target_arch = "wasm32")]
            {
                let email_val = (*email).clone();
                let password_val = (*password).clone();
                let error = error.clone();
                let loading = loading.clone();
                let navigator = navigator.clone();

                loading.set(true);
                error.set(None);
                spawn_local(async move {
                    match sign_in(&email_val, &password_val).await {
                        Ok(token) => {
                            storage::set_token(&token);
                            navigator.push(&Route::Notes);
                        }
                        Err(msg) => {
                            error.set(Some(msg));
                        }
                    }
                    loading.set(false);
                });
            }

            #[cfg(not(target_arch = "wasm32"))]
            let _ = (&email, &password, &error, &loading, &navigator);
        })
    };

    html! {
        <div class="min-h-screen bg-gray-50 flex items-center justify-center px-4">
            <div class="bg-white rounded-2xl shadow-lg p-8 w-full max-w-sm">
                <h1 class="text-2xl font-bold text-gray-900 mb-6 text-center">
                    { "openclaw-demo" }
                </h1>
                <form onsubmit={on_submit} class="flex flex-col gap-4">
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">
                            { "Email" }
                        </label>
                        <input
                            type="email"
                            class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
                            placeholder="you@example.com"
                            value={(*email).clone()}
                            oninput={on_email_input}
                            required={true}
                        />
                    </div>
                    <div>
                        <label class="block text-sm font-medium text-gray-700 mb-1">
                            { "Password" }
                        </label>
                        <input
                            type="password"
                            class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
                            placeholder="••••••••"
                            value={(*password).clone()}
                            oninput={on_password_input}
                            required={true}
                        />
                    </div>
                    if let Some(err) = (*error).as_ref() {
                        <p class="text-sm text-red-600">{ err }</p>
                    }
                    <button
                        type="submit"
                        disabled={*loading}
                        class="w-full bg-blue-600 hover:bg-blue-700 disabled:bg-blue-400 text-white font-medium rounded-lg py-2 text-sm transition-colors"
                    >
                        { if *loading { "Signing in…" } else { "Sign in" } }
                    </button>
                </form>
            </div>
        </div>
    }
}
