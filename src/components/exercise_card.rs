#[allow(unused_imports, unused_variables)]
use leptos::prelude::*;
use leptos_router::components::A;
use leptodon::badge::Badge;

#[component]
pub fn ExerciseCard(
    #[prop(into)] id: String,
    #[prop(into)] name: String,
    #[prop(into)] muscle_group: String,
    #[prop(into)] equipment: String,
    #[prop(into)] exercise_type: String,
) -> impl IntoView {
    let href = format!("/exercises/{}", id);
    let muscle_group_display = muscle_group.clone();
    view! {
        <A href=href attr:class="list-item flex items-center gap-4 px-4 py-3 hover:bg-white/5 rounded-lg">
            // Colored circle placeholder
            <div class="w-10 h-10 rounded-full bg-accent-500/20 flex items-center justify-center shrink-0">
                <span class="text-accent-500 text-sm font-bold">
                    {name.chars().next().unwrap_or(' ').to_string()}
                </span>
            </div>

            // Name and muscle group
            <div class="flex-1 min-w-0">
                <p class="text-white font-medium truncate">{name}</p>
                <p class="text-sm text-gray-500">{muscle_group_display}</p>
            </div>

            // Equipment badge and chevron
            <div class="flex items-center gap-3 shrink-0">
                <Badge class="bg-gray-700 text-gray-300">{equipment}</Badge>
                <span class="text-gray-600">">"</span>
            </div>
        </A>
    }
}
