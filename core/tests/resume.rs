mod common;
use common::*;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use stowy_core::model::*;
use stowy_core::resume::*;
use stowy_core::store::{Store, StoreError};
use uuid::Uuid;

#[derive(Default)]
struct Fake {
    delay: Duration,
    calls: Mutex<Vec<String>>,
    active: AtomicUsize,
    peak: AtomicUsize,
    fail: Option<OpenError>,
}

impl Opener for Fake {
    fn open(&self, item: &Item) -> Result<(), OpenError> {
        self.calls.lock().unwrap().push(item.locator.clone());
        self.peak.fetch_max(self.active.fetch_add(1, SeqCst) + 1, SeqCst);
        std::thread::sleep(self.delay);
        self.active.fetch_sub(1, SeqCst);
        self.fail.map_or(Ok(()), Err)
    }
}

fn files(dir: &Path, names: &[&str]) -> Vec<Item> {
    let make = |(i, n): (usize, &&str)| {
        let path = dir.join(n);
        std::fs::write(&path, b"x").unwrap();
        Item {
            id: Uuid::from_u128(i as u128 + 1),
            kind: ItemKind::File,
            label: n.to_string(),
            locator: path.to_str().unwrap().into(),
            opener_id: None,
            ordinal: i as u32,
        }
    };
    names.iter().enumerate().map(make).collect()
}

fn go(items: &[Item], fake: &Arc<Fake>, timeout_ms: u64) -> Vec<(Outcome, Option<String>)> {
    let out = run(items, fake.clone(), &AtomicBool::new(false), Duration::from_millis(timeout_ms), &mut |_| {});
    assert!(out.iter().map(|r| r.item_id).eq(items.iter().map(|i| i.id)), "urutan hasil mengikuti item");
    out.into_iter().map(|r| (r.outcome, r.reason)).collect()
}

#[test]
fn missing_drive_does_not_stop_others() {
    let dir = tempfile::tempdir().unwrap();
    let mut items = files(dir.path(), &["a.docx", "b.docx", "c.docx"]);
    let unused = (b'D'..=b'Z').rev().map(|c| format!("{}:\\", c as char)).find(|d| !Path::new(d).exists()).unwrap();
    items[1].locator = format!("{unused}b.docx");
    let fake = Arc::new(Fake::default());
    let sent = (Outcome::RequestSent, None);
    assert_eq!(go(&items, &fake, 1000), [sent.clone(), (Outcome::NeedsAction, Some("E07".into())), sent]);
    assert_eq!(fake.calls.lock().unwrap().len(), 2);
}

#[test]
fn refuses_target_that_became_a_program_or_changed_kind() {
    let dir = tempfile::tempdir().unwrap();
    let mut items = files(dir.path(), &["a.exe", "b.docx"]);
    items[1].kind = ItemKind::Folder;
    let fake = Arc::new(Fake::default());
    let blocked = (Outcome::NeedsAction, Some("E08".into()));
    assert_eq!(go(&items, &fake, 1000), [blocked.clone(), blocked]);
    assert!(fake.calls.lock().unwrap().is_empty());
}

#[test]
fn reports_missing_opener() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Arc::new(Fake { fail: Some(OpenError::Missing), ..Default::default() });
    assert_eq!(go(&files(dir.path(), &["a.vpp"]), &fake, 1000), [(Outcome::NeedsAction, Some("E08".into()))]);
}

#[test]
fn never_more_than_two_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let names: Vec<String> = (0..10).map(|i| format!("{i}.docx")).collect();
    let items = files(dir.path(), &names.iter().map(String::as_str).collect::<Vec<_>>());
    let fake = Arc::new(Fake { delay: Duration::from_millis(50), ..Default::default() });
    go(&items, &fake, 5000);
    assert_eq!((fake.peak.load(SeqCst), fake.calls.lock().unwrap().len()), (2, 10));
}

#[test]
fn slow_opener_is_uncertain() {
    let dir = tempfile::tempdir().unwrap();
    let fake = Arc::new(Fake { delay: Duration::from_millis(500), ..Default::default() });
    let out = go(&files(dir.path(), &["a.docx"]), &fake, 50);
    assert_eq!(out, [(Outcome::RequestSent, Some("E09".into()))]);
    assert_eq!(fake.calls.lock().unwrap().len(), 1);
}

#[test]
fn cancel_stops_the_queue() {
    let dir = tempfile::tempdir().unwrap();
    let names: Vec<String> = (0..10).map(|i| format!("{i}.docx")).collect();
    let items = files(dir.path(), &names.iter().map(String::as_str).collect::<Vec<_>>());
    let fake = Arc::new(Fake { delay: Duration::from_millis(50), ..Default::default() });
    let cancel = AtomicBool::new(false);
    let mut seen = 0;
    let out = run(&items, fake.clone(), &cancel, Duration::from_secs(5), &mut |_| {
        seen += 1;
        cancel.store(true, SeqCst);
    });
    let skipped = out.iter().filter(|r| r.outcome == Outcome::Skipped).count();
    let calls = fake.calls.lock().unwrap().len();
    assert_eq!((seen, skipped + calls), (10, 10));
    assert!(calls <= 4, "{calls} permintaan terkirim setelah batal");
}

#[test]
fn path_reaches_opener_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("A & B");
    std::fs::create_dir(&folder).unwrap();
    let items = files(&folder, &["100% データ %TEMP%.docx"]);
    let fake = Arc::new(Fake::default());
    go(&items, &fake, 1000);
    assert_eq!(*fake.calls.lock().unwrap(), [items[0].locator.clone()]);
}

