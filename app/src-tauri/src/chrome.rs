//! Sambungan ke ekstensi browser. Browser menjalankan stowy.exe sebagai jembatan, dan jembatan itu tersambung ke
//! Stowy lewat named pipe. Stowy selalu bertanya lebih dulu, dan tiap pertanyaan mendapat tepat satu jawaban.
use crate::icons::is_image;
use crate::windows_probe::{parent_exe, process_exe, program_name, same_path};
use serde::Deserialize;
use serde_json::{json, Value};
use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, Once};
use std::time::{Duration, Instant};
use stowy_core::model::{Item, ItemDraft, ItemKind};
use stowy_core::resume::{ItemResult, Outcome};
use stowy_core::target::key;
use stowy_core::web::{check_url, page};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{LocalFree, ERROR_FILE_NOT_FOUND, HANDLE, HLOCAL, WIN32_ERROR};
use windows::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::Win32::Storage::FileSystem::{FILE_FLAGS_AND_ATTRIBUTES, FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, GetNamedPipeServerProcessId, PeekNamedPipe,
    PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
};
use windows::Win32::System::Registry::{RegDeleteTreeW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};

const HOST: &str = "dev.stowy.chrome";
/// Ditentukan oleh "key" di extension/manifest.json.
pub const EXTENSION_ID: &str = "mdojmdhjgjeindjffednoejcbioccici";
const PROTOCOL: u64 = 1;
/// Browser lain berbasis Chromium membaca salah satu dari keduanya.
const REGISTRY: &[&str] = &[r"Software\Google\Chrome\NativeMessagingHosts", r"Software\Chromium\NativeMessagingHosts"];
const ICON_LIMIT: usize = 60_000;
const MAX_FRAME: usize = 8 << 20;
const ANSWER_LIMIT: Duration = Duration::from_secs(20);
/// Tepat setelah Windows menyala, browser bisa perlu jauh lebih lama daripada biasanya.
const LAUNCH_LIMIT: Duration = Duration::from_secs(45);
/// Jembatan yang putus perlu beberapa detik untuk tersambung lagi.
const RECHECK_LIMIT: Duration = Duration::from_secs(12);
const BYE: &[u8] = b"bye";

fn read_frame(from: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut length = [0; 4];
    from.read_exact(&mut length)?;
    let length = u32::from_ne_bytes(length) as usize;
    if length > MAX_FRAME {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut frame = vec![0; length];
    from.read_exact(&mut frame)?;
    Ok(frame)
}

fn write_frame(to: &mut impl Write, frame: &[u8]) -> io::Result<()> {
    to.write_all(&(frame.len() as u32).to_ne_bytes())?;
    to.write_all(frame)?;
    to.flush()
}

/// Tiap salinan Stowy punya pipa sendiri, jadi versi uji dan versi terpasang tidak tertukar.
fn pipe_name() -> String {
    let mut hash = DefaultHasher::new();
    std::env::current_exe().unwrap_or_default().to_string_lossy().to_lowercase().hash(&mut hash);
    format!(r"\\.\pipe\stowy-{:016x}", hash.finish())
}

/// Kedua ujung pipa harus stowy.exe yang sama, supaya program lain tidak bisa menyamar.
fn is_stowy(pid: u32) -> bool {
    let own = std::env::current_exe().ok();
    own.zip(process_exe(pid)).is_some_and(|(own, other)| same_path(&own, &other))
}

// --- Jembatan, dijalankan oleh browser ---

pub fn is_bridge(argument: Option<&str>) -> bool {
    argument.is_some_and(|a| a.starts_with("chrome-extension://"))
}

pub fn bridge() {
    let (tx, answers) = channel();
    // Masukan yang tertutup berarti browser atau ekstensinya sudah berhenti.
    std::thread::spawn(move || {
        let mut input = io::stdin().lock();
        while let Ok(frame) = read_frame(&mut input) {
            let _ = tx.send(frame);
        }
        std::process::exit(0);
    });
    let mut output = io::stdout().lock();
    loop {
        if let Some(mut stowy) = find_stowy() {
            while let Ok(question) = read_frame(&mut stowy) {
                if question == BYE || write_frame(&mut output, &question).is_err() {
                    return;
                }
                // Jawaban yang terlambat akan tertukar dengan pertanyaan berikutnya, jadi mulai lagi dari awal.
                let Ok(answer) = answers.recv_timeout(ANSWER_LIMIT) else { return };
                if write_frame(&mut stowy, &answer).is_err() {
                    break;
                }
            }
        }
        // Stowy belum berjalan. Menunggu di sini membuat sambungan pulih sendiri.
        std::thread::sleep(Duration::from_secs(2));
    }
}

fn find_stowy() -> Option<File> {
    let pipe = OpenOptions::new().read(true).write(true).open(pipe_name()).ok()?;
    let mut pid = 0;
    unsafe { GetNamedPipeServerProcessId(HANDLE(pipe.as_raw_handle()), &mut pid) }.ok()?;
    is_stowy(pid).then_some(pipe)
}

// --- Stowy ---

struct Link {
    profile: String,
    /// Browser yang menjalankan jembatannya.
    browser: PathBuf,
    name: String,
    pipe: Mutex<File>,
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static OUTDATED: AtomicBool = AtomicBool::new(false);
static LINKS: Mutex<Vec<Arc<Link>>> = Mutex::new(Vec::new());

fn ask(pipe: &mut File, mut question: Value) -> io::Result<Value> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, SeqCst);
    question["id"] = id.into();
    write_frame(pipe, question.to_string().as_bytes())?;
    let answer: Value = serde_json::from_slice(&read_frame(pipe)?)?;
    if answer["id"] != id || answer.get("error").is_some() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(answer)
}

