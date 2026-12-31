mod common;
use common::*;
use std::fs;
use stowy_core::store::{Store, StoreError};
use uuid::Uuid;

#[test]
fn survives_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stowy.db");
    let saved = Store::open(&path).unwrap().create(Uuid::new_v4(), draft("Analisis Sistem", 8)).unwrap();
    assert_eq!((saved.revision, saved.item_count), (1, 8));

    let w = Store::open(&path).unwrap().get(saved.id).unwrap();
    assert_eq!((w.name.as_str(), w.note.as_str(), w.revision), ("Analisis Sistem", "Lanjutkan diagram", 1));
    let locators: Vec<_> = w.items.iter().map(|i| i.locator.clone()).collect();
    let expected: Vec<_> = draft("", 8).items.into_iter().map(|i| i.locator).collect();
    assert_eq!(locators, expected);
}

#[test]
fn disk_holds_no_plain_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stowy.db");
    let mut store = Store::open(&path).unwrap();
    store.create(Uuid::new_v4(), draft("Analisis Sistem", 3)).unwrap();
    let mut bytes = Vec::new();
    for f in fs::read_dir(dir.path()).unwrap() {
        bytes.extend(fs::read(f.unwrap().path()).unwrap_or_default());
    }
    assert!(bytes.len() > 4096);
    for secret in ["Analisis Sistem", "Lanjutkan diagram", "Laporan0.docx", "Kuliah"] {
        let wide: Vec<u8> = secret.encode_utf16().flat_map(u16::to_le_bytes).collect();
        for needle in [secret.as_bytes(), &wide] {
            assert!(!bytes.windows(needle.len()).any(|w| w == needle), "{secret} terbaca di disk");
        }
    }
}

#[test]
fn same_operation_saves_once() {
    let (_dir, mut store) = temp_store();
    let op = Uuid::new_v4();
    let first = store.create(op, draft("Riset", 2)).unwrap();
    assert_eq!(store.create(op, draft("Riset", 2)).unwrap(), first);
    assert_eq!(store.list().unwrap().len(), 1);
}

#[test]
fn name_is_unique_ignoring_case() {
    let (_dir, mut store) = temp_store();
    let first = store.create(Uuid::new_v4(), draft("Riset", 1)).unwrap();
    assert_eq!(store.create(Uuid::new_v4(), draft("RISET", 1)), Err(StoreError::NameTaken(first.id)));
}

#[test]
fn damaged_file_is_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stowy.db");
    fs::write(&path, b"bukan sqlite").unwrap();
    assert_eq!(Store::open(&path).err(), Some(StoreError::Unreadable));
    assert_eq!(fs::read(&path).unwrap(), b"bukan sqlite");
}

#[test]
fn settings_survive_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stowy.db");
    let mut store = Store::open(&path).unwrap();
    assert_eq!(store.setting("shortcut").unwrap(), None);
    store.set_setting("shortcut", "ctrl+alt+s").unwrap();
    store.set_setting("shortcut", "").unwrap();
    drop(store);
    assert_eq!(Store::open(&path).unwrap().setting("shortcut").unwrap().as_deref(), Some(""));
}

/// Data yang disegel akun Windows lain terlihat sama: SQLite-nya sehat, isinya tidak bisa dibuka.
#[test]
fn foreign_data_is_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stowy.db");
    Store::open(&path).unwrap().create(Uuid::new_v4(), draft("Riset", 1)).unwrap();
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch("UPDATE workspace SET secret = x'0102'; PRAGMA journal_mode=DELETE;").unwrap();
    drop(conn);
    let before = fs::read(&path).unwrap();
    assert_eq!(Store::open(&path).err(), Some(StoreError::Unreadable));
    assert_eq!(fs::read(&path).unwrap(), before);
}
