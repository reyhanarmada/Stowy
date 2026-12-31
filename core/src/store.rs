//! Penyimpanan ruang kerja. Isi yang sensitif disegel DPAPI sebelum masuk SQLite.
use crate::crypto;
use crate::model::{IconKey, Item, ItemDraft, Look, Workspace, WorkspaceDraft, BANNERS};
use crate::resume::{ItemResult, Outcome};
use crate::validate::{name_key, validate, DraftError};
use rusqlite::{params, Connection, ErrorCode, OptionalExtension, Row, ToSql, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const SCHEMA_VERSION: i64 = 1;
const SCHEMA: &str = "
CREATE TABLE workspace(
  id TEXT PRIMARY KEY, secret BLOB NOT NULL, favorite INTEGER NOT NULL DEFAULT 0, archived_at INTEGER,
  revision INTEGER NOT NULL, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL, last_resumed_at INTEGER);
CREATE TABLE operation(
  id TEXT PRIMARY KEY, workspace_id TEXT NOT NULL REFERENCES workspace(id) ON DELETE CASCADE, kind TEXT NOT NULL,
  revision INTEGER NOT NULL, item_count INTEGER NOT NULL, phase TEXT NOT NULL,
  started_at INTEGER NOT NULL, finished_at INTEGER);
CREATE TABLE result(
  operation_id TEXT NOT NULL REFERENCES operation(id) ON DELETE CASCADE, item_id TEXT NOT NULL,
  outcome TEXT NOT NULL, reason_code TEXT, changed_at INTEGER NOT NULL, PRIMARY KEY(operation_id, item_id));
CREATE TABLE settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);
PRAGMA user_version = 1;";
/// Versi skema tidak naik, karena versi Stowy yang lebih lama bisa mengabaikan tabel ini.
const LOOKS: &str = "
CREATE TABLE IF NOT EXISTS look(
  workspace_id TEXT PRIMARY KEY REFERENCES workspace(id) ON DELETE CASCADE, banner INTEGER NOT NULL, secret BLOB)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    Draft(DraftError),
    NameTaken(Uuid),
    Conflict { current: u32 },
    NotFound,
    Busy,
    Archived,
    /// Data ada tetapi tidak dapat dibaca. Jangan pernah menimpanya.
    Unreadable,
    Unverified,
    Full,
    Sql(String),
}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        match e.sqlite_error_code() {
            Some(ErrorCode::DiskFull) => Self::Full,
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => Self::Unreadable,
            _ => Self::Sql(e.to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    pub id: Uuid,
    pub revision: u32,
    pub item_count: usize,
}

/// Bagian ruang kerja yang disegel sebagai satu kesatuan.
#[derive(Serialize, Deserialize)]
struct Secret {
    name: String,
    note: String,
    icon: IconKey,
    items: Vec<Item>,
}

#[derive(Serialize, Deserialize, Default)]
struct LookSecret {
    image: Option<String>,
    icons: HashMap<Uuid, String>,
}

/// Proses melanjutkan yang terputus karena aplikasi berhenti mendadak.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Interrupted {
    pub operation_id: Uuid,
    pub workspace_id: Uuid,
    pub results: Vec<ItemResult>,
}

