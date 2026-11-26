use crate::api;
use chrono::{Datelike, Local, NaiveDate};
use leptos::prelude::*;
use shared::models::{Activity, Habit, MonthlyAnalytics};
use std::collections::HashMap;

#[component]
pub fn MonthlyMatrix(
    habits: ReadSignal<Vec<Habit>>,
    refresh_trigger: ReadSignal<u32>,
) -> impl IntoView {
    let now = Local::now();
    let current_month = now.format("%Y-%m").to_string();
    let (selected_month, set_selected_month) = signal(current_month);

    let (monthly, set_monthly) = signal(None::<MonthlyAnalytics>);
    let (activities, set_activities) = signal(Vec::<Activity>::new());
    let (is_loading, set_is_loading) = signal(true);

    Effect::new(move |_| {
        let m = selected_month.get();
        let _ = refresh_trigger.get();
        leptos::task::spawn_local(async move {
            set_is_loading.set(true);
            if let Ok(res) = api::get_monthly_analytics(Some(&m)).await {
                set_monthly.set(Some(res));
            }
            let start = format!("{}-01", m);
            let end = format!("{}-31", m);
            if let Ok(acts) = api::get_activities(None, Some(&start), Some(&end), None).await {
                set_activities.set(acts);
            }
            set_is_loading.set(false);
        });
    });

    view! {
        <div style="display: flex; flex-direction: column; gap: 24px;">
            // Month selector and top stats
            <div class="card" style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 16px;">
                <div>
                    <h3 class="card-title">"Aylık Devamlılık Matrisi"</h3>
                    <p class="page-subtitle">"Günlük tamamlanma durumları ve aylık istikrar oranları"</p>
                </div>

                <div style="display: flex; align-items: center; gap: 10px;">
                    <label class="form-label" style="margin-bottom: 0;">"Ay Seçimi:"</label>
                    <input
                        type="month"
                        class="form-input"
                        style="width: auto; padding: 6px 12px;"
                        prop:value=move || selected_month.get()
                        on:change=move |e| set_selected_month.set(event_target_value(&e))
                    />
                </div>
            </div>

            // Matrix Table (1-31)
            <div class="card">
                {move || if is_loading.get() && activities.get().is_empty() {
                    view! { <p class="text-secondary">"Yükleniyor..."</p> }.into_any()
                } else {
                    let mut act_map: HashMap<(String, u32), Activity> = HashMap::new();
                    for act in activities.get() {
                        if let Ok(parsed) = NaiveDate::parse_from_str(&act.date, "%Y-%m-%d") {
                            act_map.insert((act.habit_id.clone(), parsed.day()), act);
                        }
                    }

                    let days_in_month = 31u32;

                    view! {
                        <div class="table-container">
                            <table class="data-table" style="font-size: 0.8rem;">
                                <thead>
                                    <tr>
                                        <th style="min-width: 140px; position: sticky; left: 0; background: var(--bg-surface-secondary); z-index: 2;">"Alışkanlık"</th>
                                        {(1..=days_in_month).map(|day| {
                                            view! {
                                                <th style="text-align: center; padding: 6px 4px; min-width: 28px;">{day}</th>
                                            }
                                        }).collect_view()}
                                        <th style="text-align: center;">"Toplam"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {habits.get().into_iter().map(|h| {
                                        let h_id = h.id.clone().unwrap_or_default();
                                        let mut completed_days = 0u32;

                                        let day_cells = (1..=days_in_month).map(|day| {
                                            let cell_content = match act_map.get(&(h_id.clone(), day)) {
                                                Some(act) if act.is_completed => {
                                                    completed_days += 1;
                                                    view! { <span style="color: var(--success); font-weight: bold;">"✓"</span> }
                                                }
                                                Some(_) => {
                                                    view! { <span style="color: var(--warning); font-weight: bold;">"✕"</span> }
                                                }
                                                None => {
                                                    view! { <span style="color: var(--text-muted); opacity: 0.4;">"·"</span> }
                                                }
                                            };

                                            view! {
                                                <td style="text-align: center; padding: 6px 2px;">
                                                    {cell_content}
                                                </td>
                                            }
                                        }).collect_view();

                                        view! {
                                            <tr>
                                                <td style="position: sticky; left: 0; background: var(--bg-surface); z-index: 1;">
                                                    <strong>{h.name}</strong>
                                                </td>
                                                {day_cells}
                                                <td style="text-align: center; font-weight: 700; color: var(--primary);">
                                                    {completed_days}
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any()
                }}
            </div>

            // Bottom Performance Bars & Stability
            {move || if let Some(monthly) = monthly.get() {
                view! {
                    <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 20px;">
                        <div class="card">
                            <h3 class="card-title" style="margin-bottom: 16px;">"Alışkanlık Hedef Başarısı"</h3>
                            <div style="display: flex; flex-direction: column; gap: 14px;">
                                {monthly.habit_stats.into_iter().map(|s| {
                                    view! {
                                        <div>
                                            <div style="display: flex; justify-content: space-between; font-size: 0.85rem; margin-bottom: 4px;">
                                                <span><strong>{s.habit_name}</strong></span>
                                                <span>{format!("{:.0}% ({} gün)", s.completion_percentage, s.completed_days)}</span>
                                            </div>
                                            <div style="height: 10px; border-radius: var(--radius-full); background-color: var(--bg-surface-secondary); overflow: hidden;">
                                                <div
                                                    style=format!("height: 100%; border-radius: var(--radius-full); background-color: var(--primary); width: {}%; transition: width 0.5s ease;", s.completion_percentage)
                                                ></div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <div class="card" style="display: flex; flex-direction: column; justify-content: space-between;">
                            <div>
                                <h3 class="card-title" style="margin-bottom: 16px;">"Aylık Devamlılık Oranı"</h3>
                                <div style="display: flex; align-items: center; justify-content: center; padding: 24px 0;">
                                    <div style="text-align: center;">
                                        <span style="font-size: 3rem; font-weight: 800; color: var(--success);">{format!("{:.0}%", monthly.consistency_rate)}</span>
                                        <p class="text-secondary" style="font-size: 0.9rem;">"Genel Alışkanlık İstikrarı"</p>
                                    </div>
                                </div>
                            </div>

                            <div style="display: flex; justify-content: space-around; border-top: 1px solid var(--border-color); padding-top: 14px; font-size: 0.85rem;">
                                <div>
                                    <span class="text-secondary">"Toplam Süre:"</span>
                                    <div><strong>{format!("{} dakika", monthly.total_minutes)}</strong></div>
                                </div>
                                <div>
                                    <span class="text-secondary">"Önceki Ay:"</span>
                                    <div><strong>{format!("{} dakika", monthly.previous_month_minutes)}</strong></div>
                                </div>
                            </div>
                        </div>
                    </div>
                }.into_any()
            } else {
                view! { <></> }.into_any()
            }}
        </div>
    }
}
