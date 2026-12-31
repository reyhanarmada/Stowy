//! Anggaran performa FRD bagian 7. Hanya bermakna pada build rilis:
//! cargo test -p stowy-core --release --test performance -- --ignored --nocapture --test-threads=1
mod common;
use common::*;
use std::time::{Duration, Instant};
use stowy_core::search::search;
use uuid::Uuid;

fn p95(label: &str, mut times: Vec<Duration>) -> Duration {
    times.sort();
    let at = |q: f64| times[(q * times.len() as f64).ceil() as usize - 1];
    println!("{label}: median {:?}, p95 {:?}, maks {:?}", at(0.5), at(0.95), at(1.0));
    at(0.95)
}

#[test]
#[ignore]
fn commit_50_items_p95_under_500ms() {
    let (_dir, mut store) = temp_store();
    let times = (0..30).map(|i| {
        let new = draft(&format!("Ruang {i}"), 50);
        let start = Instant::now();
        store.create(Uuid::new_v4(), new).unwrap();
        start.elapsed()
    });
    assert!(p95("simpan 50 item", times.collect()) < Duration::from_millis(500));
}

/// Termasuk membaca dan membuka enkripsi semua ruang kerja, seperti saat panel dibuka.
#[test]
#[ignore]
fn search_100_by_50_p95_under_200ms() {
    let (_dir, mut store) = temp_store();
    for i in 0..100 {
        store.create(Uuid::new_v4(), draft(&format!("Ruang {i}"), 50)).unwrap();
    }
    let times = (0..50).map(|i| {
        let start = Instant::now();
        let found = search(&store.list().unwrap(), &format!("Laporan{i}.docx"));
        let time = start.elapsed();
        assert_eq!(found.len(), 100);
        time
    });
    assert!(p95("cari di 100 x 50 item", times.collect()) < Duration::from_millis(200));
}
