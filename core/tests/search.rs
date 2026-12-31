use stowy_core::model::*;
use stowy_core::search::search;
use uuid::Uuid;

fn ws(n: u128, name: &str, updated_at: i64) -> Workspace {
    Workspace {
        id: Uuid::from_u128(n),
        name: name.into(),
        note: String::new(),
        icon: IconKey::Briefcase,
        favorite: false,
        archived_at: None,
        revision: 1,
        created_at: 0,
        updated_at,
        last_resumed_at: None,
        items: vec![],
    }
}

fn ids(found: Vec<Uuid>) -> Vec<u128> {
    found.into_iter().map(|id| id.as_u128()).collect()
}

#[test]
fn empty_query_orders_favorites_then_recent() {
    let mut all = vec![ws(1, "A", 10), ws(2, "B", 30), ws(3, "C", 20), ws(4, "D", 5)];
    all[3].favorite = true;
    all[0].last_resumed_at = Some(40);
    assert_eq!(ids(search(&all, "  ")), [4, 1, 2, 3]);
}

#[test]
fn ranks_exact_then_prefix_then_other() {
    let all = [ws(1, "Catatan riset", 30), ws(2, "Riset pustaka", 20), ws(3, "Riset", 10), ws(4, "Lain", 40)];
    assert_eq!(ids(search(&all, "rIsEt")), [3, 2, 1]);
}

#[test]
fn matches_note_and_file_name() {
    let mut w = ws(1, "Analisis", 1);
    w.note = "Lanjutkan alur persetujuan".into();
    w.items = vec![Item {
        id: Uuid::from_u128(9),
        kind: ItemKind::File,
        label: "Laporan.docx".into(),
        locator: r"D:\Kuliah\Laporan.docx".into(),
        opener_id: None,
        ordinal: 0,
    }];
    let all = [w];
    for (query, hits) in [("laporan.docx", 1), ("alur", 1), ("kuliah", 0)] {
        assert_eq!(search(&all, query).len(), hits, "{query}");
    }
}

#[test]
fn skips_archived() {
    let mut w = ws(1, "Riset", 1);
    w.archived_at = Some(1);
    let all = [w];
    assert!(search(&all, "").is_empty() && search(&all, "riset").is_empty());
}

#[test]
fn ties_break_by_activity_then_id() {
    let all = [ws(3, "Riset C", 10), ws(2, "Riset B", 10), ws(1, "Riset A", 5)];
    assert_eq!(ids(search(&all, "riset")), [2, 3, 1]);
}
