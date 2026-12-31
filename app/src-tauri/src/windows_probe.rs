//! Bertanya ke Windows apa yang sedang terbuka. Hanya membaca, dan hanya saat pengguna membuka pemilih.
use crate::open_items::{mentions, Sources, Window};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use stowy_core::target::APPS_FOLDER;
use windows::core::{w, Interface, Result, BOOL, HSTRING, PCWSTR, PWSTR};
use windows::Wdk::System::Threading::{NtQueryInformationProcess, ProcessBasicInformation, PROCESSINFOCLASS};
use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL, HWND, LPARAM, PROPERTYKEY, UNICODE_STRING};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Storage::EnhancedStorage::{PKEY_AppUserModel_ID, PKEY_FileDescription, PKEY_Link_Arguments, PKEY_Link_TargetParsingPath};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CreateBindCtx, GetRunningObjectTable, IPersistFile,
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_BASIC_INFORMATION, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::{
    AssocQueryStringW, BHID_EnumItems, CommandLineToArgvW, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItem2,
    IShellLinkW, IShellWindows, IVirtualDesktopManager, IWebBrowser2, PathCreateFromUrlW, SHCreateItemFromParsingName, SHGetKnownFolderItem, ShellLink,
    ShellWindows, VirtualDesktopManager, ASSOCF_NONE, ASSOCSTR_EXECUTABLE, KF_FLAG_DEFAULT, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING, SLGP_RAWPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
    IsWindowVisible, GWL_EXSTYLE, GW_OWNER, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

/// Batas per sumber dari FRD F03. Sumber yang macet tidak menahan yang lain.
const LIMIT: Duration = Duration::from_secs(3);
/// Program ini tidak menampilkan apa pun bila dibuka tanpa argumen aslinya.
const NEEDS_ARGUMENTS: &[&str] = &["java.exe", "javaw.exe", "python.exe", "pythonw.exe", "node.exe", "electron.exe"];
const COMMAND_LINE: PROCESSINFOCLASS = PROCESSINFOCLASS(60);

/// Jendela sebelum dicocokkan dengan aplikasi di menu Start.
struct Raw {
    title: String,
    exe: PathBuf,
    /// Nama cadangan bila aplikasinya tidak ada di menu Start.
    name: Option<String>,
    /// Tanda pengenal aplikasi dari jendela atau paketnya.
    id: Option<String>,
    args: Vec<PathBuf>,
}

#[derive(Clone)]
struct StartApp {
    id: String,
    name: String,
    target: Option<PathBuf>,
    arguments: String,
}

/// true di hasil kedua berarti ada sumber yang belum sempat menjawab.
pub fn scan() -> (Sources, bool) {
    let deadline = Instant::now() + LIMIT;
    let raw = limited(windows);
    let apps = limited(start_apps);
    let folders = limited(explorer_folders);
    let documents = limited(registered_documents);
    let projects = limited(vscode_projects);
    let mut incomplete = false;
    let raw = take(raw, deadline, &mut incomplete);
    let titles: Vec<String> = raw.iter().map(|w| w.title.clone()).collect();
    let recent = limited(move || recent_files(&titles));
    let apps = take(apps, deadline, &mut incomplete);
    let sources = Sources {
        windows: raw.into_iter().filter_map(|w| identify(w, &apps)).collect(),
        folders: take(folders, deadline, &mut incomplete),
        documents: take(documents, deadline, &mut incomplete),
        projects: take(projects, deadline, &mut incomplete),
        recent: take(recent, deadline, &mut incomplete),
    };
    (sources, incomplete)
}

fn limited<T: Send + 'static>(work: impl FnOnce() -> Result<Vec<T>> + Send + 'static) -> Receiver<Result<Vec<T>>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let _ = tx.send(work());
        if com.is_ok() {
            unsafe { CoUninitialize() };
        }
    });
    rx
}

fn take<T>(from: Receiver<Result<Vec<T>>>, deadline: Instant, incomplete: &mut bool) -> Vec<T> {
    let found = from.recv_timeout(deadline.saturating_duration_since(Instant::now()));
    found.ok().and_then(Result::ok).unwrap_or_else(|| {
        *incomplete = true;
        Vec::new()
    })
}

fn wide(buffer: &[u16]) -> OsString {
    OsString::from_wide(&buffer[..buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len())])
}

/// Salin teks dari Windows lalu bebaskan memorinya.
fn text(value: Result<PWSTR>) -> Option<String> {
    let value = value.ok()?;
    let copy = unsafe { value.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(value.0 as _)) };
    copy.filter(|s| !s.is_empty())
}

