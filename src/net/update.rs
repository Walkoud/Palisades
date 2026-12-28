//! Mise a jour automatique : verification des releases Rust sur GitHub
//! (hors thread UI), telechargement silencieux de l'installeur et etat
//! observable par le dashboard. Aucune verification bloquante cote UI.

use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

pub const RELEASES_URL: &str =
    "https://api.github.com/repos/Walkoud/Palisades/releases?per_page=30";
pub const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
/// Delai entre le telechargement termine et l'installation/relance
/// automatiques (laisse le temps de sauvegarder la config et d'eviter une
/// coupure brutale pendant une interaction).
pub const AUTO_INSTALL_DELAY: Duration = Duration::from_secs(2);
/// Delai avant de retenter l'installation auto de la meme version si la
/// precedente tentative n'a pas abouti (ex. installeur refuse par Windows).
pub const AUTO_INSTALL_COOLDOWN_SECS: u64 = 30 * 60;
const USER_AGENT: &str = "PalisadesRust (Windows; update-checker)";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag: String,
    pub page_url: String,
    pub setup_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateCmd {
    Check,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateEvent {
    Checking,
    UpToDate { version: String },
    Available(ReleaseInfo),
    Downloading { version: String },
    Ready { version: String, path: PathBuf },
    Installing { version: String },
    Error(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate { version: String },
    Available(ReleaseInfo),
    Downloading { version: String },
    Ready { version: String, path: PathBuf },
    Installing { version: String },
    Error(String),
}

#[derive(Clone, Debug, Default)]
pub struct UpdateState {
    pub status: Option<UpdateStatus>,
    pub latest: Option<ReleaseInfo>,
}

impl UpdateState {
    pub fn status(&self) -> &UpdateStatus {
        self.status.as_ref().unwrap_or(&UpdateStatus::Idle)
    }

    pub fn apply(&mut self, ev: UpdateEvent) {
        match ev {
            UpdateEvent::Checking => {
                self.status = Some(UpdateStatus::Checking);
            }
            UpdateEvent::UpToDate { version } => {
                self.latest = None;
                self.status = Some(UpdateStatus::UpToDate { version });
            }
            UpdateEvent::Available(rel) => {
                self.latest = Some(rel.clone());
                self.status = Some(UpdateStatus::Available(rel));
            }
            UpdateEvent::Downloading { version } => {
                self.status = Some(UpdateStatus::Downloading { version });
            }
            UpdateEvent::Ready { version, path } => {
                self.status = Some(UpdateStatus::Ready { version, path });
            }
            UpdateEvent::Installing { version } => {
                self.status = Some(UpdateStatus::Installing { version });
            }
            UpdateEvent::Error(message) => {
                self.status = Some(UpdateStatus::Error(message));
            }
        }
    }

    pub fn busy(&self) -> bool {
        matches!(
            self.status(),
            UpdateStatus::Checking
                | UpdateStatus::Downloading { .. }
                | UpdateStatus::Installing { .. }
        )
    }

    pub fn begin_check(&mut self) {
        self.status = Some(UpdateStatus::Checking);
    }
}

fn build_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(6))
        .timeout_read(Duration::from_secs(30))
        .timeout_write(Duration::from_secs(10))
        .user_agent(USER_AGENT)
        .build()
}

pub fn update_setup_path() -> PathBuf {
    std::env::temp_dir().join("Palisades_update_setup.exe")
}

/// Date courante en secondes Unix (0 si l'horloge est indisponible).
pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Fichier qui memorise la derniere tentative d'installation automatique.
pub fn attempt_marker_path() -> PathBuf {
    let mut dir = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    dir.push("Palisades");
    dir.push("update_attempt.json");
    dir
}

