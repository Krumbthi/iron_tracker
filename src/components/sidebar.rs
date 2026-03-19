use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

#[component]
pub fn Sidebar(
    is_open: ReadSignal<bool>,
    set_is_open: WriteSignal<bool>,
) -> impl IntoView {
    let location = use_location();
    let pathname = move || location.pathname.get();

    let nav_item = move |href: &'static str, icon: &'static str, label: &'static str| {
        let is_active = move || {
            let p = pathname();
            if href == "/" {
                p == "/"
            } else {
                p.starts_with(href)
            }
        };

        view! {
            <A
                href=href
                attr:class=move || if is_active() { "sidebar-item-active" } else { "sidebar-item" }
                on:click=move |_| set_is_open.set(false)
            >
                <span class="text-lg w-6 text-center">{icon}</span>
                <span>{label}</span>
            </A>
        }
    };

    view! {
        // Mobile overlay
        <div
            class=move || if is_open.get() { "fixed inset-0 bg-black/50 z-40 lg:hidden" } else { "hidden" }
            on:click=move |_| set_is_open.set(false)
        />

        // Sidebar
        <aside class=move || format!(
            "fixed lg:static inset-y-0 left-0 z-50 w-64 bg-surface-100 border-r border-gray-700/50 flex flex-col transition-transform duration-200 {}",
            if is_open.get() { "translate-x-0" } else { "-translate-x-full lg:translate-x-0" }
        )>
            // Brand
            <div class="px-6 py-5 border-b border-gray-700/50">
                <A href="/" attr:class="text-xl font-bold text-accent-500 tracking-tight">
                    "Iron Track"
                </A>
                <p class="text-xs text-gray-500 mt-0.5">"Fitness Tracker"</p>
            </div>

            // Primary nav
            <nav class="flex-1 px-3 py-4 space-y-1 overflow-y-auto">
                {nav_item("/", "~", "Home")}
                {nav_item("/exercises", "#", "Exercises")}
                {nav_item("/history", "=", "History")}
                {nav_item("/progress", "^", "Progress")}
                {nav_item("/profile", "@", "Profile")}

                <div class="pt-4 pb-2 px-4">
                    <p class="section-header">"YOUR PLANS"</p>
                </div>
                {nav_item("/templates", "+", "Templates")}

                <div class="pt-4 pb-2 px-4">
                    <p class="section-header">"QUICK ACTIONS"</p>
                </div>
                <A
                    href="/workout/start"
                    attr:class="flex items-center gap-3 mx-2 px-4 py-2.5 text-sm font-semibold text-white bg-accent-500 hover:bg-accent-600 rounded-lg transition-colors"
                    on:click=move |_| set_is_open.set(false)
                >
                    <span class="text-lg w-6 text-center">">"</span>
                    <span>"Start Workout"</span>
                </A>
            </nav>

            // Footer
            <div class="px-6 py-4 border-t border-gray-700/50">
                <A href="/login" attr:class="text-sm text-gray-500 hover:text-gray-300 transition-colors">
                    "Sign In"
                </A>
            </div>
        </aside>
    }
}
