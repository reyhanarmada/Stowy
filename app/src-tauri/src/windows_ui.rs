//! Jendela biasa selain panel cepat.
use crate::commands::AppState;
use crate::language::Language;
use crate::panel;
use serde::Deserialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use uuid::Uuid;

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum Screen {
    Editor,
    Collection,
    Settings,
    Result,
}

pub fn title(label: &str, language: Language) -> &'static str {
    match label.split_once('-').map_or((label, false), |(name, _)| (name, true)) {
        ("editor", true) => language.pick("Update workspace", "Perbarui ruang kerja"),
        ("editor", false) => language.pick("Save session", "Simpan sesi"),
        ("collection", _) => language.pick("Stowy Collection", "Koleksi Stowy"),
        ("settings", _) => language.pick("Stowy Settings", "Pengaturan Stowy"),
        ("result", _) => language.pick("Resume results", "Hasil melanjutkan"),
        _ => "Stowy",
    }
}

/// Panggil dari luar loop utama. Di Windows, membuat jendela dari penangan peristiwa bisa mengunci aplikasi.
pub fn open(
    app: &AppHandle,
    screen: Screen,
    workspace: Option<Uuid>,
    operation: Option<Uuid>,
    from: Option<&str>,
) -> tauri::Result<()> {
    let (name, width, height) = match screen {
        Screen::Editor => ("editor", 700.0, 756.0),
        Screen::Collection => ("collection", 1040.0, 756.0),
        Screen::Settings => ("settings", 640.0, 756.0),
        Screen::Result => ("result", 560.0, 716.0),
    };
    let mut label = name.to_string();
    let mut url = format!("index.html#screen={name}");
    for (key, id) in [("workspace", workspace), ("operation", operation)] {
        if let Some(id) = id {
            url += &format!("&{key}={id}");
            label += &format!("-{id}");
        }
    }
    let state = app.state::<AppState>();
    match from {
        Some(from) => state.origins.lock().unwrap().insert(label.clone(), from.into()),
        None => state.origins.lock().unwrap().remove(&label),
    };
    if let Some(open) = app.get_webview_window(&label) {
        return focus(&open);
    }
    let title = title(&label, Language::current(app));
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App(url.into()))
        .title(title)
        .inner_size(width, height)
        .min_inner_size(360.0, 320.0)
        // Bilah judul digambar halaman, lihat TitleBar.tsx.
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

fn focus(window: &WebviewWindow) -> tauri::Result<()> {
    window.unminimize()?;
    window.set_focus()
}

/// Menutup jendela ini dan menampilkan layar asalnya. Bila asalnya sudah ditutup, panel cepat yang muncul.
pub fn back(window: &WebviewWindow) -> tauri::Result<()> {
    let app = window.app_handle();
    let from = app.state::<AppState>().origins.lock().unwrap().get(window.label()).cloned();
    match from.filter(|from| from != panel::LABEL).and_then(|from| app.get_webview_window(&from)) {
        Some(origin) => focus(&origin)?,
        None => panel::show(app),
    }
    window.destroy()
}
