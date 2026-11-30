use crate::{
    api::logout_user,
    auth::{clear_user_session, get_user_session},
};
use leptos::*;
use shared::UserProfileResponse;
use thaw::{Button, ButtonColor, ButtonVariant};

#[component]
pub fn Navbar() -> impl IntoView {
    let user = use_context::<RwSignal<Option<UserProfileResponse>>>()
        .unwrap_or_else(|| create_rw_signal(get_user_session()));
    let (show_logout_modal, set_show_logout_modal) = create_signal(false);
    let (is_logging_out, set_is_logging_out) = create_signal(false);

    let on_confirm_logout = move |_| {
        set_is_logging_out.set(true);
        spawn_local(async move {
            let _ = logout_user().await;
            clear_user_session();
            user.set(None);
            set_show_logout_modal.set(false);
            set_is_logging_out.set(false);

            if let Some(window) = web_sys::window() {
                let _ = window.location().set_href("/login");
            }
        });
    };

    view! {
        <header class="bg-white border-b border-slate-200 sticky top-0 z-50">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 h-16 flex items-center justify-between">
                // Logo & Brand (KepriMove: Deep Maritime Navy + Strava Orange)
                <div class="flex items-center space-x-3">
                    <a href="/" class="flex items-center space-x-2.5">
                        <div class="w-9 h-9 rounded-lg bg-maritime flex items-center justify-center text-white font-extrabold text-lg shadow-sm ring-2 ring-strava/20">
                            "KM"
                        </div>
                        <span class="text-xl font-extrabold tracking-tight text-maritime">
                            "Kepri"<span class="text-strava">"Move"</span>
                        </span>
                    </a>
                </div>

                // Navigation Links
                <nav class="hidden md:flex items-center space-x-1">
                    <a href="/" class="px-3 py-2 rounded-md text-sm font-medium text-slate-700 hover:text-strava hover:bg-slate-50 transition-colors">
                        "Dashboard"
                    </a>
                    {move || {
                        let is_admin = user.get().map(|u| u.role == "admin").unwrap_or(false);
                        if is_admin {
                            view! {
                                <a href="/settings" class="px-3 py-2 rounded-md text-sm font-medium text-slate-700 hover:text-strava hover:bg-slate-50 transition-colors">
                                    "Tagar & Peserta"
                                </a>
                            }.into_view()
                        } else {
                            view! {}.into_view()
                        }
                    }}
                    <a href="/connect" class="px-3 py-2 rounded-md text-sm font-semibold text-strava bg-strava-light hover:bg-orange-100 transition-colors">
                        "Connect Strava"
                    </a>
                </nav>

                // Auth Controls (Dynamic Login/Logout State)
                <div class="flex items-center space-x-3">
                    {move || match user.get() {
                        Some(current_user) => {
                            let is_admin = current_user.role == "admin";
                            let role_icon = if is_admin { "🛡️" } else { "🏃" };
                            let role_label = if is_admin { "Admin" } else { "Peserta" };

                            view! {
                                <div class="flex items-center space-x-3">
                                    // User Profile Pill (displays actual user full_name)
                                    <div class="hidden sm:flex items-center space-x-2 bg-slate-50 border border-slate-200 py-1.5 px-3 rounded-full">
                                        <div class="w-6 h-6 rounded-full bg-slate-800 text-white flex items-center justify-center text-xs font-bold">
                                            {role_icon}
                                        </div>
                                        <div class="flex flex-col leading-tight">
                                            <span class="text-xs font-bold text-slate-800 max-w-[140px] truncate">
                                                {current_user.full_name}
                                            </span>
                                            <span class="text-[10px] text-slate-400">
                                                {role_label}
                                            </span>
                                        </div>
                                    </div>

                                    // Thaw UI Logout Button (Triggers Confirmation Modal)
                                    <Button
                                        variant=ButtonVariant::Outlined
                                        color=ButtonColor::Error
                                        on_click=move |_| set_show_logout_modal.set(true)
                                    >
                                        "🚪 Logout"
                                    </Button>
                                </div>
                            }.into_view()
                        }
                        None => view! {
                            <div class="flex items-center space-x-3">
                                <a href="/login" class="text-sm font-medium text-slate-600 hover:text-slate-900 px-3 py-2">
                                    "Masuk"
                                </a>
                                <a href="/register" class="hidden sm:inline-flex items-center justify-center px-4 py-2 border border-transparent rounded-lg text-sm font-semibold text-white bg-strava hover:bg-strava-hover shadow-sm transition-colors">
                                    "Daftar Peserta"
                                </a>
                            </div>
                        }.into_view(),
                    }}
                </div>
            </div>

            // Pop-up Modal Konfirmasi Logout & Kill Session
            {move || if show_logout_modal.get() {
                view! {
                    <div class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 backdrop-blur-sm p-4">
                        <div class="bg-white rounded-2xl shadow-2xl border border-slate-200 max-w-sm w-full p-6 space-y-5">
                            <div class="flex items-center space-x-3">
                                <div class="w-10 h-10 rounded-full bg-red-100 text-red-600 flex items-center justify-center text-xl">
                                    "⚠️"
                                </div>
                                <div>
                                    <h3 class="text-base font-bold text-slate-900">"Konfirmasi Keluar Sesi"</h3>
                                    <p class="text-xs text-slate-500">"Akhiri sesi login KepriMove"</p>
                                </div>
                            </div>

                            <p class="text-sm text-slate-600 leading-relaxed">
                                "Apakah Anda yakin ingin keluar dan " <strong class="text-slate-800">"mengakhiri (kill) sesi login"</strong> " akun Anda?"
                            </p>

                            <div class="flex items-center space-x-3 pt-2">
                                <button
                                    on:click=move |_| set_show_logout_modal.set(false)
                                    disabled=is_logging_out
                                    class="w-1/2 py-2.5 px-4 text-sm font-semibold text-slate-700 bg-slate-100 hover:bg-slate-200 rounded-xl transition-colors"
                                >
                                    "Batal"
                                </button>
                                <button
                                    on:click=on_confirm_logout
                                    disabled=is_logging_out
                                    class="w-1/2 py-2.5 px-4 text-sm font-semibold text-white bg-red-600 hover:bg-red-700 rounded-xl shadow-md shadow-red-500/20 transition-colors disabled:opacity-50"
                                >
                                    {move || if is_logging_out.get() { "Mengakhiri..." } else { "Ya, Keluar" }}
                                </button>
                            </div>
                        </div>
                    </div>
                }.into_view()
            } else {
                view! {}.into_view()
            }}
        </header>
    }
}