fn windows() -> Result<Vec<Raw>> {
    unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
        (*(list.0 as *mut Vec<HWND>)).push(window);
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    unsafe { EnumWindows(Some(collect), LPARAM(&raw mut all as isize))? };
    let desktops: Option<IVirtualDesktopManager> =
        unsafe { CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL) }.ok();
    Ok(all.into_iter().filter(|w| is_app_window(*w, desktops.as_ref())).filter_map(describe).collect())
}

fn is_app_window(window: HWND, desktops: Option<&IVirtualDesktopManager>) -> bool {
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
        let forced = style & WS_EX_APPWINDOW.0 != 0;
        let owned = GetWindow(window, GW_OWNER).is_ok_and(|o| !o.is_invalid());
        let helper = style & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0 || owned;
        if !IsWindowVisible(window).as_bool() || (helper && !forced) {
            return false;
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(window, DWMWA_CLOAKED, &raw mut cloaked as _, 4);
        // Jendela di desktop virtual lain juga disembunyikan Windows, tetapi tetap dipakai.
        let elsewhere = || desktops.is_some_and(|d| d.IsWindowOnCurrentVirtualDesktop(window).is_ok_and(|on| !on.as_bool()));
        cloaked == 0 || elsewhere()
    }
}

fn describe(window: HWND) -> Option<Raw> {
    unsafe {
        let mut title = vec![0u16; GetWindowTextLengthW(window) as usize + 1];
        GetWindowTextW(window, &mut title);
        let title = wide(&title).to_string_lossy().into_owned();
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&mut pid));
        if title.is_empty() || pid == std::process::id() {
            return None;
        }
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let exe = image(process);
        let name = exe.as_deref().and_then(program_name);
        let id = window_id(window).or_else(|| package_id(process));
        let args = file_arguments(process);
        let _ = CloseHandle(process);
        Some(Raw { title, exe: exe?, name, id, args })
    }
}

fn image(process: HANDLE) -> Option<PathBuf> {
    let mut buffer = vec![0u16; 32768];
    let mut length = buffer.len() as u32;
    let result = unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut length) };
    result.is_ok().then(|| PathBuf::from(wide(&buffer)))
}

fn with_process<T>(pid: u32, read: impl FnOnce(HANDLE) -> Option<T>) -> Option<T> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let found = read(process);
        let _ = CloseHandle(process);
        found
    }
}

pub fn process_exe(pid: u32) -> Option<PathBuf> {
    with_process(pid, image)
}

/// Program yang menjalankan proses ini. Browser versi lama memakai cmd.exe sebagai perantara.
pub fn parent_exe(pid: u32) -> Option<PathBuf> {
    let parent = parent(pid)?;
    let exe = process_exe(parent)?;
    if exe.file_name()?.eq_ignore_ascii_case("cmd.exe") {
        return process_exe(self::parent(parent)?);
    }
    Some(exe)
}

fn parent(pid: u32) -> Option<u32> {
    let mut info = PROCESS_BASIC_INFORMATION::default();
    let size = size_of_val(&info) as u32;
    with_process(pid, |process| unsafe {
        NtQueryInformationProcess(process, ProcessBasicInformation, &raw mut info as _, size, &mut 0).is_ok().then_some(())
    })?;
    Some(info.InheritedFromUniqueProcessId as u32)
}

fn window_id(window: HWND) -> Option<String> {
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(window).ok()?;
        text(PropVariantToStringAlloc(&store.GetValue(&PKEY_AppUserModel_ID).ok()?))
    }
}

fn package_id(process: HANDLE) -> Option<String> {
    let mut buffer = [0u16; 256];
    let mut length = buffer.len() as u32;
    let result = unsafe { GetApplicationUserModelId(process, &mut length, Some(PWSTR(buffer.as_mut_ptr()))) };
    result.is_ok().then(|| wide(&buffer).to_string_lossy().into_owned())
}

