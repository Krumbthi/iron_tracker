use leptos::prelude::*;
use leptos_router::components::A;
use leptodon::badge::Badge;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <div class="space-y-6">
            // Page title
            <h1 class="text-2xl font-bold text-white">"Today"</h1>

            // Planned section
            <div>
                <h2 class="section-header">"PLANNED: TODAY"</h2>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    // Workout plan card
                    <div class="card">
                        <div class="flex items-center justify-between mb-3">
                            <h3 class="text-lg font-semibold text-white">"Workout Plan"</h3>
                            <Badge class="bg-accent-500/20 text-accent-400">"Scheduled"</Badge>
                        </div>
                        <p class="text-gray-400 text-sm">"No workout planned for today."</p>
                    </div>

                    // Stats card
                    <div class="card">
                        <div class="flex items-center justify-between mb-3">
                            <h3 class="text-lg font-semibold text-white">"Today's Stats"</h3>
                            <Badge class="bg-green-500/20 text-green-400">"Ready"</Badge>
                        </div>
                        <p class="text-gray-400 text-sm">"Complete a workout to see stats here."</p>
                    </div>
                </div>
            </div>

            // Start workout button
            <A href="/workout/start" attr:class="bg-accent-500 hover:bg-accent-600 text-white font-semibold py-2.5 px-5 rounded-lg transition-colors inline-flex items-center gap-2 w-full block text-center">
                "Start Free Workout"
            </A>

            // Stats row
            <div class="flex items-center justify-between gap-4">
                <div class="flex-1 text-center">
                    <p class="text-2xl font-bold text-iron-500">"—"</p>
                    <p class="text-gray-400 text-xs">"Workouts this week"</p>
                </div>
                <div class="flex-1 text-center">
                    <p class="text-2xl font-bold text-iron-500">"—"</p>
                    <p class="text-gray-400 text-xs">"Total volume"</p>
                </div>
                <div class="flex-1 text-center">
                    <p class="text-2xl font-bold text-iron-500">"—"</p>
                    <p class="text-gray-400 text-xs">"PRs this month"</p>
                </div>
            </div>

            // Recent section
            <div>
                <h2 class="section-header">"RECENT"</h2>
                <div class="space-y-2">
                    // Empty state for when no workouts exist
                    <div class="empty-state">
                        <svg xmlns="http://www.w3.org/2000/svg" class="h-12 w-12 mx-auto mb-3 text-gray-600" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
                            <path stroke-linecap="round" stroke-linejoin="round" d="M12 6v6l4 2m6-2a9 9 0 11-18 0 9 9 0 0118 0z" />
                        </svg>
                        <p class="text-gray-400">"No recent workouts"</p>
                        <p class="text-gray-500 text-sm mt-1">"Your completed sessions will appear here."</p>
                    </div>
                </div>
            </div>
        </div>
    }
}
