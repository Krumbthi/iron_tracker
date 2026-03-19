use leptos::prelude::*;
use leptos::tachys::view::any_view::AnyView;
use leptodon::button::{Button, ButtonAppearance, ButtonType};

#[component]
pub fn Timer(#[prop(default = 90)] initial_seconds: i32) -> AnyView {
    let (time_left, set_time_left) = signal(initial_seconds);
    let (is_running, set_is_running) = signal(false);
    let (initial, _set_initial) = signal(initial_seconds);

    Effect::new(move |_| {
        if is_running.get() && time_left.get() > 0 {
            set_timeout(
                move || {
                    if is_running.get() {
                        set_time_left.update(|t| *t -= 1);
                    }
                },
                std::time::Duration::from_secs(1),
            );
        } else if time_left.get() == 0 && is_running.get() {
            set_is_running.set(false);
        }
    });

    let minutes = move || time_left.get() / 60;
    let seconds = move || time_left.get() % 60;
    let timer_color = move || {
        if time_left.get() == 0 {
            "text-green-400"
        } else {
            "text-white"
        }
    };

    view! {
        <div class="flex items-center gap-4">
            <span class="text-sm font-medium text-gray-400">"Rest"</span>
            <span class=move || format!("text-2xl font-mono font-bold {}", timer_color())>
                {move || format!("{:02}:{:02}", minutes(), seconds())}
            </span>
            <div class="flex gap-1">
                <Button
                    appearance=ButtonAppearance::Primary
                    button_type=ButtonType::Button
                    class="text-sm px-3 py-1"
                    on_click=move |_| set_is_running.set(!is_running.get())
                >
                    {move || if is_running.get() { "Pause" } else { "Start" }}
                </Button>
                <Button
                    appearance=ButtonAppearance::Secondary
                    button_type=ButtonType::Button
                    class="text-sm px-3 py-1"
                    on_click=move |_| {
                        set_time_left.set(initial.get());
                        set_is_running.set(false);
                    }
                >
                    "Reset"
                </Button>
            </div>
            <div class="flex gap-1">
                <Button
                    appearance=ButtonAppearance::Subtle
                    button_type=ButtonType::Button
                    class="text-xs px-2 py-1"
                    on_click=move |_| { set_time_left.set(60); set_is_running.set(false); }
                >
                    "1:00"
                </Button>
                <Button
                    appearance=ButtonAppearance::Subtle
                    button_type=ButtonType::Button
                    class="text-xs px-2 py-1"
                    on_click=move |_| { set_time_left.set(90); set_is_running.set(false); }
                >
                    "1:30"
                </Button>
                <Button
                    appearance=ButtonAppearance::Subtle
                    button_type=ButtonType::Button
                    class="text-xs px-2 py-1"
                    on_click=move |_| { set_time_left.set(120); set_is_running.set(false); }
                >
                    "2:00"
                </Button>
                <Button
                    appearance=ButtonAppearance::Subtle
                    button_type=ButtonType::Button
                    class="text-xs px-2 py-1"
                    on_click=move |_| { set_time_left.set(180); set_is_running.set(false); }
                >
                    "3:00"
                </Button>
            </div>
        </div>
    }.into_any()
}
