use leptos::prelude::*;
use leptodon::avatar::Avatar;
use leptodon::input::TextInput;
use leptodon::button::{Button, ButtonAppearance, ButtonType};

#[component]
pub fn ProfilePage() -> impl IntoView {
    let weight = RwSignal::new(String::new());
    let body_fat = RwSignal::new(String::new());

    view! {
        <div class="max-w-2xl mx-auto space-y-6">
            // Avatar circle
            <div class="flex flex-col items-center gap-3">
                <Avatar class="w-20 h-20" />
                <h1 class="text-2xl font-bold text-white">"Profile"</h1>
            </div>

            // User info section
            <div class="card">
                <h2 class="section-header">"User Info"</h2>
                <div class="space-y-3">
                    <div class="flex justify-between py-2">
                        <span class="text-gray-400">"Username"</span>
                        <span class="text-white">"—"</span>
                    </div>
                    <div class="border-t border-gray-700/50"></div>
                    <div class="flex justify-between py-2">
                        <span class="text-gray-400">"Email"</span>
                        <span class="text-white">"—"</span>
                    </div>
                    <div class="border-t border-gray-700/50"></div>
                    <div class="flex justify-between py-2">
                        <span class="text-gray-400">"Member since"</span>
                        <span class="text-white">"—"</span>
                    </div>
                </div>
            </div>

            // Body metrics form
            <div class="card">
                <h2 class="section-header">"Log Body Metrics"</h2>
                <div class="grid grid-cols-2 gap-4">
                    <div>
                        <TextInput
                            value=weight
                            label="Bodyweight (kg)"
                            placeholder="e.g., 85.5"
                        />
                    </div>
                    <div>
                        <TextInput
                            value=body_fat
                            label="Body Fat %"
                            placeholder="e.g., 15.0"
                        />
                    </div>
                </div>
                <Button
                    appearance=ButtonAppearance::Primary
                    button_type=ButtonType::Submit
                    class="mt-4"
                >
                    "Save Metrics"
                </Button>
            </div>

            // Recent measurements
            <div class="card">
                <h2 class="section-header">"Recent Measurements"</h2>
                <p class="text-gray-400">"No measurements recorded yet."</p>
            </div>
        </div>
    }
}