fn result(item_id: Uuid, outcome: Outcome) -> ItemResult {
    ItemResult { item_id, outcome, reason: None }
}

#[test]
fn crash_is_reported_not_repeated() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stowy.db");
    let op = Uuid::new_v4();
    let mut store = Store::open(&path).unwrap();
    let id = store.create(Uuid::new_v4(), draft("Riset", 3)).unwrap().id;
    let first = store.get(id).unwrap().items[0].id;
    store.begin_resume(op, id, 1).unwrap();
    store.record(op, &result(first, Outcome::RequestSent)).unwrap();
    drop(store);

    let mut store = Store::open(&path).unwrap();
    let found = store.interrupted().unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].operation_id, found[0].workspace_id), (op, id));
    assert_eq!(found[0].results, [result(first, Outcome::RequestSent)]);
    assert!(store.interrupted().unwrap().is_empty());
    store.begin_resume(Uuid::new_v4(), id, 1).unwrap();
}

#[test]
fn one_resume_per_workspace() {
    let (_d, mut store) = temp_store();
    let id = store.create(Uuid::new_v4(), draft("Riset", 1)).unwrap().id;
    let op = Uuid::new_v4();
    store.begin_resume(op, id, 1).unwrap();
    assert_eq!(store.begin_resume(Uuid::new_v4(), id, 1), Err(StoreError::Busy));
    assert_eq!(store.delete(id), Err(StoreError::Busy));
    assert_eq!(store.set_archived(id, true), Err(StoreError::Busy));
    assert_eq!(store.update(Uuid::new_v4(), id, 1, draft("Lain", 1)), Err(StoreError::Busy));
    store.finish(op).unwrap();
    store.delete(id).unwrap();
}

#[test]
fn resume_needs_current_unarchived_revision() {
    let (_d, mut store) = temp_store();
    let id = store.create(Uuid::new_v4(), draft("Riset", 1)).unwrap().id;
    assert_eq!(store.begin_resume(Uuid::new_v4(), id, 2), Err(StoreError::Conflict { current: 1 }));
    store.set_archived(id, true).unwrap();
    assert_eq!(store.begin_resume(Uuid::new_v4(), id, 1), Err(StoreError::Archived));
}

#[test]
fn only_verified_results_count_as_activity() {
    let (_d, mut store) = temp_store();
    let id = store.create(Uuid::new_v4(), draft("Riset", 1)).unwrap().id;
    let item = store.get(id).unwrap().items[0].id;
    let op = Uuid::new_v4();
    store.begin_resume(op, id, 1).unwrap();
    store.record(op, &result(item, Outcome::RequestSent)).unwrap();
    assert_eq!(store.get(id).unwrap().last_resumed_at, None);
    store.record(op, &result(item, Outcome::Opened)).unwrap();
    assert!(store.get(id).unwrap().last_resumed_at.is_some());
}

#[test]
fn recorded_results_can_be_read_again() {
    let (_d, mut store) = temp_store();
    let id = store.create(Uuid::new_v4(), draft("Riset", 1)).unwrap().id;
    let item = store.get(id).unwrap().items[0].id;
    let op = Uuid::new_v4();
    assert_eq!(store.recorded(op).unwrap(), None);
    store.begin_resume(op, id, 1).unwrap();
    store.record(op, &result(item, Outcome::RequestSent)).unwrap();
    assert_eq!(store.recorded(op).unwrap(), Some(vec![result(item, Outcome::RequestSent)]));
}

#[test]
fn interrupted_results_outlive_newer_operations() {
    let (_dir, mut store) = temp_store();
    let saved = store.create(Uuid::new_v4(), draft("Lama", 1)).unwrap();
    let op = Uuid::new_v4();
    store.begin_resume(op, saved.id, 1).unwrap();
    store.interrupted().unwrap();
    for i in 0..21 {
        store.create(Uuid::new_v4(), draft(&format!("Baru {i}"), 1)).unwrap();
    }
    // Bila hilang, "Tinjau hasil" akan membuka semua file lagi.
    assert_eq!(store.recorded(op).unwrap(), Some(vec![]));
}

#[test]
fn app_is_opened_and_a_removed_program_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let mut items = files(dir.path(), &["ada.exe", "hilang.exe", "file.exe"]);
    std::fs::remove_file(dir.path().join("hilang.exe")).unwrap();
    items[0].kind = ItemKind::App;
    items[1].kind = ItemKind::App;
    let fake = Arc::new(Fake::default());
    let problem = |code: &str| (Outcome::NeedsAction, Some(code.to_string()));
    assert_eq!(go(&items, &fake, 1000), [(Outcome::RequestSent, None), problem("E07"), problem("E08")]);
    assert_eq!(*fake.calls.lock().unwrap(), [items[0].locator.clone()]);
}

#[test]
fn full_disk_at_the_end_does_not_lock_the_workspace() {
    let (dir, mut store) = temp_store();
    let id = store.create(Uuid::new_v4(), draft("Riset", 1)).unwrap().id;
    let op = Uuid::new_v4();
    store.begin_resume(op, id, 1).unwrap();
    // Meniru disk penuh: catatan selesai tidak bisa ditulis.
    let disk = rusqlite::Connection::open(dir.path().join("stowy.db")).unwrap();
    disk.execute_batch("CREATE TRIGGER penuh BEFORE UPDATE ON operation BEGIN SELECT RAISE(ABORT, 'penuh'); END").unwrap();
    assert!(store.finish(op).is_err());
    disk.execute_batch("DROP TRIGGER penuh").unwrap();
    store.begin_resume(Uuid::new_v4(), id, 1).unwrap();
}
