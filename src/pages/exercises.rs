use leptos::prelude::*;
use leptodon::button::{Button, ButtonAppearance, ButtonType};
use crate::server_fns::exercises::get_exercises;
use crate::components::exercise_card::ExerciseCard;
use crate::components::loading::Loading;
use crate::models::exercise::{MuscleGroup, Equipment};

#[component]
pub fn ExercisesPage() -> impl IntoView {
    let (muscle_filter, set_muscle_filter) = signal(Option::<MuscleGroup>::None);
    let (equip_filter, set_equip_filter) = signal(Option::<Equipment>::None);

    let exercises = Resource::new(
        move || (muscle_filter.get(), equip_filter.get()),
        |(mg, eq)| async move { get_exercises(mg, eq).await },
    );

    let muscle_pill_appearance = move |group: Option<MuscleGroup>| {
        Signal::derive(move || {
            if muscle_filter.get() == group {
                ButtonAppearance::Primary
            } else {
                ButtonAppearance::Subtle
            }
        })
    };

    let equip_pill_appearance = move |equip: Option<Equipment>| {
        Signal::derive(move || {
            if equip_filter.get() == equip {
                ButtonAppearance::Primary
            } else {
                ButtonAppearance::Subtle
            }
        })
    };

    view! {
        <div class="space-y-6">
            <h1 class="text-2xl font-bold text-white">"Exercises"</h1>

            // Muscle group pill toggles
            <div class="flex gap-2 flex-wrap">
                <Button
                    appearance=muscle_pill_appearance(None)
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_muscle_filter.set(None)
                >
                    "All Muscles"
                </Button>
                <Button
                    appearance=muscle_pill_appearance(Some(MuscleGroup::Chest))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_muscle_filter.set(Some(MuscleGroup::Chest))
                >
                    "Chest"
                </Button>
                <Button
                    appearance=muscle_pill_appearance(Some(MuscleGroup::Back))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_muscle_filter.set(Some(MuscleGroup::Back))
                >
                    "Back"
                </Button>
                <Button
                    appearance=muscle_pill_appearance(Some(MuscleGroup::Shoulders))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_muscle_filter.set(Some(MuscleGroup::Shoulders))
                >
                    "Shoulders"
                </Button>
                <Button
                    appearance=muscle_pill_appearance(Some(MuscleGroup::Legs))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_muscle_filter.set(Some(MuscleGroup::Legs))
                >
                    "Legs"
                </Button>
                <Button
                    appearance=muscle_pill_appearance(Some(MuscleGroup::Arms))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_muscle_filter.set(Some(MuscleGroup::Arms))
                >
                    "Arms"
                </Button>
                <Button
                    appearance=muscle_pill_appearance(Some(MuscleGroup::Core))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_muscle_filter.set(Some(MuscleGroup::Core))
                >
                    "Core"
                </Button>
            </div>

            // Equipment pill toggles
            <div class="flex gap-2 flex-wrap">
                <Button
                    appearance=equip_pill_appearance(None)
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_equip_filter.set(None)
                >
                    "All Equipment"
                </Button>
                <Button
                    appearance=equip_pill_appearance(Some(Equipment::Barbell))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_equip_filter.set(Some(Equipment::Barbell))
                >
                    "Barbell"
                </Button>
                <Button
                    appearance=equip_pill_appearance(Some(Equipment::Dumbbell))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_equip_filter.set(Some(Equipment::Dumbbell))
                >
                    "Dumbbell"
                </Button>
                <Button
                    appearance=equip_pill_appearance(Some(Equipment::Machine))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_equip_filter.set(Some(Equipment::Machine))
                >
                    "Machine"
                </Button>
                <Button
                    appearance=equip_pill_appearance(Some(Equipment::Cable))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_equip_filter.set(Some(Equipment::Cable))
                >
                    "Cable"
                </Button>
                <Button
                    appearance=equip_pill_appearance(Some(Equipment::Bodyweight))
                    button_type=ButtonType::Button
                    class="rounded-full text-sm"
                    on_click=move |_| set_equip_filter.set(Some(Equipment::Bodyweight))
                >
                    "Bodyweight"
                </Button>
            </div>

            <h2 class="section-header">"ALL EXERCISES"</h2>

            <Suspense fallback=|| view! { <Loading/> }>
                {move || Suspend::new(async move {
                    match exercises.await {
                        Ok(list) => {
                            if list.is_empty() {
                                view! {
                                    <div class="empty-state">
                                        <p>"No exercises found matching your filters."</p>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="space-y-1">
                                        {list.into_iter().map(|ex| {
                                            view! {
                                                <ExerciseCard
                                                    id=ex.id.to_string()
                                                    name=ex.name
                                                    muscle_group=format!("{:?}", ex.muscle_group)
                                                    equipment=format!("{:?}", ex.equipment)
                                                    exercise_type=format!("{:?}", ex.exercise_type)
                                                />
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }
                        },
                        Err(e) => view! {
                            <p class="text-red-400">{format!("Error: {}", e)}</p>
                        }.into_any(),
                    }
                })}
            </Suspense>
        </div>
    }
}