impl Link {
    fn ask(self: &Arc<Self>, question: Value) -> Option<Value> {
        let answer = ask(&mut self.pipe.lock().unwrap(), question).ok();
        if answer.is_none() {
            LINKS.lock().unwrap().retain(|l| !Arc::ptr_eq(l, self));
        }
        answer
    }

    fn alive(&self) -> bool {
        // Pipa yang sedang dipakai berarti masih hidup.
        let Ok(pipe) = self.pipe.try_lock() else { return true };
        unsafe { PeekNamedPipe(HANDLE(pipe.as_raw_handle()), None, 0, None, None, None) }.is_ok()
    }
}

fn links() -> Vec<Arc<Link>> {
    let mut links = LINKS.lock().unwrap();
    links.retain(|l| l.alive());
    links.clone()
}

fn find(profile: &str) -> Option<Arc<Link>> {
    links().into_iter().find(|l| l.profile == profile)
}

pub fn profiles() -> Vec<String> {
    links().iter().map(|l| l.profile.clone()).collect()
}

pub struct Status {
    pub enabled: bool,
    pub outdated: bool,
    pub browsers: Vec<String>,
}

pub fn status() -> Status {
    let browsers: Vec<_> = links().iter().map(|l| l.name.clone()).collect();
    Status { enabled: ENABLED.load(SeqCst), outdated: browsers.is_empty() && OUTDATED.load(SeqCst), browsers }
}

fn server_pipe(first: bool) -> windows::core::Result<File> {
    // Hanya akun Windows yang sama. Bawaan Windows mengizinkan akun lain membaca.
    let mut rights = PSECURITY_DESCRIPTOR::default();
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(w!("D:P(A;;GA;;;OW)"), SDDL_REVISION_1, &mut rights, None)?;
        let security = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: rights.0,
            bInheritHandle: false.into(),
        };
        let once = if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { FILE_FLAGS_AND_ATTRIBUTES(0) };
        let pipe = CreateNamedPipeW(
            &HSTRING::from(pipe_name()),
            PIPE_ACCESS_DUPLEX | once,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_UNLIMITED_INSTANCES,
            1 << 16,
            1 << 16,
            0,
            Some(&security),
        );
        LocalFree(Some(HLOCAL(rights.0)));
        if pipe.is_invalid() {
            return Err(windows::core::Error::from_thread());
        }
        Ok(File::from_raw_handle(pipe.0))
    }
}

