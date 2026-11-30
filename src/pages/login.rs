use crate::{
    api::{login_user, logout_user},
    auth::{clear_user_session, get_user_session, save_user_session},
};
use leptos::*;
use shared::LoginRequest;

#[component]
pub fn LoginPage() -> impl IntoView {
    let (email, set_email) = create_signal("".to_string());
    let (password, set_password) = create_signal("".to_string());
    let (error_msg, set_error_msg) = create_signal(Option::<String>::None);
    let (loading, set_loading) = create_signal(false);
    let (logged_user, set_logged_user) = create_signal(get_user_session());

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        set_loading.set(true);
        set_error_msg.set(None);

        let req = LoginRequest {
            email: email.get(),
            password: password.get(),
        };

        spawn_local(async move {
            match login_user(&req).await {
                Ok(res) => {
                    if res.success {
                        if let Some(user) = res.user {
                            save_user_session(&user);
                        }
                        if let Some(window) = web_sys::window() {
                            let _ = window.location().set_href("/");
                        }
                    } else {
                        set_error_msg.set(Some(res.message));
                    }
                }
                Err(e) => {
                    set_error_msg.set(Some(e));
                }
            }
            set_loading.set(false);
        });
    };

    let on_logout_existing = move |_| {
        spawn_local(async move {
            let _ = logout_user().await;
            clear_user_session();
            set_logged_user.set(None);
        });
    };

    view! {
        <div class="min-h-[80vh] flex items-center justify-center py-12 px-4 sm:px-6 lg:px-8">
            <div class="max-w-md w-full bg-white p-8 rounded-2xl shadow-xl border border-slate-200 space-y-6">
                {move || if let Some(user) = logged_user.get() {
                    let role_icon = if user.role == "admin" { "🛡️" } else { "🏃" };
                    view! {
                        <div class="space-y-6 text-center">
                            <div class="w-16 h-16 mx-auto rounded-full bg-emerald-100 flex items-center justify-center text-3xl">
                                {role_icon}
                            </div>
                            <div>
                                <h2 class="text-xl font-bold text-slate-900">"Sesi Aktif Terdeteksi"</h2>
                                <p class="text-xs text-slate-500 mt-1">
                                    "Anda saat ini sudah masuk sebagai "
                                    <strong class="text-slate-800">{user.full_name}</strong>
                                    " (" {user.email} ")"
                                </p>
                            </div>
                            <div class="space-y-3 pt-2">
                                <a
                                    href="/"
                                    class="w-full inline-flex items-center justify-center py-2.5 px-4 rounded-xl bg-strava hover:bg-strava-hover text-white font-semibold text-sm shadow-sm transition-colors"
                                >
                                    "Buka Dashboard Utama"
                                </a>
                                <button
                                    on:click=on_logout_existing
                                    class="w-full inline-flex items-center justify-center py-2.5 px-4 rounded-xl border border-red-200 bg-red-50 text-red-600 hover:bg-red-100 font-semibold text-sm transition-colors"
                                >
                                    "Keluar / Ganti Akun"
                                </button>
                            </div>
                        </div>
                    }.into_view()
                } else {
                    view! {
                        <>
                            <div class="text-center">
                                <div class="mx-auto w-12 h-12 rounded-xl bg-strava flex items-center justify-center text-white font-extrabold text-xl shadow-md">
                                    "KM"
                                </div>
                                <h2 class="mt-4 text-2xl font-bold text-slate-900 tracking-tight">"Login"</h2>
                                <p class="text-sm text-slate-500 mt-1">"Masuk sebagai Peserta atau Admin komunitas"</p>
                            </div>

                            {move || error_msg.get().map(|err| view! {
                                <div class="p-3 rounded-lg bg-red-50 border border-red-200 text-red-600 text-xs font-semibold leading-relaxed">
                                    {err}
                                </div>
                            })}

                            <form on:submit=on_submit class="space-y-4">
                                <div>
                                    <label class="block text-xs font-semibold text-slate-600 uppercase mb-1">"Email"</label>
                                    <input
                                        type="email"
                                        placeholder="nama@email.com"
                                        prop:value=email
                                        on:input=move |ev| set_email.set(event_target_value(&ev))
                                        class="w-full px-3 py-2 text-sm border border-slate-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-strava"
                                        required
                                    />
                                </div>
                                <div>
                                    <label class="block text-xs font-semibold text-slate-600 uppercase mb-1">"Password"</label>
                                    <input
                                        type="password"
                                        placeholder="••••••••"
                                        prop:value=password
                                        on:input=move |ev| set_password.set(event_target_value(&ev))
                                        class="w-full px-3 py-2 text-sm border border-slate-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-strava"
                                        required
                                    />
                                </div>
                                <button
                                    type="submit"
                                    disabled=loading
                                    class="w-full py-3 px-4 rounded-lg bg-strava hover:bg-strava-hover text-white font-semibold text-sm shadow-md shadow-orange-500/20 transition-all disabled:opacity-50"
                                >
                                    {move || if loading.get() { "Memproses..." } else { "Masuk Sekarang" }}
                                </button>
                            </form>

                            <div class="text-center text-xs text-slate-500 pt-2 border-t border-slate-100">
                                "Belum memiliki akun peserta? "
                                <a href="/register" class="font-semibold text-strava hover:underline">"Daftar di sini"</a>
                            </div>
                        </>
                    }.into_view()
                }}
            </div>
        </div>
    }
}
