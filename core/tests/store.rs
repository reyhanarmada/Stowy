mod common;
use common::*;
use std::collections::HashMap;
use std::fs;
use stowy_core::model::IconKey;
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

#[test]
fn reinstalled_extension_replaces_the_profile_it_left_behind() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("stowy.db")).unwrap();
    store.greet_browser("lama", "helium.exe", &[]).unwrap();
    store.greet_browser("lain", "chrome.exe", &[]).unwrap();
    assert_eq!(store.current_profile("lama").unwrap(), "lama");

    store.greet_browser("baru", "helium.exe", &[]).unwrap();
    assert_eq!(store.current_profile("lama").unwrap(), "baru");
    assert_eq!(store.current_profile("lain").unwrap(), "lain");
    store.greet_browser("terbaru", "helium.exe", &[]).unwrap();
    assert_eq!(store.current_profile("lama").unwrap(), "terbaru");
}

#[test]
fn separate_browser_profiles_stay_separate() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("stowy.db")).unwrap();
    store.greet_browser("kerja", "helium.exe", &[]).unwrap();
    // Sedang tersambung, jadi jelas bukan ekstensi yang dihapus.
    store.greet_browser("pribadi", "helium.exe", &["kerja".into()]).unwrap();
    assert_eq!(store.current_profile("kerja").unwrap(), "kerja");
    // Tadinya dikira sudah dihapus, lalu muncul lagi.
    store.greet_browser("tamu", "helium.exe", &[]).unwrap();
    assert_eq!(store.current_profile("kerja").unwrap(), "tamu");
    store.greet_browser("kerja", "helium.exe", &[]).unwrap();
    store.greet_browser("tamu", "helium.exe", &[]).unwrap();
    assert_eq!(store.current_profile("kerja").unwrap(), "kerja");
}

#[test]
fn profiles_known_before_this_rule_are_replaced_too() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("stowy.db")).unwrap();
    store.set_setting("browser:lama", "helium.exe").unwrap();
    store.set_setting("browser:baru", "helium.exe").unwrap();
    store.greet_browser("baru", "helium.exe", &[]).unwrap();
    assert_eq!(store.current_profile("lama").unwrap(), "baru");
}

#[test]
fn banners_take_turns_and_looks_survive_edits() {
    let (_d, mut s) = temp_store();
    let ids: Vec<_> = (0..11).map(|n| s.create(Uuid::new_v4(), draft(&format!("Sesi {n}"), 1)).unwrap().id).collect();
    let banners: Vec<_> = ids.iter().map(|id| s.look(*id).banner).collect();
    assert_eq!(banners, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0]);

    let item = s.get(ids[0]).unwrap().items[0].id;
    s.set_icons(ids[0], HashMap::from([(item, "ikon".into())])).unwrap();
    s.customize(ids[0], IconKey::Backpack, 7, Some("gambar".into())).unwrap();
    let w = s.get(ids[0]).unwrap();
    // Mengganti tampilan bukan revisi baru, supaya layar yang sedang terbuka tidak dianggap tertinggal.
    assert_eq!((w.icon, w.revision), (IconKey::Backpack, 1));
    let look = s.look(ids[0]);
    assert_eq!((look.banner, look.image.as_deref(), look.icons[&item].as_str()), (7, Some("gambar"), "ikon"));
    assert_eq!(s.looks().len(), 11);

    s.customize(ids[0], IconKey::Folder, 7, None).unwrap();
    assert_eq!((s.look(ids[0]).image, s.look(ids[0]).icons.len()), (None, 1));
    s.delete(ids[0]).unwrap();
    assert_eq!(s.looks().len(), 10);
    assert_eq!(s.customize(ids[0], IconKey::Folder, 1, None), Err(StoreError::NotFound));
}

#[test]
fn images_are_sealed_and_older_data_gets_a_banner() {
    let (d, mut s) = temp_store();
    let id = s.create(Uuid::new_v4(), draft("Lama", 1)).unwrap().id;
    s.customize(id, IconKey::Folder, 3, Some("rahasia-gambar".into())).unwrap();
    drop(s);
    let path = d.path().join("stowy.db");
    let db = rusqlite::Connection::open(&path).unwrap();
    let sealed: Vec<u8> = db.query_row("SELECT secret FROM look", [], |r| r.get(0)).unwrap();
    assert!(!String::from_utf8_lossy(&sealed).contains("rahasia"));
    // Seperti data dari versi sebelum ada banner.
    db.execute_batch("DROP TABLE look").unwrap();
    drop(db);
    let s = Store::open(&path).unwrap();
    assert_eq!((s.look(id).banner, s.looks().len(), s.list().unwrap().len()), (0, 1, 1));
}
