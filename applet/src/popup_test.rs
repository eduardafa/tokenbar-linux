use cosmic::iced::advanced::{layout::Limits, renderer::Headless, widget::Tree};
use cosmic::iced::{Pixels, Size};
use cosmic::Application;
use serde_json::json;

use super::*;

const LIBCOSMIC_POPUP_MAX_HEIGHT: f32 = 1000.0;

fn model(name: &str) -> serde_json::Value {
    json!({
        "name": name, "cost": 888.88, "tokens": 888_800_000_u64, "input": 888_800, "output": 888_800,
        "cache_read": 888_800_000_u64, "cache_write": 888_800,
    })
}

fn claude(models: &[&str]) -> Provider {
    let rows: Vec<_> = models.iter().map(|m| model(m)).collect();
    let daily: Vec<_> = (1..=30)
        .map(|d| json!({"date": format!("2026-11-{d:02}"), "cost": d, "tokens": d * 1_000_000, "models": rows}))
        .collect();
    let resets_at = chrono::Utc::now() + chrono::Duration::hours(3);
    serde_json::from_value(json!({
        "id": "claude", "name": "Claude", "account": "you@example.com", "plan": "Max 5x",
        "updated_at": chrono::Utc::now(),
        "dashboard_url": "https://claude.ai/settings/usage",
        "status": {"indicator": "none", "url": "https://status.claude.com"},
        "windows": [
            {"key": "session", "label": "Session", "used_percent": 38.0, "resets_at": resets_at, "window_seconds": 18_000},
            {"key": "weekly", "label": "Weekly", "used_percent": 22.0, "resets_at": resets_at, "window_seconds": 604_800},
        ],
        "cost": {
            "today_cost": 30.0, "today_tokens": 30_000_000, "month_cost": 465.0, "month_tokens": 465_000_000,
            "daily": daily, "models": rows,
        },
    }))
    .unwrap()
}

fn codex() -> Provider {
    serde_json::from_value(json!({"id": "codex", "name": "Codex", "windows": []})).unwrap()
}

fn popup_height(providers: Vec<Provider>) -> f32 {
    let (mut app, _) = Applet::init(Core::default(), None);
    app.loading = false;
    app.providers = providers;

    let renderer = cosmic::iced::futures::executor::block_on(<cosmic::Renderer as Headless>::new(
        cosmic::font::default(),
        Pixels(14.0),
        Some("tiny-skia"),
    ))
    .unwrap();
    let mut popup = app.popup_view();
    let mut tree = Tree::new(popup.as_widget());
    let limits = Limits::new(Size::ZERO, Size::new(WIDTH, f32::INFINITY));
    popup.as_widget_mut().layout(&mut tree, &renderer, &limits).size().height
}

const MODELS: [&str; 4] = ["Opus 5.5", "Sonnet 5.5", "Haiku 5.5", "Fable 5.2"];

#[test]
fn busy_day_fits_without_clipping() {
    let height = popup_height(vec![claude(&MODELS)]);
    assert!(height <= LIBCOSMIC_POPUP_MAX_HEIGHT, "popup is {height} px tall");
}

#[test]
fn second_provider_does_not_change_the_popup() {
    let alone = popup_height(vec![claude(&MODELS)]);
    let with_codex = popup_height(vec![claude(&MODELS), codex()]);
    assert_eq!(alone, with_codex);
}
