use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn StartWorkoutPage() -> impl IntoView {
    view! {
        <div class="max-w-2xl mx-auto space-y-6">
            <h1 class="text-2xl font-bold text-white">"Start Workout"</h1>

            // Templates section
            <div class="card">
                <h2 class="section-header text-xs font-semibold uppercase tracking-wider text-gray-400 mb-4">"CHOOSE A TEMPLATE"</h2>
                <p class="text-gray-500 text-sm">"No templates saved yet. Start a free workout or create a template from a completed session."</p>
            </div>

            // Start free workout button
            <A href="/workout/active/new" attr:class="bg-accent-500 hover:bg-accent-600 text-white font-semibold py-2.5 px-5 rounded-lg transition-colors inline-flex items-center gap-2 w-full block text-center">
                "Start Free Workout"
            </A>
        </div>
    }
}
