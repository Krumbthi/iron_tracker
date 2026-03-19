use leptos::prelude::*;
use leptodon::button::{Button, ButtonAppearance, ButtonType};
use crate::components::progress_chart::ProgressChart;

#[component]
pub fn ProgressPage() -> impl IntoView {
    let (active_tab, set_active_tab) = signal("prs");

    let tab_appearance = move |tab: &'static str| {
        if active_tab.get() == tab {
            ButtonAppearance::Primary
        } else {
            ButtonAppearance::Subtle
        }
    };

    view! {
        <div class="space-y-6">
            <h1 class="text-2xl font-bold text-white">"Progress"</h1>

            <div class="flex gap-2">
                <Button
                    appearance=Signal::derive(move || tab_appearance("prs"))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_active_tab.set("prs")
                >
                    "Personal Records"
                </Button>
                <Button
                    appearance=Signal::derive(move || tab_appearance("volume"))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_active_tab.set("volume")
                >
                    "Volume"
                </Button>
                <Button
                    appearance=Signal::derive(move || tab_appearance("body"))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_active_tab.set("body")
                >
                    "Body Metrics"
                </Button>
            </div>

            <div>
                {move || match active_tab.get() {
                    "prs" => view! {
                        <div class="card">
                            <h2 class="section-header">"Personal Records"</h2>
                            <p class="text-gray-400">"No personal records yet. Start lifting!"</p>
                        </div>
                    }.into_any(),
                    "volume" => view! {
                        <div class="card">
                            <h2 class="section-header">"Volume Over Time"</h2>
                            <ProgressChart title="Volume Over Time"/>
                        </div>
                    }.into_any(),
                    "body" => view! {
                        <div class="card">
                            <h2 class="section-header">"Body Metrics"</h2>
                            <p class="text-gray-400">"No body metrics recorded yet."</p>
                        </div>
                    }.into_any(),
                    _ => view! { <p>"Unknown tab"</p> }.into_any(),
                }}
            </div>
        </div>
    }
}
