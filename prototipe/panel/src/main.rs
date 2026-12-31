//! Prototipe panel cepat Stowy untuk mengukur waktu muncul dan memori.
//! Tanpa argumen: jalan di tray dan dibuka dengan Ctrl+Alt+Space.
//! Ukur: --mode hangat|tidur|ulang [--solid] --uji N --hasil berkas.json --data folder
#![windows_subsystem = "windows"]

use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::menu::{Menu, MenuItem};
use tauri::window::{Color, Effect, EffectsBuilder};
use tauri::{AppHandle, Manager, RunEvent, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::TrySuspendCompletedHandler;
use windows::core::Interface;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

const PINTASAN: &str = "ctrl+alt+space";
/// Jarang dipakai aplikasi lain, supaya pengukuran tidak bergantung pada bentrokan pintasan awal.
const PINTASAN_UJI: &str = "ctrl+alt+f12";

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// Jendela disembunyikan, WebView tetap aktif.
    Hangat,
    /// Jendela disembunyikan, WebView ditidurkan dan diminta menghemat memori.
    Tidur,
    /// Jendela dihancurkan saat ditutup dan dibuat lagi saat dibuka.
    Ulang,
}

struct Opsi {
    mode: Mode,
    solid: bool,
    data: Option<String>,
}

struct Siap {
    saat: Instant,
    awal: bool,
    fokus: bool,
}

static LAPOR: OnceLock<Mutex<mpsc::Sender<Siap>>> = OnceLock::new();

fn arg(nama: &str) -> Option<String> {
    let mut a = std::env::args().skip_while(|x| x != nama);
    a.next()?;
    a.next()
}

#[tauri::command]
fn siap(awal: bool, fokus: bool) {
    let saat = Instant::now();
    if let Some(tx) = LAPOR.get() {
        let _ = tx.lock().unwrap().send(Siap { saat, awal, fokus });
    }
}

#[tauri::command]
async fn tutup(app: AppHandle) {
    sembunyikan(&app);
}

fn buat(app: &AppHandle, tampil: bool) -> tauri::Result<WebviewWindow> {
    let o = app.state::<Opsi>();
    let url = if o.solid { "index.html#solid" } else { "index.html" };
    let mut b = WebviewWindowBuilder::new(app, "panel", WebviewUrl::App(url.into()))
        .title("Stowy")
        .inner_size(560.0, 590.0)
        .center()
        .resizable(false)
        .decorations(false)
        .shadow(true)
        .skip_taskbar(true)
        .always_on_top(true)
        .visible(tampil)
        .focused(tampil);
    if !o.solid {
        let kaca = EffectsBuilder::new().effect(Effect::Acrylic).color(Color(248, 245, 244, 230));
        b = b.transparent(true).effects(kaca.build());
    }
    if let Some(d) = &o.data {
        b = b.data_directory(d.into());
    }
    b.build()
}

/// Menidurkan atau membangunkan WebView. Bangun terjadi sebelum jendela ditampilkan.
fn atur_webview(w: &WebviewWindow, aktif: bool) {
    let _ = w.with_webview(move |v| unsafe {
        let c = v.controller();
        let atur = || -> windows::core::Result<()> {
            let inti = c.CoreWebView2()?;
            let hemat: ICoreWebView2_19 = inti.cast()?;
            if aktif {
                hemat.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL)?;
                return c.SetIsVisible(true);
            }
            c.SetIsVisible(false)?;
            hemat.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW)?;
            inti.cast::<ICoreWebView2_3>()?
                .TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(()))))
        };
        if let Err(e) = atur() {
            eprintln!("atur_webview: {e}");
        }
    });
}

fn tampilkan(app: &AppHandle) {
    match app.get_webview_window("panel") {
        Some(w) => {
            if app.state::<Opsi>().mode == Mode::Tidur {
                atur_webview(&w, true);
            }
            let _ = w.show();
            let _ = w.set_focus();
        }
        // Di Windows, membuat jendela langsung dari penangan peristiwa bisa mengunci loop utama.
        None => {
            let app = app.clone();
            std::thread::spawn(move || buat(&app, true).map(|w| w.set_focus()));
        }
    }
}

fn sembunyikan(app: &AppHandle) {
    let Some(w) = app.get_webview_window("panel") else { return };
    match app.state::<Opsi>().mode {
        Mode::Ulang => drop(w.destroy()),
        Mode::Hangat => drop(w.hide()),
        Mode::Tidur => {
            let _ = w.hide();
            atur_webview(&w, false);
        }
    }
}

/// Menekan PINTASAN_UJI sungguhan, jadi jalur RegisterHotKey ikut terukur.
fn tekan_pintasan() {
    let k = |vk, lepas| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: if lepas { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                ..Default::default()
            },
        },
    };
    let urut = [(VK_CONTROL, false), (VK_MENU, false), (VK_F12, false), (VK_F12, true), (VK_MENU, true), (VK_CONTROL, true)];
    let input = urut.map(|(v, l)| k(v, l));
    unsafe { SendInput(&input, std::mem::size_of::<INPUT>() as i32) };
}

