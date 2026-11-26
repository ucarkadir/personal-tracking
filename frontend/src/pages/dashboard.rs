use crate::{
    api,
    components::{modal::ActivityModal, progress_ring::ProgressRing},
};
use leptos::prelude::*;
use shared::models::{CreateActivityRequest, DashboardSummary, Habit};

#[component]
pub fn Dashboard(
    habits: ReadSignal<Vec<Habit>>,
    refresh_trigger: ReadSignal<u32>,
    trigger_refresh: Callback<()>,
) -> impl IntoView {
    let (summary, set_summary) = signal(None::<DashboardSummary>);
    let (is_loading, set_is_loading) = signal(true);
    let (modal_open, set_modal_open) = signal(false);

    Effect::new(move |_| {
        let _ = refresh_trigger.get();
        leptos::task::spawn_local(async move {
            set_is_loading.set(true);
            if let Ok(s) = api::get_dashboard_summary(None).await {
                set_summary.set(Some(s));
            }
            set_is_loading.set(false);
        });
    });

    let on_toggle_habit = move |h: Habit| {
        let h_id = h.id.clone().unwrap_or_default();
        let h_name = h.name.clone();
        let default_unit = h.default_unit.clone();
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();

        leptos::task::spawn_local(async move {
            let req = CreateActivityRequest {
                date: today,
                habit_id: h_id,
                habit_name: h_name,
                duration_minutes: 30,
                output_amount: None,
                output_unit: default_unit,
                is_completed: true,
                personal_score: Some(5.0),
                chatgpt_score: None,
                notes: Some("Dashboard hızlı kaydı".to_string()),
                is_sample: Some(false),
                exclude_from_analytics: Some(false),
            };
            let _ = api::create_activity(&req).await;
            trigger_refresh.run(());
        });
    };

    let on_activity_submit = move |req: CreateActivityRequest| {
        set_modal_open.set(false);
        leptos::task::spawn_local(async move {
            let _ = api::create_activity(&req).await;
            trigger_refresh.run(());
        });
    };

    view! {
        <div>
            {move || if is_loading.get() && summary.get().is_none() {
                view! { <p class="text-secondary">"Yükleniyor..."</p> }.into_any()
            } else if let Some(summary) = summary.get() {
                let (progress_sig, _) = signal(summary.today_progress_percentage);
                let positive_habits: Vec<Habit> = habits.get().into_iter().filter(|h| h.is_positive).collect();
                let negative_habits: Vec<Habit> = habits.get().into_iter().filter(|h| !h.is_positive).collect();

                let today_act_map: std::collections::HashSet<String> = summary
                    .today_activities
                    .iter()
                    .filter(|a| a.is_completed)
                    .map(|a| a.habit_id.clone())
                    .collect();

                view! {
                    <div>
                        // Top Stat Cards
                        <div class="stats-grid">
                            <div class="stat-card">
                                <div class="stat-info">
                                    <span class="stat-value">{format!("{:.0}%", summary.today_progress_percentage)}</span>
                                    <span class="stat-label">"Bugünkü İlerleme"</span>
                                </div>
                                <ProgressRing percentage=progress_sig size=58.0 stroke=6.0 />
                            </div>

                            <div class="stat-card">
                                <div class="stat-info">
                                    <span class="stat-value">{summary.active_habits_count}</span>
                                    <span class="stat-label">"Aktif Alışkanlık"</span>
                                </div>
                                <div class="stat-icon" style="background-color: var(--primary-light); color: var(--primary);">"⚡"</div>
                            </div>

                            <div class="stat-card">
                                <div class="stat-info">
                                    <span class="stat-value">{summary.completed_habits_count}</span>
                                    <span class="stat-label">"Tamamlanan"</span>
                                </div>
                                <div class="stat-icon" style="background-color: var(--success-light); color: var(--success);">"✔️"</div>
                            </div>

                            <div class="stat-card">
                                <div class="stat-info">
                                    <span class="stat-value">{summary.remaining_habits_count}</span>
                                    <span class="stat-label">"Kalan Görev"</span>
                                </div>
                                <div class="stat-icon" style="background-color: var(--warning-light); color: var(--warning);">"⏳"</div>
                            </div>
                        </div>

                        // Two-column layout
                        <div class="dashboard-grid">
                            // Left column: Habit lists
                            <div style="display: flex; flex-direction: column; gap: 24px;">
                                <div class="card">
                                    <div class="card-header">
                                        <h3 class="card-title">"Pozitif Alışkanlıklar"</h3>
                                        <button class="btn btn-primary btn-sm" on:click=move |_| set_modal_open.set(true)>
                                            "+ Aktivite Ekle"
                                        </button>
                                    </div>

                                    <div class="habit-list">
                                        {positive_habits.into_iter().map(|h| {
                                            let h_clone = h.clone();
                                            let is_done = h.id.as_ref().map(|id| today_act_map.contains(id)).unwrap_or(false);
                                            let item_class = if is_done { "habit-item completed" } else { "habit-item" };
                                            let check_class = if is_done { "habit-checkbox checked" } else { "habit-checkbox" };

                                            view! {
                                                <div class=item_class>
                                                    <div class="habit-details">
                                                        <div class="habit-icon">"📖"</div>
                                                        <div>
                                                            <div class="habit-name">{h.name.clone()}</div>
                                                            <div class="habit-meta">
                                                                <span>{format!("{} {}", h.target_frequency, h.target_type)}</span>
                                                                <span>"•"</span>
                                                                <span>{h.default_unit.unwrap_or_else(|| "dakika".to_string())}</span>
                                                            </div>
                                                        </div>
                                                    </div>

                                                    <button
                                                        class=check_class
                                                        on:click=move |_| on_toggle_habit(h_clone.clone())
                                                        title="Tamamlandı olarak işaretle"
                                                    >
                                                        {if is_done { "✓" } else { "" }}
                                                    </button>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>

                                {if !negative_habits.is_empty() {
                                    view! {
                                        <div class="card">
                                            <div class="card-header">
                                                <h3 class="card-title">"Bırakılacak / Azaltılacak Alışkanlıklar"</h3>
                                            </div>
                                            <div class="habit-list">
                                                {negative_habits.into_iter().map(|h| {
                                                    view! {
                                                        <div class="habit-item">
                                                            <div class="habit-details">
                                                                <div class="habit-icon">"🛡️"</div>
                                                                <div class="habit-name">{h.name}</div>
                                                            </div>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! { <></> }.into_any()
                                }}
                            </div>

                            // Right column: Mini Calendar & Habit Progress Trend
                            <div style="display: flex; flex-direction: column; gap: 24px;">
                                <div class="card">
                                    <div class="card-header">
                                        <h3 class="card-title">"Aktivite Zaman Çizelgesi"</h3>
                                    </div>
                                    <div style="padding: 10px 0;">
                                        <div style="display: flex; justify-content: space-between; margin-bottom: 12px; font-size: 0.85rem; color: var(--text-secondary);">
                                            <span>"Haftalık Toplam:" <strong>{format!("{} dk", summary.weekly_total_minutes)}</strong></span>
                                            <span>"Bugün:" <strong>{format!("{} dk", summary.today_total_minutes)}</strong></span>
                                        </div>

                                        <svg viewBox="0 0 300 100" style="width: 100%; height: 100px; overflow: visible;">
                                            <path
                                                d="M 10 80 Q 70 30 140 60 T 290 20"
                                                fill="none"
                                                stroke="var(--primary)"
                                                stroke-width="3"
                                                stroke-linecap="round"
                                            />
                                            <path
                                                d="M 10 80 Q 70 30 140 60 T 290 20 L 290 95 L 10 95 Z"
                                                fill="var(--primary-light)"
                                                opacity="0.4"
                                            />
                                            <circle cx="290" cy="20" r="4" fill="var(--primary)" />
                                        </svg>

                                        <div style="display: flex; justify-content: space-between; font-size: 0.75rem; color: var(--text-muted); margin-top: 8px;">
                                            <span>"Pzt"</span>
                                            <span>"Sal"</span>
                                            <span>"Çar"</span>
                                            <span>"Per"</span>
                                            <span>"Cum"</span>
                                            <span>"Cmt"</span>
                                            <span>"Paz"</span>
                                        </div>
                                    </div>
                                </div>

                                <div class="card">
                                    <div class="card-header">
                                        <h3 class="card-title">"Son Aktiviteler"</h3>
                                    </div>
                                    <div style="display: flex; flex-direction: column; gap: 8px;">
                                        {summary.recent_activities.into_iter().take(5).map(|a| {
                                            view! {
                                                <div style="display: flex; justify-content: space-between; align-items: center; padding: 8px 10px; background-color: var(--bg-surface-secondary); border-radius: var(--radius-sm); font-size: 0.85rem;">
                                                    <div>
                                                        <strong>{a.habit_name}</strong>
                                                        <div style="color: var(--text-secondary); font-size: 0.75rem;">{a.date}</div>
                                                    </div>
                                                    <span style="font-weight: 600; color: var(--primary);">{format!("{} dk", a.duration_minutes)}</span>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                }.into_any()
            } else {
                view! { <p class="text-secondary">"Özet verisi bulunamadı."</p> }.into_any()
            }}

            <ActivityModal
                is_open=modal_open
                on_close=Callback::new(move |_| set_modal_open.set(false))
                habits=habits
                on_submit=Callback::new(on_activity_submit)
            />
        </div>
    }
}
