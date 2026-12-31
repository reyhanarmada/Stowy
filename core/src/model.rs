use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemKind {
    File,
    Folder,
    Project,
    /// Aplikasi yang sedang berjalan saat dipilih. Isinya tidak ikut tersimpan.
    App,
    /// Tab browser. `opener_id` berisi "profil/jendela asal".
    Tab,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IconKey {
    #[default]
    Briefcase,
    Backpack,
    Folder,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDraft {
    /// ID item yang dipertahankan, atau None untuk item baru.
    pub id: Option<Uuid>,
    pub kind: ItemKind,
    pub label: String,
    pub locator: String,
    pub opener_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceDraft {
    pub name: String,
    pub note: String,
    pub icon: IconKey,
    pub items: Vec<ItemDraft>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: Uuid,
    pub kind: ItemKind,
    pub label: String,
    pub locator: String,
    pub opener_id: Option<String>,
    pub ordinal: u32,
}

/// Banyaknya gambar kepala sesi. Berkasnya ada di assets/brand/banner.
pub const BANNERS: u8 = 10;

/// Tampilan ruang kerja. Hanya hiasan, jadi terpisah dari isinya dan tidak menaikkan revisi.
/// Gambarnya berupa data URL.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Look {
    pub banner: u8,
    pub image: Option<String>,
    pub icons: HashMap<Uuid, String>,
}

/// Semua waktu dalam milidetik UTC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub id: Uuid,
    pub name: String,
    pub note: String,
    pub icon: IconKey,
    pub favorite: bool,
    pub archived_at: Option<i64>,
    pub revision: u32,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_resumed_at: Option<i64>,
    pub items: Vec<Item>,
}
