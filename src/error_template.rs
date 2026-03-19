use leptos::prelude::*;

#[component]
pub fn ErrorTemplate() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center justify-center min-h-[60vh]">
            <h1 class="text-4xl font-bold text-red-400 mb-4">"404"</h1>
            <p class="text-gray-400 text-lg">"Page not found"</p>
            <a href="/" class="mt-6 text-blue-400 hover:text-blue-300 underline">
                "Back to home"
            </a>
        </div>
    }
}
