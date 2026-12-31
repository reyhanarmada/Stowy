//! Menyusun daftar "Sedang terbuka" dari jendela, dokumen, folder, dan proyek yang ditemukan Windows.
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use stowy_core::model::{ItemDraft, ItemKind};
use stowy_core::target::{check_app, classify, key};

/// Judul tab adalah judul halaman web, jadi tidak boleh dicocokkan dengan nama file di komputer.
const BROWSERS: &[&str] = &["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "zen", "helium", "chromium"];

/// Aplikasi yang mendaftarkan dokumennya, walau bukan pembuka bawaan.
const OFFICE: &[&str] = &["winword", "excel", "powerpnt", "visio"];

pub struct Window {
    pub title: String,
    pub exe: PathBuf,
    pub app_name: String,
    /// Lokasi untuk membuka aplikasinya lagi.
    pub app: String,
    /// File yang diberikan ke aplikasi saat dijalankan.
    pub args: Vec<PathBuf>,
}

#[derive(Default)]
pub struct Sources {
    pub windows: Vec<Window>,
    pub folders: Vec<PathBuf>,
    /// Dokumen yang didaftarkan aplikasinya sendiri sebagai sedang terbuka, misalnya oleh Word dan Excel.
    pub documents: Vec<PathBuf>,
    pub projects: Vec<PathBuf>,
    /// Daftar file terakhir milik Windows, yang terbaru lebih dulu.
    pub recent: Vec<PathBuf>,
}

pub struct Found {
    pub draft: ItemDraft,
    pub app: String,
    /// Lokasinya hanya dugaan dari daftar file terakhir, jadi pengguna perlu memeriksanya.
    pub guess: bool,
}

fn stem(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().to_lowercase()
}

fn name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Nama harus berdiri sendiri: "a.txt" tidak cocok dengan judul "data.txt".
pub fn mentions(title: &str, name: &str) -> bool {
    let (title, name) = (title.to_lowercase(), name.to_lowercase());
    let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    !name.is_empty()
        && title
            .match_indices(&name)
            .any(|(at, _)| edge(title[..at].chars().next_back()) && edge(title[at + name.len()..].chars().next()))
}

/// Aplikasi yang memakai file ini hanya dicatat bila bukan pembuka bawaannya.
fn opener(window: &Window, file: &Path, default_app: &dyn Fn(&Path) -> Option<PathBuf>) -> Option<String> {
    let packaged = window.exe.components().any(|c| c.as_os_str().eq_ignore_ascii_case("WindowsApps"));
    let same = default_app(file).is_some_and(|d| stem(&d) == stem(&window.exe));
    (!packaged && !same).then(|| window.exe.to_str().map(str::to_owned)).flatten()
}

fn contents(window: &Window, from: &Sources, default_app: &dyn Fn(&Path) -> Option<PathBuf>) -> Vec<Found> {
    let program = stem(&window.exe);
    let found = |draft, guess| Found { draft, app: window.app_name.clone(), guess };
    if program == "code" {
        let here = from.projects.iter().filter(|p| mentions(&window.title, &name(p)));
        let projects: Vec<_> = here.filter_map(|p| Some(found(classify(p, true).ok()?, false))).collect();
        if !projects.is_empty() {
            return projects;
        }
    }
    let file = |path: &PathBuf, guess| {
        let mut draft = classify(path, false).ok().filter(|d| d.kind == ItemKind::File)?;
        draft.opener_id = opener(window, path, default_app);
        Some(found(draft, guess))
    };
    // Judul jendela lain bisa kebetulan memuat nama dokumen, jadi dokumennya harus milik aplikasi ini.
    let owns = |p: &&PathBuf| OFFICE.contains(&program.as_str()) || default_app(p).is_some_and(|d| stem(&d) == program);
    let open = from.documents.iter().filter(owns).chain(&window.args);
    let sure: Vec<_> = open
        .filter(|p| mentions(&window.title, &name(p)) || mentions(&window.title, &stem(p)))
        .filter_map(|p| file(p, false))
        .collect();
    if !sure.is_empty() || BROWSERS.contains(&program.as_str()) {
        return sure;
    }
    let recent = from.recent.iter().filter(|p| p.extension().is_some() && mentions(&window.title, &name(p)));
    recent.filter_map(|p| file(p, true)).take(1).collect()
}

pub fn list(from: &Sources, default_app: &dyn Fn(&Path) -> Option<PathBuf>) -> Vec<Found> {
    let mut all = Vec::new();
    for window in from.windows.iter().filter(|w| stem(&w.exe) != "explorer") {
        let inside = contents(window, from, default_app);
        if inside.is_empty() && check_app(&window.app).is_ok() {
            let draft = ItemDraft {
                id: None,
                kind: ItemKind::App,
                label: window.app_name.clone(),
                locator: window.app.clone(),
                opener_id: None,
            };
            all.push(Found { draft, app: window.app_name.clone(), guess: false });
        }
        all.extend(inside);
    }
    let folders = from.folders.iter().filter_map(|p| classify(p, false).ok());
    all.extend(folders.map(|draft| Found { draft, app: "Explorer".into(), guess: false }));
    let mut seen = HashSet::new();
    all.retain(|f| seen.insert(key(&f.draft)));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Desk(tempfile::TempDir);

    impl Desk {
        fn new() -> Self {
            Self(tempfile::tempdir().unwrap())
        }
        fn file(&self, name: &str) -> PathBuf {
            let path = self.0.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, b"x").unwrap();
            path
        }
        fn window(&self, title: &str, program: &str) -> Window {
            Window {
                title: title.into(),
                exe: self.file(&format!("{program}.exe")),
                app_name: program.into(),
                app: format!(r"shell:AppsFolder\{program}"),
                args: vec![],
            }
        }
    }

    /// (jenis, label, dugaan)
    fn rows(from: &Sources) -> Vec<(ItemKind, String, bool)> {
        list(from, &|_| None).into_iter().map(|f| (f.draft.kind, f.draft.label, f.guess)).collect()
    }

    #[test]
    fn every_app_is_listed_once() {
        let desk = Desk::new();
        let windows = vec![desk.window("Umum", "Discord"), desk.window("Musik", "Spotify"), desk.window("DM", "Discord")];
        let got = rows(&Sources { windows, ..Default::default() });
        assert_eq!(got, [(ItemKind::App, "Discord".into(), false), (ItemKind::App, "Spotify".into(), false)]);
    }

    #[test]
    fn open_documents_replace_the_app_row() {
        let desk = Desk::new();
        let documents = vec![desk.file("Laporan.docx"), desk.file("CV.docx"), desk.file("Rahasia.docx")];
        let windows = vec![desk.window("Laporan.docx  -  Word", "winword"), desk.window("CV - Word", "winword")];
        let got = rows(&Sources { windows, documents, ..Default::default() });
        assert_eq!(got, [(ItemKind::File, "Laporan.docx".into(), false), (ItemKind::File, "CV.docx".into(), false)]);
    }

    #[test]
    fn another_apps_window_never_claims_an_open_document() {
        let desk = Desk::new();
        let documents = vec![desk.file("Laporan.docx")];
        let windows = vec![desk.window("#laporan", "Discord"), desk.window("Laporan.docx - Google Docs", "chrome")];
        let got = rows(&Sources { windows, documents, ..Default::default() });
        assert_eq!(got, [(ItemKind::App, "Discord".into(), false), (ItemKind::App, "chrome".into(), false)]);
    }

    #[test]
    fn unsaved_document_leaves_only_the_app() {
        let desk = Desk::new();
        let windows = vec![desk.window("Document1 - Word", "winword")];
        let got = rows(&Sources { windows, documents: vec![desk.file("Laporan.docx")], ..Default::default() });
        assert_eq!(got, [(ItemKind::App, "winword".into(), false)]);
    }

    #[test]
    fn startup_file_counts_only_while_the_title_shows_it() {
        let desk = Desk::new();
        let args = vec![desk.file("Poster.psd")];
        let window = |title| Window { args: args.clone(), ..desk.window(title, "Photoshop") };
        let kind = |title| rows(&Sources { windows: vec![window(title)], ..Default::default() })[0].0;
        assert_eq!(kind("Poster.psd @ 100%"), ItemKind::File);
        assert_eq!(kind("Lain.psd @ 100%"), ItemKind::App);
    }

    #[test]
    fn recent_file_is_a_guess_and_the_newest_wins() {
        let desk = Desk::new();
        let recent = vec![desk.file("baru/Denah.dwg"), desk.file("lama/Denah.dwg"), desk.file("nah.dwg")];
        let windows = vec![desk.window("*Denah.dwg - CAD", "cad")];
        let from = Sources { windows, recent, ..Default::default() };
        let got = list(&from, &|_| None);
        assert_eq!(got.len(), 1);
        assert!(got[0].guess);
        assert_eq!(Path::new(&got[0].draft.locator), from.recent[0]);
    }

    #[test]
    fn browser_title_never_points_to_a_local_file() {
        let desk = Desk::new();
        let windows = vec![desk.window("Laporan.docx - Google Docs - Google Chrome", "chrome")];
        let got = rows(&Sources { windows, recent: vec![desk.file("Laporan.docx")], ..Default::default() });
        assert_eq!(got, [(ItemKind::App, "chrome".into(), false)]);
    }

    #[test]
    fn vscode_window_gives_its_project() {
        let desk = Desk::new();
        let projects = vec![desk.file("SistemInformasi/a.ts"), desk.file("Lain/a.ts")];
        let projects = projects.iter().map(|p| p.parent().unwrap().to_owned()).collect();
        let windows = vec![desk.window("a.ts - SistemInformasi - Visual Studio Code", "Code")];
        let got = rows(&Sources { windows, projects, ..Default::default() });
        assert_eq!(got, [(ItemKind::Project, "SistemInformasi".into(), false)]);
    }

    #[test]
    fn explorer_gives_folders_not_an_app() {
        let desk = Desk::new();
        let folder = desk.file("Kuliah/a.txt").parent().unwrap().to_owned();
        let windows = vec![desk.window("Kuliah", "explorer")];
        let got = rows(&Sources { windows, folders: vec![folder.clone(), folder], ..Default::default() });
        assert_eq!(got, [(ItemKind::Folder, "Kuliah".into(), false)]);
    }

    #[test]
    fn a_script_open_in_an_editor_is_not_saved() {
        let desk = Desk::new();
        let windows = vec![Window { args: vec![desk.file("jalan.bat")], ..desk.window("jalan.bat - Editor", "editor") }];
        assert_eq!(rows(&Sources { windows, ..Default::default() }), [(ItemKind::App, "editor".into(), false)]);
    }

    #[test]
    fn remembers_the_app_only_when_it_is_not_the_default() {
        let desk = Desk::new();
        let windows = vec![Window { args: vec![desk.file("Foto.png")], ..desk.window("Foto.png", "Photoshop") }];
        let exe = windows[0].exe.clone();
        let from = Sources { windows, ..Default::default() };
        let saved = |default: &str| list(&from, &|_| Some(default.into()))[0].draft.opener_id.clone();
        assert_eq!(saved(r"C:\Foto.exe").as_deref(), exe.to_str());
        assert_eq!(saved(r"D:\PHOTOSHOP.exe"), None);
    }
}
