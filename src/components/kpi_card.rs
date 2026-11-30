use leptos::*;
use thaw::Card;

#[component]
pub fn KpiCard(
    title: &'static str,
    value: String,
    unit: &'static str,
    subtitle: String,
    icon: &'static str,
) -> impl IntoView {
    view! {
        <Card class="bg-white rounded-xl border border-slate-200 shadow-sm hover:shadow-md transition-shadow">
            <div class="flex flex-col justify-between h-full">
                <div class="flex items-center justify-between">
                    <span class="text-xs font-semibold uppercase tracking-wider text-slate-500">{title}</span>
                    <span class="text-xl p-2 bg-maritime-light text-maritime rounded-lg">{icon}</span>
                </div>
                <div class="mt-3 flex items-baseline space-x-1.5">
                    <span class="text-3xl font-bold tracking-tight text-maritime metric-number">{value}</span>
                    {if !unit.is_empty() {
                        view! { <span class="text-sm font-medium text-slate-500">{unit}</span> }.into_view()
                    } else {
                        view! {}.into_view()
                    }}
                </div>
                <p class="mt-1.5 text-xs text-slate-400">{subtitle}</p>
            </div>
        </Card>
    }
}
