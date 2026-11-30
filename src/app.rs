use crate::{
    auth::get_user_session,
    components::navbar::Navbar,
    pages::{
        connect::ConnectPage, connect_success::ConnectSuccessPage, dashboard::DashboardPage,
        login::LoginPage, register::RegisterPage, settings::SettingsPage,
        verify_email::VerifyEmailPage,
    },
};
use leptos::*;
use leptos_router::*;
use shared::UserProfileResponse;
use thaw::{Theme, ThemeProvider};

#[component]
pub fn App() -> impl IntoView {
    let user_signal: RwSignal<Option<UserProfileResponse>> = create_rw_signal(get_user_session());
    provide_context(user_signal);

    let theme = create_rw_signal({
        let mut t = Theme::light();
        t.common.color_primary = "#FC4C02".to_string();
        t.common.color_primary_hover = "#E34402".to_string();
        t.common.color_primary_active = "#C93C02".to_string();
        t
    });

    view! {
        <ThemeProvider theme=theme>
            <Router>
                <div class="min-h-screen flex flex-col bg-slate-50 text-slate-900">
                    <Navbar />
                    <main class="flex-grow">
                        <Routes>
                            <Route path="/" view=DashboardPage />
                            <Route path="/connect" view=ConnectPage />
                            <Route path="/connect/success" view=ConnectSuccessPage />
                            <Route path="/login" view=LoginPage />
                            <Route path="/register" view=RegisterPage />
                            <Route path="/verify-email" view=VerifyEmailPage />
                            <Route path="/settings" view=SettingsPage />
                        </Routes>
                    </main>
                    <footer class="bg-maritime text-slate-300 border-t border-slate-200 py-6 text-center text-xs">
                        <div class="max-w-7xl mx-auto px-4">
                            <p>"© 2026 KepriMove. Powered by Full-Stack Rust (Axum + Leptos + Thaw UI) & Strava API v3."</p>
                        </div>
                    </footer>
                </div>
            </Router>
        </ThemeProvider>
    }
}
