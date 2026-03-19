use leptos::prelude::*;

#[component]
pub fn ProgressChart(#[prop(into)] title: String) -> impl IntoView {
    view! {
        <div class="card">
            <h3 class="text-lg font-semibold mb-4">{title}</h3>
            <p class="text-gray-400">"Chart visualization coming soon"</p>
        </div>
    }
}