pub struct Store {
    conn: Connection,
    /// Proses melanjutkan yang sedang berjalan dan ruang kerjanya. Tidak dibaca dari database, karena catatan selesai
    /// bisa gagal ditulis saat disk penuh.
    active: HashMap<Uuid, Uuid>,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

fn seal(w: &Workspace) -> Result<Vec<u8>, StoreError> {
    let secret = Secret { name: w.name.clone(), note: w.note.clone(), icon: w.icon, items: w.items.clone() };
    let json = serde_json::to_vec(&secret).map_err(|e| StoreError::Sql(e.to_string()))?;
    crypto::seal(&json).map_err(|_| StoreError::Sql("DPAPI menolak menyegel data".into()))
}

fn read_row(r: &Row) -> rusqlite::Result<Result<Workspace, StoreError>> {
    let (id, sealed): (String, Vec<u8>) = (r.get("id")?, r.get("secret")?);
    let secret = crypto::open(&sealed).ok().and_then(|json| serde_json::from_slice::<Secret>(&json).ok());
    let (Ok(id), Some(s)) = (Uuid::parse_str(&id), secret) else { return Ok(Err(StoreError::Unreadable)) };
    Ok(Ok(Workspace {
        id,
        name: s.name,
        note: s.note,
        icon: s.icon,
        items: s.items,
        favorite: r.get("favorite")?,
        archived_at: r.get("archived_at")?,
        revision: r.get("revision")?,
        created_at: r.get("created_at")?,
        updated_at: r.get("updated_at")?,
        last_resumed_at: r.get("last_resumed_at")?,
    }))
}

fn load_all(conn: &Connection) -> Result<Vec<Workspace>, StoreError> {
    let mut stmt = conn.prepare("SELECT * FROM workspace")?;
    let rows = stmt.query_map([], read_row)?.collect::<Result<Vec<_>, _>>()?;
    rows.into_iter().collect()
}

fn load(conn: &Connection, id: Uuid) -> Result<Workspace, StoreError> {
    conn.query_row("SELECT * FROM workspace WHERE id = ?1", [id.to_string()], read_row)
        .optional()?
        .ok_or(StoreError::NotFound)?
}

fn check_name(conn: &Connection, name: &str, except: Option<Uuid>) -> Result<(), StoreError> {
    let key = name_key(name);
    match load_all(conn)?.iter().find(|w| Some(w.id) != except && name_key(&w.name) == key) {
        Some(taken) => Err(StoreError::NameTaken(taken.id)),
        None => Ok(()),
    }
}

/// Hasil operasi simpan yang sudah pernah selesai, agar klik ganda tidak menyimpan dua kali.
fn finished_save(conn: &Connection, op: Uuid) -> Result<Option<Saved>, StoreError> {
    let row = conn
        .query_row("SELECT workspace_id, revision, item_count FROM operation WHERE id = ?1", [op.to_string()], |r| {
            Ok((r.get::<_, String>(0)?, r.get(1)?, r.get::<_, i64>(2)?))
        })
        .optional()?;
    row.map(|(id, revision, n)| {
        Ok(Saved { id: parse_id(&id)?, revision, item_count: n as usize })
    })
    .transpose()
}

fn log_save(conn: &Connection, op: Uuid, kind: &str, saved: &Saved) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO operation VALUES(?1, ?2, ?3, ?4, ?5, 'done', ?6, ?6)",
        params![op.to_string(), saved.id.to_string(), kind, saved.revision, saved.item_count as i64, now()],
    )?;
    prune(conn)
}

/// Riwayat operasi dibatasi 20 terakhir dan 7 hari. Yang terputus disimpan: tanpa catatannya, meninjau hasil
/// akan dianggap proses baru dan membuka semua file lagi.
fn prune(conn: &Connection) -> Result<(), StoreError> {
    conn.execute(
        "DELETE FROM operation WHERE phase = 'done' AND (finished_at < ?1 OR rowid NOT IN
         (SELECT rowid FROM operation WHERE phase = 'done' ORDER BY rowid DESC LIMIT 20))",
        [now() - 7 * 24 * 3600 * 1000],
    )?;
    Ok(())
}

fn check_idle(active: &HashMap<Uuid, Uuid>, id: Uuid) -> Result<(), StoreError> {
    if active.values().any(|w| *w == id) {
        return Err(StoreError::Busy);
    }
    Ok(())
}

fn parse_id(id: &str) -> Result<Uuid, StoreError> {
    Uuid::parse_str(id).map_err(|_| StoreError::Unreadable)
}

fn load_results(conn: &Connection, op: &str) -> Result<Vec<ItemResult>, StoreError> {
    let mut stmt =
        conn.prepare("SELECT item_id, outcome, reason_code FROM result WHERE operation_id = ?1 ORDER BY rowid")?;
    let rows = stmt.query_map([op], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get(2)?)))?;
    rows.map(|row| {
        let (item, outcome, reason) = row?;
        let outcome = serde_json::from_str(&outcome).map_err(|_| StoreError::Unreadable)?;
        Ok(ItemResult { item_id: parse_id(&item)?, outcome, reason })
    })
    .collect()
}

