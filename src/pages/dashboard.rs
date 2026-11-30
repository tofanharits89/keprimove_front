use crate::{
    api::{
        activities_export_url, fetch_activities, fetch_dashboard_summary, fetch_leaderboard,
        fetch_tags, leaderboard_export_url, sync_all_athletes, sync_athlete,
    },
    auth::get_user_session,
    components::kpi_card::KpiCard,
};
use leptos::*;
use shared::{ActivityListItem, UserProfileResponse};
use thaw::{Avatar, Button, ButtonVariant, Card, Table, Tag, TagVariant};

/// Formats duration seconds into human-readable Indonesian string (e.g. "1j 12m 05d")
fn format_duration_readable(total_seconds: i32) -> String {
    let secs = total_seconds.max(0);
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{}j {:02}m {:02}d", h, m, s)
    } else {
        format!("{}m {:02}d", m, s)
    }
}

/// Returns current month in "YYYY-MM" format using browser Date
fn current_month_ym() -> String {
    let now = js_sys::Date::new_0();
    let year = now.get_full_year();
    let month = now.get_month() + 1; // JS months are 0-indexed
    format!("{:04}-{:02}", year, month)
}

/// Generates a list of the last 12 months as (value "YYYY-MM", human label "Bulan YYYY")
fn recent_month_options() -> Vec<(String, String)> {
    let month_names = [
        "Januari", "Februari", "Maret", "April", "Mei", "Juni",
        "Juli", "Agustus", "September", "Oktober", "November", "Desember",
    ];
    let now = js_sys::Date::new_0();
    let mut year = now.get_full_year() as i32;
    let mut month = now.get_month() as i32; // 0..11

    let mut options = Vec::with_capacity(12);
    for _ in 0..12 {
        let ym = format!("{:04}-{:02}", year, month + 1);
        let label = format!("{} {}", month_names[month as usize], year);
        options.push((ym, label));
        month -= 1;
        if month < 0 {
            month = 11;
            year -= 1;
        }
    }
    options
}

