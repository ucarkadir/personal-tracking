use leptos::prelude::*;
use web_sys::window;

#[component]
pub fn Header(
    title: &'static str,
    subtitle: &'static str,
    server_sleeping: ReadSignal<bool>,
    dark_mode: ReadSignal<bool>,
    set_dark_mode: WriteSignal<bool>,
) -> impl IntoView {
    let toggle_theme = move |_| {
        let new_val = !dark_mode.get();
        set_dark_mode.set(new_val);
        if let Some(doc) = window().and_then(|w| w.document()) {
            if let Some(body) = doc.body() {
                if new_val {
                    let _ = body.class_list().add_1("dark");
                } else {
                    let _ = body.class_list().remove_1("dark");
                }
            }
        }
    };

    view! {
        <header>
            {move || if server_sleeping.get() {
                view! {
                    <div class="cold-start-banner">
                        <span>"⚡"</span>
                        <span>"Render Free sunucusu uykudan uyanıyor, ilk yanıt ~30 saniye sürebilir..."</span>
                    </div>
                }.into_any()
            } else {
                view! { <></> }.into_any()
            }}

            <div class="top-header">
                <div>
                    <h2 class="page-title">{title}</h2>
                    <p class="page-subtitle">{subtitle}</p>
                </div>

                <div class="header-actions">
                    <button class="btn btn-secondary btn-sm" on:click=toggle_theme>
                        {move || if dark_mode.get() { "☀️ Açık Tema" } else { "🌙 Koyu Tema" }}
                    </button>
                </div>
            </div>
        </header>
    }
}
