//! Panel cepat. WebView ditidurkan saat panel tertutup supaya memori diam tetap rendah.
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use tauri::window::{Effect, EffectsBuilder};
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::TrySuspendCompletedHandler;
use windows::core::Interface;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

pub const LABEL: &str = "panel";
const WIDTH: f64 = 560.0;
const HEIGHT: f64 = 620.0;

static READY: AtomicBool = AtomicBool::new(false);
static WANTED: AtomicBool = AtomicBool::new(false);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html#screen=panel".into()))
        .title("Stowy")
        .inner_size(WIDTH, HEIGHT)
        .resizable(false)
        .decorations(false)
        .shadow(true)
        .skip_taskbar(true)
        .always_on_top(true)
        .visible(false)
        .focused(false)
        .transparent(true)
        .effects(EffectsBuilder::new().effect(Effect::Acrylic).build())
        .build()?;
    disable_browser_keys(&window);
    Ok(())
}

/// Halaman panel sudah tergambar. Bisa terpanggil lagi bila halaman dimuat ulang saat panel terlihat.
pub fn ready(app: &AppHandle) {
    READY.store(true, SeqCst);
    if WANTED.swap(false, SeqCst) {
        show(app);
    } else if let Some(window) = app.get_webview_window(LABEL).filter(|w| !w.is_visible().unwrap_or(false)) {
        set_awake(&window, false);
    }
}

pub fn show(app: &AppHandle) {
    if !READY.load(SeqCst) {
        return WANTED.store(true, SeqCst);
    }
    let Some(window) = app.get_webview_window(LABEL) else { return };
    set_awake(&window, true);
    let _ = place(&window);
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn toggle(app: &AppHandle) {
    let visible = app.get_webview_window(LABEL).is_some_and(|w| w.is_visible().unwrap_or(false));
    if visible {
        hide(app)
    } else {
        show(app)
    }
}

pub fn hide(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else { return };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        set_awake(&window, false);
    }
}

/// Kejadian ini juga datang saat fokus pindah ke WebView di dalam panel, jadi periksa jendela yang aktif.
/// Di thread lain, karena kejadian ini bisa datang di tengah pembuatan jendela baru dan mengunci loop utama.
pub fn lost_focus(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let own = app.get_webview_window(LABEL).and_then(|w| w.hwnd().ok());
        if own.is_none_or(|own| own.0 != unsafe { GetForegroundWindow() }.0) {
            hide(&app);
        }
    });
}

/// Di monitor tempat kursor berada, sedikit di atas pusat.
fn place(window: &WebviewWindow) -> tauri::Result<()> {
    let cursor = window.cursor_position()?;
    let monitor = match window.monitor_from_point(cursor.x, cursor.y)? {
        Some(m) => m,
        None => match window.primary_monitor()? {
            Some(m) => m,
            None => return window.center(),
        },
    };
    let (scale, area) = (monitor.scale_factor(), monitor.work_area());
    let height = HEIGHT.min(f64::from(area.size.height) / scale - 32.0);
    let x = f64::from(area.position.x) + (f64::from(area.size.width) - WIDTH * scale) / 2.0;
    let y = f64::from(area.position.y) + (f64::from(area.size.height) - height * scale) * 0.4;
    window.set_position(PhysicalPosition::new(x, y))?;
    window.set_size(LogicalSize::new(WIDTH, height))
}

fn set_awake(window: &WebviewWindow, awake: bool) {
    let _ = window.with_webview(move |view| unsafe {
        let controller = view.controller();
        let apply = || -> windows::core::Result<()> {
            let core = controller.CoreWebView2()?;
            let memory: ICoreWebView2_19 = core.cast()?;
            if awake {
                memory.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL)?;
                return controller.SetIsVisible(true);
            }
            controller.SetIsVisible(false)?;
            memory.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW)?;
            core.cast::<ICoreWebView2_3>()?.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(()))))
        };
        // Versi WebView2 lama tidak punya fitur ini. Panel tetap berfungsi, hanya memakai memori lebih banyak.
        let _ = apply();
    });
}

/// Mematikan F5, Ctrl+P, dan sejenisnya, yang tidak bermakna di aplikasi desktop.
pub fn disable_browser_keys(window: &WebviewWindow) {
    if cfg!(debug_assertions) {
        return;
    }
    let _ = window.with_webview(|view| unsafe {
        let apply = || -> windows::core::Result<()> {
            let settings = view.controller().CoreWebView2()?.Settings()?;
            settings.cast::<ICoreWebView2Settings3>()?.SetAreBrowserAcceleratorKeysEnabled(false)
        };
        let _ = apply();
    });
}
