use crate::api;
use chrono::{Datelike, Duration, Local};
use leptos::prelude::*;
use shared::models::{Activity, CreateActivityRequest, Habit};
use std::collections::HashMap;

#[component]
pub fn DailyLog(
    habits: ReadSignal<Vec<Habit>>,
    refresh_trigger: ReadSignal<u32>,
    trigger_refresh: Callback<()>,
) -> impl IntoView {
    let today = Local::now().date_naive();
    let start_date = (today - Duration::days(6)).format("%Y-%m-%d").to_string();
    let end_date = today.format("%Y-%m-%d").to_string();

    let (activities, set_activities) = signal(Vec::<Activity>::new());
    let (is_loading, set_is_loading) = signal(true);

    let start_clone = start_date.clone();
    let end_clone = end_date.clone();

    Effect::new(move |_| {
        let _ = refresh_trigger.get();
        let s = start_clone.clone();
        let e = end_clone.clone();
        leptos::task::spawn_local(async move {
            set_is_loading.set(true);
            if let Ok(list) = api::get_activities(None, Some(&s), Some(&e), None).await {
                set_activities.set(list);
            }
            set_is_loading.set(false);
        });
    });

    let days: Vec<(String, String)> = (0..7)
        .map(|i| {
            let d = today - Duration::days(i);
            let date_str = d.format("%Y-%m-%d").to_string();
            let label = if i == 0 {
                "Bugün".to_string()
            } else {
                match d.weekday() {
                    chrono::Weekday::Mon => "Pzt",
                    chrono::Weekday::Tue => "Sal",
                    chrono::Weekday::Wed => "Çar",
                    chrono::Weekday::Thu => "Per",
                    chrono::Weekday::Fri => "Cum",
                    chrono::Weekday::Sat => "Cmt",
                    chrono::Weekday::Sun => "Paz",
                }
                .to_string()
            };
            (date_str, label)
        })
        .collect();

    let on_cell_click = move |habit: Habit, date_str: String, existing_duration: Option<u32>| {
        let h_id = habit.id.clone().unwrap_or_default();
        let h_name = habit.name.clone();
        let default_unit = habit.default_unit.clone();

        leptos::task::spawn_local(async move {
            let new_duration = match existing_duration {
                Some(d) if d > 0 => 0,
                _ => 30,
            };

            let req = CreateActivityRequest {
                date: date_str,
                habit_id: h_id,
                habit_name: h_name,
                duration_minutes: new_duration,
                output_amount: None,
                output_unit: default_unit,
                is_completed: new_duration > 0,
                personal_score: Some(5.0),
                chatgpt_score: None,
                notes: None,
                is_sample: Some(false),
                exclude_from_analytics: Some(false),
            };

            let _ = api::create_activity(&req).await;
            trigger_refresh.run(());
        });
    };

    view! {
        <div class="card">
            <div class="card-header">
                <div>
                    <h3 class="card-title">"Haftalık Alışkanlık Takip Tablosu"</h3>
                    <p class="page-subtitle">"Hücreye tıklayarak değeri doğrudan güncelleyin veya tamamlandı yapın."</p>
                </div>
            </div>

            {move || if is_loading.get() && activities.get().is_empty() {
                view! { <p class="text-secondary">"Yükleniyor..."</p> }.into_any()
            } else {
                let mut act_map: HashMap<(String, String), Activity> = HashMap::new();
                for act in activities.get() {
                    act_map.insert((act.habit_id.clone(), act.date.clone()), act);
                }

                view! {
                    <div class="table-container">
                        <table class="data-table">
                            <thead>
                                <tr>
                                    <th style="min-width: 180px;">"Alışkanlık"</th>
                                    {days.clone().into_iter().map(|(date_str, label)| {
                                        let is_today = label == "Bugün";
                                        let th_class = if is_today { "cell-today" } else { "" };
                                        view! {
                                            <th class=th_class style="text-align: center;">
                                                <div>{label}</div>
                                                <div style="font-size: 0.75rem; font-weight: normal; color: var(--text-secondary);">{date_str}</div>
                                            </th>
                                        }
                                    }).collect_view()}
                                    <th style="text-align: center;">"7 Günlük Toplam"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {habits.get().into_iter().map(|h| {
                                    let h_id = h.id.clone().unwrap_or_default();
                                    let mut total_mins = 0u32;

                                    let cells = days.clone().into_iter().map(|(date_str, _)| {
                                        let act = act_map.get(&(h_id.clone(), date_str.clone()));
                                        let duration = act.map(|a| a.duration_minutes);
                                        let is_completed = act.map(|a| a.is_completed).unwrap_or(false);

                                        if let Some(d) = duration {
                                            total_mins += d;
                                        }

                                        let badge_class = match duration {
                                            Some(d) if d > 0 && is_completed => "cell-badge done",
                                            Some(d) if d > 0 => "cell-badge partial",
                                            _ => "cell-badge empty",
                                        };

                                        let badge_text = match duration {
                                            Some(d) if d > 0 => format!("{} dk", d),
                                            _ => "0 dk".to_string(),
                                        };

                                        let h_clone = h.clone();
                                        let d_clone = date_str.clone();

                                        view! {
                                            <td style="text-align: center;">
                                                <span
                                                    class=badge_class
                                                    on:click=move |_| on_cell_click(h_clone.clone(), d_clone.clone(), duration)
                                                    title="Değeri değiştirmek için tıklayın"
                                                >
                                                    {badge_text}
                                                </span>
                                            </td>
                                        }
                                    }).collect_view();

                                    view! {
                                        <tr>
                                            <td>
                                                <strong>{h.name}</strong>
                                                <div style="font-size: 0.75rem; color: var(--text-muted);">{format!("{} {}", h.target_frequency, h.target_type)}</div>
                                            </td>
                                            {cells}
                                            <td style="text-align: center; font-weight: 700; color: var(--primary);">
                                                {format!("{} dk", total_mins)}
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
    }
}
