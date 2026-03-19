use leptos::prelude::*;
use leptos_router::components::A;
use leptodon::badge::Badge;

#[component]
pub fn TemplatesPage() -> impl IntoView {
    // TODO: Get user_id from session
    // let templates = Resource::new(|| (), |_| get_templates(user_id));

    // Placeholder template data for UI scaffolding
    let has_templates = false;

    view! {
        <div class="space-y-6">
            <h1 class="text-2xl font-bold text-white">"Templates"</h1>

            <div class="section-header">"YOUR TEMPLATES"</div>

            {if has_templates {
                view! {
                    <div class="space-y-2">
                        // Example template list item — replicate per template from Resource
                        <A href="/templates/1" attr:class="list-item flex items-center gap-4">
                            <div class="w-12 h-12 rounded-lg bg-gradient-to-br from-accent-500/30 to-iron-600/30 flex-shrink-0"></div>
                            <div class="flex-1 min-w-0">
                                <div class="font-medium text-white">"Push Day"</div>
                                <div class="text-sm text-gray-500">"6 exercises"</div>
                            </div>
                            <Badge class="bg-accent-500/20 text-accent-400">"Strength"</Badge>
                            <span class="text-gray-500 text-lg">">"</span>
                        </A>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class="empty-state">
                        <p class="text-gray-400">"No templates yet"</p>
                        <A href="/templates/new" attr:class="text-accent-400 hover:text-accent-300 text-sm mt-2 inline-block">
                            "Create your first template →"
                        </A>
                    </div>
                }.into_any()
            }}

            <A href="/templates/new" attr:class="bg-accent-500 hover:bg-accent-600 text-white font-semibold py-2.5 px-5 rounded-lg transition-colors inline-flex items-center gap-2 w-full text-center block">"Create Template"</A>
        </div>
    }
}