/// `greeted` dipanggil dengan profil dan lokasi browsernya setiap kali ekstensi tersambung.
fn listen(greeted: impl Fn(&str, &Path) + Send + Sync + 'static) {
    static STARTED: Once = Once::new();
    let greeted = Arc::new(greeted);
    STARTED.call_once(|| {
        std::thread::spawn(move || {
            let mut first = true;
            while let Ok(pipe) = server_pipe(first) {
                first = false;
                // Galat di sini juga berarti jembatannya sudah tersambung lebih dulu. Yang gagal ketahuan saat menyapa.
                let _ = unsafe { ConnectNamedPipe(HANDLE(pipe.as_raw_handle()), None) };
                let greeted = greeted.clone();
                std::thread::spawn(move || greet(pipe, &*greeted));
            }
        });
    });
}

/// Nomor di extension/manifest.json mengikuti versi Stowy, misalnya 0.1.0-alpha.11 menjadi 0.1.0.11.
fn extension_version() -> String {
    env!("CARGO_PKG_VERSION").replace("-alpha.", ".")
}

fn greet(mut pipe: File, greeted: &dyn Fn(&str, &Path)) -> Option<()> {
    let mut pid = 0;
    unsafe { GetNamedPipeClientProcessId(HANDLE(pipe.as_raw_handle()), &mut pid) }.ok()?;
    if !is_stowy(pid) {
        return None;
    }
    if !ENABLED.load(SeqCst) {
        write_frame(&mut pipe, BYE).ok()?;
        return pipe.sync_all().ok();
    }
    let browser = parent_exe(pid)?;
    let hello = ask(&mut pipe, json!({ "type": "hello", "version": extension_version() })).ok()?;
    let compatible = hello["protocol"] == PROTOCOL;
    OUTDATED.store(!compatible, SeqCst);
    let profile = hello["profile"].as_str().filter(|p| compatible && uuid::Uuid::parse_str(p).is_ok())?.to_owned();
    greeted(&profile, &browser);
    let name = program_name(&browser).unwrap_or_else(|| "Browser".into());
    let mut links = LINKS.lock().unwrap();
    links.retain(|l| l.profile != profile);
    links.push(Arc::new(Link { profile, browser, name, pipe: Mutex::new(pipe) }));
    Some(())
}

fn registry_result(result: WIN32_ERROR) -> io::Result<()> {
    if result.is_ok() || result == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    Err(io::Error::from_raw_os_error(result.0 as i32))
}

/// Memberi tahu browser di mana jembatannya. Hanya ekstensi Stowy yang boleh menjalankannya.
fn register(folder: &Path) -> io::Result<()> {
    let manifest = folder.join("chrome-host.json");
    let content = json!({
        "name": HOST,
        "description": "Penghubung Stowy",
        "path": std::env::current_exe()?,
        "type": "stdio",
        "allowed_origins": [format!("chrome-extension://{EXTENSION_ID}/")],
    });
    std::fs::write(&manifest, content.to_string())?;
    let value = HSTRING::from(manifest.as_path());
    let size = (value.len() as u32 + 1) * 2;
    for base in REGISTRY {
        let name = HSTRING::from(format!(r"{base}\{HOST}"));
        registry_result(unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, &name, PCWSTR::null(), REG_SZ.0, Some(value.as_ptr() as _), size)
        })?;
    }
    Ok(())
}

pub fn enable(folder: &Path, greeted: impl Fn(&str, &Path) + Send + Sync + 'static) -> io::Result<()> {
    register(folder)?;
    ENABLED.store(true, SeqCst);
    listen(greeted);
    Ok(())
}

