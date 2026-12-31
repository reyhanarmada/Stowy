mod common;
use common::*;
use stowy_core::model::*;
use stowy_core::store::{Store, StoreError};
use uuid::Uuid;

/// Draf yang mempertahankan semua item ruang kerja tersimpan.
fn keep(w: &Workspace) -> WorkspaceDraft {
    let items = w.items.iter().map(|i| ItemDraft {
        id: Some(i.id),
        kind: i.kind,
        label: i.label.clone(),
        locator: i.locator.clone(),
        opener_id: i.opener_id.clone(),
    });
    WorkspaceDraft { name: w.name.clone(), note: w.note.clone(), icon: w.icon, items: items.collect() }
}

fn saved(store: &mut Store, name: &str, n: usize) -> Workspace {
    let id = store.create(Uuid::new_v4(), draft(name, n)).unwrap().id;
    store.get(id).unwrap()
}

#[test]
fn update_adds_without_dropping() {
    let (_d, mut store) = temp_store();
    let old = saved(&mut store, "Analisis", 8);
    let mut next = keep(&old);
    next.items.extend([item("Jurnal1.pdf", "D:\\Jurnal1.pdf"), item("Jurnal2.pdf", "D:\\Jurnal2.pdf")]);
    let out = store.update(Uuid::new_v4(), old.id, 1, next).unwrap();
    assert_eq!((out.revision, out.item_count), (2, 10));
    let now = store.get(old.id).unwrap();
    assert_eq!(now.items[..8], old.items[..]);
}

#[test]
fn second_editor_gets_conflict() {
    let (_d, mut store) = temp_store();
    let old = saved(&mut store, "Analisis", 2);
    let (mut a, mut b) = (keep(&old), keep(&old));
    a.note = "Dari editor pertama".into();
    b.note = "Dari editor kedua".into();
    store.update(Uuid::new_v4(), old.id, 1, a).unwrap();
    assert_eq!(store.update(Uuid::new_v4(), old.id, 1, b), Err(StoreError::Conflict { current: 2 }));
    assert_eq!(store.get(old.id).unwrap().note, "Dari editor pertama");
}

#[test]
fn unchanged_update_keeps_revision() {
    let (_d, mut store) = temp_store();
    let old = saved(&mut store, "Analisis", 2);
    assert_eq!(store.update(Uuid::new_v4(), old.id, 1, keep(&old)).unwrap().revision, 1);
    assert_eq!(store.get(old.id).unwrap(), old);
}

#[test]
fn repeated_update_operation_applies_once() {
    let (_d, mut store) = temp_store();
    let old = saved(&mut store, "Analisis", 2);
    let mut next = keep(&old);
    next.note = "Baru".into();
    let op = Uuid::new_v4();
    let first = store.update(op, old.id, 1, next.clone()).unwrap();
    assert_eq!(store.update(op, old.id, 1, next).unwrap(), first);
}

#[test]
fn update_rejects_unknown_item_and_taken_name() {
    let (_d, mut store) = temp_store();
    let old = saved(&mut store, "Analisis", 2);
    let other = saved(&mut store, "Riset", 1);
    let mut foreign = keep(&old);
    foreign.items[0].id = Some(other.items[0].id);
    assert_eq!(store.update(Uuid::new_v4(), old.id, 1, foreign), Err(StoreError::NotFound));
    let mut renamed = keep(&old);
    renamed.name = "riset".into();
    assert_eq!(store.update(Uuid::new_v4(), old.id, 1, renamed), Err(StoreError::NameTaken(other.id)));
}

#[test]
fn relink_changes_only_one_item() {
    let (_d, mut store) = temp_store();
    let old = saved(&mut store, "Analisis", 8);
    let target = old.items[3].id;
    let out = store.relink(Uuid::new_v4(), old.id, 1, target, item("Pindah.docx", "E:\\Pindah.docx")).unwrap();
    assert_eq!((out.revision, out.item_count), (2, 8));
    let now = store.get(old.id).unwrap();
    assert_eq!((now.items[3].id, now.items[3].locator.as_str()), (target, "E:\\Pindah.docx"));
    let others = |w: &Workspace| w.items.iter().filter(|i| i.id != target).cloned().collect::<Vec<_>>();
    assert_eq!(others(&now), others(&old));
}

#[test]
fn favorite_keeps_revision() {
    let (_d, mut store) = temp_store();
    let old = saved(&mut store, "Analisis", 1);
    store.set_favorite(old.id, true).unwrap();
    assert_eq!(store.get(old.id).unwrap(), Workspace { favorite: true, ..old });
    assert_eq!(store.set_favorite(Uuid::new_v4(), true), Err(StoreError::NotFound));
}

#[test]
fn archived_must_be_restored_first() {
    let (_d, mut store) = temp_store();
    let old = saved(&mut store, "Analisis", 1);
    let mut next = keep(&old);
    next.note = "Baru".into();
    store.set_archived(old.id, true).unwrap();
    assert_eq!(store.update(Uuid::new_v4(), old.id, 1, next.clone()), Err(StoreError::Archived));
    store.set_archived(old.id, false).unwrap();
    assert_eq!(store.update(Uuid::new_v4(), old.id, 1, next).unwrap().revision, 2);
}

#[test]
fn delete_leaves_other_workspaces() {
    let (dir, mut store) = temp_store();
    let file = dir.path().join("bersama.docx");
    std::fs::write(&file, b"isi").unwrap();
    let shared = |name: &str| WorkspaceDraft { items: vec![item("bersama.docx", file.to_str().unwrap())], ..draft(name, 0) };
    let a = store.create(Uuid::new_v4(), shared("A")).unwrap();
    let b = store.create(Uuid::new_v4(), shared("B")).unwrap();
    store.delete(a.id).unwrap();
    assert_eq!(store.get(a.id), Err(StoreError::NotFound));
    assert_eq!(store.get(b.id).unwrap().items.len(), 1);
    assert_eq!(std::fs::read(&file).unwrap(), b"isi");
}
