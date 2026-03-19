use leptos::prelude::*;
use leptodon::badge::Badge;
use crate::server_fns::exercises::get_exercise_detail;
use crate::components::muscle_group_badge::MuscleGroupBadge;
use crate::components::loading::Loading;

#[component]
pub fn ExerciseDetailPage() -> impl IntoView {
    let params = leptos_router::hooks::use_params_map();

    let exercise = Resource::new(
        move || params.read().get("id").unwrap_or_default(),
        |id| async move {
            let uuid = uuid::Uuid::parse_str(&id).ok()?;
            get_exercise_detail(uuid).await.ok()?
        },
    );

    view! {
        <Suspense fallback=|| view! { <Loading/> }>
            {move || Suspend::new(async move {
                match exercise.await {
                    Some(ex) => view! {
                        <div class="max-w-2xl mx-auto space-y-6">
                            // Gradient hero section
                            <div class="gradient-hero bg-gradient-to-br from-accent-600/30 to-iron-800/30 rounded-xl p-8">
                                <h1 class="text-2xl font-bold text-white">{ex.name.clone()}</h1>
                            </div>

                            // Badges row
                            <div class="flex flex-wrap gap-2">
                                <MuscleGroupBadge muscle_group=format!("{:?}", ex.muscle_group)/>
                                <Badge class="bg-accent-500/20 text-accent-400">
                                    {format!("{:?}", ex.equipment)}
                                </Badge>
                                <Badge class="bg-gray-700 text-gray-300">
                                    {format!("{:?}", ex.exercise_type)}
                                </Badge>
                            </div>

                            // Equipment section
                            <div class="card">
                                <h2 class="section-header text-xs font-semibold uppercase tracking-wider text-gray-400 mb-3">"EQUIPMENT"</h2>
                                <p class="text-gray-300">{format!("{:?}", ex.equipment)}</p>
                            </div>

                            // Type section
                            <div class="card">
                                <h2 class="section-header text-xs font-semibold uppercase tracking-wider text-gray-400 mb-3">"TYPE"</h2>
                                <p class="text-gray-300">{format!("{:?}", ex.exercise_type)}</p>
                            </div>

                            // Instructions section
                            {ex.instructions.map(|inst| view! {
                                <div class="card">
                                    <h2 class="section-header text-xs font-semibold uppercase tracking-wider text-gray-400 mb-3">"INSTRUCTIONS"</h2>
                                    <p class="text-gray-300 leading-relaxed">{inst}</p>
                                </div>
                            })}

                            // Personal history section
                            <div class="card">
                                <h2 class="section-header text-xs font-semibold uppercase tracking-wider text-gray-400 mb-3">"PERSONAL HISTORY"</h2>
                                <p class="text-gray-500 text-sm">"No history yet for this exercise."</p>
                            </div>
                        </div>
                    }.into_any(),
                    None => view! {
                        <p class="text-gray-400 text-center">"Exercise not found."</p>
                    }.into_any(),
                }
            })}
        </Suspense>
    }
}
