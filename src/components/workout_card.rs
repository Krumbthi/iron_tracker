use leptos::prelude::*;
use leptos_router::components::A;
use leptodon::badge::Badge;

#[component]
pub fn WorkoutCard(
    #[prop(into)] id: String,
    #[prop(into, optional)] name: Option<String>,
    #[prop(into)] date: String,
    #[prop(optional)] duration: Option<i32>,
    #[prop(into)] status: String,
    set_count: i32,
) -> impl IntoView {
    let href = format!("/history/{}", id);
    let display_name = name.unwrap_or_else(|| "Untitled Workout".to_string());

    let indicator_class = match status.as_str() {
        "completed" => "w-10 h-10 rounded-full bg-green-500/20 flex items-center justify-center flex-shrink-0",
        "abandoned" => "w-10 h-10 rounded-full bg-red-500/20 flex items-center justify-center flex-shrink-0",
        _ => "w-10 h-10 rounded-full bg-yellow-500/20 flex items-center justify-center flex-shrink-0",
    };

    let indicator_dot = match status.as_str() {
        "completed" => "w-3 h-3 rounded-full bg-green-400",
        "abandoned" => "w-3 h-3 rounded-full bg-red-400",
        _ => "w-3 h-3 rounded-full bg-yellow-400",
    };

    let badge_class = match status.as_str() {
        "completed" => "bg-green-500/20 text-green-400",
        "abandoned" => "bg-red-500/20 text-red-400",
        _ => "bg-yellow-500/20 text-yellow-400",
    };

    let duration_text = duration
        .map(|d| format!("{} min", d))
        .unwrap_or_else(|| "—".to_string());

    view! {
        <A href=href attr:class="list-item">
            <div class="flex items-center gap-4 w-full">
                // Left: status indicator circle
                <div class=indicator_class>
                    <div class=indicator_dot></div>
                </div>

                // Middle: name + subtitle
                <div class="flex-1 min-w-0">
                    <p class="font-medium text-white truncate">{display_name}</p>
                    <p class="text-sm text-gray-500">
                        {date}" · "{duration_text}" · "{format!("{} sets", set_count)}
                    </p>
                </div>

                // Right: status badge
                <Badge class=badge_class>{status.clone()}</Badge>
            </div>
        </A>
    }
}