pub fn disable(folder: &Path) -> io::Result<()> {
    ENABLED.store(false, SeqCst);
    for link in LINKS.lock().unwrap().drain(..) {
        if let Ok(mut pipe) = link.pipe.try_lock() {
            let _ = write_frame(&mut *pipe, BYE).and_then(|()| pipe.sync_all());
        }
    }
    let _ = std::fs::remove_file(folder.join("chrome-host.json"));
    for base in REGISTRY {
        let name = HSTRING::from(format!(r"{base}\{HOST}"));
        registry_result(unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &name) })?;
    }
    Ok(())
}

// --- Tab ---

#[derive(Deserialize)]
struct RawTab {
    url: String,
    title: String,
    window: i64,
    #[serde(default)]
    icon: Option<String>,
}

pub struct Tab {
    pub draft: ItemDraft,
    pub browser: String,
    /// Nomor urut jendelanya, mulai dari 1.
    pub window: usize,
    pub cleaned: bool,
    /// Logo situsnya, sudah diperiksa.
    pub icon: Option<String>,
}

fn to_tabs(raw: Vec<RawTab>, profile: &str, browser: &str) -> Vec<Tab> {
    let (mut windows, mut seen, mut tabs) = (Vec::new(), std::collections::HashSet::new(), Vec::new());
    for tab in raw {
        // Alamat mentah berhenti di sini. Yang dibuang tidak pernah sampai ke UI atau database.
        let Some(address) = check_url(&tab.url) else { continue };
        let title = tab.title.trim();
        // Sebelum halaman selesai dimuat, browser memakai alamatnya sebagai judul.
        let is_address = title.is_empty() || title.contains("://") || tab.url.contains(title);
        let draft = ItemDraft {
            id: None,
            kind: ItemKind::Tab,
            label: if is_address { page(&address.url) } else { title.into() },
            locator: address.url,
            opener_id: Some(format!("{profile}/{}", tab.window)),
        };
        if !seen.insert(key(&draft)) {
            continue;
        }
        let window = windows.iter().position(|w| *w == tab.window).unwrap_or_else(|| {
            windows.push(tab.window);
            windows.len() - 1
        });
        tabs.push(Tab { draft, browser: browser.into(), window: window + 1, cleaned: address.cleaned, icon: tab.icon.filter(|i| is_image(i, ICON_LIMIT)) });
    }
    tabs
}

/// Tab dari semua profil yang tersambung, dan browser yang tabnya sudah terbaca.
/// None berarti ada browser yang belum menjawab.
pub fn tabs(limit: Duration) -> (Vec<Tab>, Vec<PathBuf>, bool) {
    let (tx, rx) = channel();
    let links = links();
    let count = links.len();
    for (at, link) in links.into_iter().enumerate() {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let raw = link.ask(json!({ "type": "tabs" })).and_then(|a| serde_json::from_value(a["tabs"].clone()).ok());
            let _ = tx.send(raw.map(|raw| (at, to_tabs(raw, &link.profile, &link.name), link.browser.clone())));
        });
    }
    drop(tx);
    let mut found = Vec::new();
    let deadline = Instant::now() + limit;
    while let Ok(answer) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        found.extend(answer);
    }
    let late = found.len() < count;
    found.sort_by_key(|(at, ..)| *at);
    let browsers = found.iter().filter(|(_, tabs, _)| !tabs.is_empty()).map(|(.., browser)| browser.clone()).collect();
    (number_windows(found.into_iter().map(|(_, tabs, _)| tabs).collect()), browsers, late)
}

/// Dua profil browser yang sama sama-sama punya jendela 1, jadi nomornya dilanjutkan.
fn number_windows(profiles: Vec<Vec<Tab>>) -> Vec<Tab> {
    let mut all: Vec<Tab> = Vec::new();
    for tabs in profiles {
        let Some(browser) = tabs.first().map(|t| t.browser.clone()) else { continue };
        let before = all.iter().filter(|t| t.browser == browser).map(|t| t.window).max().unwrap_or(0);
        all.extend(tabs.into_iter().map(|t| Tab { window: t.window + before, ..t }));
    }
    all
}

