//! Controlla se su GitHub c'è una versione più nuova del programma.
//! Usa `curl` (presente su Windows 10/11, macOS e Linux): nessuna libreria di rete in più.
//! Se curl manca o non c'è connessione, il controllo tace.

use std::process::Command;
use std::sync::mpsc::{channel, Receiver};

pub const RELEASES_API: &str = "https://api.github.com/repos/villataf/Jukebox_Labels/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/villataf/Jukebox_Labels/releases/latest";

#[derive(Clone)]
pub struct Release {
    pub version: String,
    /// La pagina della versione su GitHub.
    pub page: String,
    /// Il file per questo sistema e processore, se c'è.
    pub download: Option<String>,
}

/// Parte di nome del file da scaricare per questo sistema e processore.
fn asset_key() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "aarch64") => "windows-arm64",
        ("windows", _) => "windows-amd64",
        ("macos", "aarch64") => "macos-apple-silicon",
        ("macos", _) => "macos-intel",
        ("linux", "aarch64") => "linux-arm64",
        _ => "linux-amd64",
    }
}

/// "0.6.1" o "v0.6.1" → (0, 6, 1).
pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    let mut it = s.split(['.', '-', '+']).map(|p| p.parse::<u64>().ok());
    let major = it.next()??;
    let minor = it.next().flatten().unwrap_or(0);
    let patch = it.next().flatten().unwrap_or(0);
    Some((major, minor, patch))
}

pub fn is_newer(remote: &str, current: &str) -> bool {
    matches!((parse_version(remote), parse_version(current)), (Some(r), Some(c)) if r > c)
}

/// Legge la risposta di GitHub; `None` se non c'è una versione più nuova di `current`.
pub fn from_json(json: &str, current: &str) -> Option<Release> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    if v["draft"].as_bool() == Some(true) || v["prerelease"].as_bool() == Some(true) {
        return None;
    }
    let version = v["tag_name"].as_str()?.trim().trim_start_matches(['v', 'V']).to_string();
    if !is_newer(&version, current) {
        return None;
    }
    let page = v["html_url"].as_str().unwrap_or(RELEASES_PAGE).to_string();
    let key = asset_key();
    let download = v["assets"].as_array().and_then(|assets| {
        assets.iter().find_map(|a| {
            let name = a["name"].as_str()?;
            name.contains(key).then(|| a["browser_download_url"].as_str().map(String::from)).flatten()
        })
    });
    Some(Release { version, page, download })
}

pub fn fetch() -> Option<String> {
    let mut cmd = Command::new("curl");
    cmd.args(["-s", "-L", "-m", "15", "-H", "Accept: application/vnd.github+json", "-A", "jukebox-etichette", RELEASES_API]);
    #[cfg(windows)]
    {
        // senza la finestra nera del terminale
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).to_string())
}

/// Controlla in un thread a parte; la risposta arriva sul canale (una volta sola).
pub fn spawn_check(ctx: eframe::egui::Context) -> Receiver<Option<Release>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let found = fetch().and_then(|json| from_json(&json, env!("CARGO_PKG_VERSION")));
        let _ = tx.send(found);
        ctx.request_repaint();
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.7.1", "0.7.0"));
        assert!(is_newer("v1.0", "0.9.9"));
        assert!(!is_newer("0.6.1", "0.7.0"));
        assert!(!is_newer("0.7.0", "0.7.0"));
        assert!(!is_newer("abc", "0.7.0"));
    }

    #[test]
    fn reads_github_answer() {
        let json = r#"{"tag_name":"0.8.0","html_url":"https://github.com/x/y/releases/tag/0.8.0","draft":false,"prerelease":false,
            "assets":[{"name":"jukebox-etichette-windows-amd64.zip","browser_download_url":"https://d/w64.zip"},
                      {"name":"jukebox-etichette-windows-arm64.zip","browser_download_url":"https://d/wa.zip"},
                      {"name":"jukebox-etichette-macos-apple-silicon.tar.gz","browser_download_url":"https://d/ma.tgz"},
                      {"name":"jukebox-etichette-macos-intel.tar.gz","browser_download_url":"https://d/mi.tgz"},
                      {"name":"jukebox-etichette-linux-amd64.tar.gz","browser_download_url":"https://d/l64.tgz"},
                      {"name":"jukebox-etichette-linux-arm64.tar.gz","browser_download_url":"https://d/la.tgz"}]}"#;
        let r = from_json(json, "0.7.0").expect("nuova versione");
        assert_eq!(r.version, "0.8.0");
        assert!(r.download.is_some());
        assert!(from_json(json, "0.8.0").is_none());
    }
}
