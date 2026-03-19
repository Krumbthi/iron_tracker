use leptos::prelude::*;
use leptodon::badge::Badge;
use leptodon::button::{Button, ButtonAppearance, ButtonType};

#[component]
pub fn HistoryPage() -> impl IntoView {
    let has_sessions = true;
    let show_more = RwSignal::new(false);

    view! {
        <div class="space-y-6">
            <h1 class="text-2xl font-bold text-white">"History"</h1>

            {if has_sessions {
                view! {
                    <div class="space-y-6">
                        // -- THIS WEEK section --
                        <div class="section-header">"THIS WEEK"</div>

                        // -- Monday --
                        <div class="space-y-1">
                            <p class="text-xs font-semibold text-gray-500 uppercase tracking-wide px-1">"Monday"</p>
                            <div class="list-item flex items-center gap-4">
                                <div class="w-10 h-10 rounded-full bg-accent-500/20 flex items-center justify-center text-accent-400 text-sm font-bold">
                                    "Mo"
                                </div>
                                <div class="flex-1 min-w-0">
                                    <p class="text-white font-medium truncate">"Upper Body Push"</p>
                                    <p class="text-sm text-gray-500">"45 min · 18 sets"</p>
                                </div>
                                <Badge class="bg-green-500/20 text-green-400">"Completed"</Badge>
                            </div>
                        </div>

                        // -- Tuesday --
                        <div class="space-y-1">
                            <p class="text-xs font-semibold text-gray-500 uppercase tracking-wide px-1">"Tuesday"</p>
                            <div class="list-item flex items-center gap-4">
                                <div class="w-10 h-10 rounded-full bg-accent-500/20 flex items-center justify-center text-accent-400 text-sm font-bold">
                                    "Tu"
                                </div>
                                <div class="flex-1 min-w-0">
                                    <p class="text-white font-medium truncate">"Lower Body"</p>
                                    <p class="text-sm text-gray-500">"52 min · 22 sets"</p>
                                </div>
                                <Badge class="bg-green-500/20 text-green-400">"Completed"</Badge>
                            </div>
                            <div class="list-item flex items-center gap-4">
                                <div class="w-10 h-10 rounded-full bg-accent-500/20 flex items-center justify-center text-accent-400 text-sm font-bold">
                                    "Tu"
                                </div>
                                <div class="flex-1 min-w-0">
                                    <p class="text-white font-medium truncate">"Evening Cardio"</p>
                                    <p class="text-sm text-gray-500">"30 min · 6 sets"</p>
                                </div>
                                <Badge class="bg-yellow-500/20 text-yellow-400">"In Progress"</Badge>
                            </div>
                        </div>

                        // -- Show More button --
                        <div class="flex justify-center pt-2">
                            <Button
                                appearance=ButtonAppearance::Transparent
                                button_type=ButtonType::Button
                                class="text-sm text-gray-400"
                                on_click=move |_| show_more.set(true)
                            >
                                "Show More"
                            </Button>
                        </div>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class="empty-state">
                        <p>"No workout history yet."</p>
                        <p class="text-sm text-gray-500">"Complete your first session to see it here."</p>
                    </div>
                }.into_any()
            }}
        </div>
    }
}
