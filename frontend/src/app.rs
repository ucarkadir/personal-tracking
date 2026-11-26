use crate::{
    api,
    components::{
        header::Header,
        sidebar::{ActiveTab, Sidebar},
    },
    pages::{
        daily_log::DailyLog, dashboard::Dashboard, history::History, login::Login,
        monthly_matrix::MonthlyMatrix, settings::Settings,
    },
};
use leptos::prelude::*;
use shared::models::Habit;

#[component]
pub fn App() -> impl IntoView {
    let (is_logged_in, set_is_logged_in) = signal(api::get_token().is_some());
    let (active_tab, set_active_tab) = signal(ActiveTab::Dashboard);
    let (dark_mode, set_dark_mode) = signal(false);
    let (server_sleeping, set_server_sleeping) = signal(false);
    let (refresh_trigger, set_refresh_trigger) = signal(0u32);
    let (habits, set_habits) = signal(Vec::<Habit>::new());

    let trigger_refresh = Callback::new(move |_| {
        set_refresh_trigger.update(|n| *n += 1);
    });

    // Check server health on app start
    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            match api::check_health().await {
                Ok(true) => set_server_sleeping.set(false),
                _ => {
                    set_server_sleeping.set(true);
                    gloo_timers::future::TimeoutFuture::new(5000).await;
                    if let Ok(true) = api::check_health().await {
                        set_server_sleeping.set(false);
                    }
                }
            }
        });
    });

    // Fetch habits whenever login state or refresh trigger changes
    Effect::new(move |_| {
        let logged = is_logged_in.get();
        let _ = refresh_trigger.get();
        if logged {
            leptos::task::spawn_local(async move {
                if let Ok(list) = api::get_habits().await {
                    set_habits.set(list);
                }
            });
        } else {
            set_habits.set(Vec::new());
        }
    });

    let on_logout = Callback::new(move |_| {
        api::remove_token();
        set_is_logged_in.set(false);
    });

    let on_login_success = Callback::new(move |_| {
        set_is_logged_in.set(true);
        trigger_refresh.run(());
    });

    view! {
        <div>
            {move || if !is_logged_in.get() {
                view! {
                    <Login on_login_success=on_login_success />
                }.into_any()
            } else {
                let tab_title = match active_tab.get() {
                    ActiveTab::Dashboard => "Dashboard & Günlük İlerleme",
                    ActiveTab::DailyLog => "Günlük Alışkanlık Kayıt Tablosu",
                    ActiveTab::MonthlyMatrix => "Aylık Devamlılık Matrisi",
                    ActiveTab::History => "Aktivite Geçmişi & Analiz",
                    ActiveTab::Settings => "Ayarlar & Alışkanlık Yönetimi",
                };

                let tab_subtitle = match active_tab.get() {
                    ActiveTab::Dashboard => "Bugünkü hedefleriniz, devamlılık serileriniz ve genel durumunuz",
                    ActiveTab::DailyLog => "Son 7 günün aktivite ve süre matrisi",
                    ActiveTab::MonthlyMatrix => "Ayın 1'inden 31'ine alışkanlık başarı haritası",
                    ActiveTab::History => "GitHub stili yıllık katkı haritası ve detaylı kayıt listesi",
                    ActiveTab::Settings => "Alışkanlık tanımları ve hibrit puanlama katsayıları",
                };

                let current_page = match active_tab.get() {
                    ActiveTab::Dashboard => view! {
                        <Dashboard
                            habits=habits
                            refresh_trigger=refresh_trigger
                            trigger_refresh=trigger_refresh
                        />
                    }.into_any(),
                    ActiveTab::DailyLog => view! {
                        <DailyLog
                            habits=habits
                            refresh_trigger=refresh_trigger
                            trigger_refresh=trigger_refresh
                        />
                    }.into_any(),
                    ActiveTab::MonthlyMatrix => view! {
                        <MonthlyMatrix
                            habits=habits
                            refresh_trigger=refresh_trigger
                        />
                    }.into_any(),
                    ActiveTab::History => view! {
                        <History
                            refresh_trigger=refresh_trigger
                            trigger_refresh=trigger_refresh
                        />
                    }.into_any(),
                    ActiveTab::Settings => view! {
                        <Settings
                            habits=habits
                            refresh_trigger=refresh_trigger
                            trigger_refresh=trigger_refresh
                        />
                    }.into_any(),
                };

                view! {
                    <div class="app-container">
                        <Sidebar
                            active_tab=active_tab
                            set_active_tab=set_active_tab
                            on_logout=on_logout
                        />
                        <main class="main-content">
                            <Header
                                title=tab_title
                                subtitle=tab_subtitle
                                server_sleeping=server_sleeping
                                dark_mode=dark_mode
                                set_dark_mode=set_dark_mode
                            />
                            {current_page}
                        </main>
                    </div>
                }.into_any()
            }}
        </div>
    }
}
