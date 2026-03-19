use leptos::prelude::*;
use leptodon::input::TextInput;
use leptodon::checkbox::Checkbox;

#[component]
pub fn SetRow(
    set_number: i32,
    #[prop(optional)] weight: Option<f64>,
    #[prop(optional)] reps: Option<i32>,
    #[prop(optional)] completed: bool,
) -> impl IntoView {
    let weight_val = RwSignal::new(weight.unwrap_or(0.0).to_string());
    let reps_val = RwSignal::new(reps.unwrap_or(0).to_string());
    let is_done = RwSignal::new(completed);

    let row_class = move || {
        if is_done.get() {
            "flex items-center gap-2 p-1.5 rounded bg-gray-700/50 opacity-75"
        } else {
            "flex items-center gap-2 p-1.5 rounded bg-gray-800"
        }
    };

    view! {
        <div class=row_class>
            <span class="w-6 h-6 rounded-full bg-gray-700 text-xs text-gray-400 font-mono flex items-center justify-center shrink-0">
                {set_number}
            </span>
            <TextInput
                value=weight_val
                placeholder="kg"
                class="w-16 text-center text-sm py-1"
            />
            <span class="text-gray-500 text-xs">"x"</span>
            <TextInput
                value=reps_val
                placeholder="reps"
                class="w-14 text-center text-sm py-1"
            />
            <Checkbox checked=is_done>""</Checkbox>
        </div>
    }
}
