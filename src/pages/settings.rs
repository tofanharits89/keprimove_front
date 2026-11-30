use crate::api::{create_tag, fetch_athletes, fetch_tags, sync_athlete, toggle_tag};
use leptos::*;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let (refresh_trigger, set_refresh_trigger) = create_signal(0);
    let tags_resource = create_resource(
        move || refresh_trigger.get(),
        |_| async move { fetch_tags().await },
    );
    let athletes_resource = create_resource(
        move || refresh_trigger.get(),
        |_| async move { fetch_athletes().await },
    );

    let (new_tag_name, set_new_tag_name) = create_signal("".to_string());
    let (new_tag_desc, set_new_tag_desc) = create_signal("".to_string());
    let (action_message, set_action_message) = create_signal(Option::<String>::None);

    let on_submit_tag = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let name = new_tag_name.get();
        let desc = new_tag_desc.get();

        if name.trim().is_empty() {
            return;
        }

        spawn_local(async move {
            match create_tag(name, if desc.is_empty() { None } else { Some(desc) }).await {
                Ok(_) => {
                    set_action_message.set(Some("Tagar berhasil ditambahkan!".to_string()));
                    set_new_tag_name.set("".to_string());
                    set_new_tag_desc.set("".to_string());
                    set_refresh_trigger.update(|n| *n += 1);
                }
                Err(err) => {
                    set_action_message.set(Some(format!("Gagal menambahkan tagar: {}", err)));
                }
            }
        });
    };

    view! {
        <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 w-full space-y-10">
            <div>
                <h1 class="text-2xl font-bold tracking-tight text-slate-900">"Pengaturan & Manajemen"</h1>
                <p class="text-sm text-slate-500 mt-1">"Kelola tagar pemantauan aktivitas dan akun peserta komunitas yang terhubung."</p>
            </div>

            {move || action_message.get().map(|msg| view! {
                <div class="p-4 rounded-xl bg-orange-50 border border-orange-200 text-strava text-sm font-medium flex items-center justify-between">
                    <span>{msg}</span>
                    <button on:click=move |_| set_action_message.set(None) class="text-slate-400 hover:text-slate-600">"✕"</button>
                </div>
            })}

            <div class="grid grid-cols-1 lg:grid-cols-12 gap-8">
                // Form Tambah Tagar Baru (4 Kolom)
                <div class="lg:col-span-4 bg-white p-6 rounded-xl border border-slate-200 shadow-sm space-y-4">
                    <h2 class="text-lg font-bold text-slate-900">"Tambah Tagar Baru"</h2>
                    <form on:submit=on_submit_tag class="space-y-4">
                        <div>
                            <label class="block text-xs font-semibold text-slate-600 uppercase mb-1">"Nama Tagar (Hashtag)"</label>
                            <input
                                type="text"
                                placeholder="#LariPagi2026"
                                prop:value=new_tag_name
                                on:input=move |ev| set_new_tag_name.set(event_target_value(&ev))
                                class="w-full px-3 py-2 text-sm border border-slate-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-strava"
                                required
                            />
                        </div>
                        <div>
                            <label class="block text-xs font-semibold text-slate-600 uppercase mb-1">"Deskripsi (Opsional)"</label>
                            <textarea
                                placeholder="Tantangan lari bulan November..."
                                prop:value=new_tag_desc
                                on:input=move |ev| set_new_tag_desc.set(event_target_value(&ev))
                                rows="3"
                                class="w-full px-3 py-2 text-sm border border-slate-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-strava"
                            ></textarea>
                        </div>
                        <button
                            type="submit"
                            class="w-full py-2.5 px-4 rounded-lg bg-strava hover:bg-strava-hover text-white font-semibold text-sm shadow-sm transition-colors"
                        >
                            "Simpan Tagar"
                        </button>
                    </form>
                </div>

                // Daftar Tagar yang Dipantau (8 Kolom)
                <div class="lg:col-span-8 bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden flex flex-col">
                    <div class="px-6 py-4 border-b border-slate-200">
                        <h2 class="font-bold text-slate-900">"Daftar Tagar Pemantauan"</h2>
                    </div>
                    <div class="divide-y divide-slate-100 overflow-x-auto">
                        {move || {
                            match tags_resource.get() {
                                Some(Ok(tags)) => {
                                    if tags.is_empty() {
                                        view! { <div class="p-8 text-center text-slate-400 text-sm">"Belum ada tagar yang ditambahkan."</div> }.into_view()
                                    } else {
                                        view! {
                                            <table class="min-w-full text-left text-sm">
                                                <thead class="bg-slate-50 text-slate-500 text-xs font-semibold">
                                                    <tr>
                                                        <th class="px-6 py-3">"Tagar"</th>
                                                        <th class="px-6 py-3">"Deskripsi"</th>
                                                        <th class="px-4 py-3">"Status"</th>
                                                        <th class="px-6 py-3 text-right">"Aksi"</th>
                                                    </tr>
                                                </thead>
                                                <tbody class="divide-y divide-slate-100">
                                                    {tags.into_iter().map(|tag| {
                                                        let id_clone = tag.id.clone();
                                                        view! {
                                                            <tr class="hover:bg-slate-50">
                                                                <td class="px-6 py-4 font-bold text-strava">{tag.tag_name}</td>
                                                                <td class="px-6 py-4 text-slate-500 text-xs">{tag.description.unwrap_or_else(|| "-".to_string())}</td>
                                                                <td class="px-4 py-4">
                                                                    {if tag.is_active {
                                                                        view! { <span class="px-2 py-0.5 rounded-full text-xs font-semibold bg-emerald-100 text-emerald-800">"Aktif"</span> }.into_view()
                                                                    } else {
                                                                        view! { <span class="px-2 py-0.5 rounded-full text-xs font-semibold bg-slate-100 text-slate-500">"Nonaktif"</span> }.into_view()
                                                                    }}
                                                                </td>
                                                                <td class="px-6 py-4 text-right">
                                                                    <button
                                                                        on:click=move |_| {
                                                                            let id = id_clone.clone();
                                                                            spawn_local(async move {
                                                                                let _ = toggle_tag(&id).await;
                                                                                set_refresh_trigger.update(|n| *n += 1);
                                                                            });
                                                                        }
                                                                        class="text-xs font-medium text-slate-600 hover:text-strava underline"
                                                                    >
                                                                        {if tag.is_active { "Nonaktifkan" } else { "Aktifkan" }}
                                                                    </button>
                                                                </td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        }.into_view()
                                    }
                                },
                                _ => view! { <div class="p-6 text-center text-slate-400">"Memuat tagar..."</div> }.into_view(),
                            }
                        }}
                    </div>
                </div>
            </div>

            // Daftar Peserta Terhubung (Tabel Atlet)
            <div class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden flex flex-col">
                <div class="px-6 py-4 border-b border-slate-200 flex items-center justify-between">
                    <div>
                        <h2 class="font-bold text-slate-900">"Daftar Peserta / Atlet Terhubung"</h2>
                        <p class="text-xs text-slate-500 mt-0.5">"Akun Strava peserta yang telah mengizinkan pembacaan aktivitas."</p>
                    </div>
                    <button
                        on:click=move |_| set_refresh_trigger.update(|n| *n += 1)
                        class="text-xs font-medium text-strava hover:underline"
                    >
                        "🔄 Refresh Data"
                    </button>
                </div>
                <div class="divide-y divide-slate-100 overflow-x-auto">
                    {move || {
                        match athletes_resource.get() {
                            Some(Ok(athletes)) => {
                                if athletes.is_empty() {
                                    view! { <div class="p-8 text-center text-slate-400 text-sm">"Belum ada peserta yang terhubung via OAuth."</div> }.into_view()
                                } else {
                                    view! {
                                        <table class="min-w-full text-left text-sm">
                                            <thead class="bg-slate-50 text-slate-500 text-xs font-semibold">
                                                <tr>
                                                    <th class="px-6 py-3">"Nama Atlet"</th>
                                                    <th class="px-6 py-3">"Strava ID"</th>
                                                    <th class="px-4 py-3">"Status Token"</th>
                                                    <th class="px-6 py-3 text-right">"Sinkronisasi Manual"</th>
                                                </tr>
                                            </thead>
                                            <tbody class="divide-y divide-slate-100">
                                                {athletes.into_iter().map(|ath| {
                                                    let id_clone = ath.id.clone();
                                                    let strava_id_str = ath
                                                        .strava_athlete_id
                                                        .map(|id| id.to_string())
                                                        .unwrap_or_else(|| "Belum terhubung".to_string());
                                                    let has_strava = ath.strava_athlete_id.is_some();
                                                    view! {
                                                        <tr class="hover:bg-slate-50">
                                                            <td class="px-6 py-4 flex items-center space-x-3">
                                                                <div class="w-8 h-8 rounded-full bg-slate-200 overflow-hidden">
                                                                    {match ath.profile_picture_url {
                                                                        Some(url) => view! { <img src=url alt="avatar" class="w-full h-full object-cover" /> }.into_view(),
                                                                        None => view! { <div class="w-full h-full flex items-center justify-center font-bold text-slate-600 text-xs">"A"</div> }.into_view(),
                                                                    }}
                                                                </div>
                                                                <div>
                                                                    <div class="font-semibold text-slate-900">{ath.full_name}</div>
                                                                    {ath.email.map(|e| view! { <div class="text-xs text-slate-400">{e}</div> })}
                                                                </div>
                                                            </td>
                                                            <td class="px-6 py-4 text-xs font-mono text-slate-500">{strava_id_str}</td>
                                                            <td class="px-4 py-4">
                                                                {if has_strava {
                                                                    view! {
                                                                        <span class="px-2 py-0.5 rounded-full text-xs font-medium bg-emerald-100 text-emerald-800">
                                                                            "Strava Aktif"
                                                                        </span>
                                                                    }.into_view()
                                                                } else if ath.is_verified {
                                                                    view! {
                                                                        <span class="px-2 py-0.5 rounded-full text-xs font-medium bg-blue-100 text-blue-800">
                                                                            "Email Terverifikasi"
                                                                        </span>
                                                                    }.into_view()
                                                                } else {
                                                                    view! {
                                                                        <span class="px-2 py-0.5 rounded-full text-xs font-medium bg-amber-100 text-amber-800">
                                                                            "Menunggu Verifikasi Email"
                                                                        </span>
                                                                    }.into_view()
                                                                }}
                                                            </td>
                                                            <td class="px-6 py-4 text-right">
                                                                <button
                                                                    disabled=!has_strava
                                                                    on:click=move |_| {
                                                                        let id = id_clone.clone();
                                                                        spawn_local(async move {
                                                                            let _ = sync_athlete(&id).await;
                                                                            set_action_message.set(Some("Sinkronisasi 30 aktivitas historis dipicu!".to_string()));
                                                                        });
                                                                    }
                                                                    class="px-3 py-1.5 text-xs font-semibold text-white bg-slate-800 hover:bg-slate-900 rounded-lg shadow-sm disabled:opacity-40"
                                                                >
                                                                    "Tarik Riwayat"
                                                                </button>
                                                            </td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    }.into_view()
                                }
                            },
                            _ => view! { <div class="p-6 text-center text-slate-400">"Memuat data peserta..."</div> }.into_view(),
                        }
                    }}
                </div>
            </div>
        </div>
    }
}