/// Vrai si la version peut etre installee automatiquement : aucune tentative
/// recente, ou tentative d'une autre version, ou delai de recharge ecoule.
pub fn auto_install_allowed_at(version: &str, last: Option<(&str, u64)>, now: u64) -> bool {
    match last {
        Some((last_version, attempted_at)) if last_version == version => {
            now.saturating_sub(attempted_at) >= AUTO_INSTALL_COOLDOWN_SECS
        }
        _ => true,
    }
}

/// Lit le marqueur de tentative (version, timestamp) ; None si absent/illisible.
pub fn read_attempt_marker(path: &Path) -> Option<(String, u64)> {
    let text = std::fs::read_to_string(path).ok()?;
    let json: Value = serde_json::from_str(&text).ok()?;
    let version = json.get("version")?.as_str()?.to_string();
    let attempted_at = json.get("attempted_at")?.as_u64()?;
    Some((version, attempted_at))
}

/// Enregistre la tentative d'installation auto (ecriture atomique simple).
pub fn record_attempt_at(path: &Path, version: &str, now: u64) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::json!({
        "version": version,
        "attempted_at": now,
    });
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, body.to_string()).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(path);
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// Autorisation d'installation auto pour `version` a l'instant present
/// (marqueur sur disque inclus).
pub fn auto_install_allowed(version: &str, now: u64) -> bool {
    let path = attempt_marker_path();
    let last = read_attempt_marker(&path);
    let last_ref = last.as_ref().map(|(v, t)| (v.as_str(), *t));
    auto_install_allowed_at(version, last_ref, now)
}

/// Memorise la tentative d'installation auto dans le dossier de config.
pub fn record_attempt(version: &str, now: u64) -> Result<(), String> {
    record_attempt_at(&attempt_marker_path(), version, now)
}

/// Version numerique (M.m.p) d'une chaine `v1.2.3` ou `0.2.1`.
pub fn parse_version(s: &str) -> (u64, u64, u64) {
    let mut it = s
        .trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .map(|p| {
            p.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u64>()
                .unwrap_or(0)
        });
    (
        it.next().unwrap_or(0),
        it.next().unwrap_or(0),
        it.next().unwrap_or(0),
    )
}

pub fn version_is_newer(remote: &str, current: &str) -> bool {
    parse_version(remote) > parse_version(current)
}

/// Une release Rust est identifiee par un tag/nom contenant "rust" (ex.
/// `rust-v0.2.1` ou `v0.3.0-rust`) ; les releases .NET `v2.x` sont ignorees.
pub fn parse_rust_version(tag: &str, name: &str) -> Option<String> {
    let has_rust = tag.to_lowercase().contains("rust") || name.to_lowercase().contains("rust");
    if !has_rust {
        return None;
    }
    let start = tag.find(|c: char| c.is_ascii_digit())?;
    let digits: String = tag[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let digits = digits.trim_end_matches('.');
    if digits.is_empty() {
        return None;
    }
    let (a, b, c) = parse_version(digits);
    Some(format!("{}.{}.{}", a, b, c))
}

/// Choisit la release Rust publiee la plus recente strictement plus recente
/// que `current`, avec l'asset installeur s'il existe.
pub fn select_latest_from_releases(
    releases: &Value,
    current: &str,
) -> Result<Option<ReleaseInfo>, String> {
    let arr = releases
        .as_array()
        .ok_or_else(|| "invalid releases JSON".to_string())?;
    let (cur_major, cur_minor, cur_patch) = parse_version(current);
    let cur = (cur_major, cur_minor, cur_patch);
    let mut best: Option<((u64, u64, u64), ReleaseInfo)> = None;
    for item in arr {
        if item.get("draft").and_then(|v| v.as_bool()).unwrap_or(false)
            || item
                .get("prerelease")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        {
            continue;
        }
        let Some(tag) = item.get("tag_name").and_then(|v| v.as_str()) else {
            continue;
        };
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let Some(version) = parse_rust_version(tag, name) else {
            continue;
        };
        let vp = parse_version(&version);
        if vp <= cur {
            continue;
        }
        let page_url = item
            .get("html_url")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| {
                format!(
                    "https://github.com/Walkoud/Palisades/releases/tag/{}",
                    tag
                )
            });
        let mut setup_url = None;
        if let Some(assets) = item.get("assets").and_then(|v| v.as_array()) {
            for asset in assets {
                let Some(asset_name) = asset.get("name").and_then(|v| v.as_str()) else {
                    continue;
                };
                let url = asset
                    .get("browser_download_url")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if url.is_empty() {
                    continue;
                }
                let lower = asset_name.to_lowercase();
                if lower == "palisades_setup.exe" {
                    setup_url = Some(url.to_string());
                    break;
                }
                if setup_url.is_none() && lower.contains("setup") && lower.ends_with(".exe") {
                    setup_url = Some(url.to_string());
                }
            }
        }
        let rel = ReleaseInfo {
            version,
            tag: tag.to_string(),
            page_url,
            setup_url,
        };
        if best.as_ref().map_or(true, |(bv, _)| vp > *bv) {
            best = Some((vp, rel));
        }
    }
    Ok(best.map(|(_, rel)| rel))
}

