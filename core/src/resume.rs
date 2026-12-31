//! Antrean membuka item. Jendela baru bukan bukti dokumen terbuka, jadi hasilnya "permintaan terkirim".
use crate::model::{Item, ItemKind};
use crate::target::{check_app, classify, TargetError};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;
use uuid::Uuid;

const WORKERS: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Opened,
    AlreadyOpen,
    RequestSent,
    NeedsAction,
    Skipped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemResult {
    pub item_id: Uuid,
    pub outcome: Outcome,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenError {
    Missing,
    Denied,
    Other(i32),
}

pub trait Opener: Send + Sync {
    fn open(&self, item: &Item) -> Result<(), OpenError>;
}

fn open_one(item: &Item, opener: &Arc<dyn Opener>, timeout: Duration) -> (Outcome, Option<&'static str>) {
    let found = match item.kind {
        ItemKind::App => check_app(&item.locator).map(|()| ItemKind::App),
        kind => classify(Path::new(&item.locator), kind == ItemKind::Project).map(|target| target.kind),
    };
    match found {
        Err(TargetError::NotFound) => return (Outcome::NeedsAction, Some("E07")),
        Ok(kind) if kind == item.kind => {}
        _ => return (Outcome::NeedsAction, Some("E08")),
    }
    // Thread terpisah, karena pembuka yang macet tidak dapat dihentikan dengan aman.
    let (tx, rx) = mpsc::channel();
    let (opener, item) = (opener.clone(), item.clone());
    thread::spawn(move || tx.send(opener.open(&item)));
    match rx.recv_timeout(timeout) {
        Ok(Ok(())) => (Outcome::RequestSent, None),
        Ok(Err(OpenError::Missing | OpenError::Denied)) => (Outcome::NeedsAction, Some("E08")),
        Ok(Err(OpenError::Other(_))) => (Outcome::Failed, Some("E08")),
        Err(_) => (Outcome::RequestSent, Some("E09")),
    }
}

pub fn run(
    items: &[Item],
    opener: Arc<dyn Opener>,
    cancel: &AtomicBool,
    timeout: Duration,
    on_result: &mut dyn FnMut(&ItemResult),
) -> Vec<ItemResult> {
    let next = AtomicUsize::new(0);
    let (tx, rx) = mpsc::channel();
    let mut done: Vec<(usize, ItemResult)> = thread::scope(|s| {
        for _ in 0..WORKERS {
            let (tx, next, opener) = (tx.clone(), &next, &opener);
            s.spawn(move || loop {
                let i = next.fetch_add(1, SeqCst);
                let Some(item) = items.get(i) else { break };
                let (outcome, reason) =
                    if cancel.load(SeqCst) { (Outcome::Skipped, None) } else { open_one(item, opener, timeout) };
                let _ = tx.send((i, ItemResult { item_id: item.id, outcome, reason: reason.map(Into::into) }));
            });
        }
        drop(tx);
        rx.iter().inspect(|(_, r)| on_result(r)).collect()
    });
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, r)| r).collect()
}
