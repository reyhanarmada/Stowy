//! Aturan lokasi yang boleh disimpan dan dibuka: hanya data dan folder lokal.
use crate::model::{ItemDraft, ItemKind};
use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::{Component, Path, Prefix};
use windows::core::HSTRING;
use windows::Win32::Storage::FileSystem::GetDriveTypeW;

/// Jenis yang menjalankan sesuatu saat dibuka, bukan sekadar menampilkan data.
const BLOCKED: &[&str] = &[
    "exe", "com", "scr", "bat", "cmd", "ps1", "psm1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "hta", "msi", "msp",
    "msix", "appx", "appinstaller", "lnk", "url", "pif", "reg", "cpl", "msc", "chm", "jar", "dll", "sys", "inf", "scf",
    "gadget", "application", "appref-ms", "settingcontent-ms", "library-ms", "py", "pyw", "pyc", "pyo", "pyz", "pyzw",
    "sh", "xll", "jnlp", "diagcab", "msu", "mst", "msixbundle", "appxbundle", "xbap", "website", "ws", "wsc", "vb",
    "ahk", "hlp", "rdp",
];
const DRIVE_UNKNOWN: u32 = 0;
const DRIVE_NO_ROOT_DIR: u32 = 1;
const DRIVE_REMOTE: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetError {
    NotFound,
    NotLocal,
    Blocked,
    Denied,
}

fn check_drive(path: &Path) -> Result<(), TargetError> {
    let letter = match path.components().next() {
        Some(Component::Prefix(p)) => match p.kind() {
            Prefix::Disk(c) | Prefix::VerbatimDisk(c) => c as char,
            _ => return Err(TargetError::NotLocal),
        },
        _ => return Err(TargetError::NotLocal),
    };
    if !path.is_absolute() {
        return Err(TargetError::NotLocal);
    }
    match unsafe { GetDriveTypeW(&HSTRING::from(format!("{letter}:\\"))) } {
        DRIVE_REMOTE => Err(TargetError::NotLocal),
        DRIVE_UNKNOWN | DRIVE_NO_ROOT_DIR => Err(TargetError::NotFound),
        _ => Ok(()),
    }
}

fn check_name(path: &Path, is_dir: bool) -> Result<(), TargetError> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let extension = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    // Titik dua menandai aliran data tersembunyi, kurung kurawal menandai folder khusus shell.
    if name.contains(':') || extension.starts_with('{') || (!is_dir && BLOCKED.contains(&extension.as_str())) {
        return Err(TargetError::Blocked);
    }
    Ok(())
}

pub fn classify(path: &Path, as_project: bool) -> Result<ItemDraft, TargetError> {
    check_drive(path)?;
    check_name(path, true)?;
    let real = dunce::canonicalize(path).map_err(|e| match e.kind() {
        ErrorKind::PermissionDenied => TargetError::Denied,
        _ => TargetError::NotFound,
    })?;
    check_drive(&real)?;
    let is_dir = real.is_dir();
    check_name(path, is_dir)?;
    check_name(&real, is_dir)?;
    let kind = match (is_dir, as_project) {
        (true, true) => ItemKind::Project,
        (true, false) => ItemKind::Folder,
        (false, false) => ItemKind::File,
        (false, true) => return Err(TargetError::Blocked),
    };
    // Lokasi non-Unicode tidak bisa disimpan tanpa berubah, jadi ditolak.
    let locator = path.to_str().ok_or(TargetError::Blocked)?.to_owned();
    let label = path.file_name().map_or_else(|| locator.clone(), |n| n.to_string_lossy().into_owned());
    Ok(ItemDraft { id: None, kind, label, locator, opener_id: as_project.then(|| "vscode".into()) })
}

/// Awalan aplikasi yang terdaftar di menu Start. Tetap berlaku setelah aplikasinya diperbarui.
pub const APPS_FOLDER: &str = r"shell:AppsFolder\";

/// Lokasi item Aplikasi: ID menu Start, atau program lokal tanpa argumen.
pub fn check_app(locator: &str) -> Result<(), TargetError> {
    if locator.strip_prefix(APPS_FOLDER).is_some_and(|id| !id.is_empty()) {
        return Ok(());
    }
    let path = Path::new(locator);
    check_drive(path)?;
    let real = dunce::canonicalize(path).map_err(|_| TargetError::NotFound)?;
    check_drive(&real)?;
    let is_program = real.is_file() && real.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));
    is_program.then_some(()).ok_or(TargetError::Blocked)
}

fn identity(locator: &str) -> String {
    let real = dunce::canonicalize(locator).ok().and_then(|p| p.to_str().map(str::to_owned));
    real.unwrap_or_else(|| locator.replace('/', "\\")).to_lowercase()
}

/// Dua item dengan kunci sama menunjuk hal yang sama. Folder dan proyek di lokasi sama tetap berbeda.
pub fn key(item: &ItemDraft) -> (bool, bool, String) {
    // Huruf besar dan garis miring punya arti di alamat web, jadi tidak disamakan seperti lokasi file.
    if item.kind == ItemKind::Tab {
        let profile = item.opener_id.as_deref().unwrap_or_default().split('/').next().unwrap_or_default();
        return (false, false, format!("{profile} {}", item.locator));
    }
    (item.kind == ItemKind::Project, item.kind == ItemKind::App, identity(&item.locator))
}

/// Gabungkan item yang menunjuk lokasi sama. Yang pertama dipertahankan.
pub fn merge(items: Vec<ItemDraft>) -> Vec<ItemDraft> {
    let mut seen = HashSet::new();
    items.into_iter().filter(|i| seen.insert(key(i))).collect()
}
