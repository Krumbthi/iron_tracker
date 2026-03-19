use leptos::prelude::*;
use leptos_router::components::A;
use leptodon::input::TextInput;
use leptodon::button::{Button, ButtonAppearance, ButtonType};
use crate::server_fns::auth::server_register;

#[component]
pub fn RegisterPage() -> impl IntoView {
    let email = RwSignal::new(String::new());
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let confirm = RwSignal::new(String::new());
    let (error, set_error) = signal(Option::<String>::None);

    let register_action = Action::new(move |_: &()| {
        let email = email.get();
        let username = username.get();
        let password = password.get();
        let confirm = confirm.get();
        async move {
            if password != confirm {
                return Err(ServerFnError::new("Passwords do not match"));
            }
            server_register(email, username, password).await
        }
    });

    Effect::new(move |_| {
        if let Some(result) = register_action.value().get() {
            match result {
                Ok(_) => {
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
                        <h1 class="text-2xl font-bold text-white text-center">"Create Account"</h1>
                        <p class="text-gray-400 text-sm text-center mt-1">"Join Iron Track today"</p>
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
                            value=username
                            label="Username"
                            placeholder="ironlifter"
                        />
                        <TextInput
                            value=password
                            label="Password"
                            placeholder="••••••••"
                        />
                        <TextInput
                            value=confirm
                            label="Confirm Password"
                            placeholder="••••••••"
                        />
                        <Button
                            appearance=ButtonAppearance::Primary
                            button_type=ButtonType::Button
                            class="w-full"
                            loading=register_action.pending()
                            on_click=move |_| { register_action.dispatch(()); }
                        >
                            "Create Account"
                        </Button>
                    </div>

                    <p class="text-center text-gray-400 text-sm mt-6">
                        "Already have an account? "
                        <A href="/login" attr:class="text-iron-400 hover:text-iron-300 underline">"Sign In"</A>
                    </p>
                </div>
            </div>
        </div>
    }
}
