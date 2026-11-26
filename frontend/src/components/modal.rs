use leptos::prelude::*;
use shared::models::{CreateActivityRequest, Habit};

#[component]
pub fn ActivityModal(
    is_open: ReadSignal<bool>,
    on_close: Callback<()>,
    habits: ReadSignal<Vec<Habit>>,
    on_submit: Callback<CreateActivityRequest>,
) -> impl IntoView {
    let (date, set_date) = signal(chrono::Local::now().format("%Y-%m-%d").to_string());
    let (selected_habit_id, set_selected_habit_id) = signal(String::new());
    let (duration, set_duration) = signal(30u32);
    let (output_amount, set_output_amount) = signal(String::new());
    let (output_unit, set_output_unit) = signal(String::new());
    let (is_completed, set_is_completed) = signal(true);
    let (personal_score, set_personal_score) = signal(5.0f64);
    let (notes, set_notes) = signal(String::new());

    // When habits load, set default selected habit
    Effect::new(move |_| {
        let list = habits.get();
        if !list.is_empty() && selected_habit_id.get().is_empty() {
            if let Some(first) = list.first() {
                if let Some(ref id) = first.id {
                    set_selected_habit_id.set(id.clone());
                    if let Some(ref unit) = first.default_unit {
                        set_output_unit.set(unit.clone());
                    }
                }
            }
        }
    });

    let on_habit_change = move |ev: web_sys::Event| {
        let val = event_target_value(&ev);
        set_selected_habit_id.set(val.clone());
        if let Some(h) = habits.get().into_iter().find(|h| h.id.as_deref() == Some(&val)) {
            if let Some(u) = h.default_unit {
                set_output_unit.set(u);
            }
        }
    };

    let handle_save = move |_| {
        let habit_id = selected_habit_id.get();
        let habit_name = habits
            .get()
            .into_iter()
            .find(|h| h.id.as_deref() == Some(&habit_id))
            .map(|h| h.name)
            .unwrap_or_else(|| "Aktivite".to_string());

        let amt = output_amount.get().trim().parse::<f64>().ok();
        let unit = if output_unit.get().trim().is_empty() {
            None
        } else {
            Some(output_unit.get().trim().to_string())
        };
        let note_text = if notes.get().trim().is_empty() {
            None
        } else {
            Some(notes.get().trim().to_string())
        };

        let req = CreateActivityRequest {
            date: date.get(),
            habit_id,
            habit_name,
            duration_minutes: duration.get(),
            output_amount: amt,
            output_unit: unit,
            is_completed: is_completed.get(),
            personal_score: Some(personal_score.get()),
            chatgpt_score: None,
            notes: note_text,
            is_sample: Some(false),
            exclude_from_analytics: Some(false),
        };

        on_submit.run(req);
    };

    view! {
        {move || if is_open.get() {
            view! {
                <div class="modal-backdrop">
                    <div class="modal-content">
                        <div class="modal-header">
                            <h3 class="card-title">"Yeni Aktivite Kaydet"</h3>
                            <button class="btn btn-secondary btn-sm" on:click=move |_| on_close.run(())>"✕"</button>
                        </div>

                        <div class="form-group">
                            <label class="form-label">"Tarih (YYYY-MM-DD)"</label>
                            <input
                                type="date"
                                class="form-input"
                                prop:value=move || date.get()
                                on:change=move |e| set_date.set(event_target_value(&e))
                            />
                        </div>

                        <div class="form-group">
                            <label class="form-label">"Alışkanlık"</label>
                            <select class="form-select" on:change=on_habit_change>
                                {move || habits.get().into_iter().map(|h| {
                                    let id = h.id.clone().unwrap_or_default();
                                    view! {
                                        <option value=id.clone() selected=move || selected_habit_id.get() == id>
                                            {h.name}
                                        </option>
                                    }
                                }).collect_view()}
                            </select>
                        </div>

                        <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 12px;">
                            <div class="form-group">
                                <label class="form-label">"Süre (Dakika)"</label>
                                <input
                                    type="number"
                                    min="0"
                                    class="form-input"
                                    prop:value=move || duration.get().to_string()
                                    on:change=move |e| set_duration.set(event_target_value(&e).parse().unwrap_or(0))
                                />
                            </div>

                            <div class="form-group">
                                <label class="form-label">"Kişisel Puan (1-5)"</label>
                                <select
                                    class="form-select"
                                    on:change=move |e| set_personal_score.set(event_target_value(&e).parse().unwrap_or(5.0))
                                >
                                    <option value="5" selected=move || personal_score.get() == 5.0>"⭐⭐⭐⭐⭐ 5 (Mükemmel)"</option>
                                    <option value="4" selected=move || personal_score.get() == 4.0>"⭐⭐⭐⭐ 4 (İyi)"</option>
                                    <option value="3" selected=move || personal_score.get() == 3.0>"⭐⭐⭐ 3 (Orta)"</option>
                                    <option value="2" selected=move || personal_score.get() == 2.0>"⭐⭐ 2 (Yetersiz)"</option>
                                    <option value="1" selected=move || personal_score.get() == 1.0>"⭐ 1 (Kötü)"</option>
                                </select>
                            </div>
                        </div>

                        <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 12px;">
                            <div class="form-group">
                                <label class="form-label">"Çıktı Miktarı (Opsiyonel)"</label>
                                <input
                                    type="number"
                                    step="any"
                                    placeholder="örn: 25"
                                    class="form-input"
                                    prop:value=move || output_amount.get()
                                    on:change=move |e| set_output_amount.set(event_target_value(&e))
                                />
                            </div>

                            <div class="form-group">
                                <label class="form-label">"Çıktı Birimi"</label>
                                <input
                                    type="text"
                                    placeholder="sayfa, ders, adet..."
                                    class="form-input"
                                    prop:value=move || output_unit.get()
                                    on:change=move |e| set_output_unit.set(event_target_value(&e))
                                />
                            </div>
                        </div>

                        <div class="form-group">
                            <label style="display: flex; align-items: center; gap: 8px; cursor: pointer; font-weight: 500;">
                                <input
                                    type="checkbox"
                                    prop:checked=move || is_completed.get()
                                    on:change=move |e| set_is_completed.set(event_target_checked(&e))
                                />
                                <span>"Bu aktivite başarıyla tamamlandı"</span>
                            </label>
                        </div>

                        <div class="form-group">
                            <label class="form-label">"Notlar"</label>
                            <textarea
                                class="form-textarea"
                                rows="3"
                                placeholder="Günün veya çalışmanın öne çıkan detayları..."
                                prop:value=move || notes.get()
                                on:change=move |e| set_notes.set(event_target_value(&e))
                            ></textarea>
                        </div>

                        <div style="display: flex; justify-content: flex-end; gap: 10px; margin-top: 20px;">
                            <button class="btn btn-secondary" on:click=move |_| on_close.run(())>"Vazgeç"</button>
                            <button class="btn btn-primary" on:click=handle_save>"Kaydet"</button>
                        </div>
                    </div>
                </div>
            }.into_any()
        } else {
            view! { <></> }.into_any()
        }}
    }
}
