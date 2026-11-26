use leptos::prelude::*;

#[component]
pub fn ProgressRing(
    percentage: ReadSignal<f64>,
    #[prop(default = 72.0)] size: f64,
    #[prop(default = 8.0)] stroke: f64,
) -> impl IntoView {
    let radius = (size - stroke) / 2.0;
    let circumference = 2.0 * std::f64::consts::PI * radius;

    let stroke_dashoffset = move || {
        let p = percentage.get().clamp(0.0, 100.0);
        circumference - (p / 100.0) * circumference
    };

    view! {
        <div style=format!("width: {}px; height: {}px; position: relative; display: flex; align-items: center; justify-content: center;", size, size)>
            <svg width=size.to_string() height=size.to_string() style="transform: rotate(-90deg);">
                <circle
                    cx=(size / 2.0).to_string()
                    cy=(size / 2.0).to_string()
                    r=radius.to_string()
                    stroke="var(--bg-surface-secondary)"
                    stroke-width=stroke.to_string()
                    fill="transparent"
                />
                <circle
                    cx=(size / 2.0).to_string()
                    cy=(size / 2.0).to_string()
                    r=radius.to_string()
                    stroke="var(--primary)"
                    stroke-width=stroke.to_string()
                    stroke-dasharray=circumference.to_string()
                    stroke-dashoffset=move || stroke_dashoffset().to_string()
                    stroke-linecap="round"
                    fill="transparent"
                    style="transition: stroke-dashoffset 0.5s ease;"
                />
            </svg>
            <span style="position: absolute; font-size: 0.95rem; font-weight: 700;">
                {move || format!("{:.0}%", percentage.get())}
            </span>
        </div>
    }
}
