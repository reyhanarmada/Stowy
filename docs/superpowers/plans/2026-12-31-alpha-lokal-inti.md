# Alpha Lokal Inti Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Pengguna dapat menyimpan file, folder, dan proyek VS Code ke satu ruang kerja, menyalakan ulang laptop, melanjutkannya dari panel cepat, lalu memperbaruinya.

**Architecture:** Aturan data dan operasi berada di crate Rust `stowy-core` tanpa ketergantungan pada Tauri, sehingga dapat diuji tanpa membuka jendela. Aplikasi Tauri di `app/` menghubungkan inti itu dengan tray, shortcut, dialog file, dan UI React. UI hanya mengirim ID dan teks. Lokasi file dipegang host.

**Tech Stack:** Rust 2021, Tauri 2, rusqlite (SQLite bawaan), DPAPI, React 19, TypeScript, Vite, Vitest.

**Spec:** [FRD.md](../../../FRD.md) untuk perilaku, [design.md](../../../design.md) untuk tampilan, [PRD.md](../../../PRD.md) untuk cakupan, [HASIL.md](../../../prototipe/HASIL.md) untuk hasil ukur panel.

## Posisi rencana ini

Alpha di PRD mencakup beberapa bagian yang dapat berdiri sendiri, jadi dipecah menjadi beberapa rencana. Rencana berikutnya ditulis setelah rencana sebelumnya selesai, karena bentuknya bergantung pada hasil nyata.

| Rencana | Isi | Tes FRD |
|---|---|---|
| **1. Inti lokal (dokumen ini)** | File, folder, proyek, simpan, lanjutkan, perbarui, koleksi, shortcut, masukan | T01, T02, T05, T08, T14, T16–T20, T23, T32 untuk item lokal |
| 2. Aplikasi terbuka (dikerjakan lebih dulu, tanpa rencana terpisah) | Semua aplikasi terbuka beserta dokumen, folder, dan proyek yang dikenali | T33 |
| 3. Chrome (bagian dasar selesai di alpha.4, tanpa rencana terpisah; S03a, S06a, E03, dan E17 menyusul) | Ekstensi, penghubung, tab, tautan web, S03a, S06a | T03, T04, T06, T12, T13, T24, T29–T31 |
| 4. Bukti dan tata letak | Bukti terbuka, posisi jendela | T10, T12, T15 |

Simpan & tutup (F07) masuk tahap beta. Mulai saat masuk Windows, pengaturan tema, dan hapus semua data masuk sebelum beta.

**Akibat yang perlu diketahui:** tanpa rencana 3, Stowy belum bisa membuktikan sebuah file benar-benar terbuka. Hasil sukses di alpha ini ditulis **Permintaan terkirim**, bukan **Terbuka**, dan `lastResumedAt` tidak berubah.

## Global Constraints

- Windows 11 x64. Tidak meminta elevasi dan tidak membuat sambungan jaringan.
- Tidak menulis, memindahkan, menyalin, atau menghapus file pengguna.
- Nama 1–80 karakter tampak setelah dipangkas dan dinormalisasi NFC. Catatan maksimal 500. Item 1–200.
- Nama unik tanpa membedakan kapital, termasuk arsip.
- Nama, catatan, label, dan lokasi dilindungi DPAPI cakupan pengguna sebelum masuk SQLite. Log hanya memuat kode, waktu, dan versi.
- Tidak menjalankan shell. Lokasi file diteruskan sebagai satu argumen utuh.
- Maksimal dua permintaan peluncuran bersamaan, batas 15 detik per peluncuran.
- Data yang tidak terbaca tidak pernah diganti database kosong (E15).
- Panel hangat p95 ≤300 ms, memori diam ≤80 MiB, CPU diam <0,5%. Commit 50 item p95 ≤500 ms. Pencarian 100 × 50 item p95 ≤200 ms.
- WebView ditidurkan saat panel tertutup, memakai cara `tidur` pada prototipe.
- Teks antarmuka berbahasa Indonesia dan mengikuti pesan di FRD bagian 6. Nama kode berbahasa Inggris.
- Semua tugas inti dapat dijalankan dengan keyboard.
- Versi aplikasi `0.1.0-alpha.1`, hanya ditulis di `app/src-tauri/Cargo.toml`. UI, installer, dan formulir masukan membacanya dari sana.
- Stowy tidak mengirim masukan sendiri. Menu hanya membuka formulir GitHub di browser, berisi versi Stowy dan Windows saja.

## Review Focus