fn uji(app: AppHandle, rx: mpsc::Receiver<Siap>, mulai: Instant, n: usize, jeda: Duration, hasil: String) {
    let batas = Duration::from_secs(5);
    let ms = |d: Duration| (d.as_secs_f64() * 10_000.0).round() / 10.0;
    let dingin = rx.recv_timeout(Duration::from_secs(20)).ok().map(|s| ms(s.saat - mulai));
    std::thread::sleep(Duration::from_millis(800));
    sembunyikan(&app);
    std::thread::sleep(Duration::from_millis(1500));

    let (mut waktu, mut gagal) = (vec![], 0);
    for _ in 0..n {
        while rx.try_recv().is_ok() {}
        let t0 = Instant::now();
        tekan_pintasan();
        let mut dapat = None;
        while let Ok(s) = rx.recv_timeout(batas.saturating_sub(t0.elapsed())) {
            if s.fokus && (!s.awal || app.state::<Opsi>().mode == Mode::Ulang) {
                dapat = Some(s.saat - t0);
                break;
            }
        }
        let depan = app
            .get_webview_window("panel")
            .and_then(|w| w.hwnd().ok())
            .is_some_and(|h| h.0 == unsafe { GetForegroundWindow() }.0);
        match dapat {
            Some(d) if depan => waktu.push(ms(d)),
            _ => gagal += 1,
        }
        std::thread::sleep(Duration::from_millis(120));
        sembunyikan(&app);
        std::thread::sleep(jeda);
    }
    let j = serde_json::json!({ "dingin_ms": dingin, "waktu_ms": waktu, "gagal": gagal });
    std::fs::write(hasil, j.to_string()).expect("hasil tidak bisa ditulis");
    if n > 0 {
        app.exit(0);
    }
}

fn main() {
    let mulai = Instant::now();
    let opsi = Opsi {
        mode: match arg("--mode").as_deref() {
            Some("tidur") => Mode::Tidur,
            Some("ulang") => Mode::Ulang,
            _ => Mode::Hangat,
        },
        solid: std::env::args().any(|a| a == "--solid"),
        data: arg("--data"),
    };
    let n: Option<usize> = arg("--uji").map(|x| x.parse().expect("--uji butuh angka"));
    let jeda = Duration::from_millis(arg("--jeda").map_or(600, |x| x.parse().expect("--jeda butuh angka")));

    let app = tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, e| {
                    if e.state() == ShortcutState::Pressed {
                        tampilkan(app);
                    }
                })
                .build(),
        )
        .manage(opsi)
        .invoke_handler(tauri::generate_handler![siap, tutup])
        .setup(move |app| {
            let h = app.handle().clone();
            // Uji memori (--uji 0) menjalankan beberapa salinan sekaligus, jadi tanpa pintasan.
            let mut keterangan = "Stowy (prototipe)".to_string();
            match n {
                Some(0) => {}
                Some(_) => app.global_shortcut().register(PINTASAN_UJI)?,
                None => {
                    if app.global_shortcut().register(PINTASAN).is_err() {
                        keterangan = format!("Stowy: {PINTASAN} dipakai aplikasi lain, buka dari menu ini");
                    }
                }
            }
            let buka = MenuItem::with_id(app, "buka", "Panel cepat", true, None::<&str>)?;
            let keluar = MenuItem::with_id(app, "keluar", "Keluar", true, None::<&str>)?;
            tauri::tray::TrayIconBuilder::new()
                .icon(app.default_window_icon().expect("ikon ada di konfigurasi").clone())
                .tooltip(keterangan)
                .menu(&Menu::with_items(app, &[&buka, &keluar])?)
                .on_menu_event(|app, e| if e.id() == "buka" { tampilkan(app) } else { app.exit(0) })
                .build(app)?;
            if let Some(n) = n {
                let (tx, rx) = mpsc::channel();
                let _ = LAPOR.set(Mutex::new(tx));
                buat(&h, true)?;
                let hasil = arg("--hasil").expect("--uji butuh --hasil");
                std::thread::spawn(move || uji(h, rx, mulai, n, jeda, hasil));
            } else if h.state::<Opsi>().mode != Mode::Ulang {
                let w = buat(&h, false)?;
                if h.state::<Opsi>().mode == Mode::Tidur {
                    atur_webview(&w, false);
                }
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Tauri gagal dimulai");

    app.run(|_, e| {
        // Menghancurkan panel tidak boleh menutup aplikasi di tray.
        if let RunEvent::ExitRequested { api, code: None, .. } = e {
            api.prevent_exit();
        }
    });
}
