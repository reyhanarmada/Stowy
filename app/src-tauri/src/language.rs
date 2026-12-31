//! Bahasa untuk teks milik Windows: menu tray, judul jendela, dan dialog. Teks halaman ada di app/src/i18n.ts.
use crate::commands::AppState;
use crate::{tray_menu, windows_ui, TRAY};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Serialize, Deserialize, Clone, Copy, Default, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    #[default]
    En,
    Id,
}

impl Language {
    pub fn load(stored: Option<String>) -> Self {
        stored.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }
    /// Data yang tidak terbaca tidak boleh menahan menu atau jendela, jadi pakai bahasa bawaan.
    pub fn current(app: &AppHandle) -> Self {
        let state = app.state::<AppState>();
        let store = state.store.lock().unwrap();
        Self::load(store.as_ref().ok().and_then(|s| s.setting("language").ok()).flatten())
    }
    pub fn pick(self, en: &'static str, id: &'static str) -> &'static str {
        match self {
            Self::En => en,
            Self::Id => id,
        }
    }
    /// Mengganti menu, judul, dan isi jendela yang sedang terbuka.
    pub fn apply(self, app: &AppHandle) -> tauri::Result<()> {
        if let Some(tray) = app.tray_by_id(TRAY) {
            tray.set_menu(Some(tray_menu(app, self)?))?;
        }
        for (label, window) in app.webview_windows() {
            window.set_title(windows_ui::title(&label, self))?;
        }
        app.emit("language", self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_unless_indonesian_was_chosen() {
        assert_eq!(Language::load(None), Language::En);
        assert_eq!(Language::load(Some("\"fr\"".into())), Language::En);
        let stored = serde_json::to_string(&Language::Id).unwrap();
        assert_eq!(stored, "\"id\"");
        assert_eq!(Language::load(Some(stored)), Language::Id);
    }

    #[test]
    fn titles_follow_the_window_label() {
        let title = |label| windows_ui::title(label, Language::En);
        assert_eq!(title("editor"), "Save session");
        assert_eq!(title("editor-5f0c"), "Update workspace");
        assert_eq!(title("result-5f0c-77aa"), "Resume results");
        assert_eq!(title("panel"), "Stowy");
        assert_eq!(windows_ui::title("settings", Language::Id), "Pengaturan Stowy");
    }
}
