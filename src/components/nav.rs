use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn Nav(set_sidebar_open: WriteSignal<bool>) -> impl IntoView {
    view! {
        <nav class="lg:hidden bg-surface-100 border-b border-gray-700/50 sticky top-0 z-30">
            <div class="flex items-center justify-between h-14 px-4">
                <button
                    class="text-gray-400 hover:text-white p-2 -ml-2"
                    on:click=move |_| set_sidebar_open.update(|v| *v = !*v)
                >
                    <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16"/>
                    </svg>
                </button>
                <A href="/" attr:class="text-lg font-bold text-accent-500">
                    "Iron Track"
                </A>
                <div class="w-10"/>
            </div>
        </nav>
    }
}