/// Hanya argumen berupa lokasi file yang ada. Argumen lain bisa berisi rahasia, jadi langsung dibuang.
fn file_arguments(process: HANDLE) -> Vec<PathBuf> {
    // u64 menjaga perataan memori untuk UNICODE_STRING.
    let mut buffer = vec![0u64; 9000];
    let size = (buffer.len() * 8) as u32;
    unsafe {
        if NtQueryInformationProcess(process, COMMAND_LINE, buffer.as_mut_ptr() as _, size, &mut 0).is_err() {
            return vec![];
        }
        let line = &*(buffer.as_ptr() as *const UNICODE_STRING);
        if line.Buffer.is_null() || line.Length == 0 {
            return vec![];
        }
        let line = HSTRING::from_wide(std::slice::from_raw_parts(line.Buffer.0, line.Length as usize / 2));
        let mut count = 0;
        let parts = CommandLineToArgvW(&line, &mut count);
        if parts.is_null() {
            return vec![];
        }
        let all = std::slice::from_raw_parts(parts, count as usize);
        let paths = all.iter().skip(1).filter_map(|p| p.to_string().ok()).map(PathBuf::from);
        let files = paths.filter(|p| p.is_absolute() && !p.starts_with(r"\\") && p.is_file()).collect();
        LocalFree(Some(HLOCAL(parts as _)));
        files
    }
}

fn property(item: &IShellItem2, key: &PROPERTYKEY) -> Option<String> {
    text(unsafe { item.GetString(key) })
}

/// Menyusun daftar ini memakan sekitar satu detik, jadi hasilnya dipakai lagi.
/// shortcut: aplikasi yang baru dipasang dibuka lewat lokasi programnya sampai Stowy dimulai ulang, segarkan bila mengganggu
fn start_apps() -> Result<Vec<StartApp>> {
    static KNOWN: Mutex<Vec<StartApp>> = Mutex::new(Vec::new());
    let known = KNOWN.lock().unwrap().clone();
    if !known.is_empty() {
        return Ok(known);
    }
    let mut apps = Vec::new();
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let list: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut next = [None];
            if list.Next(&mut next, None).is_err() {
                break;
            }
            let [Some(item)] = next else { break };
            let Ok(item) = item.cast::<IShellItem2>() else { continue };
            let (Some(id), Some(name)) =
                (text(item.GetDisplayName(SIGDN_PARENTRELATIVEPARSING)), text(item.GetDisplayName(SIGDN_NORMALDISPLAY)))
            else {
                continue;
            };
            let target = property(&item, &PKEY_Link_TargetParsingPath).map(PathBuf::from);
            apps.push(StartApp { id, name, target, arguments: property(&item, &PKEY_Link_Arguments).unwrap_or_default() });
        }
    }
    *KNOWN.lock().unwrap() = apps.clone();
    Ok(apps)
}

/// Nama dari keterangan programnya, misalnya "Google Chrome" untuk chrome.exe.
pub fn program_name(exe: &Path) -> Option<String> {
    let item: IShellItem2 = unsafe { SHCreateItemFromParsingName(&HSTRING::from(exe), None) }.ok()?;
    property(&item, &PKEY_FileDescription).filter(|name| !name.trim().is_empty())
}

pub fn same_path(a: &Path, b: &Path) -> bool {
    a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
}

/// Program yang memperbarui diri berjalan dari subfolder bernomor versi, di bawah peluncurnya di menu Start.
fn launched_by(app: &StartApp, exe: &Path) -> bool {
    let (Some(target), Some(program)) = (&app.target, exe.file_name()) else { return false };
    let below = target.parent().is_some_and(|dir| exe.ancestors().skip(2).any(|up| same_path(up, dir)));
    let program = program.to_string_lossy().to_lowercase();
    let same_name = target.file_name().is_some_and(|n| n.eq_ignore_ascii_case(program.as_str()));
    below && ((same_name && app.arguments.is_empty()) || app.arguments.to_lowercase().contains(&program))
}

fn start_app<'a>(window: &Raw, apps: &'a [StartApp]) -> Option<&'a StartApp> {
    let by_id = window.id.as_ref().and_then(|id| apps.iter().find(|a| a.id.eq_ignore_ascii_case(id)));
    let exact = |a: &&StartApp| a.arguments.is_empty() && a.target.as_ref().is_some_and(|t| same_path(t, &window.exe));
    by_id.or_else(|| apps.iter().find(exact)).or_else(|| apps.iter().find(|a| launched_by(a, &window.exe)))
}