1. **Disk eksternal dicabut saat melanjutkan.** Item ditandai E07 dan tetap tersimpan, item lain tetap dibuka. (Task 5)
2. **File yang sama dipilih lewat penulisan lokasi berbeda**, misalnya beda kapital atau `/` dan `\`. Hasilnya satu item. (Task 4)
3. **Aplikasi mati di tengah proses melanjutkan.** Saat dibuka lagi muncul E14 dan tidak ada file yang dibuka otomatis. (Task 5)
4. **Lokasi memuat spasi, `&`, `%`, atau huruf non-Latin.** Lokasi sampai ke pembuka tanpa berubah. (Task 5)
5. **Database rusak atau berasal dari akun Windows lain.** Muncul E15 dan byte file database tidak berubah. (Task 2)

## Struktur berkas

| Berkas | Tanggung jawab |
|---|---|
| `Cargo.toml` | Workspace `core` dan `app/src-tauri`. `prototipe/panel` dikecualikan. |
| `core/src/model.rs` | Tipe data bersama |
| `core/src/validate.rs` | Aturan nama, catatan, dan jumlah |
| `core/src/crypto.rs` | Pembungkus DPAPI |
| `core/src/store.rs` | SQLite, revisi, dan catatan operasi |
| `core/src/target.rs` | Pemeriksaan lokasi file dan penggabungan duplikat |
| `core/src/search.rs` | Urutan dan pencarian |
| `core/src/resume.rs` | Antrean membuka item |
| `app/src-tauri/src/main.rs` | Penyusunan aplikasi dan tray |
| `app/src-tauri/src/panel.rs` | Jendela panel dan WebView tidur |
| `app/src-tauri/src/shortcut.rs` | Pendaftaran dan penggantian shortcut |
| `app/src-tauri/src/opener.rs` | Membuka file, folder, dan VS Code |
| `app/src-tauri/src/commands.rs` | Perintah yang boleh dipanggil UI |
| `app/src-tauri/src/feedback.rs` | Alamat formulir masukan |
| `.github/ISSUE_TEMPLATE/*.yml` | Formulir bug dan saran |
| `app/src/api.ts` | Tipe dan pemanggilan perintah |
| `app/src/screens/*.tsx` | Satu berkas per layar |

---

### Task 1: Model dan validasi

**Files:**
- Create: `Cargo.toml`, `.gitignore`, `core/Cargo.toml`, `core/src/lib.rs`, `core/src/model.rs`, `core/src/validate.rs`
- Test: di dalam `core/src/validate.rs`

**Interfaces:**
- Produces:

```rust
pub enum ItemKind { File, Folder, Project }
pub enum IconKey { Briefcase, Backpack, Folder }           // awal: Briefcase
pub struct ItemDraft { pub id: Option<Uuid>, pub kind: ItemKind, pub label: String,
                       pub locator: String, pub opener_id: Option<String> }
pub struct WorkspaceDraft { pub name: String, pub note: String, pub icon: IconKey, pub items: Vec<ItemDraft> }
pub struct Item { pub id: Uuid, pub kind: ItemKind, pub label: String, pub locator: String,
                  pub opener_id: Option<String>, pub ordinal: u32 }
pub struct Workspace { pub id: Uuid, pub name: String, pub note: String, pub icon: IconKey, pub favorite: bool,
                       pub archived_at: Option<i64>, pub revision: u32, pub created_at: i64, pub updated_at: i64,
                       pub last_resumed_at: Option<i64>, pub items: Vec<Item> }   // waktu: milidetik UTC
pub enum DraftError { NameEmpty, NameTooLong(usize), NoteTooLong(usize), NoItems, TooManyItems(usize) }
pub fn validate(draft: WorkspaceDraft) -> Result<WorkspaceDraft, DraftError>
pub fn name_key(name: &str) -> String                      // NFC lalu huruf kecil, untuk keunikan
```

- [ ] **Step 1: Siapkan workspace.** Dependensi `core`: `cargo add uuid -F v4,serde`, `cargo add serde -F derive`, `cargo add unicode-normalization unicode-segmentation`. `.gitignore` memuat `target/`, `node_modules/`, dan `app/dist/`.
- [ ] **Step 2: Tulis tes yang gagal**

```rust
#[test] fn trims_and_normalizes_name() {
    assert_eq!(validate(draft("  Cafe\u{301}  ", "", 1)).unwrap().name, "Café"); }
#[test] fn counts_visible_characters() {
    assert!(validate(draft(&"👨‍👩‍👧".repeat(80), "", 1)).is_ok());
    assert_eq!(validate(draft(&"a".repeat(81), "", 1)), Err(DraftError::NameTooLong(81))); }
#[test] fn rejects_out_of_range() {
    assert_eq!(validate(draft("   ", "", 1)), Err(DraftError::NameEmpty));
    assert_eq!(validate(draft("A", &"x".repeat(501), 1)), Err(DraftError::NoteTooLong(501)));
    assert_eq!(validate(draft("A", "", 0)), Err(DraftError::NoItems));
    assert!(validate(draft("A", "", 200)).is_ok());
    assert_eq!(validate(draft("A", "", 201)), Err(DraftError::TooManyItems(201))); }
#[test] fn name_key_ignores_case() { assert_eq!(name_key("RISET"), name_key("riset")); }
```

- [ ] **Step 3:** Jalankan `cargo test -p stowy-core`. Harapan: gagal kompilasi karena `validate` belum ada.
- [ ] **Step 4:** Implementasikan `validate` dan `name_key`. Hitung karakter tampak dengan `graphemes(true)`.
- [ ] **Step 5:** Jalankan lagi. Harapan: 4 lulus.
- [ ] **Step 6:** Commit `feat(core): add workspace model and draft validation`.

### Task 2: Penyimpanan terlindungi

**Files:**
- Create: `core/src/crypto.rs`, `core/src/store.rs`
- Test: `core/tests/store.rs`

**Interfaces:**
- Consumes: `WorkspaceDraft`, `Workspace`, `validate`, `name_key`
- Produces:

```rust
pub fn seal(plain: &[u8]) -> Result<Vec<u8>, CryptoError>  // CryptProtectData, tanpa UI
pub fn open(sealed: &[u8]) -> Result<Vec<u8>, CryptoError>
pub enum StoreError { Draft(DraftError), NameTaken(Uuid), Conflict { current: u32 }, NotFound, Busy, Archived,
                      Unreadable, Unverified, Full, Sql(String) }
pub struct Saved { pub id: Uuid, pub revision: u32, pub item_count: usize }
impl Store {
  pub fn open(path: &Path) -> Result<Store, StoreError>;
  pub fn create(&mut self, op: Uuid, draft: WorkspaceDraft) -> Result<Saved, StoreError>;
  pub fn get(&self, id: Uuid) -> Result<Workspace, StoreError>;
  pub fn list(&self) -> Result<Vec<Workspace>, StoreError>;   // termasuk arsip
}
```

Skema versi 1, dicatat di `PRAGMA user_version`:

| Tabel | Kolom |
|---|---|
| `workspace` | id, name\*, note\*, icon, favorite, archived_at, revision, created_at, updated_at, last_resumed_at |
| `item` | id, workspace_id (hapus berantai), kind, label\*, locator\*, opener_id, ordinal |
| `operation` | id, workspace_id (hapus berantai), kind, revision, item_count, phase, started_at, finished_at |
| `result` | operation_id (hapus berantai), item_id, outcome, reason_code, changed_at |
| `settings` | key, value |

Kolom bertanda \* berisi hasil `seal`. Pakai `journal_mode=WAL`, `foreign_keys=ON`, dan `synchronous=FULL`.

- [ ] **Step 1: Tulis tes yang gagal**

```rust
#[test] fn survives_reopen()              // create 8 item, tutup, Store::open lagi: get() sama persis, revision 1
#[test] fn disk_holds_no_plain_text()     // byte .db dan .db-wal tidak memuat "Analisis Sistem", "Laporan.docx", "Kuliah" (UTF-8 maupun UTF-16)
#[test] fn same_operation_saves_once()    // create dua kali dengan op sama: Saved sama, list().len() == 1
#[test] fn name_is_unique_ignoring_case() // "Riset" lalu "RISET": Err(NameTaken(id pertama))
#[test] fn full_disk_keeps_old_data()     // PRAGMA max_page_count = jumlah halaman kini; create 200 item: Err(Full); data lama terbaca
#[test] fn damaged_file_is_untouched()    // berkas berisi b"bukan sqlite": Err(Unreadable), byte berkas tetap sama
#[test] fn damaged_secret_is_unreadable() // ganti blob name dengan byte acak: list() Err(Unreadable), baris masih ada
#[test] fn newer_schema_is_untouched()    // user_version = 99: Err(Unreadable), user_version tetap 99
```

- [ ] **Step 2:** `cargo add rusqlite -F bundled`, `cargo add windows` dengan fitur `Win32_Security_Cryptography` dan `Win32_Foundation`, `cargo add --dev tempfile`. Jalankan `cargo test -p stowy-core --test store`. Harapan: gagal kompilasi.
- [ ] **Step 3:** Implementasikan `seal` dan `open` dengan `CRYPTPROTECT_UI_FORBIDDEN`.
- [ ] **Step 4:** Implementasikan `Store`. `create` memakai satu transaksi `IMMEDIATE` untuk workspace, item, dan `operation`. Keunikan nama diperiksa di dalam transaksi itu dengan membuka semua nama. Setelah commit, baca ulang revisi dan jumlah item. Jika berbeda, kembalikan `Unverified` (E06). `SQLITE_FULL` menjadi `Full`.
- [ ] **Step 5:** Jalankan lagi. Harapan: 8 lulus.
- [ ] **Step 6:** Commit `feat(core): add DPAPI-protected workspace store`.

### Task 3: Perbarui, konflik, dan siklus hidup

**Files:**
- Modify: `core/src/store.rs`
- Test: `core/tests/lifecycle.rs`

**Interfaces:**
- Consumes: `Store`, `Saved`, `StoreError`
- Produces:

```rust
pub fn update(&mut self, op: Uuid, id: Uuid, base: u32, draft: WorkspaceDraft) -> Result<Saved, StoreError>;
pub fn relink(&mut self, op: Uuid, id: Uuid, base: u32, item: Uuid, new: ItemDraft) -> Result<Saved, StoreError>;
pub fn set_favorite(&mut self, id: Uuid, on: bool) -> Result<(), StoreError>;
pub fn set_archived(&mut self, id: Uuid, on: bool) -> Result<(), StoreError>;
pub fn delete(&mut self, id: Uuid) -> Result<(), StoreError>;
```

`ItemDraft.id` berisi ID lama untuk item yang dipertahankan dan `None` untuk item baru.

- [ ] **Step 1: Tulis tes yang gagal**

```rust
#[test] fn update_adds_without_dropping()    // 8 item + 2 baru: 10 item, revision 2, ID 8 item lama tetap
#[test] fn second_editor_gets_conflict()     // dua update dengan base 1: kedua Err(Conflict { current: 2 }), isi pertama bertahan
#[test] fn unchanged_update_keeps_revision() // draft identik: revision tetap 1
#[test] fn relink_changes_only_one_item()    // locator satu item berubah, 7 lain sama, revision 2
#[test] fn favorite_keeps_revision()         // set_favorite: revision tetap 1
#[test] fn archived_must_be_restored_first() // update pada arsip: Err(Archived); setelah dipulihkan berhasil
#[test] fn delete_leaves_other_workspaces()  // dua ruang kerja berisi file sama: hapus satu, yang lain utuh, file asli masih ada
```

- [ ] **Step 2:** Jalankan `cargo test -p stowy-core --test lifecycle`. Harapan: gagal kompilasi.
- [ ] **Step 3:** Implementasikan kelima fungsi. Pemeriksaan `base` dan penulisan berada dalam satu transaksi. Pengulangan `op` mengembalikan `Saved` yang sama.
- [ ] **Step 4:** Jalankan lagi. Harapan: 7 lulus.
- [ ] **Step 5:** Commit `feat(core): add revisions, relink, archive and delete`.

### Task 4: Pemeriksaan lokasi dan pencarian

**Files:**
- Create: `core/src/target.rs`, `core/src/search.rs`
- Test: `core/tests/target.rs`, `core/tests/search.rs`

**Interfaces:**
- Consumes: `ItemDraft`, `ItemKind`, `Workspace`
- Produces:

```rust
pub enum TargetError { NotFound, NotLocal, Blocked, Denied }
pub fn classify(path: &Path, as_project: bool) -> Result<ItemDraft, TargetError>;
pub fn merge(items: Vec<ItemDraft>) -> Vec<ItemDraft>;               // gabungkan lokasi yang sama, urutan pertama menang
pub fn search(all: &[Workspace], query: &str) -> Vec<Uuid>;          // tanpa arsip
```

Aturan `classify`:
- Simpan lokasi absolut seperti yang dipilih pengguna. Identitas untuk `merge` memakai lokasi kanonis berhuruf kecil.
- Terima drive tetap dan lepasan. Tolak drive jaringan dan UNC dengan `NotLocal`. Lokasi akhir setelah tautan sistem diikuti harus lolos aturan yang sama.
- Tolak dengan `Blocked`: `exe com scr bat cmd ps1 psm1 vbs vbe js jse wsf wsh hta msi msp msix appx appinstaller lnk url pif reg cpl msc chm jar dll sys inf scf gadget application appref-ms settingcontent-ms library-ms py pyw`.
- Folder dengan `as_project` menjadi `Project` dengan `opener_id = "vscode"`.

- [ ] **Step 1: Tulis tes yang gagal**

```rust
#[test] fn accepts_file_folder_project()   // Laporan.docx -> File; folder -> Folder; folder + as_project -> Project "vscode"
#[test] fn blocks_programs_and_shortcuts() // "a.exe", "a.LNK", "a.ps1", "a.js", "laporan.pdf.exe": Err(Blocked)
#[test] fn blocks_network_paths()          // r"\\server\bagi\a.docx": Err(NotLocal)
#[test] fn missing_is_not_found()          // Err(NotFound)
#[test] fn link_to_program_is_blocked()    // symlink catatan.txt -> alat.exe: Err(Blocked); lewati dengan pesan bila Windows menolak membuat symlink
#[test] fn merges_same_file()              // "D:/x/A.docx" dan r"d:\X\a.docx": 1 item
#[test] fn keeps_same_name_elsewhere()     // dua A.docx di folder berbeda: 2 item

#[test] fn empty_query_orders_favorites_then_recent()
#[test] fn ranks_exact_then_prefix_then_other() // "riset": ["Riset", "Riset pustaka", "Catatan riset"]
#[test] fn matches_note_and_file_name()    // "laporan.docx" dan potongan catatan ditemukan; nama folder induk tidak
#[test] fn skips_archived()
#[test] fn ties_break_by_activity_then_id()
```

- [ ] **Step 2:** `cargo add dunce`, tambah fitur `windows` `Win32_Storage_FileSystem`. Jalankan `cargo test -p stowy-core --test target --test search`. Harapan: gagal kompilasi.
- [ ] **Step 3:** Implementasikan `classify` dan `merge`. Jenis drive memakai `GetDriveTypeW`.
- [ ] **Step 4:** Implementasikan `search` dengan `name_key` untuk membandingkan. Aktivitas adalah nilai terbaru dari `updated_at` dan `last_resumed_at`.
- [ ] **Step 5:** Jalankan lagi. Harapan: 12 lulus.
- [ ] **Step 6:** Commit `feat(core): add path policy and local search`.

### Task 5: Melanjutkan dan memulihkan operasi

**Files:**
- Create: `core/src/resume.rs`
- Modify: `core/src/store.rs`
- Test: `core/tests/resume.rs`

**Interfaces:**
- Consumes: `Item`, `Store`, `classify`, `TargetError`
- Produces:

```rust
pub enum Outcome { Opened, AlreadyOpen, RequestSent, NeedsAction, Skipped, Failed }
pub struct ItemResult { pub item_id: Uuid, pub outcome: Outcome, pub reason: Option<String> } // "E07", "E08", "E09"
pub enum OpenError { Missing, Denied, Other(i32) }
pub trait Opener: Send + Sync { fn open(&self, item: &Item) -> Result<(), OpenError>; }
pub fn run(items: &[Item], opener: Arc<dyn Opener>, cancel: &AtomicBool, timeout: Duration,
           on_result: &mut dyn FnMut(&ItemResult)) -> Vec<ItemResult>;

// Store
pub fn begin_resume(&mut self, op: Uuid, id: Uuid, revision: u32) -> Result<(), StoreError>; // Busy bila ada yang berjalan
pub fn record(&mut self, op: Uuid, r: &ItemResult) -> Result<(), StoreError>;
pub fn finish(&mut self, op: Uuid) -> Result<(), StoreError>;     // simpan 20 operasi terakhir, maksimal 7 hari
pub fn interrupted(&mut self) -> Result<Vec<(Uuid, Vec<ItemResult>)>, StoreError>; // menandai terputus, tidak membuka apa pun
```

| Keadaan | Hasil |
|---|---|
| Pembuka menerima permintaan | `RequestSent` |
| File atau disk tidak ada | `NeedsAction` + E07 |
| Pembuka tidak ada, akses ditolak, atau target kini terlarang | `NeedsAction` + E08 |
| Tidak ada jawaban dalam batas waktu | `RequestSent` + E09 |
| Dibatalkan sebelum dikirim | `Skipped` |

- [ ] **Step 1: Tulis tes yang gagal** dengan pembuka palsu yang mencatat panggilan

```rust
#[test] fn missing_drive_does_not_stop_others() // 3 item, satu di lokasi hilang: E07 untuk satu, 2 RequestSent
#[test] fn never_more_than_two_at_once()        // 10 item, pembuka 50 ms: puncak bersamaan == 2
#[test] fn slow_opener_is_uncertain()           // timeout 50 ms, pembuka 500 ms: RequestSent + E09, dipanggil sekali
#[test] fn cancel_stops_the_queue()             // batal setelah hasil pertama: sisa antrean Skipped, tidak dipanggil
#[test] fn crash_is_reported_not_repeated()     // begin + record 1 dari 3, buka ulang Store: interrupted() memuat 1 hasil; panggilan kedua kosong
#[test] fn one_resume_per_workspace()           // begin_resume kedua: Err(Busy)
#[test] fn path_reaches_opener_unchanged()      // r"D:\A & B\100% データ.docx" diterima persis sama
```

- [ ] **Step 2:** Jalankan `cargo test -p stowy-core --test resume`. Harapan: gagal kompilasi.
- [ ] **Step 3:** Implementasikan `run` dengan dua thread pekerja. Panggil `classify` lagi tepat sebelum membuka. Pembuka dijalankan di thread terpisah dan ditunggu dengan `recv_timeout`.
- [ ] **Step 4:** Implementasikan fungsi operasi di `Store`.
- [ ] **Step 5:** Jalankan `cargo test -p stowy-core`. Harapan: semua lulus, 7 di antaranya dari `resume`.
- [ ] **Step 6:** Commit `feat(core): add resume queue and interrupted recovery`.

### Task 6: Kerangka aplikasi, tray, dan shortcut

**Files:**
- Create: `app/package.json`, `app/vite.config.ts`, `app/index.html`, `app/src/main.tsx`, `app/src/api.ts`, `app/src/theme.css`, `app/src-tauri/Cargo.toml`, `app/src-tauri/tauri.conf.json`, `app/src-tauri/capabilities/default.json`, `app/src-tauri/src/{main,panel,shortcut,opener,commands}.rs`
- Reference: `prototipe/panel/src/main.rs` untuk `buat`, `atur_webview`, `tampilkan`, dan `sembunyikan`

**Interfaces:**
- Consumes: seluruh API `stowy-core`
- Produces `pub struct WindowsOpener;` yang mengimplementasikan `Opener`, dan perintah untuk UI. Tipe TypeScript di `api.ts` memakai camelCase dari struct yang sama.

```ts
type WorkspaceSummary = { id: string; name: string; note: string; icon: IconKey; favorite: boolean; archived: boolean;
                          revision: number; updatedAt: number; counts: { file: number; folder: number; project: number } }
type WorkspaceDetail = WorkspaceSummary & { items: { id: string; kind: ItemKind; label: string; folder: string }[] }
type Interrupted = { operationId: string; workspaceId: string; results: ItemResult[] }
type Candidate = { candidateId: string; kind: ItemKind; label: string; folder: string }
type CommandError = { code: string; detail?: string }   // "E01".."E15", "NAME_TAKEN", "NAME_EMPTY", "NAME_TOO_LONG", "NOTE_TOO_LONG", "NO_ITEMS", "TOO_MANY_ITEMS", "ARCHIVED", "BUSY"
search(query: string): Promise<WorkspaceSummary[]>
listWorkspaces(): Promise<WorkspaceSummary[]>           // termasuk arsip
getWorkspace(id: string): Promise<WorkspaceDetail>
pickItems(kind: "file" | "folder" | "project"): Promise<{ added: Candidate[]; rejected: { label: string; code: string }[] }>
commitWorkspace(input: { operationId: string; workspaceId?: string; baseRevision?: number; name: string; note: string;
                         icon: IconKey; keepItemIds: string[]; candidateIds: string[] }): Promise<Saved>
resume(input: { operationId: string; workspaceId: string; revision: number; itemIds?: string[] }): Promise<ItemResult[]>  // event "resume-progress"
cancelResume(operationId: string): Promise<void>
relink(input: { operationId: string; workspaceId: string; revision: number; itemId: string; candidateId: string }): Promise<Saved>
setFavorite(id: string, on: boolean): Promise<void>
setArchived(id: string, on: boolean): Promise<void>
deleteWorkspace(id: string): Promise<void>
getInterrupted(): Promise<Interrupted[]>
getShortcut(): Promise<{ value: string | null; registered: boolean }>
setShortcut(value: string | null): Promise<void>        // gagal E01: shortcut lama tetap aktif
openWindow(screen: "editor" | "collection" | "settings", workspaceId?: string): Promise<void>
hidePanel(): Promise<void>
```

Kandidat disimpan di memori host dan dibuang saat editor ditutup. UI tidak dapat mengirim lokasi file.

- [ ] **Step 1:** Buat proyek dengan `npm create vite@latest app -- --template react-ts`. Tambahkan `@tauri-apps/api`, `@tauri-apps/cli`, `vitest`, `jsdom`, dan `@testing-library/react`. Di Rust pasang `tauri@2`, `tauri-plugin-global-shortcut@2`, `tauri-plugin-single-instance@2`, dan `tauri-plugin-dialog@2`. Dialog hanya dipanggil dari Rust, jadi jangan beri izin dialog kepada UI.
- [ ] **Step 2: Tulis tes yang gagal** di `shortcut.rs`, `opener.rs`, dan `commands.rs`

```rust
#[test] fn taken_shortcut_keeps_the_old_one()   // pendaftar palsu menolak yang baru: Err("E01"), nilai aktif tetap yang lama
#[test] fn cleared_shortcut_stays_cleared()     // set None, muat ulang pengaturan: None, bukan nilai awal
#[test] fn vscode_gets_single_argument()        // folder berspasi menjadi satu argumen berisi lokasi utuh
#[test] fn unknown_candidate_is_rejected()      // commit dengan candidateId asing: error, list() tetap kosong
#[test] fn store_errors_map_to_codes()          // Conflict->E10, Unreadable->E15, Unverified->E06, NameTaken->NAME_TAKEN
```

- [ ] **Step 3:** Jalankan `cargo test -p stowy-app`. Harapan: gagal kompilasi.
- [ ] **Step 4:** Implementasikan `shortcut.rs`. Nilai awal `ctrl+alt+space`. Daftarkan yang baru sebelum melepas yang lama. Kegagalan saat aplikasi mulai tidak menghentikan aplikasi.
- [ ] **Step 5:** Implementasikan `panel.rs` dari cara `tidur` pada prototipe. Tampilkan jendela setelah halaman mengirim tanda siap, supaya tidak ada kilatan putih.
- [ ] **Step 6:** Implementasikan `WindowsOpener`. File dan folder memakai `ShellExecuteExW` verb `open` dengan `SEE_MASK_FLAG_NO_UI`. Proyek mencari `Code.exe` di `%LOCALAPPDATA%\Programs\Microsoft VS Code` lalu `%ProgramFiles%\Microsoft VS Code`, dan menjalankannya dengan `std::process::Command`. Jika tidak ada, kembalikan `Missing`.
- [ ] **Step 7:** Implementasikan `commands.rs` dan tray: **Panel cepat**, **Simpan sesi**, **Koleksi**, **Pengaturan**, **Keluar**. Data berada di `%LOCALAPPDATA%\Stowy\stowy.db`. Build debug memakai `Stowy-dev`. Instans kedua membuka panel instans pertama. Jika `Store::open` gagal dengan `Unreadable`, jalankan mode baca-saja dan tampilkan E15.
- [ ] **Step 8:** Tulis token warna terang dan gelap dari design.md di `theme.css` dan sertakan font Schibsted Grotesk beserta berkas OFL.
- [ ] **Step 9:** Jalankan `cargo test --workspace`. Harapan: semua lulus, 5 di antaranya dari crate aplikasi.
- [ ] **Step 10:** Jalankan `npm run tauri dev` saat `Ctrl+Alt+Space` dipakai aplikasi lain. Harapan: tray muncul, panel terbuka dari tray, dan membuka aplikasi dua kali tetap menghasilkan satu ikon tray.
- [ ] **Step 11:** Commit `feat(app): add tray app shell with configurable shortcut`.

### Task 7: Panel cepat

**Files:**
- Create: `app/src/screens/QuickPanel.tsx`, `app/src/components/Fox.tsx`
- Test: `app/src/screens/QuickPanel.test.tsx`

**Interfaces:**
- Consumes: `search`, `resume`, `getInterrupted`, `getShortcut`, `openWindow`, `hidePanel`
- Produces: `<Fox pose="melambai" | "dokumen" | "tas" | "mencari" | "senang" | "tidur" width={number} />`, selalu `aria-hidden`, dari `assets/brand/pose/`

- [ ] **Step 1: Tulis tes yang gagal** dengan `api.ts` tiruan

```tsx
it("memfokuskan pencarian saat dibuka")
it("memindahkan pilihan dengan panah dan melanjutkan dengan Enter")  // resume dipanggil sekali dengan ID baris kedua
it("tidak melakukan apa pun pada Enter tanpa hasil")
it("mengosongkan pencarian pada Escape pertama dan menutup pada Escape kedua")
it("menampilkan sambutan S01 saat belum ada ruang kerja")            // "Simpan pekerjaan yang ingin dilanjutkan"
it("meminta shortcut lain bila shortcut awal sudah dipakai")          // "Shortcut sudah digunakan." + tombol "Ganti shortcut"
it("menawarkan tinjauan untuk sesi yang terputus")                    // "Sesi sebelumnya terputus" + "Tinjau hasil", resume tidak dipanggil
```

- [ ] **Step 2:** Jalankan `npm test -- --run QuickPanel`. Harapan: gagal karena komponen belum ada.
- [ ] **Step 3:** Implementasikan layar mengikuti S02 di design.md dan Figma. Daftar memakai pola `listbox` dengan `aria-activedescendant`.
- [ ] **Step 4:** Jalankan lagi. Harapan: 7 lulus.
- [ ] **Step 5:** Commit `feat(app): add quick panel with keyboard search`.

### Task 8: Simpan dan perbarui

**Files:**
- Create: `app/src/screens/Editor.tsx`
- Test: `app/src/screens/Editor.test.tsx`

**Interfaces:**
- Consumes: `pickItems`, `commitWorkspace`, `getWorkspace`, `Fox`
- Produces: `<Editor workspaceId?: string />`

- [ ] **Step 1: Tulis tes yang gagal**

```tsx
it("mencentang item yang baru ditambahkan dan menghitungnya")         // "3 terpilih"
it("menyimpan hanya item yang dicentang")                             // candidateIds tanpa item yang dilepas
it("menampilkan hasil setelah tersimpan")                             // "3 item tersimpan. Semua jendela tetap terbuka."
it("mengirim satu operationId walau tombol diklik dua kali")
it("menjelaskan item yang ditolak")                                   // alat.exe: "Jenis file ini tidak dapat disimpan."
it("mempertahankan draf saat nama sudah dipakai")                     // tawarkan "Buka" atau "Ubah nama"
it("mengelompokkan Tersimpan dan Baru saat memperbarui")              // tombol "Perbarui 10 item"
it("mempertahankan draf saat revisi berubah")                         // E10: "Ruang kerja telah berubah." + "Tinjau perubahan"
it("bertanya sebelum membuang draf yang berubah")                     // "Lanjut edit" dan "Buang draf"
```

- [ ] **Step 2:** Jalankan `npm test -- --run Editor`. Harapan: gagal.
- [ ] **Step 3:** Implementasikan S03 dan S04 dalam satu komponen. Pada alpha ini daftar hanya berisi pilihan manual: **Tambah file**, **Tambah folder**, **Tambah proyek VS Code**. Jangan tampilkan Chrome, **Pindai ulang**, **Simpan & tutup**, atau **Ingat tata letak**, karena belum berfungsi.
- [ ] **Step 4:** Jalankan lagi. Harapan: 9 lulus.
- [ ] **Step 5:** Commit `feat(app): add save and update editor`.

### Task 9: Hasil dan perbaikan lokasi

**Files:**
- Create: `app/src/screens/ResumeResult.tsx`, `app/src/screens/Relink.tsx`
- Test: `app/src/screens/ResumeResult.test.tsx`

**Interfaces:**
- Consumes: `resume`, `cancelResume`, `pickItems`, `relink`, event `resume-progress`
- Produces: `<ResumeResult workspaceId: string operationId: string />`

- [ ] **Step 1: Tulis tes yang gagal**

```tsx
it("menampilkan catatan sebelum hasil pertama tiba")
it("tidak menyebut permintaan terkirim sebagai terbuka")              // judul "7 dari 8 permintaan terkirim", pose "mencari"
it("menawarkan cari file atau lewati untuk E07")                      // "File tidak ditemukan di lokasi terakhir."
it("menyimpan lokasi baru hanya setelah Ganti lokasi")                // relink tidak dipanggil saat file baru dipilih
it("mencoba ulang hanya item yang belum selesai")                     // itemIds berisi satu ID
it("meminta konfirmasi sebelum mengulang hasil yang belum pasti")     // E09: "Periksa jendela sebelum mencoba lagi"
it("menghentikan antrean saat dibatalkan")
```

- [ ] **Step 2:** Jalankan `npm test -- --run ResumeResult`. Harapan: gagal.
- [ ] **Step 3:** Implementasikan S06 dan S07. Kemajuan diumumkan lewat `aria-live="polite"`.
- [ ] **Step 4:** Jalankan lagi. Harapan: 7 lulus.
- [ ] **Step 5:** Commit `feat(app): add resume results and relink`.

### Task 10: Koleksi, pengaturan shortcut, dan masukan

**Files:**
- Create: `app/src/screens/Collection.tsx`, `app/src/screens/Settings.tsx`, `app/src-tauri/src/feedback.rs`, `.github/ISSUE_TEMPLATE/bug.yml`, `.github/ISSUE_TEMPLATE/saran.yml`
- Modify: `app/src-tauri/src/main.rs` (menu tray **Kirim masukan**), `app/src-tauri/src/commands.rs`, `app/src/api.ts`
- Test: `app/src/screens/Collection.test.tsx`, `app/src/screens/Settings.test.tsx`

**Interfaces:**
- Consumes: `listWorkspaces`, `getWorkspace`, `setFavorite`, `setArchived`, `deleteWorkspace`, `getShortcut`, `setShortcut`
- Produces:

```rust
pub enum FeedbackKind { Bug, Idea }
/// `repo` berasal dari `option_env!("STOWY_REPO_URL")`. None selama repo belum dibuka.
pub fn feedback_url(repo: Option<&str>, kind: FeedbackKind, version: &str, windows: &str) -> Option<String>
```

```ts
getAppInfo(): Promise<{ version: string; windows: string; feedbackReady: boolean }>
openFeedback(kind: "bug" | "idea"): Promise<void>
```

- [ ] **Step 1: Tulis tes yang gagal**

```tsx
it("memisahkan Semua, Favorit, dan Arsip")
it("mewajibkan Pulihkan sebelum Lanjutkan pada arsip")
it("menyebut nama ruang kerja dan nasib file asli sebelum menghapus") // "File asli tidak ikut terhapus."
it("menampilkan rubah tidur saat daftar kosong")
it("merekam shortcut baru")                                           // Ctrl+Alt+S -> setShortcut("ctrl+alt+s")
it("menolak shortcut tanpa Ctrl, Alt, atau Win")
it("mempertahankan shortcut lama saat yang baru sudah dipakai")       // pesan E01
it("dapat mengosongkan dan mengembalikan ke awal")
it("menjelaskan bahwa perintah aplikasi lain bisa terambil alih")
it("menampilkan versi dan membuka formulir bug atau saran")
it("menjelaskan bila formulir belum tersedia")                        // "Formulir tersedia setelah repo Stowy dibuka." + "Salin info versi"
```

```rust
#[test] fn feedback_url_has_only_versions()   // .../issues/new?template=bug.yml&versi=0.1.0-alpha.1&windows=10.0.26300, tanpa parameter lain
#[test] fn feedback_needs_a_repo()            // repo None: None
#[test] fn feedback_only_opens_github()       // "http://github.com/a/b", "https://contoh.com/a/b": None
```

- [ ] **Step 2:** Jalankan `npm test -- --run Collection Settings`. Harapan: gagal.
- [ ] **Step 3:** Implementasikan S08, bagian shortcut dari S09, dan bagian **Masukan** di S09. Kedua formulir GitHub mengingatkan bahwa laporan bersifat publik dan meminta pengguna tidak menulis nama file pribadi.
- [ ] **Step 4:** Jalankan lagi beserta `cargo test -p stowy-app`. Harapan: 11 tes UI dan 3 tes baru di Rust lulus.
- [ ] **Step 5:** Commit `feat(app): add collection, shortcut settings and feedback`.

### Task 11: Pembuktian alpha

**Files:**
- Create: `core/tests/performance.rs`, `docs/alpha/hasil-uji.md`
- Modify: `prototipe/ukur.ps1`, `FRD.md`, `design.md`

**Interfaces:**
- Consumes: aplikasi rilis dari Task 6–10

- [ ] **Step 1: Tulis tes performa**, ditandai `#[ignore]` agar hanya berjalan pada build rilis

```rust
#[test] #[ignore] fn commit_50_items_p95_under_500ms()        // 30 transaksi
#[test] #[ignore] fn search_100_by_50_p95_under_200ms()       // 50 kueri
```

- [ ] **Step 2:** Jalankan `cargo test -p stowy-core --release --test performance -- --ignored --nocapture`. Harapan: 2 lulus dengan angka p95 tercetak.
- [ ] **Step 3:** Tambahkan parameter `-Exe` ke `ukur.ps1`. Pindahkan mode `--uji` prototipe ke aplikasi di balik fitur Cargo `measure`, yang tidak ikut dalam build rilis untuk pengguna. Ukur 50 kemunculan panel, serta memori diam 2 menit lalu 10 menit sampel sesuai FRD. Harapan: p95 ≤300 ms dan rata-rata ≤80 MiB.
- [ ] **Step 4: Jalankan uji manual** dengan file sintetis dan catat hasil tiap baris di `docs/alpha/hasil-uji.md`:
  1. Simpan 8 item, nyalakan ulang Windows, lanjutkan. Catatan terlihat dan semua file terbuka.
  2. Pindahkan satu file, lanjutkan, perbaiki lokasinya, lalu coba lagi. Tujuh item lain tidak terbuka dua kali.
  3. Tambah dua item. Jumlahnya menjadi sepuluh setelah aplikasi dibuka ulang.
  4. Matikan proses Stowy saat melanjutkan. Saat dibuka lagi muncul E14 dan tidak ada file yang terbuka sendiri.
  5. Hapus satu ruang kerja. File asli dan ruang kerja lain tetap ada.
  6. Jalankan alur 1–3 hanya dengan keyboard, lalu dengan Narrator dan skala 200%.
- [ ] **Step 5:** Perbarui FRD dan design.md dengan keputusan yang sudah terbukti: WebView ditidurkan, shortcut lain diminta saat bentrok, dan sudut panel kaca mengikuti Windows.
- [ ] **Step 6:** Bangun installer NSIS per pengguna dengan `npm run tauri build`. Harapan: satu berkas `Stowy_0.1.0-alpha.1_x64-setup.exe`. Berkas ini tidak masuk git.
- [ ] **Step 7:** Commit `test: record local alpha acceptance results`.

## Selesai bila

- `cargo test --workspace` dan `npm test -- --run` lulus tanpa tes yang dilewati, kecuali tes symlink bila Windows menolaknya.
- Enam uji manual di Task 11 lulus dan angka performanya tercatat.
- Tidak ada nama file, lokasi, atau catatan yang terbaca di database dan log.
