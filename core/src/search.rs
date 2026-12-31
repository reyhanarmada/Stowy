use crate::model::Workspace;
use crate::validate::name_key;
use std::cmp::Reverse;
use uuid::Uuid;

/// Urutan panel cepat. Tidak mencari isi dokumen maupun folder induk, dan arsip tidak ikut.
pub fn search(all: &[Workspace], query: &str) -> Vec<Uuid> {
    let query = name_key(query);
    let rank = |w: &Workspace| -> Option<u8> {
        if query.is_empty() {
            return Some(u8::from(!w.favorite));
        }
        let name = name_key(&w.name);
        if name == query {
            Some(0)
        } else if name.starts_with(&query) {
            Some(1)
        } else {
            let found = name.contains(&query)
                || name_key(&w.note).contains(&query)
                || w.items.iter().any(|i| name_key(&i.label).contains(&query));
            found.then_some(2)
        }
    };
    let mut hits: Vec<_> = all
        .iter()
        .filter(|w| w.archived_at.is_none())
        .filter_map(|w| Some((rank(w)?, Reverse(w.updated_at.max(w.last_resumed_at.unwrap_or(0))), w.id)))
        .collect();
    hits.sort();
    hits.into_iter().map(|(_, _, id)| id).collect()
}