fn fetch_latest_rust_release(
    agent: &ureq::Agent,
    current: &str,
) -> Result<Option<ReleaseInfo>, String> {
    let resp = agent
        .get(RELEASES_URL)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GitHub: {e}"))?;
    let body = resp.into_string().map_err(|e| e.to_string())?;
    let json: Value = serde_json::from_str(&body).map_err(|e| format!("JSON: {e}"))?;
    select_latest_from_releases(&json, current)
}

fn download_to(agent: &ureq::Agent, url: &str, path: &Path) -> Result<PathBuf, String> {
    let resp = agent
        .get(url)
        .set("Accept", "application/octet-stream")
        .call()
        .map_err(|e| format!("HTTP: {e}"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("exe.part");
    let _ = std::fs::remove_file(&tmp);
    {
        let mut file = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        let mut reader = resp.into_reader();
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            use std::io::Write as _;
            file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        }
        file.sync_all().map_err(|e| e.to_string())?;
    }
    let len = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    if len < 100_000 {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("downloaded installer too small ({len} bytes)"));
    }
    let _ = std::fs::remove_file(path);
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(path.to_path_buf())
}

fn check_and_fetch(
    agent: &ureq::Agent,
    current: &str,
    ev_tx: &Sender<UpdateEvent>,
    cached: &mut Option<(String, PathBuf)>,
) {
    let _ = ev_tx.send(UpdateEvent::Checking);
    match fetch_latest_rust_release(agent, current) {
        Ok(Some(rel)) => {
            let _ = ev_tx.send(UpdateEvent::Available(rel.clone()));
            let Some(url) = rel.setup_url.clone() else {
                return;
            };
            let path = update_setup_path();
            if let Some((ver, p)) = cached.as_ref() {
                if ver == &rel.version && p.exists() {
                    let _ = ev_tx.send(UpdateEvent::Ready {
                        version: rel.version.clone(),
                        path: p.clone(),
                    });
                    return;
                }
            }
            let _ = ev_tx.send(UpdateEvent::Downloading {
                version: rel.version.clone(),
            });
            match download_to(agent, &url, &path) {
                Ok(p) => {
                    *cached = Some((rel.version.clone(), p.clone()));
                    let _ = ev_tx.send(UpdateEvent::Ready {
                        version: rel.version,
                        path: p,
                    });
                }
                Err(e) => {
                    let _ = ev_tx.send(UpdateEvent::Error(format!(
                        "Update download failed: {e}"
                    )));
                }
            }
        }
        Ok(None) => {
            let _ = ev_tx.send(UpdateEvent::UpToDate {
                version: current.to_string(),
            });
        }
        Err(e) => {
            let _ = ev_tx.send(UpdateEvent::Error(format!("Update check failed: {e}")));
        }
    }
}