/// None untuk bagian Windows sendiri dan program yang tidak bisa dibuka lagi dengan berarti.
fn identify(window: Raw, apps: &[StartApp]) -> Option<Window> {
    let file = window.exe.file_name()?.to_string_lossy().to_lowercase();
    if file == "stowy.exe" {
        return None;
    }
    let (app_name, app) = match start_app(&window, apps) {
        Some(app) => (app.name.clone(), format!("{APPS_FOLDER}{}", app.id)),
        None => {
            let system = std::env::var_os("SystemRoot").map(PathBuf::from)?;
            let part_of_windows = window.exe.ancestors().any(|up| same_path(up, &system));
            if (part_of_windows && file != "explorer.exe") || NEEDS_ARGUMENTS.contains(&file.as_str()) {
                return None;
            }
            let name = window.name.or_else(|| Some(window.exe.file_stem()?.to_string_lossy().into_owned()))?;
            (name, window.exe.to_str()?.to_owned())
        }
    };
    Some(Window { title: window.title, exe: window.exe, app_name, app, args: window.args })
}

fn url_path(url: &str) -> Option<PathBuf> {
    if !url.starts_with("file:///") {
        return None;
    }
    let mut buffer = [0u16; 2084];
    let mut length = buffer.len() as u32;
    unsafe { PathCreateFromUrlW(&HSTRING::from(url.replacen("%3A", ":", 1)), PWSTR(buffer.as_mut_ptr()), &mut length, 0) }.ok()?;
    Some(wide(&buffer).into())
}

fn explorer_folders() -> Result<Vec<PathBuf>> {
    unsafe {
        let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        let urls = (0..shell.Count()?).filter_map(|i| {
            let window: IWebBrowser2 = shell.Item(&VARIANT::from(i)).ok()?.cast().ok()?;
            window.LocationURL().ok()
        });
        Ok(urls.filter_map(|url| url_path(&url.to_string())).collect())
    }
}

fn registered_documents() -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    unsafe {
        let context = CreateBindCtx(0)?;
        let list = GetRunningObjectTable(0)?.EnumRunning()?;
        loop {
            let mut next = [None];
            if list.Next(&mut next, None).is_err() {
                break;
            }
            let [Some(moniker)] = next else { break };
            let name = text(moniker.GetDisplayName(&context, None)).map(PathBuf::from);
            found.extend(name.filter(|p| p.is_absolute() && p.extension().is_some()));
        }
    }
    Ok(found)
}

/// Membaca ratusan pintasan bisa memakan beberapa detik, jadi hanya yang namanya tampil di judul jendela.
fn recent_files(titles: &[String]) -> Result<Vec<PathBuf>> {
    let Some(base) = std::env::var_os("APPDATA") else { return Ok(vec![]) };
    let Ok(entries) = std::fs::read_dir(Path::new(&base).join(r"Microsoft\Windows\Recent")) else { return Ok(vec![]) };
    let links = entries.flatten().filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")));
    let shown = |path: &Path| {
        // Windows bisa menamai pintasannya "Denah.dwg", "Denah", atau "Denah (2)".
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let name = name.rsplit_once(" (").filter(|(_, n)| n.ends_with(')')).map_or(name.as_str(), |(n, _)| n);
        titles.iter().any(|t| mentions(t, name))
    };
    let links = links.filter(|e| shown(&e.path()));
    let mut links: Vec<_> = links.filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    links.sort_by(|a, b| b.0.cmp(&a.0));
    let target = |path: &Path| unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL).ok()?;
        link.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(path), STGM_READ).ok()?;
        let mut buffer = [0u16; 1024];
        link.GetPath(&mut buffer, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32).ok()?;
        Some(PathBuf::from(wide(&buffer))).filter(|p| p.is_absolute())
    };
    Ok(links.iter().filter_map(|(_, path)| target(path)).collect())
}

/// VS Code mencatat folder yang sedang terbuka di berkas status miliknya.
fn vscode_projects() -> Result<Vec<PathBuf>> {
    let Some(base) = std::env::var_os("APPDATA") else { return Ok(vec![]) };
    let file = Path::new(&base).join(r"Code\User\globalStorage\storage.json");
    let json = std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    Ok(project_folders(&json))
}

fn project_folders(json: &serde_json::Value) -> Vec<PathBuf> {
    let state = &json["windowsState"];
    let list = |v: &serde_json::Value, key: &str| -> Vec<String> {
        v.as_array().into_iter().flatten().filter_map(|w| w[key].as_str().map(str::to_owned)).collect()
    };
    let mut urls = list(&json["backupWorkspaces"]["folders"], "folderUri");
    urls.extend(list(&state["openedWindows"], "folder"));
    urls.extend(state["lastActiveWindow"]["folder"].as_str().map(str::to_owned));
    urls.iter().filter_map(|url| url_path(url)).collect()
}

