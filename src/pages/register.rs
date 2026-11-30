use crate::{api::register_user, auth::clear_user_session};
use leptos::*;
use shared::RegisterRequest;

#[component]
pub fn RegisterPage() -> impl IntoView {
    let (name, set_name) = create_signal("".to_string());
    let (email, set_email) = create_signal("".to_string());
    let (password, set_password) = create_signal("".to_string());
    let (error_msg, set_error_msg) = create_signal(Option::<String>::None);
    let (success_msg, set_success_msg) = create_signal(Option::<String>::None);
    let (loading, set_loading) = create_signal(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        set_loading.set(true);
        set_error_msg.set(None);

        let req = RegisterRequest {
            full_name: name.get(),
            email: email.get(),
            password: password.get(),
        };

        spawn_local(async move {
            match register_user(&req).await {
                Ok(res) => {
                    if res.success {
                        // Ensure no stale session remains from a previous user
                        clear_user_session();
                        set_success_msg.set(Some(res.message));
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

    view! {
        <div class="min-h-[80vh] flex items-center justify-center py-12 px-4 sm:px-6 lg:px-8">
            <div class="max-w-md w-full bg-white p-8 rounded-2xl shadow-xl border border-slate-200 space-y-6">
                {move || if let Some(msg) = success_msg.get() {
                    view! {
                        <div class="text-center space-y-5 py-2">
                            <div class="mx-auto w-16 h-16 rounded-full bg-emerald-100 text-emerald-600 flex items-center justify-center text-3xl">
                                "✅"
                            </div>
                            <div>
                                <h2 class="text-xl font-bold text-slate-900">"Pendaftaran Berhasil!"</h2>
                                <p class="text-sm text-slate-600 mt-2 leading-relaxed">
                                    {msg}
                                </p>
                            </div>
                            <div class="pt-2">
                                <a
                                    href="/login"
                                    class="w-full inline-flex items-center justify-center py-3 px-4 rounded-xl bg-strava hover:bg-strava-hover text-white font-semibold text-sm shadow-md transition-colors"
                                >
                                    "Ke Halaman Login"
                                </a>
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
                                <h2 class="mt-4 text-2xl font-bold text-slate-900 tracking-tight">"Daftar Peserta KepriMove"</h2>
                                <p class="text-sm text-slate-500 mt-1">"Buat akun peserta untuk bergabung dalam tantangan komunitas"</p>
                            </div>

                            {move || error_msg.get().map(|err| view! {
                                <div class="p-3 rounded-lg bg-red-50 border border-red-200 text-red-600 text-xs font-semibold leading-relaxed">
                                    {err}
                                </div>
                            })}

                            <form on:submit=on_submit class="space-y-4">
                                <div>
                                    <label class="block text-xs font-semibold text-slate-600 uppercase mb-1">"Nama Lengkap"</label>
                                    <input
                                        type="text"
                                        placeholder="Nama lengkap Anda"
                                        prop:value=name
                                        on:input=move |ev| set_name.set(event_target_value(&ev))
                                        class="w-full px-3 py-2 text-sm border border-slate-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-strava"
                                        required
                                    />
                                </div>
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
                                    <label class="block text-xs font-semibold text-slate-600 uppercase mb-1">"Password (min. 8 karakter)"</label>
                                    <input
                                        type="password"
                                        placeholder="••••••••"
                                        prop:value=password
                                        on:input=move |ev| set_password.set(event_target_value(&ev))
                                        class="w-full px-3 py-2 text-sm border border-slate-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-strava"
                                        minlength="8"
                                        required
                                    />
                                </div>
                                <button
                                    type="submit"
                                    disabled=loading
                                    class="w-full py-3 px-4 rounded-lg bg-strava hover:bg-strava-hover text-white font-semibold text-sm shadow-md shadow-orange-500/20 transition-all disabled:opacity-50"
                                >
                                    {move || if loading.get() { "Mendaftarkan..." } else { "Daftar Sekarang" }}
                                </button>
                            </form>

                            <div class="text-center text-xs text-slate-500 pt-2 border-t border-slate-100">
                                "Sudah memiliki akun? "
                                <a href="/login" class="font-semibold text-strava hover:underline">"Masuk di sini"</a>
                            </div>
                        </>
                    }.into_view()
                }}
            </div>
        </div>
    }
}