/// Tab tiap profil, dikelompokkan menurut jendela asalnya. Urutannya mengikuti urutan item.
fn plan(items: &[Item]) -> Vec<(String, Vec<Vec<&Item>>)> {
    let mut profiles: Vec<(String, Vec<(&str, Vec<&Item>)>)> = Vec::new();
    for item in items {
        let origin = item.opener_id.as_deref().unwrap_or_default();
        let profile = origin.split('/').next().unwrap_or_default();
        let at = profiles.iter().position(|(p, _)| p == profile).unwrap_or_else(|| {
            profiles.push((profile.into(), vec![]));
            profiles.len() - 1
        });
        let windows = &mut profiles[at].1;
        match windows.iter_mut().find(|(o, _)| *o == origin) {
            Some((_, tabs)) => tabs.push(item),
            None => windows.push((origin, vec![item])),
        }
    }
    profiles.into_iter().map(|(p, windows)| (p, windows.into_iter().map(|(_, tabs)| tabs).collect())).collect()
}

/// Alamat tab lain dari jendela asal yang sama, supaya tab yang dibuka satu per satu tetap berkumpul.
fn beside<'a>(group: &[&Item], saved: &'a [Item]) -> Vec<&'a str> {
    let others = saved.iter().filter(|s| group.iter().all(|i| i.id != s.id) && s.opener_id == group[0].opener_id);
    others.map(|s| s.locator.as_str()).collect()
}

/// Hasil satu tab. `seen` berisi alamat yang terbuka, diperiksa hanya kalau jawabannya hilang.
fn verdict(item: &Item, answered: Option<&str>, seen: &[String]) -> (Outcome, Option<&'static str>) {
    match answered {
        Some("opened") => (Outcome::Opened, None),
        Some("alreadyOpen") => (Outcome::AlreadyOpen, None),
        Some(_) => (Outcome::Failed, Some("E08")),
        None if seen.contains(&item.locator) => (Outcome::Opened, None),
        // Permintaannya mungkin sudah dijalankan, jadi tidak diulang supaya tabnya tidak terbuka dua kali.
        None => (Outcome::RequestSent, Some("E09")),
    }
}

