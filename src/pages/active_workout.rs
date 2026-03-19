use leptos::prelude::*;
use leptos::tachys::view::any_view::AnyView;
use leptodon::button::{Button, ButtonAppearance, ButtonType};
use crate::components::set_row::SetRow;
use crate::components::timer::Timer;

#[component]
pub fn ActiveWorkoutPage() -> AnyView {
    let params = leptos_router::hooks::use_params_map();
    let _session_id = move || params.read().get("id").unwrap_or_default();

    let (elapsed_seconds, set_elapsed) = signal(0i32);

    // Elapsed time counter
    Effect::new(move |_| {
        set_timeout(
            move || set_elapsed.update(|t| *t += 1),
            std::time::Duration::from_secs(1),
        );
    });

    let elapsed_display = move || {
        let t = elapsed_seconds.get();
        format!("{:02}:{:02}:{:02}", t / 3600, (t % 3600) / 60, t % 60)
    };

    view! {
        <div class="max-w-2xl mx-auto space-y-6 pb-24">
            // Header: workout name + elapsed time inline, action buttons top right
            <div class="flex items-center justify-between">
                <div class="flex items-baseline gap-3">
                    <h1 class="text-2xl font-bold text-white">"Active Workout"</h1>
                    <span class="text-sm text-gray-400 font-mono">{elapsed_display}</span>
                </div>
                <div class="flex gap-2">
                    <Button appearance=ButtonAppearance::Primary button_type=ButtonType::Button>
                        "Complete"
                    </Button>
                    <Button appearance=ButtonAppearance::Danger button_type=ButtonType::Button>
                        "Abandon"
                    </Button>
                </div>
            </div>

            // Timer displayed inline — no card wrapper
            <Timer initial_seconds=90/>

            // Exercise section: Bench Press
            <div>
                <div class="flex items-center justify-between mb-2">
                    <div>
                        <h2 class="text-lg font-semibold text-white">"Bench Press"</h2>
                        <p class="text-xs text-gray-400">"Previous: 80kg x 8"</p>
                    </div>
                </div>
                <div class="space-y-1">
                    <SetRow set_number=1/>
                    <SetRow set_number=2/>
                    <SetRow set_number=3/>
                </div>
                <Button
                    appearance=ButtonAppearance::Transparent
                    button_type=ButtonType::Button
                    class="text-sm text-accent-500 mt-2"
                >
                    "+ Add Set"
                </Button>
            </div>

            // Exercise section: Incline Dumbbell Press
            <div>
                <div class="flex items-center justify-between mb-2">
                    <div>
                        <h2 class="text-lg font-semibold text-white">"Incline Dumbbell Press"</h2>
                        <p class="text-xs text-gray-400">"Previous: 30kg x 10"</p>
                    </div>
                </div>
                <div class="space-y-1">
                    <SetRow set_number=1/>
                    <SetRow set_number=2/>
                    <SetRow set_number=3/>
                </div>
                <Button
                    appearance=ButtonAppearance::Transparent
                    button_type=ButtonType::Button
                    class="text-sm text-accent-500 mt-2"
                >
                    "+ Add Set"
                </Button>
            </div>

            <Button
                appearance=ButtonAppearance::Secondary
                button_type=ButtonType::Button
                class="w-full"
            >
                "+ Add Exercise"
            </Button>
        </div>

        // Floating "Complete Workout" button
        <div class="fixed bottom-0 left-0 right-0 p-4 bg-gray-900/95 backdrop-blur-sm border-t border-gray-800">
            <Button
                appearance=ButtonAppearance::Primary
                button_type=ButtonType::Button
                class="w-full"
            >
                "Complete Workout"
            </Button>
        </div>
    }.into_any()
}