impl Store {
    pub fn open(path: &Path) -> Result<Store, StoreError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| StoreError::Sql(e.kind().to_string()))?;
        }
        let mut conn = Connection::open(path)?;
        // Periksa dulu tanpa menulis, supaya data yang tidak dikenali tetap utuh.
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let tables: i64 = conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0))?;
        if version != SCHEMA_VERSION && (version != 0 || tables != 0) {
            return Err(StoreError::Unreadable);
        }
        if version == SCHEMA_VERSION {
            load_all(&conn)?;
        }
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA foreign_keys=ON;")?;
        if version == 0 {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute_batch(SCHEMA)?;
            tx.commit()?;
        }
        let store = Store { conn, active: HashMap::new() };
        // Tampilan hanya hiasan, jadi kegagalannya tidak boleh menahan data pengguna.
        let _ = store.conn.execute_batch(LOOKS);
        store.assign_banners();
        Ok(store)
    }

    pub fn create(&mut self, op: Uuid, draft: WorkspaceDraft) -> Result<Saved, StoreError> {
        let draft = validate(draft).map_err(StoreError::Draft)?;
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(saved) = finished_save(&tx, op)? {
            return Ok(saved);
        }
        check_name(&tx, &draft.name, None)?;
        let at = now();
        let w = Workspace {
            id: Uuid::new_v4(),
            items: new_items(draft.items),
            name: draft.name,
            note: draft.note,
            icon: draft.icon,
            favorite: false,
            archived_at: None,
            revision: 1,
            created_at: at,
            updated_at: at,
            last_resumed_at: None,
        };
        tx.execute(
            "INSERT INTO workspace(id, secret, revision, created_at, updated_at) VALUES(?1, ?2, 1, ?3, ?3)",
            params![w.id.to_string(), seal(&w)?, at],
        )?;
        let saved = Saved { id: w.id, revision: 1, item_count: w.items.len() };
        log_save(&tx, op, "create", &saved)?;
        tx.commit()?;
        self.assign_banners();
        self.verify(saved)
    }

    pub fn update(&mut self, op: Uuid, id: Uuid, base: u32, draft: WorkspaceDraft) -> Result<Saved, StoreError> {
        let draft = validate(draft).map_err(StoreError::Draft)?;
        self.revise(op, "update", id, base, |w| {
            if draft.items.iter().filter_map(|d| d.id).any(|d| w.items.iter().all(|i| i.id != d)) {
                return Err(StoreError::NotFound);
            }
            w.name = draft.name;
            w.note = draft.note;
            w.icon = draft.icon;
            w.items = new_items(draft.items);
            Ok(())
        })
    }

    pub fn relink(&mut self, op: Uuid, id: Uuid, base: u32, item: Uuid, new: ItemDraft) -> Result<Saved, StoreError> {
        self.revise(op, "relink", id, base, |w| {
            let old = w.items.iter_mut().find(|i| i.id == item).ok_or(StoreError::NotFound)?;
            *old = Item { id: item, ordinal: old.ordinal, kind: new.kind, label: new.label, locator: new.locator, opener_id: new.opener_id };
            Ok(())
        })
    }

    /// Satu-satunya jalan mengubah isi: periksa revisi dasar, ubah, lalu naikkan revisi sekali.
    fn revise(
        &mut self,
        op: Uuid,
        kind: &str,
        id: Uuid,
        base: u32,
        change: impl FnOnce(&mut Workspace) -> Result<(), StoreError>,
    ) -> Result<Saved, StoreError> {
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(saved) = finished_save(&tx, op)? {
            return Ok(saved);
        }
        let old = load(&tx, id)?;
        if old.archived_at.is_some() {
            return Err(StoreError::Archived);
        }
        if old.revision != base {
            return Err(StoreError::Conflict { current: old.revision });
        }
        check_idle(&self.active, id)?;
        let mut new = old.clone();
        change(&mut new)?;
        if new == old {
            return Ok(Saved { id, revision: old.revision, item_count: old.items.len() });
        }
        check_name(&tx, &new.name, Some(id))?;
        let saved = Saved { id, revision: base + 1, item_count: new.items.len() };
        tx.execute(
            "UPDATE workspace SET secret = ?2, revision = ?3, updated_at = ?4 WHERE id = ?1",
            params![id.to_string(), seal(&new)?, saved.revision, now()],
        )?;
        log_save(&tx, op, kind, &saved)?;
        tx.commit()?;
        self.verify(saved)
    }

    /// Banner bergiliran supaya sesi yang berdekatan tidak berwajah sama.
    fn assign_banners(&self) {
        let _ = self.conn.execute(
            "INSERT INTO look(workspace_id, banner)
             SELECT id, (coalesce((SELECT banner FROM look ORDER BY rowid DESC LIMIT 1), -1)
               + row_number() OVER (ORDER BY created_at, rowid)) % ?1
             FROM workspace WHERE id NOT IN (SELECT workspace_id FROM look) ORDER BY created_at, rowid",
            [BANNERS],
        );
    }

    /// Tampilan yang tidak terbaca diganti bawaan, karena isinya tetap bisa dipakai.
    pub fn looks(&self) -> HashMap<Uuid, Look> {
        let read = || -> rusqlite::Result<HashMap<Uuid, Look>> {
            let mut stmt = self.conn.prepare("SELECT workspace_id, banner, secret FROM look")?;
            let rows = stmt.query_map([], |r| {
                let (id, banner, sealed): (String, u8, Option<Vec<u8>>) = (r.get(0)?, r.get(1)?, r.get(2)?);
                let json = sealed.and_then(|s| crypto::open(&s).ok());
                let secret: LookSecret = json.and_then(|j| serde_json::from_slice(&j).ok()).unwrap_or_default();
                Ok((id, Look { banner: banner % BANNERS, image: secret.image, icons: secret.icons }))
            })?;
            Ok(rows.flatten().filter_map(|(id, look)| Some((Uuid::parse_str(&id).ok()?, look))).collect())
        };
        read().unwrap_or_default()
    }

    pub fn look(&self, id: Uuid) -> Look {
        self.looks().remove(&id).unwrap_or_default()
    }

    fn put_look(conn: &Connection, id: Uuid, look: Look) -> Result<(), StoreError> {
        let json = serde_json::to_vec(&LookSecret { image: look.image, icons: look.icons }).map_err(|e| StoreError::Sql(e.to_string()))?;
        let sealed = crypto::seal(&json).map_err(|_| StoreError::Sql("DPAPI menolak menyegel data".into()))?;
        conn.execute(
            "INSERT INTO look VALUES(?1, ?2, ?3) ON CONFLICT(workspace_id) DO UPDATE SET banner = ?2, secret = ?3",
            params![id.to_string(), look.banner, sealed],
        )?;
        Ok(())
    }

    /// Mengganti semua ikon item ruang kerja ini.
    pub fn set_icons(&mut self, id: Uuid, icons: HashMap<Uuid, String>) -> Result<(), StoreError> {
        Self::put_look(&self.conn, id, Look { icons, ..self.look(id) })
    }

    /// Mengganti ikon, banner, dan gambar sesi. Revisinya tetap, karena isinya tidak berubah.
    pub fn customize(&mut self, id: Uuid, icon: IconKey, banner: u8, image: Option<String>) -> Result<(), StoreError> {
        let icons = self.look(id).icons;
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut w = load(&tx, id)?;
        if w.icon != icon {
            w.icon = icon;
            tx.execute("UPDATE workspace SET secret = ?2 WHERE id = ?1", params![id.to_string(), seal(&w)?])?;
        }
        Self::put_look(&tx, id, Look { banner: banner % BANNERS, image, icons })?;
        Ok(tx.commit()?)
    }

    pub fn set_favorite(&mut self, id: Uuid, on: bool) -> Result<(), StoreError> {
        self.touch("UPDATE workspace SET favorite = ?2 WHERE id = ?1", params![id.to_string(), on])
    }

    pub fn set_archived(&mut self, id: Uuid, on: bool) -> Result<(), StoreError> {
        check_idle(&self.active, id)?;
        self.touch("UPDATE workspace SET archived_at = ?2 WHERE id = ?1", params![id.to_string(), on.then(now)])
    }

    /// Menghapus catatan Stowy saja. File asli tidak pernah disentuh.
    pub fn delete(&mut self, id: Uuid) -> Result<(), StoreError> {
        check_idle(&self.active, id)?;
        self.touch("DELETE FROM workspace WHERE id = ?1", params![id.to_string()])
    }

    /// Catat dulu di database sebelum membuka apa pun, supaya operasi yang terputus dapat dikenali.
    pub fn begin_resume(&mut self, op: Uuid, id: Uuid, revision: u32) -> Result<(), StoreError> {
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let w = load(&tx, id)?;
        if w.archived_at.is_some() {
            return Err(StoreError::Archived);
        }
        if w.revision != revision {
            return Err(StoreError::Conflict { current: w.revision });
        }
        check_idle(&self.active, id)?;
        tx.execute(
            "INSERT INTO operation VALUES(?1, ?2, 'resume', ?3, ?4, 'running', ?5, NULL)",
            params![op.to_string(), id.to_string(), revision, w.items.len() as i64, now()],
        )?;
        tx.commit()?;
        self.active.insert(op, id);
        Ok(())
    }

    pub fn record(&mut self, op: Uuid, r: &ItemResult) -> Result<(), StoreError> {
        let outcome = serde_json::to_string(&r.outcome).map_err(|e| StoreError::Sql(e.to_string()))?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO result VALUES(?1, ?2, ?3, ?4, ?5)",
            params![op.to_string(), r.item_id.to_string(), outcome, r.reason, now()],
        )?;
        if matches!(r.outcome, Outcome::Opened | Outcome::AlreadyOpen) {
            tx.execute(
                "UPDATE workspace SET last_resumed_at = ?2 WHERE id = (SELECT workspace_id FROM operation WHERE id = ?1)",
                params![op.to_string(), now()],
            )?;
        }
        Ok(tx.commit()?)
    }

    /// Hasil proses melanjutkan yang sudah pernah dimulai, atau None bila belum pernah.
    pub fn recorded(&self, op: Uuid) -> Result<Option<Vec<ItemResult>>, StoreError> {
        let sql = "SELECT count(*) FROM operation WHERE id = ?1 AND kind = 'resume'";
        match self.conn.query_row(sql, [op.to_string()], |r| r.get::<_, i64>(0))? {
            0 => Ok(None),
            _ => load_results(&self.conn, &op.to_string()).map(Some),
        }
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self.conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0)).optional()?)
    }

    pub fn set_setting(&mut self, key: &str, value: &str) -> Result<(), StoreError> {
        self.conn.execute("INSERT OR REPLACE INTO settings VALUES(?1, ?2)", [key, value])?;
        Ok(())
    }

    /// Ekstensi yang dipasang ulang mendapat profil baru. Saat profil baru menyapa, profil lama di browser yang sama
    /// dianggap sudah diganti, kecuali sedang tersambung. Profil lama yang menyapa lagi kembali berdiri sendiri.
    pub fn greet_browser(&mut self, profile: &str, browser: &str, connected: &[String]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        let put = |key: String, value: &str| tx.execute("INSERT OR REPLACE INTO settings VALUES(?1, ?2)", [&key, value]);
        let own = format!("instead:{profile}");
        let known = tx.query_row("SELECT 1 FROM settings WHERE key = ?1", [&own], |_| Ok(())).optional()?.is_some();
        put(own, "")?;
        put(format!("browser:{profile}"), browser)?;
        if !known {
            let others: Vec<String> = tx
                .prepare("SELECT substr(key, 9) FROM settings WHERE key LIKE 'browser:%' AND value = ?1")?
                .query_map([browser], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
            for old in others.iter().filter(|o| *o != profile && !connected.contains(o)) {
                put(format!("instead:{old}"), profile)?;
            }
        }
        Ok(tx.commit()?)
    }

    pub fn current_profile(&self, profile: &str) -> Result<String, StoreError> {
        let instead = self.setting(&format!("instead:{profile}"))?;
        Ok(instead.filter(|p| !p.is_empty()).unwrap_or_else(|| profile.into()))
    }

    pub fn finish(&mut self, op: Uuid) -> Result<(), StoreError> {
        self.active.remove(&op);
        self.touch(
            "UPDATE operation SET phase = 'done', finished_at = ?2 WHERE id = ?1",
            params![op.to_string(), now()],
        )?;
        prune(&self.conn)
    }

    /// Dipanggil sekali saat aplikasi mulai. Hanya melaporkan, tidak membuka ulang apa pun.
    pub fn interrupted(&mut self) -> Result<Vec<Interrupted>, StoreError> {
        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut found = Vec::new();
        {
            let mut stmt = tx.prepare("SELECT id, workspace_id FROM operation WHERE phase = 'running'")?;
            for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
                let (op, id) = row?;
                let results = load_results(&tx, &op)?;
                found.push(Interrupted { operation_id: parse_id(&op)?, workspace_id: parse_id(&id)?, results });
            }
        }
        tx.execute("UPDATE operation SET phase = 'interrupted', finished_at = ?1 WHERE phase = 'running'", [now()])?;
        tx.commit()?;
        self.active.clear();
        Ok(found)
    }

    fn touch(&mut self, sql: &str, params: &[&dyn ToSql]) -> Result<(), StoreError> {
        match self.conn.execute(sql, params)? {
            0 => Err(StoreError::NotFound),
            _ => Ok(()),
        }
    }

    pub fn get(&self, id: Uuid) -> Result<Workspace, StoreError> {
        load(&self.conn, id)
    }

    /// Semua ruang kerja, termasuk arsip.
    pub fn list(&self) -> Result<Vec<Workspace>, StoreError> {
        load_all(&self.conn)
    }

    /// Baca ulang setelah commit. Hanya hasil yang cocok boleh disebut tersimpan.
    fn verify(&self, saved: Saved) -> Result<Saved, StoreError> {
        match self.get(saved.id) {
            Ok(w) if w.revision == saved.revision && w.items.len() == saved.item_count => Ok(saved),
            _ => Err(StoreError::Unverified),
        }
    }
}

