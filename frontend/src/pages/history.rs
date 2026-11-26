use crate::api;
use leptos::prelude::*;
use shared::models::Activity;

#[component]
pub fn History(
    refresh_trigger: ReadSignal<u32>,
    trigger_refresh: Callback<()>,
) -> impl IntoView {
    let (history_data, set_history_data) = signal(None::<serde_json::Value>);
    let (activities, set_activities) = signal(Vec::<Activity>::new());
    let (is_loading, set_is_loading) = signal(true);

    Effect::new(move |_| {
        let _ = refresh_trigger.get();
        leptos::task::spawn_local(async move {
            set_is_loading.set(true);
            if let Ok(data) = api::get_history_heatmap().await {
                set_history_data.set(Some(data));
            }
            if let Ok(acts) = api::get_activities(None, None, None, None).await {
                set_activities.set(acts);
            }
            set_is_loading.set(false);
        });
    });

    let on_delete_activity = move |id: String| {
        leptos::task::spawn_local(async move {
            let _ = api::delete_activity(&id).await;
            trigger_refresh.run(());
        });
    };

    view! {
        <div style="display: flex; flex-direction: column; gap: 24px;">
            // GitHub Style Heatmap & Top Stats (Screen 4)
            <div class="card">
                <div class="card-header">
                    <div>
                        <h3 class="card-title">"Aktivite Geçmişi (Yıllık Katkı Haritası)"</h3>
                        <p class="page-subtitle">"Son 365 günün alışkanlık ve çalışma yoğunluğu"</p>
                    </div>
                </div>

                {move || if is_loading.get() && history_data.get().is_none() {
                    view! { <p class="text-secondary">"Analiz yükleniyor..."</p> }.into_any()
                } else if let Some(data) = history_data.get() {
                    let current_streak = data.get("currentStreak").and_then(|v| v.as_u64()).unwrap_or(0);
                    let total_completed = data.get("totalCompleted").and_then(|v| v.as_u64()).unwrap_or(0);
                    let active_days = data.get("activeDaysCount").and_then(|v| v.as_u64()).unwrap_or(0);
                    let completion_rate = data.get("completionRate").and_then(|v| v.as_f64()).unwrap_or(0.0);

                    let heatmap_items = data.get("heatmap").and_then(|v| v.as_array()).cloned().unwrap_or_default();

                    view! {
                        <div>
                            // Heatmap Squares
                            <div class="heatmap-container">
                                <div class="heatmap-grid">
                                    {heatmap_items.into_iter().map(|item| {
                                        let lvl = item.get("level").and_then(|v| v.as_u64()).unwrap_or(0);
                                        let d = item.get("date").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                        let mins = item.get("minutes").and_then(|v| v.as_u64()).unwrap_or(0);
                                        let cell_class = format!("heatmap-cell heat-level-{}", lvl);
                                        let title_text = format!("{}: {} dk aktivite", d, mins);

                                        view! {
                                            <div class=cell_class title=title_text></div>
                                        }
                                    }).collect_view()}
                                </div>

                                <div style="display: flex; justify-content: flex-end; align-items: center; gap: 6px; font-size: 0.75rem; color: var(--text-secondary);">
                                    <span>"Daha Az"</span>
                                    <div class="heatmap-cell heat-level-0"></div>
                                    <div class="heatmap-cell heat-level-1"></div>
                                    <div class="heatmap-cell heat-level-2"></div>
                                    <div class="heatmap-cell heat-level-3"></div>
                                    <div class="heatmap-cell heat-level-4"></div>
                                    <span>"Daha Çok"</span>
                                </div>
                            </div>

                            // Metric 4-Cards
                            <div class="stats-grid" style="margin-top: 24px; margin-bottom: 0;">
                                <div class="stat-card">
                                    <div class="stat-info">
                                        <span class="stat-value">{total_completed}</span>
                                        <span class="stat-label">"Toplam Tamamlanan"</span>
                                    </div>
                                </div>

                                <div class="stat-card">
                                    <div class="stat-info">
                                        <span class="stat-value">{active_days}</span>
                                        <span class="stat-label">"Aktif Gün Sayısı"</span>
                                    </div>
                                </div>

                                <div class="stat-card">
                                    <div class="stat-info">
                                        <span class="stat-value">{format!("{:.0}%", completion_rate)}</span>
                                        <span class="stat-label">"Başarı Oranı"</span>
                                    </div>
                                </div>

                                <div class="stat-card">
                                    <div class="stat-info">
                                        <span class="stat-value">{format!("{} Gün", current_streak)}</span>
                                        <span class="stat-label">"Güncel Seri (Streak)"</span>
                                    </div>
                                </div>
                            </div>
                        </div>
                    }.into_any()
                } else {
                    view! { <></> }.into_any()
                }}
            </div>

            // All activities log list with delete
            <div class="card">
                <div class="card-header">
                    <h3 class="card-title">"Tüm Geçmiş Kayıtlar"</h3>
                </div>

                <div class="table-container">
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>"Tarih"</th>
                                <th>"Alışkanlık"</th>
                                <th>"Süre"</th>
                                <th>"Çıktı"</th>
                                <th>"Genel Puan"</th>
                                <th>"Notlar"</th>
                                <th style="text-align: right;">"İşlemler"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {move || activities.get().into_iter().map(|a| {
                                let id = a.id.clone().unwrap_or_default();
                                let id_for_del = id.clone();
                                let score_display = a.overall_score.map(|s| format!("⭐ {:.1}", s)).unwrap_or_else(|| "-".to_string());
                                let output_display = match (a.output_amount, a.output_unit) {
                                    (Some(amt), Some(unit)) => format!("{} {}", amt, unit),
                                    (Some(amt), None) => format!("{}", amt),
                                    _ => "-".to_string(),
                                };

                                view! {
                                    <tr>
                                        <td><strong>{a.date}</strong></td>
                                        <td>{a.habit_name}</td>
                                        <td>{format!("{} dk", a.duration_minutes)}</td>
                                        <td>{output_display}</td>
                                        <td><span style="font-weight: 600; color: var(--warning);">{score_display}</span></td>
                                        <td style="max-width: 250px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">
                                            {a.notes.unwrap_or_else(|| "-".to_string())}
                                        </td>
                                        <td style="text-align: right;">
                                            <button
                                                class="btn btn-danger btn-sm"
                                                on:click=move |_| {
                                                    if web_sys::window().and_then(|w| w.confirm_with_message("Bu aktivite kaydını silmek istediğinize emin misiniz?").ok()).unwrap_or(false) {
                                                        on_delete_activity(id_for_del.clone());
                                                    }
                                                }
                                            >
                                                "Sil"
                                            </button>
                                        </td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            </div>
        </div>
    }
}