/// Menunggu browser tersambung lagi, lalu membaca alamat tab yang terbuka.
fn open_addresses(connected: &dyn Fn() -> Option<Arc<Link>>, cancel: &AtomicBool) -> Vec<String> {
    let deadline = Instant::now() + RECHECK_LIMIT;
    while Instant::now() < deadline && !cancel.load(SeqCst) {
        if let Some(answer) = connected().and_then(|link| link.ask(json!({ "type": "tabs" }))) {
            let tabs = answer["tabs"].as_array().into_iter().flatten();
            return tabs.filter_map(|t| t["url"].as_str().map(Into::into)).collect();
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    Vec::new()
}

fn launch(connected: &dyn Fn() -> Option<Arc<Link>>, browser: &Path, cancel: &AtomicBool) -> Option<Arc<Link>> {
    let quiet = Stdio::null;
    Command::new(browser).stdin(quiet()).stdout(quiet()).stderr(quiet()).spawn().ok()?;
    let deadline = Instant::now() + LAUNCH_LIMIT;
    while Instant::now() < deadline && !cancel.load(SeqCst) {
        std::thread::sleep(Duration::from_millis(250));
        if let Some(link) = connected() {
            return Some(link);
        }
    }
    None
}

/// `saved` semua tab di ruang kerjanya, termasuk yang tidak diminta.
/// `browser_of` memberi lokasi browser terakhir untuk sebuah profil, dipakai bila browsernya belum berjalan.
/// `current` memberi profil penggantinya bila ekstensinya pernah dipasang ulang.
pub fn open(
    items: &[Item],
    saved: &[Item],
    cancel: &AtomicBool,
    browser_of: &dyn Fn(&str) -> Option<PathBuf>,
    current: &dyn Fn(&str) -> String,
    on_result: &dyn Fn(&ItemResult),
) -> Vec<ItemResult> {
    let mut all = Vec::new();
    let mut report = |item: &Item, outcome, reason: Option<&str>| {
        let result = ItemResult { item_id: item.id, outcome, reason: reason.map(Into::into) };
        on_result(&result);
        all.push(result);
    };
    // Aturan alamat diperiksa lagi, karena data tersimpan bisa berasal dari versi lain.
    let (good, bad): (Vec<_>, Vec<_>) =
        items.iter().cloned().partition(|i| check_url(&i.locator).is_some_and(|a| !a.cleaned));
    bad.iter().for_each(|i| report(i, Outcome::NeedsAction, Some("E08")));
    for (profile, windows) in plan(&good) {
        let members = || windows.iter().flatten();
        if cancel.load(SeqCst) {
            members().for_each(|i| report(i, Outcome::Skipped, None));
            continue;
        }
        let allowed = || ENABLED.load(SeqCst).then(|| browser_of(&profile)).flatten().filter(|b| b.is_file());
        // Ditanyakan ulang selama menunggu, karena penggantinya bisa baru dikenal saat menyapa.
        let connected = || find(&current(&profile));
        let link = connected().or_else(|| launch(&connected, &allowed()?, cancel));
        let Some(link) = link else {
            members().for_each(|i| report(i, Outcome::NeedsAction, Some("E02")));
            continue;
        };
        let question: Vec<Vec<Value>> =
            windows.iter().map(|w| w.iter().map(|i| json!({ "item": i.id, "url": i.locator })).collect()).collect();
        let beside: Vec<_> = windows.iter().map(|w| beside(w, saved)).collect();
        let answer = link.ask(json!({ "type": "open", "windows": question, "beside": beside }));
        // Melepas pipa yang gagal, supaya jembatannya menyambung lagi.
        drop(link);
        let seen = if answer.is_none() { open_addresses(&connected, cancel) } else { Vec::new() };
        for item in members() {
            let id = item.id.to_string();
            let found = answer.as_ref().and_then(|a| a["results"].as_array()?.iter().find(|r| r["item"] == id.as_str()));
            let (outcome, reason) = verdict(item, found.and_then(|r| r["outcome"].as_str()), &seen);
            report(item, outcome, reason);
        }
    }
    all
}

/// Lokasi folder ekstensi untuk dipasang manual.
pub fn extension_folder(resources: &Path) -> PathBuf {
    let folder = resources.join("extension");
    // Awalan \\?\ tidak diterima dialog browser.
    let text = folder.to_string_lossy().into_owned();
    PathBuf::from(OsStr::new(text.strip_prefix(r"\\?\").unwrap_or(&text)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn manifest_key_gives_the_allowed_id() {
        let manifest: Value = serde_json::from_str(include_str!("../../../extension/manifest.json")).unwrap();
        assert_eq!(manifest["permissions"], json!(["tabs", "favicon", "nativeMessaging", "storage"]));
        assert_eq!(manifest["incognito"], "not_allowed");
        assert_eq!(manifest["version"], extension_version());
        assert!(manifest["key"].is_string());
        assert!(include_str!("../../../extension/background.js").contains(HOST));
    }

    #[test]
    fn frames_survive_and_oversized_ones_are_refused() {
        let mut wire = Vec::new();
        write_frame(&mut wire, "tab é".as_bytes()).unwrap();
        assert_eq!(read_frame(&mut wire.as_slice()).unwrap(), "tab é".as_bytes());
        assert!(read_frame(&mut (u32::MAX).to_ne_bytes().as_slice()).is_err());
        assert!(read_frame(&mut [9, 0, 0, 0, 1].as_slice()).is_err());
    }

    fn raw(url: &str, title: &str, window: i64) -> RawTab {
        RawTab { url: url.into(), title: title.into(), window, icon: Some("https://a.id/logo.png".into()) }
    }

    #[test]
    fn private_parts_never_leave_the_reader() {
        let secret = "https://a.id/masuk?token=RAHASIA";
        let raws = vec![
            raw("https://a.id/1", " Satu ", 70),
            raw("https://a.id/1", "Satu lagi", 70),
            raw(secret, secret, 90),
            raw("a.id/masuk?token=RAHASIA", "x", 90),
            raw("https://u:RAHASIA@a.id/", "Kredensial", 90),
            raw("chrome://settings", "Setelan", 90),
        ];
        let tabs = to_tabs(raws, "p", "Chrome");
        let got: Vec<_> = tabs.iter().map(|t| (t.draft.label.as_str(), t.window, t.cleaned)).collect();
        assert_eq!(got, [("Satu", 1, false), ("a.id/masuk", 2, true)]);
        assert!(tabs.iter().all(|t| !format!("{:?}", t.draft).contains("RAHASIA")));
        // Alamat gambar di internet tidak boleh sampai ke halaman Stowy.
        assert!(tabs.iter().all(|t| t.icon.is_none()));
        let logo = "data:image/png;base64,AAAA";
        let own = to_tabs(vec![RawTab { icon: Some(logo.into()), ..raw("https://a.id/", "A", 1) }], "p", "Chrome");
        assert_eq!(own[0].icon.as_deref(), Some(logo));
    }

    #[test]
    fn windows_of_two_profiles_keep_separate_numbers() {
        let profile = |browser: &str| to_tabs(vec![raw("https://a.id/", "A", 5), raw("https://b.id/", "B", 6)], "p", browser);
        let all = number_windows(vec![profile("Chrome"), vec![], profile("Edge"), profile("Chrome")]);
        assert_eq!(all.iter().map(|t| t.window).collect::<Vec<_>>(), [1, 2, 1, 2, 3, 4]);
    }

    fn item(url: &str, origin: &str) -> Item {
        let id = Uuid::new_v4();
        Item { id, kind: ItemKind::Tab, label: url.into(), locator: url.into(), opener_id: Some(origin.into()), ordinal: 0 }
    }

    #[test]
    fn tabs_return_to_their_own_profile_and_window() {
        let items = [item("1", "p/7"), item("2", "q/7"), item("3", "p/9"), item("4", "p/7")];
        let plan = plan(&items);
        let names: Vec<(_, Vec<Vec<_>>)> =
            plan.iter().map(|(p, w)| (p.as_str(), w.iter().map(|t| t.iter().map(|i| i.label.as_str()).collect()).collect())).collect();
        assert_eq!(names, [("p", vec![vec!["1", "4"], vec!["3"]]), ("q", vec![vec!["2"]])]);
    }

    #[test]
    fn neighbours_come_from_the_same_saved_window() {
        let saved = [item("1", "p/7"), item("2", "q/7"), item("3", "p/9"), item("4", "p/7")];
        assert_eq!(beside(&[&saved[0]], &saved), ["4"]);
        assert!(beside(&[&saved[0], &saved[3]], &saved).is_empty());
    }

    #[test]
    fn lost_answers_are_checked_against_the_open_tabs() {
        let (there, gone) = (item("https://a.id/", "p/1"), item("https://b.id/", "p/1"));
        let seen = ["https://a.id/".to_string()];
        assert_eq!(verdict(&there, None, &seen), (Outcome::Opened, None));
        assert_eq!(verdict(&gone, None, &seen), (Outcome::RequestSent, Some("E09")));
        assert_eq!(verdict(&there, Some("failed"), &seen), (Outcome::Failed, Some("E08")));
    }

    #[test]
    fn unconnected_browser_is_reported_without_opening_another() {
        let items = [item("https://a.id/", "hilang/1"), item("https://a.id/?token=x", "hilang/1")];
        let got = open(&items, &items, &AtomicBool::new(false), &|_| None, &|p| p.into(), &|_| ());
        let reasons: Vec<_> = got.iter().map(|r| (r.outcome, r.reason.as_deref())).collect();
        assert_eq!(reasons, [(Outcome::NeedsAction, Some("E08")), (Outcome::NeedsAction, Some("E02"))]);
    }
}
