mod common;
use common::item;
use std::fs;
use std::path::Path;
use stowy_core::model::{ItemDraft, ItemKind};
use stowy_core::target::{check_app, classify, merge, TargetError};

#[test]
fn accepts_file_folder_project() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Laporan.docx");
    fs::write(&file, b"x").unwrap();
    let got = classify(&file, false).unwrap();
    assert_eq!((got.kind, got.label.as_str(), got.locator.as_str()), (ItemKind::File, "Laporan.docx", file.to_str().unwrap()));
    assert_eq!(classify(dir.path(), false).unwrap().kind, ItemKind::Folder);
    let project = classify(dir.path(), true).unwrap();
    assert_eq!((project.kind, project.opener_id.as_deref()), (ItemKind::Project, Some("vscode")));
    assert_eq!(classify(&file, true), Err(TargetError::Blocked));
}

#[test]
fn accepts_drive_root() {
    let got = classify(Path::new("C:\\"), false).unwrap();
    assert_eq!((got.kind, got.label.as_str()), (ItemKind::Folder, "C:\\"));
}

#[test]
fn blocks_programs_and_shortcuts() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a.exe", "a.LNK", "a.ps1", "a.js", "laporan.pdf.exe", "a.bat", "a.sh", "a.pyz", "a.xll", "a.jnlp", "a.rdp"] {
        let path = dir.path().join(name);
        fs::write(&path, b"x").unwrap();
        assert_eq!(classify(&path, false), Err(TargetError::Blocked), "{name}");
    }
    // Windows membuang titik di akhir, jadi ini tetap program yang sama.
    assert_eq!(classify(&dir.path().join("a.exe."), false), Err(TargetError::Blocked));
    assert_eq!(classify(&dir.path().join("a.exe::$DATA"), false), Err(TargetError::Blocked));
}

#[test]
fn blocks_network_and_relative_paths() {
    for path in [r"\\server\bagi\a.docx", r"\\?\UNC\server\bagi\a.docx", r"\\.\PhysicalDrive0", "a.docx"] {
        assert_eq!(classify(Path::new(path), false), Err(TargetError::NotLocal), "{path}");
    }
}

#[test]
fn missing_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(classify(&dir.path().join("hilang.docx"), false), Err(TargetError::NotFound));
    let unused = (b'D'..=b'Z').rev().map(|c| format!("{}:\\", c as char)).find(|d| !Path::new(d).exists()).unwrap();
    assert_eq!(classify(&Path::new(&unused).join("a.docx"), false), Err(TargetError::NotFound));
}

#[test]
fn link_to_program_is_blocked() {
    let dir = tempfile::tempdir().unwrap();
    let (program, link) = (dir.path().join("alat.exe"), dir.path().join("catatan.txt"));
    fs::write(&program, b"x").unwrap();
    if let Err(e) = std::os::windows::fs::symlink_file(&program, &link) {
        eprintln!("DILEWATI: Windows menolak membuat symlink ({e})");
        return;
    }
    assert_eq!(classify(&link, false), Err(TargetError::Blocked));
}

#[test]
fn merges_same_file() {
    let got = merge(vec![item("A.docx", "D:/x/A.docx"), item("a.docx", r"d:\X\a.docx")]);
    assert_eq!(got, vec![item("A.docx", "D:/x/A.docx")]);
}

#[test]
fn keeps_same_name_elsewhere() {
    assert_eq!(merge(vec![item("A.docx", r"D:\x\A.docx"), item("A.docx", r"D:\y\A.docx")]).len(), 2);
}

fn app(locator: &str) -> ItemDraft {
    ItemDraft { kind: ItemKind::App, ..item("Aplikasi", locator) }
}

#[test]
fn app_is_only_an_installed_app_or_a_local_program() {
    let dir = tempfile::tempdir().unwrap();
    let (program, script) = (dir.path().join("Alat.exe"), dir.path().join("Alat.bat"));
    fs::write(&program, b"x").unwrap();
    fs::write(&script, b"x").unwrap();
    let check = |locator: &str| check_app(locator);
    assert_eq!(check(r"shell:AppsFolder\com.squirrel.Discord.Discord"), Ok(()));
    assert_eq!(check(program.to_str().unwrap()), Ok(()));
    assert_eq!(check(script.to_str().unwrap()), Err(TargetError::Blocked));
    assert_eq!(check(dir.path().to_str().unwrap()), Err(TargetError::Blocked));
    assert_eq!(check(dir.path().join("hilang.exe").to_str().unwrap()), Err(TargetError::NotFound));
    for path in [r"\\server\bagi\a.exe", "a.exe", "https://contoh.id/a.exe", r"shell:startup\a.exe"] {
        assert_eq!(check(path), Err(TargetError::NotLocal), "{path}");
    }
    assert_eq!(check(r"shell:AppsFolder\"), Err(TargetError::NotLocal));
}

#[test]
fn same_app_is_merged_but_never_with_a_file() {
    let id = r"shell:AppsFolder\Chrome";
    assert_eq!(merge(vec![app(id), app(&id.to_uppercase()), item("Chrome", id)]).len(), 2);
}

#[test]
fn same_address_is_merged_per_profile_and_keeps_letter_case() {
    let tab = |url: &str, from: &str| ItemDraft { kind: ItemKind::Tab, opener_id: Some(from.into()), ..item("Tab", url) };
    let same = vec![tab("https://a.id/X", "p1/7"), tab("https://a.id/X", "p1/9")];
    assert_eq!(merge(same).len(), 1);
    let different = vec![tab("https://a.id/X", "p1/7"), tab("https://a.id/x", "p1/7"), tab("https://a.id/X", "p2/7")];
    assert_eq!(merge(different).len(), 3);
}
