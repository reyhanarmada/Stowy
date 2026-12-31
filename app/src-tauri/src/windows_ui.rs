//! Jendela utama. Semua layar selain panel cepat ada di dalamnya.
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use uuid::Uuid;

pub const LABEL: &str = "main";

#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum Screen {
    Sessions,
    Editor,
    Settings,
    Result,
}

#[derive(Serialize, Clone)]
struct Route {
    screen: Screen,
    workspace: Option<Uuid>,
    operation: Option<Uuid>,
}

/// Panggil dari luar loop utama. Di Windows, membuat jendela dari penangan peristiwa bisa mengunci aplikasi.
pub fn open(app: &AppHandle, screen: Screen, workspace: Option<Uuid>, operation: Option<Uuid>) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        // Halamannya yang berpindah, supaya draf yang belum disimpan bisa ditanyakan dulu.
        window.emit("navigate", Route { screen, workspace, operation })?;
        window.unminimize()?;
        return window.set_focus();
    }
    let name = serde_json::to_string(&screen)?;
    let mut url = format!("index.html#screen={}", name.trim_matches('"'));
    for (key, id) in [("workspace", workspace), ("operation", operation)] {
        if let Some(id) = id {
            url += &format!("&{key}={id}");
        }
    }
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(url.into()))
        .title("Stowy")
        .inner_size(1100.0, 720.0)
        .min_inner_size(360.0, 320.0)
        // Tombol jendela digambar halaman, lihat WindowButtons.tsx.
        .decorations(false)
        .shadow(true)
        .prevent_overflow()
        .center()
        .focused(false)
        .visible(false)
        .build()?;
    crate::panel::disable_browser_keys(&window);
    Ok(())
}
