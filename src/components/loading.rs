use leptos::prelude::*;
use leptodon::spinner::Spinner;

#[component]
pub fn Loading() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-8">
            <Spinner />
        </div>
    }
}