fn new_items(drafts: Vec<ItemDraft>) -> Vec<Item> {
    let to_item = |(i, d): (usize, ItemDraft)| Item {
        id: d.id.unwrap_or_else(Uuid::new_v4),
        kind: d.kind,
        label: d.label,
        locator: d.locator,
        opener_id: d.opener_id,
        ordinal: i as u32,
    };
    drafts.into_iter().enumerate().map(to_item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ItemKind;

    fn draft(name: &str, items: usize) -> WorkspaceDraft {
        let item = |i| ItemDraft {
            id: None,
            kind: ItemKind::File,
            label: format!("{i}.docx"),
            locator: format!("D:\\{i}.docx"),
            opener_id: None,
        };
        WorkspaceDraft { name: name.into(), note: String::new(), icon: IconKey::Briefcase, items: (0..items).map(item).collect() }
    }

    #[test]
    fn full_disk_keeps_old_data() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(&dir.path().join("s.db")).unwrap();
        let old = store.create(Uuid::new_v4(), draft("Lama", 2)).unwrap();
        let pages: i64 = store.conn.query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap();
        store.conn.query_row(&format!("PRAGMA max_page_count={pages}"), [], |_| Ok(())).unwrap();
        assert_eq!(store.create(Uuid::new_v4(), draft("Baru", 200)), Err(StoreError::Full));
        assert_eq!(store.list().unwrap().len(), 1);
        assert_eq!(store.get(old.id).unwrap().items.len(), 2);
    }

    #[test]
    fn keeps_twenty_operations_for_seven_days() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(&dir.path().join("s.db")).unwrap();
        let id = store.create(Uuid::new_v4(), draft("A", 1)).unwrap().id;
        for _ in 0..25 {
            let op = Uuid::new_v4();
            store.begin_resume(op, id, 1).unwrap();
            store.finish(op).unwrap();
        }
        let count = |s: &Store| s.conn.query_row("SELECT count(*) FROM operation", [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(count(&store), 20);
        let old = now() - 8 * 24 * 3600 * 1000;
        store.conn.execute("UPDATE operation SET finished_at = ?1", [old]).unwrap();
        let op = Uuid::new_v4();
        store.begin_resume(op, id, 1).unwrap();
        store.finish(op).unwrap();
        assert_eq!(count(&store), 1);
    }

    #[test]
    fn damaged_secret_is_unreadable() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(&dir.path().join("s.db")).unwrap();
        store.create(Uuid::new_v4(), draft("A", 1)).unwrap();
        store.conn.execute("UPDATE workspace SET secret = x'0102'", []).unwrap();
        assert_eq!(store.list(), Err(StoreError::Unreadable));
        assert_eq!(store.create(Uuid::new_v4(), draft("B", 1)), Err(StoreError::Unreadable));
        let rows: i64 = store.conn.query_row("SELECT count(*) FROM workspace", [], |r| r.get(0)).unwrap();
        assert_eq!(rows, 1);
    }

    #[test]
    fn newer_or_foreign_schema_is_untouched() {
        let dir = tempfile::tempdir().unwrap();
        for (file, sql) in [("baru.db", "PRAGMA user_version=99"), ("asing.db", "CREATE TABLE lain(x)")] {
            let path = dir.path().join(file);
            Connection::open(&path).unwrap().execute_batch(sql).unwrap();
            let before = std::fs::read(&path).unwrap();
            assert_eq!(Store::open(&path).err(), Some(StoreError::Unreadable));
            assert_eq!(std::fs::read(&path).unwrap(), before);
        }
    }
}
