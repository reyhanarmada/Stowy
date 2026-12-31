#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod chrome;
mod commands;
mod feedback;
mod icons;
mod language;
mod open_items;
mod opener;
mod panel;
mod shortcut;
mod update;
mod windows_probe;
mod windows_ui;

use commands::{AppState, ThemeChoice};
use feedback::FeedbackKind;
use language::Language;
use shortcut::{Registrar, Shortcut};
use std::path::PathBuf;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::Mutex;
use stowy_core::store::{Store, StoreError};
use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, RunEvent, WindowEvent, Wry};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use windows_ui::Screen;

pub struct GlobalShortcuts<'a>(pub &'a AppHandle);

impl Registrar for GlobalShortcuts<'_> {
    fn register(&self, value: &str) -> bool {
        self.0.global_shortcut().register(value).is_ok()
    }
    fn unregister(&self, value: &str) {
        let _ = self.0.global_shortcut().unregister(value);
    }
}

fn data_folder() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    base.join(if cfg!(debug_assertions) { "Stowy-dev" } else { "Stowy" })
}

fn open_screen(app: &AppHandle, screen: Screen) {
    let app = app.clone();
    std::thread::spawn(move || windows_ui::open(&app, screen, None, None));
}

/// Bila browser gagal dibuka, Pengaturan menampilkan versi yang perlu ditulis di laporan.
fn send_feedback(app: &AppHandle, kind: FeedbackKind) {
    if commands::open_feedback(kind).is_err() {
        open_screen(app, Screen::Settings);
    }
}

pub fn is_resuming(app: &AppHandle) -> bool {
    !app.state::<AppState>().running.lock().unwrap().is_empty()
}

pub fn is_editing(app: &AppHandle) -> bool {
    app.state::<AppState>().editing.load(SeqCst)
}

/// Keluar tidak boleh diam-diam menghentikan proses atau membuang draf.
fn quit(app: &AppHandle) {
    let language = Language::current(app);
    let message = if is_resuming(app) {
        language.pick(
            "Stowy is still opening items. The rest will be stopped, and items that are already open stay open.",
            "Stowy masih membuka item. Sisa antrean akan dihentikan, dan item yang sudah dibuka tetap terbuka.",
        )
    } else if is_editing(app) {
        language.pick(
            "You have a session that isn't saved yet. Its changes will be lost.",
            "Ada sesi yang belum disimpan. Perubahannya akan hilang.",
        )
    } else {
        return app.exit(0);
    };
    let handle = app.clone();
    app.dialog()
        .message(message)
        .title(language.pick("Quit Stowy?", "Keluar dari Stowy?"))
        .buttons(MessageDialogButtons::OkCancelCustom(
            language.pick("Quit", "Keluar").into(),
            language.pick("Cancel", "Batal").into(),
        ))
        .show(move |yes| {
            if yes {
                handle.exit(0);
            }
        });
}

pub const TRAY: &str = "tray";

pub fn tray_menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<Wry>> {
    let item = |id, en, idn| MenuItemBuilder::with_id(id, language.pick(en, idn)).build(app);
    let feedback = SubmenuBuilder::new(app, language.pick("Send feedback", "Kirim masukan"))
        .items(&[&item("bug", "Report a bug", "Laporkan bug")?, &item("idea", "Suggest an idea", "Beri saran")?])
        .build()?;
    MenuBuilder::new(app)
        .items(&[&item("panel", "Quick panel", "Panel cepat")?, &item("editor", "Save session", "Simpan sesi")?])
        .items(&[&item("sessions", "Sessions", "Sesi")?, &item("settings", "Settings", "Pengaturan")?])
        .item(&feedback)
        .separator()
        .item(&item("quit", "Quit", "Keluar")?)
        .build()
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();
    let mut store = Store::open(&data_folder().join("stowy.db"));
    let interrupted = match &mut store {
        Ok(s) => s.interrupted().unwrap_or_default(),
        Err(_) => vec![],
    };
    let stored = store.as_ref().map_err(StoreError::clone).and_then(|s| s.setting("shortcut")).unwrap_or_default();
    let theme = store.as_ref().ok().and_then(|s| s.setting("theme").ok()).flatten();
    ThemeChoice::load(theme).apply(&handle);
    app.manage(AppState {
        store: Mutex::new(store),
        candidates: Mutex::default(),
        running: Mutex::default(),
        interrupted: Mutex::new(interrupted),
        shortcut: Mutex::new(Shortcut::start(&GlobalShortcuts(&handle), stored)),
        icons: Mutex::default(),
        editing: Default::default(),
    });

    let menu = tray_menu(&handle, Language::current(&handle))?;
    TrayIconBuilder::with_id(TRAY)
        .icon(Image::from_bytes(include_bytes!("../../../assets/icons/tray.ico"))?)
        .tooltip("Stowy")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "panel" => panel::show(app),
            "editor" => open_screen(app, Screen::Editor),
            "sessions" => open_screen(app, Screen::Sessions),
            "settings" => open_screen(app, Screen::Settings),
            "bug" => send_feedback(app, FeedbackKind::Bug),
            "idea" => send_feedback(app, FeedbackKind::Idea),
            _ => quit(app),
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                panel::show(tray.app_handle());
            }
        })
        .build(app)?;
    commands::start_chrome(&handle);
    panel::create(&handle)?;
    // Ikon tray bisa tersembunyi dan shortcut bisa bentrok, jadi tunjukkan bahwa Stowy sudah berjalan.
    panel::show(&handle);
    Ok(())
}

fn main() {
    if chrome::is_bridge(std::env::args().nth(1).as_deref()) {
        return chrome::bridge();
    }
    let shortcuts = tauri_plugin_global_shortcut::Builder::new().with_handler(|app, _, event| {
        if event.state() == ShortcutState::Pressed {
            panel::toggle(app);
        }
    });
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| panel::show(app)))
        .plugin(shortcuts.build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(setup)
        .on_window_event(|window, event| match event {
            WindowEvent::Focused(false) if window.label() == panel::LABEL => panel::lost_focus(window.app_handle()),
            // Lokasinya tetap di sini, dan halaman hanya menerima gambarnya.
            WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) if window.label() == windows_ui::LABEL => {
                let (window, paths) = (window.clone(), paths.clone());
                std::thread::spawn(move || window.emit("image-dropped", paths.first().and_then(|p| icons::dropped(p))));
            }
            WindowEvent::Destroyed => {
                window.state::<AppState>().candidates.lock().unwrap().remove(window.label());
                window.state::<AppState>().editing.store(false, SeqCst);
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::search,
            commands::list_workspaces,
            commands::get_workspace,
            commands::pick_items,
            commands::scan_open,
            commands::commit_workspace,
            commands::resume,
            commands::cancel_resume,
            commands::relink,
            commands::set_favorite,
            commands::set_archived,
            commands::delete_workspace,
            commands::get_interrupted,
            commands::get_shortcut,
            commands::set_shortcut,
            commands::get_chrome,
            commands::set_chrome,
            commands::get_language,
            commands::set_language,
            commands::get_theme,
            commands::set_theme,
            commands::get_app_info,
            commands::open_feedback,
            commands::open_releases,
            commands::install_update,
            commands::open_window,
            commands::customize_workspace,
            commands::set_editing,
            commands::hide_panel,
            commands::page_ready,
        ])
        .build(tauri::generate_context!())
        .expect("Stowy failed to start")
        .run(|_, event| {
            // Menutup semua jendela mengembalikan Stowy ke tray.
            if let RunEvent::ExitRequested { api, code: None, .. } = event {
                api.prevent_exit();
            }
        });
}
