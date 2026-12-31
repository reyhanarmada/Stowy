//! Membuka item lewat Windows. Lokasi selalu diteruskan utuh, tanpa shell perintah.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use stowy_core::model::{Item, ItemKind};
use stowy_core::resume::{OpenError, Opener};
use stowy_core::target::{check_app, APPS_FOLDER};
use windows::core::{w, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_NO_ASSOCIATION};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
use windows::Win32::UI::Shell::{
    IShellItem, PathFindExtensionW, SHCreateItemFromParsingName, ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub struct WindowsOpener;

impl Opener for WindowsOpener {
    fn open(&self, item: &Item) -> Result<(), OpenError> {
        match (item.kind, &item.opener_id) {
            (ItemKind::Project, _) => {}
            (ItemKind::App, _) if !app_exists(&item.locator) => return Err(OpenError::Missing),
            (ItemKind::App, _) => return patiently(Duration::from_secs(1), || shell_open(&item.locator)),
            // Program yang sudah pindah atau meminta hak lebih tinggi diganti pembuka bawaan file ini.
            (ItemKind::File, Some(exe)) if check_app(exe).is_ok() && open_with(Path::new(exe), &item.locator).spawn().is_ok() => {
                return Ok(())
            }
            _ => return shell_open(&shell_target(item).ok_or(OpenError::Missing)?),
        }
        let exe = find_vscode().ok_or(OpenError::Missing)?;
        let started = open_with(&exe, &item.locator).spawn();
        started.map(drop).map_err(|e| OpenError::Other(e.raw_os_error().unwrap_or_default()))
    }
}

/// Windows kadang menolak sesaat, misalnya saat aplikasinya baru ditutup atau diperbarui.
/// Aman diulang, karena galat berarti aplikasinya belum dijalankan.
fn patiently(pause: Duration, mut open: impl FnMut() -> Result<(), OpenError>) -> Result<(), OpenError> {
    for wait in [pause, pause * 3] {
        match open() {
            Err(OpenError::Other(_)) => std::thread::sleep(wait),
            done => return done,
        }
    }
    open()
}

/// Windows menambahkan .exe, .bat, dan sejenisnya pada nama tanpa ekstensi, lalu menjalankan program di sebelahnya.
/// Garis miring di akhir memastikan folder dibuka sebagai folder. File tanpa ekstensi memang tidak punya aplikasi pembuka.
fn shell_target(item: &Item) -> Option<String> {
    if item.kind == ItemKind::Folder {
        return Some(format!("{}\\", item.locator.trim_end_matches(['\\', '/'])));
    }
    let wide = HSTRING::from(&item.locator);
    let extension = unsafe { PathFindExtensionW(&wide).to_string() }.ok()?;
    (extension.len() > 1).then(|| item.locator.clone())
}

/// Windows membuka folder daftar aplikasi bila ID-nya sudah tidak ada, jadi periksa dulu.
fn app_exists(locator: &str) -> bool {
    if !locator.starts_with(APPS_FOLDER) {
        return true;
    }
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let found = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(locator), None).is_ok();
        if com.is_ok() {
            CoUninitialize();
        }
        found
    }
}

pub fn find_vscode() -> Option<PathBuf> {
    [("LOCALAPPDATA", r"Programs\Microsoft VS Code\Code.exe"), ("ProgramFiles", r"Microsoft VS Code\Code.exe")]
        .into_iter()
        .filter_map(|(base, rest)| Some(PathBuf::from(std::env::var_os(base)?).join(rest)))
        .find(|exe| exe.is_file())
}

fn open_with(exe: &Path, target: &str) -> Command {
    let mut command = Command::new(exe);
    command.arg(target).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    command
}

pub fn shell_open(locator: &str) -> Result<(), OpenError> {
    let file = HSTRING::from(locator);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
        lpVerb: w!("open"),
        lpFile: PCWSTR(file.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    let result = unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let result = ShellExecuteExW(&mut info);
        if com.is_ok() {
            CoUninitialize();
        }
        result
    };
    result.map_err(|e| match e.code() {
        c if c == HRESULT::from_win32(ERROR_NO_ASSOCIATION.0) => OpenError::Missing,
        c if c == HRESULT::from_win32(ERROR_ACCESS_DENIED.0) => OpenError::Denied,
        c => OpenError::Other(c.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn program_gets_single_argument() {
        let command = open_with(Path::new(r"C:\Code.exe"), r"D:\Kuliah & Riset\Sistem Informasi");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, [r"D:\Kuliah & Riset\Sistem Informasi"]);
    }

    fn target(kind: ItemKind, locator: &str) -> Option<String> {
        shell_target(&Item { id: Default::default(), kind, label: String::new(), locator: locator.into(), opener_id: None, ordinal: 0 })
    }

    #[test]
    fn windows_cannot_swap_target_for_a_program() {
        assert_eq!(target(ItemKind::Folder, r"D:\Unduhan\Laporan").as_deref(), Some(r"D:\Unduhan\Laporan\"));
        assert_eq!(target(ItemKind::Folder, r"D:\").as_deref(), Some(r"D:\"));
        assert_eq!(target(ItemKind::File, r"D:\a b\Laporan.docx").as_deref(), Some(r"D:\a b\Laporan.docx"));
        assert_eq!(target(ItemKind::File, r"D:\.gitignore").as_deref(), Some(r"D:\.gitignore"));
        for name in ["Laporan", "Laporan.", "Rapat 1. Catatan", "Laporan. "] {
            assert_eq!(target(ItemKind::File, &format!(r"D:\v1.2\{name}")), None, "{name}");
        }
    }

    #[test]
    fn retries_only_a_passing_refusal() {
        let tries = |mut answers: Vec<Result<(), OpenError>>| {
            let before = answers.len();
            let result = patiently(Duration::ZERO, || answers.remove(0));
            (result, before - answers.len())
        };
        let busy = Err(OpenError::Other(5023));
        assert_eq!(tries(vec![busy, Ok(()), Ok(())]), (Ok(()), 2));
        assert_eq!(tries(vec![busy, busy, busy, Ok(())]), (busy, 3));
        assert_eq!(tries(vec![Err(OpenError::Denied), Ok(())]), (Err(OpenError::Denied), 1));
    }

    #[test]
    fn removed_app_is_reported_missing() {
        assert!(app_exists(r"shell:AppsFolder\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel"));
        assert!(!app_exists(r"shell:AppsFolder\Stowy.Uji.TidakAda"));
    }

    /// Membuka jendela Explorer sungguhan: cargo test -p stowy-app -- --ignored
    #[test]
    #[ignore]
    fn folder_beside_a_program_opens_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let (folder, marker) = (dir.path().join("Laporan"), dir.path().join("jalan.txt"));
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(dir.path().join("Laporan.bat"), format!("@echo x> \"{}\"", marker.display())).unwrap();
        let locator = folder.to_str().unwrap().into();
        let item = Item { id: Default::default(), kind: ItemKind::Folder, label: String::new(), locator, opener_id: None, ordinal: 0 };
        WindowsOpener.open(&item).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert!(!marker.exists());
    }

    #[test]
    fn missing_file_is_not_reported_as_sent() {
        let dir = tempfile::tempdir().unwrap();
        assert!(shell_open(dir.path().join("tidak ada.txt").to_str().unwrap()).is_err());
    }
}
