use crate::api;
use leptos::prelude::*;
use shared::models::LoginRequest;

#[component]
pub fn Login(
    on_login_success: Callback<()>,
) -> impl IntoView {
    let (username, set_username) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (error_msg, set_error_msg) = signal(String::new());
    let (is_loading, set_is_loading) = signal(false);

    let handle_login = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let u = username.get().trim().to_string();
        let p = password.get();

        if u.is_empty() || p.is_empty() {
            set_error_msg.set("Kullanıcı adı ve parola zorunludur.".to_string());
            return;
        }

        set_is_loading.set(true);
        set_error_msg.set(String::new());

        leptos::task::spawn_local(async move {
            let req = LoginRequest {
                username: u,
                password: p,
            };
            match api::login(&req).await {
                Ok(_) => {
                    set_is_loading.set(false);
                    on_login_success.run(());
                }
                Err(err) => {
                    set_is_loading.set(false);
                    set_error_msg.set(err);
                }
            }
        });
    };

    view! {
        <div style="min-height: 100vh; display: flex; align-items: center; justify-content: center; background-color: var(--bg-primary); padding: 20px;">
            <div class="card" style="width: 100%; max-width: 420px; box-shadow: var(--card-shadow-hover);">
                <div style="text-align: center; margin-bottom: 28px;">
                    <div style="width: 52px; height: 52px; border-radius: var(--radius-md); background: linear-gradient(135deg, var(--primary), #818CF8); color: white; display: flex; align-items: center; justify-content: center; font-size: 1.5rem; font-weight: 800; margin: 0 auto 16px;">
                        "AG"
                    </div>
                    <h2 class="page-title" style="font-size: 1.4rem;">"Kişisel Takip Uygulaması"</h2>
                    <p class="page-subtitle">"Lütfen devam etmek için oturum açın"</p>
                </div>

                {move || if !error_msg.get().is_empty() {
                    view! {
                        <div style="padding: 10px 14px; background-color: var(--danger-light); color: var(--danger); border-radius: var(--radius-sm); font-size: 0.85rem; margin-bottom: 16px;">
                            {error_msg.get()}
                        </div>
                    }.into_any()
                } else {
                    view! { <></> }.into_any()
                }}

                <form on:submit=handle_login>
                    <div class="form-group">
                        <label class="form-label">"Kullanıcı Adı"</label>
                        <input
                            type="text"
                            required
                            class="form-input"
                            prop:value=move || username.get()
                            on:input=move |e| set_username.set(event_target_value(&e))
                        />
                    </div>

                    <div class="form-group" style="margin-bottom: 24px;">
                        <label class="form-label">"Parola"</label>
                        <input
                            type="password"
                            required
                            class="form-input"
                            prop:value=move || password.get()
                            on:input=move |e| set_password.set(event_target_value(&e))
                        />
                    </div>

                    <button
                        type="submit"
                        class="btn btn-primary"
                        style="width: 100%; padding: 12px; font-size: 1rem;"
                        disabled=move || is_loading.get()
                    >
                        {move || if is_loading.get() { "Giriş yapılıyor..." } else { "Giriş Yap" }}
                    </button>
                </form>
            </div>
        </div>
    }
}
