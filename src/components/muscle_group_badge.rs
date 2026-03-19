use leptos::prelude::*;
use leptodon::badge::Badge;

#[component]
pub fn MuscleGroupBadge(#[prop(into)] muscle_group: String) -> impl IntoView {
    let color_classes = match muscle_group.to_lowercase().as_str() {
        "chest" => "bg-red-900/50 text-red-400",
        "back" => "bg-blue-900/50 text-blue-400",
        "shoulders" => "bg-yellow-900/50 text-yellow-400",
        "legs" => "bg-green-900/50 text-green-400",
        "arms" => "bg-purple-900/50 text-purple-400",
        "core" => "bg-orange-900/50 text-orange-400",
        _ => "bg-gray-700 text-gray-300",
    };

    view! {
        <Badge class=color_classes>
            {muscle_group}
        </Badge>
    }
}
