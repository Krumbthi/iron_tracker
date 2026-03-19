use leptos::prelude::*;
use leptos_router::components::A;
use leptodon::input::TextInput;
use leptodon::textarea::TextArea;
use leptodon::button::{Button, ButtonAppearance, ButtonType};

#[component]
pub fn TemplateEditorPage() -> impl IntoView {
    let params = leptos_router::hooks::use_params_map();
    let _is_edit = move || params.read().get("id").is_some();

    let name = RwSignal::new(String::new());
    let description = RwSignal::new(String::new());

    // Placeholder: no exercises yet
    let has_exercises = false;

    view! {
        <div class="space-y-6">
            // Gradient hero header with template name input
            <div class="gradient-hero">
                <TextInput
                    value=name
                    placeholder="Template Name"
                    class="bg-transparent text-2xl font-bold text-white"
                />
                <TextArea
                    value=description
                    placeholder="Optional description..."
                    class="bg-transparent text-sm text-gray-400 mt-2"
                />
            </div>

            // Schedule section
            <div>
                <div class="section-header">"SCHEDULE"</div>
                <div class="list-item flex items-center gap-4">
                    <div class="w-10 h-10 rounded-lg bg-iron-700 flex items-center justify-center text-gray-400 flex-shrink-0">
                        "📅"
                    </div>
                    <div class="flex-1 min-w-0">
                        <div class="font-medium text-white">"Schedule"</div>
                        <div class="text-sm text-gray-500">"No schedule set"</div>
                    </div>
                    <span class="text-gray-500 text-lg">">"</span>
                </div>
            </div>

            // Exercises section
            <div>
                <div class="section-header flex items-center justify-between">
                    <span>"EXERCISES"</span>
                    <Button
                        appearance=ButtonAppearance::Transparent
                        button_type=ButtonType::Button
                        class="text-accent-400 text-xs font-medium"
                    >
                        "+ Add"
                    </Button>
                </div>

                {if has_exercises {
                    view! {
                        <div class="space-y-2">
                            // Example exercise list item — replicate per exercise
                            <div class="list-item flex items-center gap-4">
                                <div class="w-10 h-10 rounded-lg bg-gradient-to-br from-accent-500/30 to-iron-600/30 flex items-center justify-center flex-shrink-0">
                                    <span class="text-accent-400 text-sm">"💪"</span>
                                </div>
                                <div class="flex-1 min-w-0">
                                    <div class="font-medium text-white">"Bench Press"</div>
                                    <div class="text-sm text-gray-500">"3 x 8 Reps"</div>
                                </div>
                                <span class="text-gray-500 text-lg">">"</span>
                            </div>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="empty-state">
                            <p class="text-gray-400 text-sm">"No exercises added yet."</p>
                        </div>
                    }.into_any()
                }}
            </div>

            // Save button
            <Button
                appearance=ButtonAppearance::Primary
                button_type=ButtonType::Button
                class="w-full"
            >
                "Save Template"
            </Button>

            <A href="/templates" attr:class="block text-center text-sm text-gray-500 hover:text-gray-400">
                "Cancel"
            </A>
        </div>
    }
}
