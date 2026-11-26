use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Dashboard,
    DailyLog,
    MonthlyMatrix,
    History,
    Settings,
}

#[component]
pub fn Sidebar(
    active_tab: ReadSignal<ActiveTab>,
    set_active_tab: WriteSignal<ActiveTab>,
    on_logout: Callback<()>,
) -> impl IntoView {
    view! {
        <aside class="sidebar">
            <div class="sidebar-header">
                <div class="sidebar-logo">"AG"</div>
                <div>
                    <h1 class="sidebar-title">"Habits"</h1>
                </div>
            </div>

            <nav class="sidebar-nav">
                <button
                    class=move || if active_tab.get() == ActiveTab::Dashboard { "nav-item active" } else { "nav-item" }
                    on:click=move |_| set_active_tab.set(ActiveTab::Dashboard)
                >
                    <span>"📊"</span>
                    <span class="nav-text">"Dashboard"</span>
                </button>

                <button
                    class=move || if active_tab.get() == ActiveTab::DailyLog { "nav-item active" } else { "nav-item" }
                    on:click=move |_| set_active_tab.set(ActiveTab::DailyLog)
                >
                    <span>"📝"</span>
                    <span class="nav-text">"Günlük Kayıt"</span>
                </button>

                <button
                    class=move || if active_tab.get() == ActiveTab::MonthlyMatrix { "nav-item active" } else { "nav-item" }
                    on:click=move |_| set_active_tab.set(ActiveTab::MonthlyMatrix)
                >
                    <span>"📅"</span>
                    <span class="nav-text">"Aylık Matris"</span>
                </button>

                <button
                    class=move || if active_tab.get() == ActiveTab::History { "nav-item active" } else { "nav-item" }
                    on:click=move |_| set_active_tab.set(ActiveTab::History)
                >
                    <span>"🕒"</span>
                    <span class="nav-text">"Aktivite Geçmişi"</span>
                </button>
            </nav>

            <div class="sidebar-footer">
                <button
                    class=move || if active_tab.get() == ActiveTab::Settings { "nav-item active" } else { "nav-item" }
                    on:click=move |_| set_active_tab.set(ActiveTab::Settings)
                >
                    <span>"⚙️"</span>
                    <span class="nav-text">"Ayarlar"</span>
                </button>

                <button
                    class="nav-item text-danger"
                    on:click=move |_| on_logout.run(())
                >
                    <span>"🚪"</span>
                    <span class="nav-text">"Çıkış Yap"</span>
                </button>
            </div>
        </aside>
    }
}
