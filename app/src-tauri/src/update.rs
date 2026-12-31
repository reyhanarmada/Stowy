//! Memasang versi baru dari GitHub Releases. Installernya hanya dijalankan bila tanda tangannya cocok dengan kunci
//! publik di tauri.conf.json dan dibuat untuk nomor versi yang diminta.
use crate::{is_editing, is_resuming, TRAY};
use tauri::{AppHandle, Url};
use tauri_plugin_updater::UpdaterExt;

/// Alamat lain hanya untuk menguji, dan ditentukan saat program dibangun.
const DOWNLOADS: &str = match option_env!("STOWY_DOWNLOADS") {
    Some(url) => url,
    None => "https://github.com/reyhanarmada/stowy/releases/download",
};

fn manifest_url(version: &str) -> Option<Url> {
    let safe = |c: char| c.is_ascii_alphanumeric() || ".-".contains(c);
    let valid = version.starts_with(|c: char| c.is_ascii_digit()) && version.chars().all(safe);
    valid.then(|| format!("{DOWNLOADS}/v{version}/latest.json").parse().ok()).flatten()
}

/// Bila berhasil, fungsi ini tidak kembali: Stowy keluar dan installer membukanya lagi.
pub async fn install(app: &AppHandle, version: &str) -> Result<(), &'static str> {
    let busy = || is_resuming(app) || is_editing(app);
    if busy() {
        return Err("UPDATE_BUSY");
    }
    let failed = |_| "UPDATE_FAILED";
    let url = manifest_url(version).ok_or("UPDATE_FAILED")?;
    let tray = |visible| app.tray_by_id(TRAY).map(|t| t.set_visible(visible));
    let handle = app.clone();
    let updater = app
        .updater_builder()
        .endpoints(vec![url])
        .map_err(failed)?
        // Prosesnya langsung berhenti setelah ini, jadi ikon tray dihapus dulu supaya tidak tertinggal.
        .on_before_exit(move || {
            let _ = handle.tray_by_id(TRAY).map(|t| t.set_visible(false));
        })
        .build()
        .map_err(failed)?;
    let update = updater.check().await.map_err(failed)?.ok_or("UPDATE_FAILED")?;
    let installer = update.download(|_, _| {}, || {}).await.map_err(failed)?;
    // Unduhannya bisa lama, dan sementara itu pengguna bisa mulai menyimpan sesi.
    if busy() {
        return Err("UPDATE_BUSY");
    }
    let result = update.install(installer).map_err(failed);
    let _ = tray(true);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_comes_only_from_a_stowy_release() {
        let url = |v| manifest_url(v).map(String::from);
        let expected = "https://github.com/reyhanarmada/stowy/releases/download/v0.1.0-alpha.12/latest.json";
        assert_eq!(url("0.1.0-alpha.12").as_deref(), Some(expected));
        for bad in ["", "../../lain", "1/../../../x", "1?x", "1#x", "1%2f..", "v1.0.0", "1 0"] {
            assert_eq!(url(bad), None, "{bad}");
        }
    }

    #[test]
    fn signed_versions_are_required() {
        let config: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let updater = &config["plugins"]["updater"];
        assert_eq!(updater["requireSignedVersion"], true);
        assert!(updater.get("dangerousInsecureTransportProtocol").is_none() && updater.get("allowDowngrades").is_none());
    }
}