pub fn default_app(file: &Path) -> Option<PathBuf> {
    let extension = HSTRING::from(format!(".{}", file.extension()?.to_str()?));
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    let out = Some(PWSTR(buffer.as_mut_ptr()));
    let result =
        unsafe { AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_EXECUTABLE, PCWSTR(extension.as_ptr()), w!("open"), out, &mut length) };
    result.is_ok().then(|| wide(&buffer).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, target: &str, arguments: &str) -> StartApp {
        StartApp { id: id.into(), name: id.into(), target: Some(target.into()), arguments: arguments.into() }
    }

    fn raw(exe: &str, id: Option<&str>) -> Raw {
        Raw { title: "x".into(), exe: exe.into(), name: None, id: id.map(Into::into), args: vec![] }
    }

    #[test]
    fn matches_the_start_menu_even_after_an_update() {
        let apps = [
            app("Node", r"C:\Windows\System32\cmd.exe", "/k node.bat"),
            app("Discord", r"C:\U\Discord\Update.exe", "--processStart Discord.exe"),
            app("Desktop", r"C:\U\GitHub\GitHubDesktop.exe", ""),
            app("Surat", r"C:\P\chrome_proxy.exe", "--app-id=x"),
            app("Chrome", r"C:\P\chrome.exe", ""),
        ];
        let id = |exe, id| start_app(&raw(exe, id), &apps).map(|a| a.id.as_str());
        assert_eq!(id(r"C:\U\Discord\app-1.0.9\Discord.exe", None), Some("Discord"));
        assert_eq!(id(r"C:\U\GitHub\app-4.0.1\GitHubDesktop.exe", None), Some("Desktop"));
        assert_eq!(id(r"c:\p\CHROME.exe", None), Some("Chrome"));
        assert_eq!(id(r"C:\P\chrome.exe", Some("surat")), Some("Surat"));
        assert_eq!(id(r"C:\Windows\System32\cmd.exe", None), None);
        assert_eq!(id(r"C:\Lain\Discord.exe", None), None);
    }

    #[test]
    fn hides_windows_parts_and_itself() {
        let root = std::env::var("SystemRoot").unwrap();
        assert!(identify(raw(&format!(r"{root}\SystemApps\TextInputHost.exe"), None), &[]).is_none());
        assert!(identify(raw(r"C:\P\Stowy.exe", None), &[]).is_none());
        assert!(identify(raw(r"C:\Java\javaw.exe", None), &[]).is_none());
        assert_eq!(identify(raw(r"D:\Alat\Peta.exe", None), &[]).unwrap().app, r"D:\Alat\Peta.exe");
    }

    #[test]
    fn names_a_program_by_its_description() {
        let system = PathBuf::from(std::env::var("SystemRoot").unwrap()).join("System32");
        assert_ne!(program_name(&system.join("cmd.exe")).unwrap(), "cmd");
        assert_eq!(program_name(&system.join("tidak ada.exe")), None);
    }

    #[test]
    fn reads_vscode_folders() {
        let json = serde_json::json!({
            "backupWorkspaces": { "folders": [{ "folderUri": "file:///d%3A/Kuliah%20%26%20Riset/Sistem" }] },
            "windowsState": {
                "openedWindows": [{ "folder": "file:///c%3A/b" }, { "folder": "vscode-remote://wsl/x" }],
                "lastActiveWindow": {}
            }
        });
        let want: [PathBuf; 2] = [r"d:\Kuliah & Riset\Sistem".into(), r"c:\b".into()];
        assert_eq!(project_folders(&json), want);
        assert!(project_folders(&serde_json::Value::Null).is_empty());
    }

    /// Melihat hasil sungguhan di komputer ini: cargo test -p stowy-app lihat -- --ignored --nocapture
    #[test]
    #[ignore]
    fn lihat_yang_terbuka() {
        let start = Instant::now();
        let (from, incomplete) = scan();
        println!("{} ms, belum lengkap: {incomplete}", start.elapsed().as_millis());
        println!("jendela {}, folder {}, dokumen {}, proyek {}, terakhir {}", from.windows.len(), from.folders.len(),
            from.documents.len(), from.projects.len(), from.recent.len());
        for f in crate::open_items::list(&from, &default_app) {
            println!("{:?} | {} | {} | dugaan {} | pembuka {:?}", f.draft.kind, f.draft.label, f.app, f.guess, f.draft.opener_id);
        }
        assert!(!incomplete);
    }
}
