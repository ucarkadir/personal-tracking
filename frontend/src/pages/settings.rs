use crate::api;
use leptos::prelude::*;
use shared::models::{AppSettings, Habit};

#[component]
pub fn Settings(
    habits: ReadSignal<Vec<Habit>>,
    refresh_trigger: ReadSignal<u32>,
    trigger_refresh: Callback<()>,
) -> impl IntoView {
    // Habit form state
    let (habit_name, set_habit_name) = signal(String::new());
    let (target_freq, set_target_freq) = signal(7u32);
    let (default_unit, set_default_unit) = signal("dakika".to_string());
    let (is_positive, _) = signal(true);

    // Scoring weights state
    let (personal_weight, set_personal_weight) = signal(0.5f64);
    let (chatgpt_weight, set_chatgpt_weight) = signal(0.5f64);
    let (settings_status, set_settings_status) = signal(String::new());

    // Populate score weights when settings load
    Effect::new(move |_| {
        let _ = refresh_trigger.get();
        leptos::task::spawn_local(async move {
            if let Ok(s) = api::get_settings().await {
                set_personal_weight.set(s.personal_score_weight);
                set_chatgpt_weight.set(s.chatgpt_score_weight);
            }
        });
    });

    let on_add_habit = move |_| {
        let name = habit_name.get().trim().to_string();
        if name.is_empty() {
            return;
        }

        let unit = default_unit.get().trim().to_string();
        let payload = serde_json::json!({
            "name": name,
            "targetType": "daily",
            "targetFrequency": target_freq.get(),
            "defaultUnit": if unit.is_empty() { None } else { Some(unit) },
            "isPositive": is_positive.get(),
            "order": 10
        });

        leptos::task::spawn_local(async move {
            let _ = api::create_habit(&payload).await;
            set_habit_name.set(String::new());
            trigger_refresh.run(());
        });
    };

    let on_delete_habit = move |id: String| {
        leptos::task::spawn_local(async move {
            let _ = api::delete_habit(&id).await;
            trigger_refresh.run(());
        });
    };

    let on_save_weights = move |_| {
        leptos::task::spawn_local(async move {
            let req = AppSettings {
                personal_score_weight: personal_weight.get(),
                chatgpt_score_weight: chatgpt_weight.get(),
            };
            match api::update_settings(&req).await {
                Ok(_) => {
                    set_settings_status.set("Puanlama ağırlıkları başarıyla kaydedildi.".to_string());
                }
                Err(e) => {
                    set_settings_status.set(format!("Hata: {}", e));
                }
            }
        });
    };

    view! {
        <div style="display: flex; flex-direction: column; gap: 24px;">
            // Habit Management
            <div class="card">
                <div class="card-header">
                    <div>
                        <h3 class="card-title">"Alışkanlık Yönetimi"</h3>
                        <p class="page-subtitle">"Uygulamada takip edilen alışkanlık kategorilerini ekleyin veya silin"</p>
                    </div>
                </div>

                <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)) 120px; gap: 12px; align-items: flex-end; margin-bottom: 24px;">
                    <div class="form-group" style="margin-bottom: 0;">
                        <label class="form-label">"Yeni Alışkanlık Adı"</label>
                        <input
                            type="text"
                            placeholder="örn: Piyano Pratiği"
                            class="form-input"
                            prop:value=move || habit_name.get()
                            on:input=move |e| set_habit_name.set(event_target_value(&e))
                        />
                    </div>

                    <div class="form-group" style="margin-bottom: 0;">
                        <label class="form-label">"Haftalık Hedef Sıklığı"</label>
                        <input
                            type="number"
                            min="1"
                            max="7"
                            class="form-input"
                            prop:value=move || target_freq.get().to_string()
                            on:change=move |e| set_target_freq.set(event_target_value(&e).parse().unwrap_or(7))
                        />
                    </div>

                    <div class="form-group" style="margin-bottom: 0;">
                        <label class="form-label">"Varsayılan Çıktı Birimi"</label>
                        <input
                            type="text"
                            placeholder="dakika, sayfa, ders..."
                            class="form-input"
                            prop:value=move || default_unit.get()
                            on:input=move |e| set_default_unit.set(event_target_value(&e))
                        />
                    </div>

                    <button class="btn btn-primary" on:click=on_add_habit style="height: 44px;">
                        "+ Ekle"
                    </button>
                </div>

                <div class="table-container">
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>"Alışkanlık Adı"</th>
                                <th>"Hedef Sıklık"</th>
                                <th>"Birimi"</th>
                                <th>"Tür"</th>
                                <th style="text-align: right;">"İşlem"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {habits.get().into_iter().map(|h| {
                                let id = h.id.clone().unwrap_or_default();
                                let id_clone = id.clone();
                                view! {
                                    <tr>
                                        <td><strong>{h.name}</strong></td>
                                        <td>{format!("{} gün/hafta", h.target_frequency)}</td>
                                        <td>{h.default_unit.unwrap_or_else(|| "-".to_string())}</td>
                                        <td>{if h.is_positive { "Pozitif Alışkanlık" } else { "Bırakılacak" }}</td>
                                        <td style="text-align: right;">
                                            <button
                                                class="btn btn-danger btn-sm"
                                                on:click=move |_| {
                                                    if web_sys::window().and_then(|w| w.confirm_with_message("Bu alışkanlığı silmek istediğinize emin misiniz?").ok()).unwrap_or(false) {
                                                        on_delete_habit(id_clone.clone());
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

            // Scoring Weights Configuration
            <div class="card">
                <div class="card-header">
                    <div>
                        <h3 class="card-title">"Puanlama Ağırlıkları Ayarları"</h3>
                        <p class="page-subtitle">"Genel Puan = (Kişisel Puan × W1) + (ChatGPT Puanı × W2)"</p>
                    </div>
                </div>

                <div style="max-width: 500px; display: flex; flex-direction: column; gap: 16px;">
                    <div class="form-group">
                        <label class="form-label">{move || format!("Kişisel Puan Ağırlığı: {:.2}", personal_weight.get())}</label>
                        <input
                            type="range"
                            min="0"
                            max="1"
                            step="0.05"
                            class="form-input"
                            prop:value=move || personal_weight.get().to_string()
                            on:input=move |e| {
                                let val = event_target_value(&e).parse::<f64>().unwrap_or(0.5);
                                set_personal_weight.set(val);
                                set_chatgpt_weight.set(((1.0 - val) * 100.0).round() / 100.0);
                            }
                        />
                    </div>

                    <div class="form-group">
                        <label class="form-label">{move || format!("ChatGPT Değerlendirme Ağırlığı: {:.2}", chatgpt_weight.get())}</label>
                        <input
                            type="range"
                            min="0"
                            max="1"
                            step="0.05"
                            class="form-input"
                            prop:value=move || chatgpt_weight.get().to_string()
                            on:input=move |e| {
                                let val = event_target_value(&e).parse::<f64>().unwrap_or(0.5);
                                set_chatgpt_weight.set(val);
                                set_personal_weight.set(((1.0 - val) * 100.0).round() / 100.0);
                            }
                        />
                    </div>

                    <button class="btn btn-primary" on:click=on_save_weights style="align-self: flex-start;">
                        "Ağırlıkları Kaydet"
                    </button>

                    {move || if !settings_status.get().is_empty() {
                        view! { <p class="text-secondary" style="font-size: 0.9rem;">{settings_status.get()}</p> }.into_any()
                    } else {
                        view! { <></> }.into_any()
                    }}
                </div>
            </div>
        </div>
    }
}
