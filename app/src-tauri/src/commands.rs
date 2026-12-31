//! Perintah yang boleh dipanggil UI. UI hanya mengirim ID dan teks, tidak pernah lokasi file.
use crate::feedback::{self, FeedbackKind};
use crate::opener::{shell_open, WindowsOpener};
use crate::shortcut::Shortcut;
use crate::{chrome, open_items, panel, update, windows_probe, windows_ui, GlobalShortcuts};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use stowy_core::model::{IconKey, ItemDraft, ItemKind, Workspace, WorkspaceDraft};
use stowy_core::resume::{run, ItemResult};
use stowy_core::store::{Interrupted, Saved, Store, StoreError};
use stowy_core::target::{classify, key, merge, TargetError};
use stowy_core::validate::DraftError;
use stowy_core::web::page;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use crate::language::Language;
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

const LAUNCH_TIMEOUT: Duration = Duration::from_secs(15);
const TABS_LIMIT: Duration = Duration::from_secs(3);

type Candidates = HashMap<Uuid, ItemDraft>;

pub struct AppState {
    /// Err berarti data tidak terbaca. Aplikasi tetap jalan tanpa menulis apa pun.
    pub store: Mutex<Result<Store, StoreError>>,
    /// Kandidat per jendela, dibuang saat jendelanya ditutup.
    pub candidates: Mutex<HashMap<String, Candidates>>,
    pub running: Mutex<HashMap<Uuid, Arc<AtomicBool>>>,
    pub interrupted: Mutex<Vec<Interrupted>>,
    pub shortcut: Mutex<Shortcut>,
    /// Jendela yang membuka tiap jendela, untuk tombol Kembali.
    pub origins: Mutex<HashMap<String, String>>,
}

