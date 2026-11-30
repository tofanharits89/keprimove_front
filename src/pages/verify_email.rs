use crate::api::verify_email_token;
use leptos::*;
use leptos_router::use_query_map;

#[component]
pub fn VerifyEmailPage() -> impl IntoView {
    let query = use_query_map();
    let token = move || query.with(|q| q.get("token").cloned().unwrap_or_default());

    let verify_resource = create_resource(token, |tok| async move {
        if tok.trim().is_empty() {
            return Err("Token verifikasi tidak ditemukan pada tautan.".to_string());
        }
        verify_email_token(&tok).await
    });

    view! {
        <div class="min-h-[80vh] flex items-center justify-center py-12 px-4 sm:px-6 lg:px-8">
            <div class="max-w-md w-full bg-white p-8 rounded-2xl shadow-xl border border-slate-200 text-center space-y-6">
                {move || match verify_resource.get() {
                    None => view! {
                        <div class="space-y-4 py-4">
                            <div class="mx-auto w-14 h-14 rounded-full bg-orange-100 text-strava flex items-center justify-center text-2xl animate-pulse">
                                "⏳"
                            </div>
                            <h2 class="text-xl font-bold text-slate-900">"Memverifikasi Email..."</h2>
                            <p class="text-sm text-slate-500">"Mohon tunggu sebentar, kami sedang memvalidasi akun Anda."</p>
                        </div>
                    }.into_view(),
                    Some(Ok(res)) => view! {
                        <div class="space-y-5 py-2">
                            <div class="mx-auto w-16 h-16 rounded-full bg-emerald-100 text-emerald-600 flex items-center justify-center text-3xl">
                                "✅"
                            </div>
                            <div>
                                <h2 class="text-xl font-bold text-slate-900">"Email Terverifikasi!"</h2>
                                <p class="text-sm text-slate-600 mt-2">{res.message}</p>
                            </div>
                            <a
                                href="/login"
                                class="w-full inline-flex items-center justify-center py-3 px-4 rounded-xl bg-strava hover:bg-strava-hover text-white font-semibold text-sm shadow-md transition-colors"
                            >
                                "Login Sekarang"
                            </a>
                        </div>
                    }.into_view(),
                    Some(Err(err)) => view! {
                        <div class="space-y-5 py-2">
                            <div class="mx-auto w-16 h-16 rounded-full bg-red-100 text-red-600 flex items-center justify-center text-3xl">
                                "❌"
                            </div>
                            <div>
                                <h2 class="text-xl font-bold text-slate-900">"Verifikasi Gagal"</h2>
                                <p class="text-sm text-red-600 mt-2">{err}</p>
                            </div>
                            <a
                                href="/register"
                                class="w-full inline-flex items-center justify-center py-3 px-4 rounded-xl bg-slate-800 hover:bg-slate-900 text-white font-semibold text-sm shadow-md transition-colors"
                            >
                                "Kembali ke Pendaftaran"
                            </a>
                        </div>
                    }.into_view(),
                }}
            </div>
        </div>
    }
}
