use crate::{api::fetch_tags, auth::get_user_session};
use leptos::*;
use leptos_router::use_query_map;
use thaw::Card;

#[component]
pub fn ConnectPage() -> impl IntoView {
    let tags_resource = create_resource(|| (), |_| async move { fetch_tags().await });
    let current_user = get_user_session();
    let query = use_query_map();
    let (copied_tag, set_copied_tag) = create_signal(Option::<String>::None);

    let connect_url = match &current_user {
        Some(u) if u.role == "athlete" => {
            format!("http://localhost:3007/api/auth/strava/connect?athlete_id={}", u.id)
        }
        _ => "http://localhost:3007/api/auth/strava/connect".to_string(),
    };

    let oauth_error = move || query.with(|q| q.get("error").cloned());

    let copy_to_clipboard = move |tag: String| {
        if let Some(window) = web_sys::window() {
            let clipboard = window.navigator().clipboard();
            let _ = clipboard.write_text(&tag);
        }
        set_copied_tag.set(Some(tag));
    };

    view! {
        <div class="min-h-[85vh] flex items-center justify-center py-10 px-4">
            <div class="w-full max-w-[480px]">
                <Card class="bg-white rounded-2xl shadow-xl border border-slate-200 p-2">
                    <div class="p-4 space-y-6">
                        // Logo KepriMove & Event Title
                        <div class="text-center space-y-3">
                            <div class="mx-auto w-16 h-16 rounded-2xl bg-maritime flex items-center justify-center text-white text-3xl font-black shadow-md ring-4 ring-strava/20">
                                "KM"
                            </div>
                            <h2 class="text-2xl font-extrabold text-maritime tracking-tight">
                                "Kepri"<span class="text-strava">"Move"</span>" Challenge"
                            </h2>
                            <p class="text-sm text-slate-500">
                                "Hubungkan akun Strava Anda untuk mencatatkan aktivitas olahraga Anda secara otomatis ke papan peringkat komunitas."
                            </p>
                        </div>

                        // Error banner if user cancelled Strava consent
                        {move || oauth_error().map(|err| view! {
                            <div class="p-3 rounded-lg bg-red-50 border border-red-200 text-red-600 text-xs font-semibold text-center">
                                "Otorisasi Strava dibatalkan atau ditolak (" {err} "). Silakan coba lagi."
                            </div>
                        })}

                        // Show which logged-in athlete account will be linked
                        {match current_user {
                            Some(u) if u.role == "athlete" => view! {
                                <div class="p-3.5 rounded-xl bg-maritime-light border border-maritime/20 flex items-center space-x-3">
                                    <span class="text-lg">"🏃"</span>
                                    <div class="text-xs text-maritime">
                                        <div class="font-medium">"Terhubung ke akun peserta:"</div>
                                        <div class="font-bold">{u.full_name} " (" {u.email} ")"</div>
                                    </div>
                                </div>
                            }.into_view(),
                            _ => view! {
                                <div class="p-3 rounded-xl bg-slate-50 border border-slate-200 text-xs text-slate-600 text-center">
                                    "Sudah mendaftar akun peserta? "
                                    <a href="/login" class="font-bold text-strava hover:underline">"Login dulu"</a>
                                    " agar Strava langsung tersambung ke profil Anda."
                                </div>
                            }.into_view(),
                        }}

                        // Tagar Aktif Wajib (Copyable Badges)
                        <div class="bg-orange-50/70 border border-orange-200/80 rounded-xl p-4 space-y-2.5">
                            <div class="flex items-center justify-between">
                                <span class="text-xs font-bold text-strava uppercase tracking-wider">
                                    "📌 Tagar Wajib (Klik untuk Salin):"
                                </span>
                                {move || copied_tag.get().map(|t| view! {
                                    <span class="text-[11px] font-bold text-emerald-600">
                                        "✓ " {t} " tersalin!"
                                    </span>
                                })}
                            </div>
                            <div class="flex flex-wrap gap-2 pt-0.5">
                                {move || match tags_resource.get() {
                                    Some(Ok(tags)) => {
                                        let active: Vec<_> = tags.into_iter().filter(|t| t.is_active).collect();
                                        if active.is_empty() {
                                            view! { <span class="text-xs text-slate-400">"Belum ada tagar aktif."</span> }.into_view()
                                        } else {
                                            active.into_iter().map(|t| {
                                                let tag_click = t.tag_name.clone();
                                                view! {
                                                    <button
                                                        type="button"
                                                        on:click=move |_| copy_to_clipboard(tag_click.clone())
                                                        title="Klik untuk menyalin tagar"
                                                        class="inline-flex items-center space-x-1.5 px-3 py-1.5 rounded-full text-xs font-bold bg-white text-strava border border-orange-300 shadow-sm hover:bg-strava hover:text-white transition-colors cursor-pointer"
                                                    >
                                                        <span>{t.tag_name}</span>
                                                        <span class="text-[10px] opacity-75">"📋"</span>
                                                    </button>
                                                }
                                            }).collect_view()
                                        }
                                    }
                                    _ => view! { <span class="text-xs text-slate-400">"Memuat tagar..."</span> }.into_view(),
                                }}
                            </div>
                            <p class="text-[11px] text-slate-500 pt-1 leading-relaxed">
                                "Cantumkan salah satu tagar di atas pada " <strong class="text-slate-700">"Judul"</strong> " atau " <strong class="text-slate-700">"Deskripsi"</strong> " aktivitas Strava Anda."
                            </p>
                        </div>

                        // CTA Button (Connect with Strava #FC4C02)
                        <div class="pt-1">
                            <a
                                href=connect_url
                                class="w-full flex items-center justify-center space-x-3 py-3.5 px-4 rounded-xl text-white font-bold bg-strava hover:bg-strava-hover shadow-lg shadow-orange-500/25 transition-all transform active:scale-[0.98]"
                            >
                                <svg class="w-6 h-6 fill-current" viewBox="0 0 24 24">
                                    <path d="M15.387 17.944l-2.089-4.116h-3.065L15.387 24l5.15-10.172h-3.066m-7.008-5.599l2.836 5.598h4.172L10.463 0l-7.04 13.828h4.169" />
                                </svg>
                                <span>"Connect with Strava"</span>
                            </a>
                            <p class="text-center text-[11px] text-slate-400 mt-3">
                                "Email akun KepriMove tidak harus sama dengan email Strava Anda."
                            </p>
                        </div>
                    </div>
                </Card>
            </div>
        </div>
    }
}
