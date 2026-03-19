use leptos::prelude::*;
use leptos_router::components::A;
use leptodon::input::TextInput;
use leptodon::button::{Button, ButtonAppearance, ButtonType};
use crate::server_fns::auth::server_login;

#[component]
pub fn LoginPage() -> impl IntoView {
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let (error, set_error) = signal(Option::<String>::None);

    let login_action = Action::new(move |_: &()| {
        let email = email.get();
        let password = password.get();
        async move { server_login(email, password).await }
    });

    Effect::new(move |_| {
        if let Some(result) = login_action.value().get() {
            match result {
                Ok(_auth) => {
                    // TODO: Store token and redirect
                    let navigate = leptos_router::hooks::use_navigate();
                    navigate("/", Default::default());
                }
                Err(e) => set_error.set(Some(e.to_string())),
            }
        }
    });

    view! {
        <div class="min-h-screen flex items-center justify-center px-4">
            <div class="w-full max-w-md">
                <div class="card overflow-hidden">
                    // Gradient accent header
                    <div class="gradient-hero bg-gradient-to-br from-accent-600/30 to-iron-800/30 rounded-t-xl p-6 -mx-6 -mt-6 mb-6">
                        <h1 class="text-2xl font-bold text-white text-center">"Sign In"</h1>
                        <p class="text-gray-400 text-sm text-center mt-1">"Welcome back to Iron Track"</p>
                    </div>

                    {move || error.get().map(|e| view! {
                        <div class="bg-red-900/50 text-red-400 px-4 py-2 rounded-lg mb-4 text-sm">
                            {e}
                        </div>
                    })}

                    <div class="space-y-4">
                        <TextInput
                            value=email
                            label="Email"
                            placeholder="you@example.com"
                        />
                        <TextInput
                            value=password
                            label="Password"
                            placeholder="••••••••"
                        />
                        <Button
                            appearance=ButtonAppearance::Primary
                            button_type=ButtonType::Button
                            class="w-full"
                            loading=login_action.pending()
                            on_click=move |_| { login_action.dispatch(()); }
                        >
                            "Sign In"
                        </Button>
                    </div>

                    <p class="text-center text-gray-400 text-sm mt-6">
                        "Don't have an account? "
                        <A href="/register" attr:class="text-iron-400 hover:text-iron-300 underline">
                            "Register"
                        </A>
                    </p>
                </div>
            </div>
        </div>
    }
}
