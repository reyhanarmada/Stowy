use crate::model::WorkspaceDraft;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

pub const MAX_NAME: usize = 80;
pub const MAX_NOTE: usize = 500;
pub const MAX_ITEMS: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftError {
    NameEmpty,
    NameTooLong(usize),
    NoteTooLong(usize),
    NoItems,
    TooManyItems(usize),
}

pub fn validate(mut draft: WorkspaceDraft) -> Result<WorkspaceDraft, DraftError> {
    draft.name = draft.name.trim().nfc().collect();
    let name = draft.name.graphemes(true).count();
    let note = draft.note.graphemes(true).count();
    match draft.items.len() {
        _ if name == 0 => Err(DraftError::NameEmpty),
        _ if name > MAX_NAME => Err(DraftError::NameTooLong(name)),
        _ if note > MAX_NOTE => Err(DraftError::NoteTooLong(note)),
        0 => Err(DraftError::NoItems),
        n if n > MAX_ITEMS => Err(DraftError::TooManyItems(n)),
        _ => Ok(draft),
    }
}

/// Kunci pembanding nama: dua nama dengan kunci sama dianggap bentrok.
pub fn name_key(name: &str) -> String {
    name.trim().nfc().collect::<String>().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{IconKey, ItemDraft, ItemKind};

    fn draft(name: &str, note: &str, items: usize) -> WorkspaceDraft {
        let item = |i| ItemDraft {
            id: None,
            kind: ItemKind::File,
            label: format!("{i}.docx"),
            locator: format!("D:\\{i}.docx"),
            opener_id: None,
        };
        WorkspaceDraft {
            name: name.into(),
            note: note.into(),
            icon: IconKey::Briefcase,
            items: (0..items).map(item).collect(),
        }
    }

    #[test]
    fn trims_and_normalizes_name() {
        assert_eq!(validate(draft("  Cafe\u{301}  ", "", 1)).unwrap().name, "Caf\u{e9}");
    }

    #[test]
    fn counts_visible_characters() {
        assert!(validate(draft(&"👨‍👩‍👧".repeat(80), "", 1)).is_ok());
        assert_eq!(validate(draft(&"a".repeat(81), "", 1)), Err(DraftError::NameTooLong(81)));
    }

    #[test]
    fn rejects_out_of_range() {
        assert_eq!(validate(draft("   ", "", 1)), Err(DraftError::NameEmpty));
        assert_eq!(validate(draft("A", &"x".repeat(501), 1)), Err(DraftError::NoteTooLong(501)));
        assert_eq!(validate(draft("A", "", 0)), Err(DraftError::NoItems));
        assert!(validate(draft("A", "", 200)).is_ok());
        assert_eq!(validate(draft("A", "", 201)), Err(DraftError::TooManyItems(201)));
    }

    #[test]
    fn name_key_ignores_case() {
        assert_eq!(name_key("RISET"), name_key("riset"));
        assert_eq!(name_key("Cafe\u{301}"), name_key("CAF\u{c9}"));
    }
}