#[component]
pub fn DashboardPage() -> impl IntoView {
    let month_options = recent_month_options();
    let default_month = current_month_ym();

    let user_signal = use_context::<RwSignal<Option<UserProfileResponse>>>()
        .unwrap_or_else(|| create_rw_signal(get_user_session()));

    // Filter & Sync signals (monthly filter defaults to current month)
    let (selected_month, set_selected_month) = create_signal(default_month);
    let (selected_tag, set_selected_tag) = create_signal("all".to_string());
    let (selected_sport, set_selected_sport) = create_signal("all".to_string());
    let (refresh_trigger, set_refresh_trigger) = create_signal(0u32);
    let (is_syncing, set_is_syncing) = create_signal(false);
    let (sync_banner, set_sync_banner) = create_signal(Option::<(bool, String)>::None);
    let (selected_activity, set_selected_activity) = create_signal(Option::<ActivityListItem>::None);

    // Reactive resources synced with monthly/tag/sport filters + manual sync trigger
    let tags_resource = create_resource(|| (), |_| async move { fetch_tags().await });

    let summary_resource = create_resource(
        move || {
            (
                selected_month.get(),
                selected_tag.get(),
                selected_sport.get(),
                refresh_trigger.get(),
            )
        },
        |(m, t, s, _)| async move { fetch_dashboard_summary(&m, &t, &s).await },
    );

    let activities_resource = create_resource(
        move || {
            (
                selected_month.get(),
                selected_tag.get(),
                selected_sport.get(),
                refresh_trigger.get(),
            )
        },
        |(m, t, s, _)| async move { fetch_activities(&m, &t, &s).await },
    );

    let leaderboard_resource = create_resource(
        move || {
            (
                selected_month.get(),
                selected_tag.get(),
                selected_sport.get(),
                refresh_trigger.get(),
            )
        },
        |(m, t, s, _)| async move { fetch_leaderboard(&m, &t, &s).await },
    );

    let on_sync_click = move |_| {
        if is_syncing.get() {
            return;
        }
        set_is_syncing.set(true);
        set_sync_banner.set(None);

        let current_user = user_signal.get();

        spawn_local(async move {
            let result = match current_user {
                Some(u) if u.role == "athlete" => sync_athlete(&u.id).await,
                _ => sync_all_athletes().await,
            };

            match result {
                Ok(msg) => {
                    set_sync_banner.set(Some((true, msg)));
                    set_refresh_trigger.update(|n| *n += 1);
                }
                Err(err) => {
                    set_sync_banner.set(Some((false, format!("Gagal tarik data Strava: {}", err))));
                }
            }
            set_is_syncing.set(false);
        });
    };

    let active_month_label = {
        let opts = month_options.clone();
        create_memo(move |_| {
            let m = selected_month.get();
            if m == "all" {
                "Semua Periode".to_string()
            } else {
                opts.iter()
                    .find(|(val, _)| val == &m)
                    .map(|(_, lbl)| lbl.clone())
                    .unwrap_or(m)
            }
        })
    };

    view! {
        <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 w-full space-y-7">
            // Hero Header with Deep Maritime Navy Accent
            <div class="flex flex-col md:flex-row md:items-center justify-between gap-4 pb-6 border-b border-slate-200">
                <div>
                    <div class="inline-flex items-center space-x-2 px-2.5 py-0.5 rounded-full bg-maritime-light text-maritime text-xs font-semibold mb-2">
                        <span>"🌊 KepriMove Monitoring"</span>
                        <span>"•"</span>
                        <span>{active_month_label.clone()}</span>
                    </div>
                    <h1 class="text-2xl font-extrabold tracking-tight text-maritime">
                        "Strava Activity Dashboard & Leaderboard"
                    </h1>
                    <p class="text-sm text-slate-500 mt-1">
                        "Pantau progres jarak, durasi bergerak, dan peringkat seluruh peserta secara bulanan."
                    </p>
                </div>
                <div class="flex flex-wrap items-center gap-3">
                    <Button
                        variant=ButtonVariant::Outlined
                        loading=is_syncing
                        on_click=on_sync_click
                    >
                        {move || if is_syncing.get() {
                            "Menarik Data Strava..."
                        } else if user_signal.get().map(|u| u.role == "athlete").unwrap_or(false) {
                            "🔄 Tarik Data Strava Saya"
                        } else {
                            "🔄 Tarik Data Strava"
                        }}
                    </Button>
                    <a href="/connect" class="inline-flex items-center px-4 py-2 rounded-lg bg-strava hover:bg-strava-hover text-white text-sm font-semibold shadow-sm transition-colors">
                        <span>"⚡ Hubungkan Strava Anda"</span>
                    </a>
                </div>
            </div>

            // Sync Status Feedback Banner
            {move || sync_banner.get().map(|(ok, msg)| {
                let style = if ok {
                    "p-4 rounded-xl bg-emerald-50 border border-emerald-200 text-emerald-800 text-sm font-medium flex items-center justify-between"
                } else {
                    "p-4 rounded-xl bg-red-50 border border-red-200 text-red-700 text-sm font-medium flex items-center justify-between"
                };
                view! {
                    <div class=style>
                        <span>{if ok { "✅ " } else { "⚠️ " }} {msg}</span>
                        <button on:click=move |_| set_sync_banner.set(None) class="text-xs opacity-60 hover:opacity-100 pl-4">"✕"</button>
                    </div>
                }
            })}

            // 1. Filter Bar (Bulanan, Tagar, Jenis Olahraga)
            <Card class="bg-white rounded-xl border border-slate-200 shadow-sm">
                <div class="flex flex-wrap items-center justify-between gap-4">
                    <div class="flex flex-wrap items-center gap-3">
                        <span class="text-xs font-bold uppercase tracking-wider text-maritime">"Filter:"</span>

                        // Filter Bulanan
                        <select
                            prop:value=selected_month
                            on:change=move |ev| set_selected_month.set(event_target_value(&ev))
                            class="text-sm font-medium bg-slate-50 border border-slate-200 rounded-lg px-3 py-2 text-slate-800 focus:outline-none focus:ring-2 focus:ring-strava"
                        >
                            {month_options.into_iter().map(|(val, label)| view! {
                                <option value=val>{format!("📅 {}", label)}</option>
                            }).collect_view()}
                            <option value="all">"📅 Semua Bulan"</option>
                        </select>

                        // Filter Tagar
                        <select
                            prop:value=selected_tag
                            on:change=move |ev| set_selected_tag.set(event_target_value(&ev))
                            class="text-sm font-medium bg-slate-50 border border-slate-200 rounded-lg px-3 py-2 text-slate-800 focus:outline-none focus:ring-2 focus:ring-strava"
                        >
                            <option value="all">"🏷️ Semua Tagar"</option>
                            {move || {
                                tags_resource.get().map(|res| match res {
                                    Ok(tags) => tags.into_iter().map(|t| view! {
                                        <option value=t.tag_name.clone()>{t.tag_name}</option>
                                    }).collect_view(),
                                    _ => view! {}.into_view(),
                                })
                            }}
                        </select>

                        // Filter Jenis Olahraga
                        <select
                            prop:value=selected_sport
                            on:change=move |ev| set_selected_sport.set(event_target_value(&ev))
                            class="text-sm font-medium bg-slate-50 border border-slate-200 rounded-lg px-3 py-2 text-slate-800 focus:outline-none focus:ring-2 focus:ring-strava"
                        >
                            <option value="all">"🏅 Semua Olahraga"</option>
                            <option value="Run">"🏃 Lari (Run)"</option>
                            <option value="Ride">"🚴 Sepeda (Ride)"</option>
                            <option value="Walk">"🚶 Jalan Kaki (Walk)"</option>
                        </select>
                    </div>

                    <div class="text-xs font-medium text-slate-400 flex items-center space-x-1.5">
                        <span class="w-2 h-2 rounded-full bg-emerald-500"></span>
                        <span>"Sinkronisasi Real-Time via Strava Webhook"</span>
                    </div>
                </div>
            </Card>

            // 2. KPI Summary Cards Grid (4 Columns using Thaw <Card> & Geist Mono)
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
                {move || {
                    let period_sub = format!("Periode: {}", active_month_label.get());
                    match summary_resource.get() {
                        Some(Ok(s)) => view! {
                            <>
                                <KpiCard
                                    title="Total Peserta Aktif"
                                    value=format!("{}", s.total_active_athletes)
                                    unit="Orang"
                                    subtitle="Atlet terdaftar di KepriMove".to_string()
                                    icon="🏃"
                                />
                                <KpiCard
                                    title="Total Aktivitas Valid"
                                    value=format!("{}", s.total_validated_activities)
                                    unit="Sesi"
                                    subtitle=period_sub.clone()
                                    icon="🎯"
                                />
                                <KpiCard
                                    title="Akumulasi Jarak"
                                    value=format!("{:.1}", s.total_distance_km)
                                    unit="km"
                                    subtitle=period_sub.clone()
                                    icon="📍"
                                />
                                <KpiCard
                                    title="Total Waktu Bergerak"
                                    value=format!("{:.1}", s.total_moving_hours)
                                    unit="Jam"
                                    subtitle=period_sub
                                    icon="⏱️"
                                />
                            </>
                        }.into_view(),
                        _ => view! {
                            <>
                                <KpiCard title="Total Peserta Aktif" value="...".to_string() unit="" subtitle="Memuat data...".to_string() icon="🏃" />
                                <KpiCard title="Total Aktivitas Valid" value="...".to_string() unit="" subtitle="Memuat data...".to_string() icon="🎯" />
                                <KpiCard title="Akumulasi Jarak" value="...".to_string() unit="km" subtitle="Memuat data...".to_string() icon="📍" />
                                <KpiCard title="Total Waktu Bergerak" value="...".to_string() unit="Jam" subtitle="Memuat data...".to_string() icon="⏱️" />
                            </>
                        }.into_view(),
                    }
                }}
            </div>

            // 3. Main Content Split: 70% Left Activity Feed (<Table>) / 30% Right Full Leaderboard (<Card>)
            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6">
                // Left Column: Activity Feed (8 Cols ~ 67-70%)
                <div class="lg:col-span-8">
                    <Card class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
                        <div class="pb-4 mb-4 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                            <div class="flex items-center space-x-2">
                                <span class="w-2.5 h-2.5 rounded-full bg-strava animate-pulse"></span>
                                <h2 class="text-base font-bold text-maritime">"Live Activity Feed"</h2>
                            </div>
                            <div class="flex items-center space-x-3">
                                <span class="text-xs text-slate-500">{active_month_label.clone()}</span>
                                <a
                                    href=move || activities_export_url(&selected_month.get(), &selected_tag.get(), &selected_sport.get())
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="inline-flex items-center space-x-1.5 px-3 py-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-700 text-white text-xs font-semibold shadow-sm transition-colors"
                                    title="Download Excel Data Aktivitas (sesuai filter aktif)"
                                >
                                    <span>"📥"</span>
                                    <span>"Download Excel"</span>
                                </a>
                            </div>
                        </div>

                        <div class="overflow-x-auto">
                            {move || match activities_resource.get() {
                                Some(Ok(activities)) => {
                                    if activities.is_empty() {
                                        view! {
                                            <div class="py-12 text-center text-slate-400">
                                                <div class="text-4xl mb-3">"🏃‍♂️"</div>
                                                <p class="font-semibold text-slate-600">"Belum ada aktivitas pada periode ini"</p>
                                                <p class="text-xs mt-1">"Pastikan judul atau deskripsi Strava memuat tagar resmi yang dipantau."</p>
                                            </div>
                                        }.into_view()
                                    } else {
                                        view! {
                                            <Table>
                                                <thead>
                                                    <tr>
                                                        <th class="text-xs font-semibold text-slate-500">"Peserta & Aktivitas"</th>
                                                        <th class="text-xs font-semibold text-slate-500">"Tagar"</th>
                                                        <th class="text-xs font-semibold text-slate-500">"Jarak"</th>
                                                        <th class="text-xs font-semibold text-slate-500">"Pace"</th>
                                                        <th class="text-xs font-semibold text-slate-500">"Waktu"</th>
                                                        <th class="text-xs font-semibold text-slate-500 text-right">"Validasi"</th>
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {activities.into_iter().map(|item| {
                                                        let item_for_row = item.clone();
                                                        let item_for_btn = item.clone();
                                                        let avatar_src = item.athlete_picture.unwrap_or_default();
                                                        let date_str = item.start_date_local.format("%d %b %H:%M").to_string();
                                                        view! {
                                                            <tr
                                                                on:click=move |_| set_selected_activity.set(Some(item_for_row.clone()))
                                                                class="cursor-pointer hover:bg-slate-50 transition-colors"
                                                            >
                                                                <td>
                                                                    <div class="flex items-center space-x-3 py-1">
                                                                        {if !avatar_src.is_empty() {
                                                                            view! { <Avatar src=avatar_src size=36 round=true /> }.into_view()
                                                                        } else {
                                                                            view! {
                                                                                <div class="w-9 h-9 rounded-full bg-maritime-light text-maritime flex items-center justify-center font-bold text-xs flex-shrink-0">
                                                                                    {item.athlete_name.chars().next().unwrap_or('A').to_uppercase().to_string()}
                                                                                </div>
                                                                            }.into_view()
                                                                        }}
                                                                        <div>
                                                                            <div class="font-semibold text-slate-900 text-sm">{item.athlete_name}</div>
                                                                            <div class="text-xs text-slate-500 line-clamp-1">{item.name}</div>
                                                                        </div>
                                                                    </div>
                                                                </td>
                                                                <td>
                                                                    <Tag variant=TagVariant::Warning>
                                                                        {item.matched_tag_name}
                                                                    </Tag>
                                                                </td>
                                                                <td class="font-bold text-maritime metric-number">
                                                                    {format!("{:.2} km", item.distance_km)}
                                                                </td>
                                                                <td class="text-slate-600 metric-number">
                                                                    {item.pace_formatted}
                                                                </td>
                                                                <td class="text-xs text-slate-500">
                                                                    <div class="font-medium text-slate-700">{item.activity_type}</div>
                                                                    <div class="text-[11px] text-slate-400 metric-number">{date_str}</div>
                                                                </td>
                                                                <td class="text-right">
                                                                    <button
                                                                        type="button"
                                                                        on:click=move |ev| {
                                                                            ev.stop_propagation();
                                                                            set_selected_activity.set(Some(item_for_btn.clone()));
                                                                        }
                                                                        class="inline-flex items-center space-x-1 px-2.5 py-1 rounded-md bg-maritime-light hover:bg-maritime text-maritime hover:text-white text-xs font-semibold transition-colors"
                                                                    >
                                                                        <span>"🔍"</span>
                                                                        <span>"Detail"</span>
                                                                    </button>
                                                                </td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </tbody>
                                            </Table>
                                        }.into_view()
                                    }
                                }
                                _ => view! { <div class="py-10 text-center text-slate-400 text-sm">"Memuat aktivitas..."</div> }.into_view(),
                            }}
                        </div>
                    </Card>
                </div>

                // Right Column: Full Leaderboard of ALL Participants (4 Cols ~ 30-33%)
                <div class="lg:col-span-4">
                    <Card class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
                        <div class="pb-4 mb-3 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                            <div class="flex items-center space-x-2">
                                <span class="text-lg">"🏆"</span>
                                <h2 class="text-base font-bold text-maritime">"Leaderboard Peserta"</h2>
                            </div>
                            <a
                                href=move || leaderboard_export_url(&selected_month.get(), &selected_tag.get(), &selected_sport.get())
                                target="_blank"
                                rel="noopener noreferrer"
                                class="inline-flex items-center space-x-1.5 px-2.5 py-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-700 text-white text-xs font-semibold shadow-sm transition-colors"
                                title="Download Excel Leaderboard (terfilter per bulan)"
                            >
                                <span>"📥"</span>
                                <span>"Excel"</span>
                            </a>
                        </div>

                        <div class="max-h-[560px] overflow-y-auto pr-1 space-y-1">
                            {move || match leaderboard_resource.get() {
                                Some(Ok(entries)) => {
                                    if entries.is_empty() {
                                        view! {
                                            <div class="py-10 text-center text-slate-400 text-sm">
                                                "Belum ada peserta terdaftar."
                                            </div>
                                        }.into_view()
                                    } else {
                                        view! {
                                            <div class="divide-y divide-slate-100">
                                                {entries.into_iter().map(|entry| {
                                                    let rank_badge = match entry.rank {
                                                        1 => "bg-yellow-400 text-white font-black shadow-sm",
                                                        2 => "bg-slate-300 text-slate-800 font-bold",
                                                        3 => "bg-amber-600 text-white font-bold",
                                                        _ => "bg-maritime-light text-maritime font-semibold",
                                                    };

                                                    view! {
                                                        <div class="flex items-center justify-between py-2.5 px-2 rounded-lg hover:bg-slate-50 transition-colors">
                                                            <div class="flex items-center space-x-3 min-w-0">
                                                                <span class=format!("w-6 h-6 rounded-full flex items-center justify-center text-xs flex-shrink-0 {}", rank_badge)>
                                                                    {entry.rank}
                                                                </span>
                                                                <div class="min-w-0">
                                                                    <div class="text-sm font-semibold text-slate-900 truncate">{entry.athlete_name}</div>
                                                                    <div class="text-xs text-slate-400">{format!("{} sesi valid", entry.activity_count)}</div>
                                                                </div>
                                                            </div>
                                                            <div class="text-right flex-shrink-0 pl-2">
                                                                <div class="text-sm font-bold text-maritime metric-number">
                                                                    {format!("{:.1} km", entry.total_distance_km)}
                                                                </div>
                                                                <div class="text-[11px] text-slate-400 metric-number">
                                                                    {format!("{:.1} jam", entry.total_moving_hours)}
                                                                </div>
                                                            </div>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }.into_view()
                                    }
                                }
                                _ => view! { <div class="py-8 text-center text-slate-400 text-sm">"Memuat leaderboard..."</div> }.into_view(),
                            }}
                        </div>
                    </Card>
                </div>
            </div>

            // 4. Activity Detail & Strava Validation Modal Pop-up
            {move || selected_activity.get().map(|act| {
                let strava_url = format!("https://www.strava.com/activities/{}", act.strava_activity_id);
                let strava_url_display = strava_url.clone();
                let avatar_src = act.athlete_picture.clone().unwrap_or_default();
                let full_date = act.start_date_local.format("%d %b %Y • %H:%M").to_string();
                let duration_str = format_duration_readable(act.moving_time_seconds);
                let description_text = act.description.clone().unwrap_or_default();

                view! {
                    <div
                        class="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/60 backdrop-blur-sm p-4"
                        on:click=move |_| set_selected_activity.set(None)
                    >
                        <div
                            class="bg-white rounded-2xl shadow-2xl border border-slate-200 max-w-lg w-full overflow-hidden"
                            on:click=move |ev| ev.stop_propagation()
                        >
                            // Modal Header
                            <div class="px-6 py-4 bg-maritime text-white flex items-center justify-between">
                                <div class="flex items-center space-x-3 min-w-0">
                                    {if !avatar_src.is_empty() {
                                        view! { <Avatar src=avatar_src size=40 round=true /> }.into_view()
                                    } else {
                                        view! {
                                            <div class="w-10 h-10 rounded-full bg-white/20 text-white flex items-center justify-center font-bold text-sm flex-shrink-0">
                                                {act.athlete_name.chars().next().unwrap_or('A').to_uppercase().to_string()}
                                            </div>
                                        }.into_view()
                                    }}
                                    <div class="min-w-0">
                                        <div class="text-xs text-sky-200 font-medium">"Detail Aktivitas & Validasi Strava"</div>
                                        <h3 class="text-base font-bold truncate">{act.athlete_name.clone()}</h3>
                                    </div>
                                </div>
                                <button
                                    type="button"
                                    on:click=move |_| set_selected_activity.set(None)
                                    class="w-8 h-8 rounded-lg bg-white/10 hover:bg-white/20 flex items-center justify-center text-white text-sm transition-colors"
                                    aria-label="Tutup"
                                >
                                    "✕"
                                </button>
                            </div>

                            // Modal Body
                            <div class="p-6 space-y-5">
                                // Activity Title, Sport, Date, Tag
                                <div>
                                    <div class="flex flex-wrap items-center gap-2 mb-2">
                                        <Tag variant=TagVariant::Warning>{act.matched_tag_name.clone()}</Tag>
                                        <span class="px-2.5 py-0.5 rounded-full bg-slate-100 text-slate-700 text-xs font-semibold">
                                            {act.activity_type.clone()}
                                        </span>
                                        <span class="text-xs text-slate-400 metric-number">{full_date}</span>
                                    </div>
                                    <h4 class="text-lg font-extrabold text-slate-900">{act.name.clone()}</h4>
                                    {if !description_text.trim().is_empty() {
                                        view! {
                                            <p class="text-xs text-slate-600 mt-1.5 bg-slate-50 border border-slate-100 rounded-lg p-3 whitespace-pre-line">
                                                {description_text}
                                            </p>
                                        }.into_view()
                                    } else {
                                        view! {}.into_view()
                                    }}
                                </div>

                                // 4-Box Metrics Grid
                                <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                                    <div class="p-3 rounded-xl bg-slate-50 border border-slate-100 text-center">
                                        <div class="text-[11px] text-slate-400 font-medium">"Jarak"</div>
                                        <div class="text-base font-extrabold text-maritime metric-number mt-0.5">
                                            {format!("{:.2} km", act.distance_km)}
                                        </div>
                                    </div>
                                    <div class="p-3 rounded-xl bg-slate-50 border border-slate-100 text-center">
                                        <div class="text-[11px] text-slate-400 font-medium">"Durasi"</div>
                                        <div class="text-base font-extrabold text-slate-800 metric-number mt-0.5">
                                            {duration_str}
                                        </div>
                                    </div>
                                    <div class="p-3 rounded-xl bg-slate-50 border border-slate-100 text-center">
                                        <div class="text-[11px] text-slate-400 font-medium">"Pace"</div>
                                        <div class="text-base font-extrabold text-slate-800 metric-number mt-0.5">
                                            {act.pace_formatted.clone()}
                                        </div>
                                    </div>
                                    <div class="p-3 rounded-xl bg-slate-50 border border-slate-100 text-center">
                                        <div class="text-[11px] text-slate-400 font-medium">"Elevasi"</div>
                                        <div class="text-base font-extrabold text-slate-800 metric-number mt-0.5">
                                            {format!("{:.0} m", act.total_elevation_gain)}
                                        </div>
                                    </div>
                                </div>

                                // Strava Authenticity Verification Box
                                <div class="p-4 rounded-xl bg-orange-50 border border-orange-200 space-y-3">
                                    <div class="flex items-center justify-between">
                                        <div class="flex items-center space-x-2">
                                            <span class="text-base">"✅"</span>
                                            <span class="text-xs font-bold uppercase tracking-wider text-orange-900">
                                                "Validasi Keaslian Data Strava"
                                            </span>
                                        </div>
                                        <span class="text-[11px] font-mono text-orange-700 bg-orange-100 px-2 py-0.5 rounded">
                                            {format!("ID: {}", act.strava_activity_id)}
                                        </span>
                                    </div>
                                    <p class="text-xs text-orange-800/90">
                                        "Klik tautan resmi di bawah ini untuk memverifikasi peta rute, waktu, dan jarak langsung pada halaman aktivitas Strava asli."
                                    </p>
                                    <div class="bg-white border border-orange-200 rounded-lg px-3 py-2 text-xs font-mono text-slate-700 break-all">
                                        <a
                                            href=strava_url.clone()
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            class="text-strava hover:underline font-semibold"
                                        >
                                            {strava_url_display}
                                        </a>
                                    </div>
                                    <div class="flex items-center justify-end gap-2 pt-1">
                                        <button
                                            type="button"
                                            on:click=move |_| set_selected_activity.set(None)
                                            class="px-4 py-2 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 text-slate-700 text-xs font-semibold transition-colors"
                                        >
                                            "Tutup"
                                        </button>
                                        <a
                                            href=strava_url
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            class="inline-flex items-center space-x-1.5 px-4 py-2 rounded-lg bg-strava hover:bg-strava-hover text-white text-xs font-bold shadow-sm transition-colors"
                                        >
                                            <span>"🔗"</span>
                                            <span>"Buka di Strava"</span>
                                        </a>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                }
            })}
        </div>
    }
}