/// Worker de mise a jour : verification auto au demarrage et toutes les 6 h,
/// plus verification a la demande (bouton Check for updates).
pub fn spawn_worker(
    cmd_rx: Receiver<UpdateCmd>,
    ev_tx: Sender<UpdateEvent>,
    current_version: String,
) {
    std::thread::spawn(move || {
        let agent = build_agent();
        let current = current_version;
        let mut cached: Option<(String, PathBuf)> = None;
        let mut check_now = true;
        loop {
            if check_now {
                check_and_fetch(&agent, &current, &ev_tx, &mut cached);
            }
            check_now = false;
            match cmd_rx.recv_timeout(CHECK_INTERVAL) {
                Ok(UpdateCmd::Check) => check_now = true,
                Err(RecvTimeoutError::Timeout) => check_now = true,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });
}

/// Lance l'installeur telecharge en mode silencieux. L'installeur ferme
/// l'instance en cours, remplace l'exe puis relance Palisades en `--autostart`
/// (entree [Run] silencieuse de l'installeur).
pub fn launch_installer(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("installer not found: {}", path.display()));
    }
    std::process::Command::new(path)
        .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rust_tags_and_ignores_dotnet_releases() {
        assert_eq!(
            parse_rust_version("rust-v0.2.1", "Palisades Rust 0.2.1"),
            Some("0.2.1".to_string())
        );
        assert_eq!(
            parse_rust_version("v0.3.0-rust", ""),
            Some("0.3.0".to_string())
        );
        assert_eq!(parse_rust_version("rust-v1.2", ""), Some("1.2.0".to_string()));
        assert_eq!(parse_rust_version("v2.0.4", "v2.0.4"), None);
        assert!(version_is_newer("0.3.0", "0.2.1"));
        assert!(!version_is_newer("0.2.1", "0.2.1"));
        assert!(!version_is_newer("0.2.0", "0.2.1"));
    }

    #[test]
    fn selects_newest_rust_release_with_setup_asset() {
        let releases = serde_json::json!([
            {
                "tag_name": "v2.0.4",
                "name": "v2.0.4",
                "draft": false,
                "prerelease": false,
                "html_url": "https://github.com/Walkoud/Palisades/releases/tag/v2.0.4",
                "assets": [{"name": "Palisades_setup.exe", "browser_download_url": "https://x/dotnet.exe"}]
            },
            {
                "tag_name": "rust-v0.2.1",
                "name": "Palisades Rust 0.2.1",
                "draft": false,
                "prerelease": false,
                "html_url": "https://github.com/Walkoud/Palisades/releases/tag/rust-v0.2.1",
                "assets": [
                    {"name": "palisades-rust-portable.zip", "browser_download_url": "https://x/portable.zip"},
                    {"name": "Palisades_setup.exe", "browser_download_url": "https://x/setup-021.exe"}
                ]
            },
            {
                "tag_name": "rust-v0.3.0",
                "name": "Palisades Rust 0.3.0",
                "draft": false,
                "prerelease": false,
                "html_url": "https://github.com/Walkoud/Palisades/releases/tag/rust-v0.3.0",
                "assets": [
                    {"name": "Palisades_setup.exe", "browser_download_url": "https://x/setup-030.exe"},
                    {"name": "palisades-rust-portable.zip", "browser_download_url": "https://x/portable.zip"}
                ]
            },
            {
                "tag_name": "rust-v0.4.0",
                "name": "Palisades Rust 0.4.0",
                "draft": true,
                "prerelease": false,
                "assets": []
            }
        ]);
        let rel = select_latest_from_releases(&releases, "0.2.1")
            .unwrap()
            .expect("update available");
        assert_eq!(rel.version, "0.3.0");
        assert_eq!(rel.tag, "rust-v0.3.0");
        assert_eq!(rel.setup_url.as_deref(), Some("https://x/setup-030.exe"));
        assert!(select_latest_from_releases(&releases, "0.3.0")
            .unwrap()
            .is_none());
        assert!(select_latest_from_releases(&serde_json::json!([]), "0.3.0")
            .unwrap()
            .is_none());
    }

    #[test]
    fn state_tracks_auto_update_lifecycle() {
        let rel = ReleaseInfo {
            version: "0.3.0".to_string(),
            tag: "rust-v0.3.0".to_string(),
            page_url: "https://github.com/Walkoud/Palisades/releases/tag/rust-v0.3.0".to_string(),
            setup_url: Some("https://x/setup.exe".to_string()),
        };
        let mut st = UpdateState::default();
        st.apply(UpdateEvent::Checking);
        assert!(st.busy());
        st.apply(UpdateEvent::Available(rel.clone()));
        assert_eq!(st.latest.as_ref(), Some(&rel));
        assert!(!st.busy());
        st.apply(UpdateEvent::Downloading {
            version: "0.3.0".to_string(),
        });
        assert!(st.busy());
        let p = std::env::temp_dir().join("palisades_update_test_setup.exe");
        st.apply(UpdateEvent::Ready {
            version: "0.3.0".to_string(),
            path: p.clone(),
        });
        assert_eq!(
            st.status(),
            &UpdateStatus::Ready {
                version: "0.3.0".to_string(),
                path: p
            }
        );
        st.apply(UpdateEvent::Installing {
            version: "0.3.0".to_string(),
        });
        assert!(st.busy());
        assert_eq!(
            st.status(),
            &UpdateStatus::Installing {
                version: "0.3.0".to_string()
            }
        );
        st.apply(UpdateEvent::UpToDate {
            version: "0.3.0".to_string(),
        });
        assert_eq!(st.status(), &UpdateStatus::UpToDate { version: "0.3.0".to_string() });
        assert!(st.latest.is_none());
        st.apply(UpdateEvent::Error("network".to_string()));
        assert_eq!(st.status(), &UpdateStatus::Error("network".to_string()));
    }

    #[test]
    fn auto_install_cooldown_prevents_update_loops() {
        let now = 1_800_000_000u64;
        // Aucune tentative : installation auto autorisee.
        assert!(auto_install_allowed_at("0.3.38", None, now));
        // Meme version juste apres une tentative : bloquee.
        assert!(!auto_install_allowed_at(
            "0.3.38",
            Some(("0.3.38", now - 60)),
            now
        ));
        // Meme version mais delai de recharge ecoule : nouvelle tentative.
        assert!(auto_install_allowed_at(
            "0.3.38",
            Some(("0.3.38", now - AUTO_INSTALL_COOLDOWN_SECS)),
            now
        ));
        // Autre version : autorisee sans attendre.
        assert!(auto_install_allowed_at(
            "0.3.39",
            Some(("0.3.38", now - 5)),
            now
        ));
        // Horloge en arriere : bloquee par prudence.
        assert!(!auto_install_allowed_at(
            "0.3.38",
            Some(("0.3.38", now + 120)),
            now
        ));
    }

    #[test]
    fn attempt_marker_roundtrip_and_cooldown() {
        let dir = std::env::temp_dir().join(format!(
            "palisades_update_marker_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("update_attempt.json");
        assert_eq!(read_attempt_marker(&path), None);
        let now = 1_800_000_000u64;
        record_attempt_at(&path, "0.3.38", now).expect("write marker");
        assert_eq!(
            read_attempt_marker(&path),
            Some(("0.3.38".to_string(), now))
        );
        let last = read_attempt_marker(&path);
        let last_ref = last.as_ref().map(|(v, t)| (v.as_str(), *t));
        assert!(!auto_install_allowed_at("0.3.38", last_ref, now + 10));
        assert!(auto_install_allowed_at(
            "0.3.38",
            last_ref,
            now + AUTO_INSTALL_COOLDOWN_SECS + 1
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
