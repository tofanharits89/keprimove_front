use crate::{api::fetch_tags, auth::save_user_session};
use leptos::*;
use leptos_router::use_query_map;
use shared::UserProfileResponse;

#[component]
pub fn ConnectSuccessPage() -> impl IntoView {
    let tags_resource = create_resource(|| (), |_| async move { fetch_tags().await });
    let query = use_query_map();
    let user_signal = use_context::<RwSignal<Option<UserProfileResponse>>>();

    // Restore / persist athlete session on this origin so Navbar immediately shows the user badge
    create_effect(move |_| {
        query.with(|q| {
            if let (Some(id), Some(name)) = (q.get("athlete_id"), q.get("name")) {
                if !id.is_empty() && !name.is_empty() {
                    let email = q.get("email").cloned().unwrap_or_default();
                    let profile = UserProfileResponse {
                        id: id.clone(),
                        full_name: name.clone(),
                        email,
                        role: "athlete".to_string(),
                    };
                    save_user_session(&profile);
                    if let Some(sig) = user_signal {
                        sig.set(Some(profile));
                    }
                }
            }
        });
    });

    view! {
        <div class="min-h-[82vh] flex items-center justify-center py-12 px-4 sm:px-6 lg:px-8">
            <div class="max-w-md w-full bg-white rounded-2xl shadow-xl border border-slate-200 p-8 text-center space-y-6">
                <div class="mx-auto w-20 h-20 rounded-full bg-emerald-100 text-emerald-600 flex items-center justify-center text-4xl shadow-inner">
                    "✅"
                </div>

                <div class="space-y-2">
                    <h1 class="text-2xl font-black text-slate-900 tracking-tight">
                        "Akun Strava Berhasil Terhubung!"
                    </h1>
                    <p class="text-sm text-slate-600 leading-relaxed">
                        "Profil Strava Anda sudah tersambung dengan KepriMove. Sistem sedang menarik 30 aktivitas terakhir Anda di latar belakang."
                    </p>
                </div>

                <div class="bg-orange-50 border border-orange-200 rounded-xl p-4 text-left space-y-2">
                    <div class="text-xs font-bold text-strava uppercase tracking-wider">
                        "📌 Jangan Lupa Cantumkan Tagar Resmi:"
                    </div>
                    <div class="flex flex-wrap gap-2">
                        {move || match tags_resource.get() {
                            Some(Ok(tags)) => {
                                let active: Vec<_> = tags.into_iter().filter(|t| t.is_active).collect();
                                if active.is_empty() {
                                    view! { <span class="text-xs text-slate-500">"Belum ada tagar aktif."</span> }.into_view()
                                } else {
                                    active.into_iter().map(|t| view! {
                                        <span class="inline-flex items-center px-3 py-1 rounded-full text-xs font-bold bg-white text-strava border border-orange-300 shadow-sm">
                                            {t.tag_name}
                                        </span>
                                    }).collect_view()
                                }
                            }
                            _ => view! { <span class="text-xs text-slate-400">"Memuat tagar..."</span> }.into_view(),
                        }}
                    </div>
                    <p class="text-xs text-slate-600 pt-1">
                        "Tulis tagar di atas pada " <strong>"Judul"</strong> " atau " <strong>"Deskripsi"</strong> " aktivitas Strava Anda agar otomatis masuk ke leaderboard."
                    </p>
                </div>

                <div class="pt-2 space-y-3">
                    <a
                        href="/"
                        class="w-full inline-flex items-center justify-center py-3 px-4 rounded-xl bg-strava hover:bg-strava-hover text-white font-bold text-sm shadow-md shadow-orange-500/20 transition-colors"
                    >
                        "Lihat Dashboard & Leaderboard"
                    </a>
                </div>
            </div>
        </div>
    }
}
