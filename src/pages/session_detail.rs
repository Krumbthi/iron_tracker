use leptos::prelude::*;
use leptodon::badge::Badge;

#[component]
pub fn SessionDetailPage() -> impl IntoView {
    let params = leptos_router::hooks::use_params_map();
    let _session_id = move || params.read().get("id").unwrap_or_default();

    view! {
        <div class="max-w-2xl mx-auto space-y-6">
            // -- Back link --
            <a href="/history" class="inline-flex items-center gap-1 text-sm text-gray-400 hover:text-white transition-colors">
                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7"/>
                </svg>
                "Back to History"
            </a>

            // -- Gradient hero header --
            <div class="gradient-hero">
                <h1 class="text-2xl font-bold text-white">"Upper Body Push"</h1>
                <p class="text-sm text-gray-300 mt-1">"Monday, March 16 · Morning Session"</p>
            </div>

            // -- Stats row --
            <div class="flex flex-wrap gap-3">
                <Badge class="bg-accent-500/20 text-accent-400">"45 min"</Badge>
                <Badge class="bg-accent-500/20 text-accent-400">"18 sets"</Badge>
                <Badge class="bg-accent-500/20 text-accent-400">"4,320 kg volume"</Badge>
            </div>

            // -- Exercises section --
            <div class="space-y-3">
                <div class="section-header">"EXERCISES"</div>

                <div class="list-item flex items-center justify-between">
                    <div>
                        <p class="text-white font-medium">"Bench Press"</p>
                        <p class="text-sm text-gray-500">"4 × 8 reps"</p>
                    </div>
                    <p class="text-sm text-gray-400 font-medium">"80 kg"</p>
                </div>

                <div class="list-item flex items-center justify-between">
                    <div>
                        <p class="text-white font-medium">"Overhead Press"</p>
                        <p class="text-sm text-gray-500">"3 × 10 reps"</p>
                    </div>
                    <p class="text-sm text-gray-400 font-medium">"40 kg"</p>
                </div>

                <div class="list-item flex items-center justify-between">
                    <div>
                        <p class="text-white font-medium">"Incline Dumbbell Press"</p>
                        <p class="text-sm text-gray-500">"3 × 12 reps"</p>
                    </div>
                    <p class="text-sm text-gray-400 font-medium">"24 kg"</p>
                </div>

                <div class="list-item flex items-center justify-between">
                    <div>
                        <p class="text-white font-medium">"Lateral Raises"</p>
                        <p class="text-sm text-gray-500">"4 × 15 reps"</p>
                    </div>
                    <p class="text-sm text-gray-400 font-medium">"10 kg"</p>
                </div>

                <div class="list-item flex items-center justify-between">
                    <div>
                        <p class="text-white font-medium">"Tricep Pushdowns"</p>
                        <p class="text-sm text-gray-500">"4 × 12 reps"</p>
                    </div>
                    <p class="text-sm text-gray-400 font-medium">"25 kg"</p>
                </div>
            </div>
        </div>
    }
}
