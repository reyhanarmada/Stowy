#![allow(dead_code)]
use stowy_core::model::*;
use stowy_core::store::Store;

pub fn item(label: &str, locator: &str) -> ItemDraft {
    ItemDraft { id: None, kind: ItemKind::File, label: label.into(), locator: locator.into(), opener_id: None }
}

pub fn draft(name: &str, items: usize) -> WorkspaceDraft {
    WorkspaceDraft {
        name: name.into(),
        note: "Lanjutkan diagram".into(),
        icon: IconKey::Briefcase,
        items: (0..items).map(|i| item(&format!("Laporan{i}.docx"), &format!("D:\\Kuliah\\Laporan{i}.docx"))).collect(),
    }
}

pub fn temp_store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("stowy.db")).unwrap();
    (dir, store)
}