impl AppState {
    fn store<T>(&self, f: impl FnOnce(&mut Store) -> Result<T, StoreError>) -> Reply<T> {
        match &mut *self.store.lock().unwrap() {
            Ok(store) => Ok(f(store)?),
            Err(e) => Err(e.clone().into()),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CommandError {
    pub code: String,
    pub detail: Option<String>,
}

type Reply<T> = Result<T, CommandError>;

fn fail(code: &str) -> CommandError {
    CommandError { code: code.into(), detail: None }
}

impl From<StoreError> for CommandError {
    fn from(e: StoreError) -> Self {
        let detail = match &e {
            StoreError::NameTaken(id) => Some(id.to_string()),
            _ => None,
        };
        let code = match e {
            StoreError::Draft(DraftError::NameEmpty) => "NAME_EMPTY",
            StoreError::Draft(DraftError::NameTooLong(_)) => "NAME_TOO_LONG",
            StoreError::Draft(DraftError::NoteTooLong(_)) => "NOTE_TOO_LONG",
            StoreError::Draft(DraftError::NoItems) => "NO_ITEMS",
            StoreError::Draft(DraftError::TooManyItems(_)) => "TOO_MANY_ITEMS",
            StoreError::NameTaken(_) => "NAME_TAKEN",
            StoreError::Conflict { .. } => "E10",
            StoreError::NotFound => "NOT_FOUND",
            StoreError::Busy => "BUSY",
            StoreError::Archived => "ARCHIVED",
            StoreError::Unreadable => "E15",
            StoreError::Unverified => "E06",
            StoreError::Full => "DISK_FULL",
            StoreError::Sql(_) => "SAVE_FAILED",
        };
        CommandError { code: code.into(), detail }
    }
}

#[derive(Serialize, Default)]
struct Counts {
    file: usize,
    folder: usize,
    project: usize,
    app: usize,
    tab: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    id: Uuid,
    name: String,
    note: String,
    icon: IconKey,
    favorite: bool,
    archived: bool,
    revision: u32,
    updated_at: i64,
    counts: Counts,
}

#[derive(Serialize)]
struct ItemView {
    id: Uuid,
    kind: ItemKind,
    label: String,
    folder: String,
    address: Option<String>,
}

#[derive(Serialize)]
pub struct Detail {
    #[serde(flatten)]
    summary: Summary,
    items: Vec<ItemView>,
}

fn summary(w: &Workspace) -> Summary {
    let count = |kind| w.items.iter().filter(|i| i.kind == kind).count();
    Summary {
        id: w.id,
        name: w.name.clone(),
        note: w.note.clone(),
        icon: w.icon,
        favorite: w.favorite,
        archived: w.archived_at.is_some(),
        revision: w.revision,
        updated_at: w.updated_at,
        counts: Counts {
            file: count(ItemKind::File),
            folder: count(ItemKind::Folder),
            project: count(ItemKind::Project),
            app: count(ItemKind::App),
            tab: count(ItemKind::Tab),
        },
    }
}

fn view(id: Uuid, kind: ItemKind, label: &str, locator: &str) -> ItemView {
    let folder = match kind {
        ItemKind::App => String::new(),
        ItemKind::Tab => page(locator),
        _ => Path::new(locator).parent().unwrap_or(Path::new(locator)).to_string_lossy().into_owned(),
    };
    // Halaman yang tampil tidak memuat parameternya, jadi UI membandingkan tab lewat sidik alamatnya.
    let address = (kind == ItemKind::Tab).then(|| {
        let mut hash = DefaultHasher::new();
        locator.hash(&mut hash);
        format!("{:016x}", hash.finish())
    });
    ItemView { id, kind, label: label.into(), folder, address }
}

#[tauri::command(async)]
pub fn search(state: State<AppState>, query: String) -> Reply<Vec<Summary>> {
    let all = state.store(|s| s.list())?;
    let by_id: HashMap<_, _> = all.iter().map(|w| (w.id, w)).collect();
    Ok(stowy_core::search::search(&all, &query).iter().map(|id| summary(by_id[id])).collect())
}

#[tauri::command(async)]
pub fn list_workspaces(state: State<AppState>) -> Reply<Vec<Summary>> {
    Ok(state.store(|s| s.list())?.iter().map(summary).collect())
}

#[tauri::command(async)]
pub fn get_workspace(state: State<AppState>, id: Uuid) -> Reply<Detail> {
    let w = state.store(|s| s.get(id))?;
    let items = w.items.iter().map(|i| view(i.id, i.kind, &i.label, &i.locator)).collect();
    Ok(Detail { summary: summary(&w), items })
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum PickKind {
    File,
    Folder,
    Project,
}

#[derive(Serialize)]
struct Rejected {
    label: String,
    code: &'static str,
}

#[derive(Serialize)]
pub struct Picked {
    added: Vec<ItemView>,
    rejected: Vec<Rejected>,
}

/// Hal yang sama memakai kandidat yang sama, supaya tidak muncul dua kali dan centangnya bertahan saat memindai ulang.
fn remember(mine: &mut Candidates, draft: ItemDraft) -> ItemView {
    let known = mine.iter().find(|(_, d)| key(d) == key(&draft));
    let id = known.map_or_else(Uuid::new_v4, |(id, _)| *id);
    let item = view(id, draft.kind, &draft.label, &draft.locator);
    mine.entry(id).or_insert(draft);
    item
}

#[derive(Serialize)]
struct OpenView {
    #[serde(flatten)]
    item: ItemView,
    app: String,
    guess: bool,
    /// Nomor jendela browser, hanya untuk tab.
    window: Option<usize>,
    /// Bagian pribadi alamatnya dibuang.
    cleaned: bool,
}

#[derive(Serialize)]
pub struct Scan {
    items: Vec<OpenView>,
    incomplete: bool,
    /// Ada browser yang tersambung.
    linked: bool,
}

/// Membaca apa yang sedang terbuka. Tidak menyimpan apa pun sampai pengguna mencentang dan menyimpan.
#[tauri::command]
pub async fn scan_open(window: WebviewWindow) -> Reply<Scan> {
    let work = move || {
        let tabs = std::thread::spawn(|| chrome::tabs(TABS_LIMIT));
        let (mut sources, mut incomplete) = windows_probe::scan();
        let (tabs, browsers, late) = tabs.join().unwrap_or_default();
        incomplete |= late;
        // Tabnya sudah tampil satu per satu, jadi browsernya tidak perlu muncul lagi sebagai aplikasi.
        sources.windows.retain(|w| !browsers.iter().any(|b| windows_probe::same_path(b, &w.exe)));
        let found = open_items::list(&sources, &windows_probe::default_app);
        let state = window.state::<AppState>();
        let mut all = state.candidates.lock().unwrap();
        let mine = all.entry(window.label().into()).or_default();
        let mut view = |draft, app, guess, window, cleaned| OpenView { item: remember(mine, draft), app, guess, window, cleaned };
        let mut items: Vec<_> = found.into_iter().map(|f| view(f.draft, f.app, f.guess, None, false)).collect();
        items.extend(tabs.into_iter().map(|t| view(t.draft, t.browser, false, Some(t.window), t.cleaned)));
        Scan { items, incomplete, linked: !chrome::status().browsers.is_empty() }
    };
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| fail("SCAN_FAILED"))
}

#[tauri::command]
pub async fn pick_items(window: WebviewWindow, kind: PickKind) -> Reply<Picked> {
    let work = move || {
        let language = Language::current(window.app_handle());
        let dialog = window.dialog().file().set_parent(&window);
        let paths = match kind {
            PickKind::File => dialog.set_title(language.pick("Choose files", "Pilih file")).blocking_pick_files(),
            PickKind::Folder => dialog.set_title(language.pick("Choose folders", "Pilih folder")).blocking_pick_folders(),
            PickKind::Project => dialog.set_title(language.pick("Choose VS Code project folders", "Pilih folder proyek VS Code")).blocking_pick_folders(),
        };
        let mut picked = Picked { added: vec![], rejected: vec![] };
        let state = window.state::<AppState>();
        let mut all = state.candidates.lock().unwrap();
        let mine = all.entry(window.label().into()).or_default();
        for path in paths.unwrap_or_default().into_iter().filter_map(|p| p.into_path().ok()) {
            match classify(&path, kind == PickKind::Project) {
                Ok(draft) => picked.added.push(remember(mine, draft)),
                Err(e) => picked.rejected.push(Rejected {
                    label: path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned(),
                    code: match e {
                        TargetError::NotFound => "E07",
                        TargetError::NotLocal => "NOT_LOCAL",
                        TargetError::Blocked => "BLOCKED",
                        TargetError::Denied => "DENIED",
                    },
                }),
            }
        }
        picked
    };
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| fail("SAVE_FAILED"))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitInput {
    operation_id: Uuid,
    workspace_id: Option<Uuid>,
    base_revision: Option<u32>,
    name: String,
    note: String,
    icon: IconKey,
    keep_item_ids: Vec<Uuid>,
    candidate_ids: Vec<Uuid>,
}

fn commit(store: &mut Store, candidates: &Candidates, input: CommitInput) -> Reply<Saved> {
    let base = input.base_revision.unwrap_or_default();
    let mut items = Vec::new();
    if let Some(id) = input.workspace_id {
        let current = store.get(id)?;
        if current.revision != base {
            return Err(StoreError::Conflict { current: current.revision }.into());
        }
        let keep = current.items.into_iter().filter(|i| input.keep_item_ids.contains(&i.id));
        items.extend(keep.map(|i| ItemDraft {
            id: Some(i.id),
            kind: i.kind,
            label: i.label,
            locator: i.locator,
            opener_id: i.opener_id,
        }));
    }
    for id in &input.candidate_ids {
        items.push(candidates.get(id).cloned().ok_or_else(|| fail("UNKNOWN_CANDIDATE"))?);
    }
    let draft = WorkspaceDraft { name: input.name, note: input.note, icon: input.icon, items: merge(items) };
    Ok(match input.workspace_id {
        Some(id) => store.update(input.operation_id, id, base, draft)?,
        None => store.create(input.operation_id, draft)?,
    })
}

#[tauri::command(async)]
pub fn commit_workspace(window: WebviewWindow, state: State<AppState>, input: CommitInput) -> Reply<Saved> {
    let mine = state.candidates.lock().unwrap().get(window.label()).cloned().unwrap_or_default();
    match &mut *state.store.lock().unwrap() {
        Ok(store) => commit(store, &mine, input),
        Err(e) => Err(e.clone().into()),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeInput {
    operation_id: Uuid,
    workspace_id: Uuid,
    revision: u32,
    item_ids: Option<Vec<Uuid>>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Progress {
    operation_id: Uuid,
    result: ItemResult,
}

/// Operasi yang sudah tercatat hanya dibaca ulang, supaya memuat ulang jendela tidak membuka file dua kali.
#[tauri::command]
pub async fn resume(app: AppHandle, input: ResumeInput) -> Reply<Vec<ItemResult>> {
    let work = move || {
        let state = app.state::<AppState>();
        let op = input.operation_id;
        if let Some(results) = state.store(|s| s.recorded(op))? {
            return Ok(results);
        }
        let mut items = state
            .store(|s| {
                let workspace = s.get(input.workspace_id)?;
                s.begin_resume(op, input.workspace_id, input.revision)?;
                Ok(workspace)
            })?
            .items;
        let saved: Vec<_> = items.iter().filter(|i| i.kind == ItemKind::Tab).cloned().collect();
        if let Some(only) = input.item_ids {
            items.retain(|i| only.contains(&i.id));
        }
        let cancel = Arc::new(AtomicBool::new(false));
        state.running.lock().unwrap().insert(op, cancel.clone());
        let report = |r: &ItemResult| {
            let _ = state.store(|s| s.record(op, r));
            let _ = app.emit("resume-progress", Progress { operation_id: op, result: r.clone() });
        };
        let browser_of = |profile: &str| state.store(|s| s.setting(&format!("browser:{profile}"))).ok().flatten().map(Into::into);
        let current = |profile: &str| state.store(|s| s.current_profile(profile)).unwrap_or_else(|_| profile.into());
        // Tab dikirim sekaligus supaya urutan dan jendelanya terjaga. Browser yang lambat tidak menahan item lain.
        let (tabs, others): (Vec<_>, Vec<_>) = items.iter().cloned().partition(|i| i.kind == ItemKind::Tab);
        let mut results = std::thread::scope(|scope| {
            let tabs = scope.spawn(|| chrome::open(&tabs, &saved, &cancel, &browser_of, &current, &report));
            let mut results = run(&others, Arc::new(WindowsOpener), &cancel, LAUNCH_TIMEOUT, &mut |r| report(r));
            results.extend(tabs.join().unwrap_or_default());
            results
        });
        results.sort_by_key(|r| items.iter().position(|i| i.id == r.item_id));
        state.running.lock().unwrap().remove(&op);
        let _ = state.store(|s| s.finish(op));
        Ok(results)
    };
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| fail("E09"))?
}

#[tauri::command(async)]
pub fn cancel_resume(state: State<AppState>, operation_id: Uuid) {
    if let Some(cancel) = state.running.lock().unwrap().get(&operation_id) {
        cancel.store(true, SeqCst);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelinkInput {
    operation_id: Uuid,
    workspace_id: Uuid,
    revision: u32,
    item_id: Uuid,
    candidate_id: Uuid,
}

#[tauri::command(async)]
pub fn relink(window: WebviewWindow, state: State<AppState>, input: RelinkInput) -> Reply<Saved> {
    let found = state.candidates.lock().unwrap().get(window.label()).and_then(|c| c.get(&input.candidate_id)).cloned();
    let new = found.ok_or_else(|| fail("UNKNOWN_CANDIDATE"))?;
    state.store(|s| s.relink(input.operation_id, input.workspace_id, input.revision, input.item_id, new))
}

#[tauri::command(async)]
pub fn set_favorite(state: State<AppState>, id: Uuid, on: bool) -> Reply<()> {
    state.store(|s| s.set_favorite(id, on))
}

#[tauri::command(async)]
pub fn set_archived(state: State<AppState>, id: Uuid, on: bool) -> Reply<()> {
    state.store(|s| s.set_archived(id, on))
}

#[tauri::command(async)]
pub fn delete_workspace(state: State<AppState>, id: Uuid) -> Reply<()> {
    state.store(|s| s.delete(id))
}

#[tauri::command(async)]
pub fn get_interrupted(state: State<AppState>) -> Vec<Interrupted> {
    state.interrupted.lock().unwrap().clone()
}

#[derive(Serialize)]
pub struct ShortcutView {
    value: Option<String>,
    registered: bool,
}

#[tauri::command(async)]
pub fn get_shortcut(state: State<AppState>) -> ShortcutView {
    let shortcut = state.shortcut.lock().unwrap();
    ShortcutView { value: shortcut.value().map(Into::into), registered: shortcut.registered() }
}

#[tauri::command(async)]
pub fn set_shortcut(app: AppHandle, state: State<AppState>, value: Option<String>) -> Reply<()> {
    let mut shortcut = state.shortcut.lock().unwrap();
    shortcut.replace(&GlobalShortcuts(&app), value).map_err(fail)?;
    let stored = shortcut.stored();
    state.store(|s| s.set_setting("shortcut", &stored))
}

fn enable_chrome(app: &AppHandle) -> Reply<()> {
    let handle = app.clone();
    // Lokasi browser dicatat supaya tabnya bisa dibuka lagi saat browser itu belum berjalan.
    let greeted = move |profile: &str, browser: &Path| {
        let state = handle.state::<AppState>();
        let _ = state.store(|s| s.greet_browser(profile, &browser.to_string_lossy(), &chrome::profiles()));
    };
    chrome::enable(&crate::data_folder(), greeted).map_err(|_| fail("CHROME_FAILED"))
}

/// Dipanggil saat Stowy dimulai. Pendaftarannya diperbarui, karena lokasi Stowy bisa berubah.
pub fn start_chrome(app: &AppHandle) {
    let on = app.state::<AppState>().store(|s| s.setting("chrome")).ok().flatten();
    if on.as_deref() == Some("on") {
        let _ = enable_chrome(app);
    }
}

#[derive(Serialize)]
pub struct ChromeView {
    enabled: bool,
    outdated: bool,
    browsers: Vec<String>,
    folder: String,
}

#[tauri::command(async)]
pub fn get_chrome(app: AppHandle) -> Reply<ChromeView> {
    let resources = app.path().resource_dir().map_err(|_| fail("CHROME_FAILED"))?;
    let chrome::Status { enabled, outdated, browsers } = chrome::status();
    let folder = chrome::extension_folder(&resources).to_string_lossy().into_owned();
    Ok(ChromeView { enabled, outdated, browsers, folder })
}

#[tauri::command(async)]
pub fn set_chrome(app: AppHandle, state: State<AppState>, on: bool) -> Reply<()> {
    state.store(|s| s.set_setting("chrome", if on { "on" } else { "off" }))?;
    if on {
        enable_chrome(&app)
    } else {
        chrome::disable(&crate::data_folder()).map_err(|_| fail("CHROME_FAILED"))
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Default, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    pub fn load(stored: Option<String>) -> Self {
        stored.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }
    pub fn apply(self, app: &AppHandle) {
        app.set_theme(match self {
            Self::System => None,
            Self::Light => Some(tauri::Theme::Light),
            Self::Dark => Some(tauri::Theme::Dark),
        });
    }
}

#[tauri::command(async)]
pub fn get_language(state: State<AppState>) -> Reply<Language> {
    Ok(Language::load(state.store(|s| s.setting("language"))?))
}

#[tauri::command(async)]
pub fn set_language(app: AppHandle, state: State<AppState>, value: Language) -> Reply<()> {
    let stored = serde_json::to_string(&value).map_err(|_| fail("SAVE_FAILED"))?;
    state.store(|s| s.set_setting("language", &stored))?;
    // Pilihannya sudah tersimpan. Teks yang gagal berganti sekarang akan benar saat Stowy dibuka lagi.
    let _ = value.apply(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn get_theme(state: State<AppState>) -> Reply<ThemeChoice> {
    Ok(ThemeChoice::load(state.store(|s| s.setting("theme"))?))
}

#[tauri::command(async)]
pub fn set_theme(app: AppHandle, state: State<AppState>, value: ThemeChoice) -> Reply<()> {
    let stored = serde_json::to_string(&value).map_err(|_| fail("SAVE_FAILED"))?;
    state.store(|s| s.set_setting("theme", &stored))?;
    value.apply(&app);
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: &'static str,
    windows: String,
}

#[tauri::command(async)]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        windows: feedback::windows_version(),
    }
}

#[tauri::command(async)]
pub fn open_feedback(kind: FeedbackKind) -> Reply<()> {
    shell_open(&feedback::current_url(kind)).map_err(|_| fail("E08"))
}

#[tauri::command]
pub async fn install_update(app: AppHandle, version: String) -> Reply<()> {
    update::install(&app, &version).await.map_err(fail)
}

#[tauri::command(async)]
pub fn open_releases() -> Reply<()> {
    shell_open(&feedback::releases_url()).map_err(|_| fail("E08"))
}

#[tauri::command]
pub async fn open_window(
    window: WebviewWindow,
    state: State<'_, AppState>,
    screen: windows_ui::Screen,
    workspace_id: Option<Uuid>,
    operation_id: Option<Uuid>,
) -> Reply<()> {
    if let Some(op) = operation_id {
        state.interrupted.lock().unwrap().retain(|i| i.operation_id != op);
    }
    windows_ui::open(window.app_handle(), screen, workspace_id, operation_id, Some(window.label()))
        .map_err(|_| fail("WINDOW_FAILED"))
}

#[tauri::command(async)]
pub fn go_back(window: WebviewWindow) -> Reply<()> {
    windows_ui::back(&window).map_err(|_| fail("WINDOW_FAILED"))
}

#[tauri::command(async)]
pub fn hide_panel(app: AppHandle) {
    panel::hide(&app);
}

/// Halaman sudah tergambar, jadi jendelanya boleh terlihat tanpa kilatan putih.
#[tauri::command(async)]
pub fn page_ready(window: WebviewWindow) {
    if window.label() == panel::LABEL {
        panel::ready(window.app_handle());
    } else {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stowy_core::model::IconKey;
    use stowy_core::store::Store;

    fn input(candidates: Vec<Uuid>) -> CommitInput {
        CommitInput {
            operation_id: Uuid::new_v4(),
            workspace_id: None,
            base_revision: None,
            name: "Riset".into(),
            note: String::new(),
            icon: IconKey::Briefcase,
            keep_item_ids: vec![],
            candidate_ids: candidates,
        }
    }

    fn candidate(name: &str) -> (Uuid, ItemDraft) {
        let draft = ItemDraft {
            id: None,
            kind: ItemKind::File,
            label: name.into(),
            locator: format!("D:\\{name}"),
            opener_id: None,
        };
        (Uuid::new_v4(), draft)
    }

    fn temp_store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("s.db")).unwrap();
        (dir, store)
    }

    #[test]
    fn rescanning_keeps_the_same_candidate_and_hides_the_app_location() {
        let app = ItemDraft { kind: ItemKind::App, locator: r"D:\Alat\Peta.exe".into(), ..candidate("Peta").1 };
        let mut mine = HashMap::new();
        let first = remember(&mut mine, app.clone());
        assert_eq!(remember(&mut mine, app).id, first.id);
        assert_ne!(remember(&mut mine, candidate("Peta").1).id, first.id);
        assert_eq!(first.folder, "");
    }

    #[test]
    fn unreadable_theme_follows_windows() {
        assert_eq!(ThemeChoice::load(Some("\"light\"".into())), ThemeChoice::Light);
        assert_eq!(ThemeChoice::load(Some("ungu".into())), ThemeChoice::System);
        assert_eq!(ThemeChoice::load(None), ThemeChoice::System);
    }

    #[test]
    fn unknown_candidate_is_rejected() {
        let (_d, mut store) = temp_store();
        let error = commit(&mut store, &HashMap::new(), input(vec![Uuid::new_v4()])).unwrap_err();
        assert_eq!(error.code, "UNKNOWN_CANDIDATE");
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn update_keeps_chosen_items_and_adds_candidates() {
        let (_d, mut store) = temp_store();
        let candidates = HashMap::from([candidate("a.docx"), candidate("b.docx"), candidate("c.docx")]);
        let ids: Vec<_> = candidates.keys().copied().collect();
        let first = commit(&mut store, &candidates, input(ids[..2].to_vec())).unwrap();
        let kept = store.get(first.id).unwrap().items[0].clone();
        let update = || CommitInput {
            workspace_id: Some(first.id),
            base_revision: Some(1),
            keep_item_ids: vec![kept.id],
            ..input(vec![ids[2]])
        };
        let next = commit(&mut store, &candidates, update()).unwrap();
        assert_eq!((next.revision, next.item_count), (2, 2));
        assert_eq!(store.get(first.id).unwrap().items[0].id, kept.id);
        assert_eq!(commit(&mut store, &candidates, update()).unwrap_err().code, "E10");
    }

    #[test]
    fn same_place_is_saved_once() {
        let (_d, mut store) = temp_store();
        let candidates = HashMap::from([candidate("a.docx"), candidate("A.DOCX")]);
        let ids = candidates.keys().copied().collect();
        assert_eq!(commit(&mut store, &candidates, input(ids)).unwrap().item_count, 1);
    }

    #[test]
    fn store_errors_map_to_codes() {
        let id = Uuid::new_v4();
        for (error, code) in [
            (StoreError::Conflict { current: 2 }, "E10"),
            (StoreError::Unreadable, "E15"),
            (StoreError::Unverified, "E06"),
            (StoreError::NameTaken(id), "NAME_TAKEN"),
            (StoreError::Busy, "BUSY"),
            (StoreError::Archived, "ARCHIVED"),
        ] {
            assert_eq!(CommandError::from(error).code, code);
        }
        assert_eq!(CommandError::from(StoreError::NameTaken(id)).detail, Some(id.to_string()));
    }
}
