//! Alamat formulir masukan dan halaman unduhan. Stowy tidak mengirim apa pun, hanya membuka browser.
use serde::Deserialize;
use windows::Wdk::System::SystemServices::RtlGetVersion;
use windows::Win32::System::SystemInformation::OSVERSIONINFOW;

const REPO: &str = "https://github.com/reyhanarmada/stowy";

pub fn releases_url() -> String {
    format!("{REPO}/releases")
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum FeedbackKind {
    Bug,
    Idea,
}

fn feedback_url(kind: FeedbackKind, version: &str, windows: &str) -> String {
    let template = match kind {
        FeedbackKind::Bug => "bug.yml",
        FeedbackKind::Idea => "idea.yml",
    };
    format!("{REPO}/issues/new?template={template}&version={version}&windows={windows}")
}

pub fn current_url(kind: FeedbackKind) -> String {
    feedback_url(kind, env!("CARGO_PKG_VERSION"), &windows_version())
}

pub fn windows_version() -> String {
    let mut v = OSVERSIONINFOW { dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32, ..Default::default() };
    let _ = unsafe { RtlGetVersion(&mut v) };
    format!("{}.{}.{}", v.dwMajorVersion, v.dwMinorVersion, v.dwBuildNumber)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_url_has_only_versions() {
        assert_eq!(
            feedback_url(FeedbackKind::Bug, "0.1.0-alpha.1", "10.0.26300"),
            "https://github.com/reyhanarmada/stowy/issues/new?template=bug.yml&version=0.1.0-alpha.1&windows=10.0.26300"
        );
        assert!(feedback_url(FeedbackKind::Idea, "1", "2").contains("template=idea.yml"));
    }

    /// GitHub mengisi kolom lewat ID-nya, dan formulirnya harus ada dengan nama itu.
    #[test]
    fn forms_have_the_prefilled_fields() {
        let forms = [
            include_str!("../../../.github/ISSUE_TEMPLATE/bug.yml"),
            include_str!("../../../.github/ISSUE_TEMPLATE/idea.yml"),
        ];
        assert!(forms.iter().all(|f| f.contains("id: version") && f.contains("id: windows")));
    }

    #[test]
    fn windows_version_is_numeric() {
        let version = windows_version();
        assert!(version.starts_with("10.0.") && version.split('.').all(|n| n.parse::<u32>().is_ok()), "{version}");
    }
}
