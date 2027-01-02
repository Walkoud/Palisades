use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
pub struct DiscordUpdate {
    pub client_id: String,
    pub title: String,
    pub artist: String,
    pub app: String,
    pub playing: bool,
    pub position_s: f64,
    pub visible: bool,
    pub idle: bool,
    pub private: bool,
    pub show_cover: bool,
    pub buttons_enabled: bool,
    pub button1_label: String,
    pub button1_url: String,
    pub button2_label: String,
    pub button2_url: String,
    pub show_elapsed: bool,
    pub show_app: bool,
}

enum WorkerMsg {
    Update(DiscordUpdate),
    Cover { key: String, url: Option<String> },
}

struct CoverRequest {
    key: String,
    title: String,
    artist: String,
    app: String,
}

const SEND_MIN_INTERVAL: Duration = Duration::from_millis(2500);
const RETRY_INTERVAL: Duration = Duration::from_secs(20);

pub fn spawn_worker(rx: Receiver<DiscordUpdate>) {
    let (tx, worker_rx) = channel::<WorkerMsg>();
    let bridge_tx = tx.clone();
    // Pont entre le canal de l'UI et le worker principal (IPC + cover).
    std::thread::spawn(move || {
        while let Ok(upd) = rx.recv() {
            if bridge_tx.send(WorkerMsg::Update(upd)).is_err() {
                break;
            }
        }
    });
    let (cover_tx, cover_rx) = channel::<CoverRequest>();
    // Résolution réseau de la couverture hors thread UI et hors IPC Discord.
    std::thread::spawn(move || {
        while let Ok(req) = cover_rx.recv() {
            let url = resolve_cover_url(&req.title, &req.artist, &req.app);
            if tx.send(WorkerMsg::Cover { key: req.key, url }).is_err() {
                break;
            }
        }
    });
    std::thread::spawn(move || run_worker(worker_rx, cover_tx));
}

fn run_worker(rx: Receiver<WorkerMsg>, cover_tx: Sender<CoverRequest>) {
    let mut file: Option<File> = None;
    let mut connected_client = String::new();
    let mut current: Option<DiscordUpdate> = None;
    let mut cover_key = String::new();
    let mut cover_url = String::new();
    let mut requested_cover_key = String::new();
    let mut last_sent_sig = String::new();
    let mut last_sent_at: Option<Instant> = None;
    let mut pending_deadline: Option<Instant> = None;
    let mut retry_at: Option<Instant> = None;

    loop {
        let now = Instant::now();
        let mut wait: Option<Duration> = None;
        if let Some(deadline) = pending_deadline {
            wait = Some(deadline.saturating_duration_since(now));
        }
        if let Some(r) = retry_at {
            let w = r.saturating_duration_since(now);
            wait = Some(wait.map_or(w, |old| old.min(w)));
        }
        let msg = match wait {
            Some(d) if d.is_zero() => None,
            Some(d) => match rx.recv_timeout(d) {
                Ok(m) => Some(m),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            },
            None => match rx.recv() {
                Ok(m) => Some(m),
                Err(_) => break,
            },
        };
        if let Some(m) = msg {
            match m {
                WorkerMsg::Update(u) => {
                    let key = format!("{}\0{}\0{}", u.title, u.artist, u.app);
                    let has_track = !u.title.is_empty() || !u.artist.is_empty();
                    let can_cover = u.show_cover && !u.private && !u.idle && u.visible && has_track;
                    if !can_cover {
                        cover_key.clear();
                        cover_url.clear();
                        requested_cover_key.clear();
                    } else if key != cover_key {
                        cover_key = key;
                        cover_url.clear();
                        requested_cover_key.clear();
                    }
                    if can_cover && requested_cover_key != cover_key {
                        requested_cover_key = cover_key.clone();
                        let _ = cover_tx.send(CoverRequest {
                            key: cover_key.clone(),
                            title: u.title.clone(),
                            artist: u.artist.clone(),
                            app: u.app.clone(),
                        });
                    }
                    current = Some(u);
                }
                WorkerMsg::Cover { key, url } => {
                    if key == cover_key {
                        cover_url = url.unwrap_or_default();
                    }
                }
            }
            if let Some(u) = &current {
                let sig = signature(u, &cover_url);
                if sig != last_sent_sig {
                    let wait_due = last_sent_at
                        .map(|t| SEND_MIN_INTERVAL.saturating_sub(t.elapsed()))
                        .unwrap_or(Duration::ZERO);
                    pending_deadline = Some(Instant::now() + wait_due);
                }
            }
        }
        let now = Instant::now();
        if let Some(deadline) = pending_deadline {
            if now >= deadline {
                pending_deadline = None;
                let ok = send_current(
                    &mut file,
                    &mut connected_client,
                    &current,
                    &cover_url,
                    &mut last_sent_sig,
                    &mut last_sent_at,
                );
                if ok {
                    retry_at = None;
                } else if current.as_ref().is_some_and(|u| u.visible) {
                    retry_at = Some(now + RETRY_INTERVAL);
                }
            }
        } else if let Some(r) = retry_at {
            if now >= r {
                let ok = send_current(
                    &mut file,
                    &mut connected_client,
                    &current,
                    &cover_url,
                    &mut last_sent_sig,
                    &mut last_sent_at,
                );
                if ok {
                    retry_at = None;
                } else {
                    retry_at = Some(now + RETRY_INTERVAL);
                }
            }
        }
    }
}

fn signature(upd: &DiscordUpdate, cover_url: &str) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        upd.client_id,
        upd.title,
        upd.artist,
        upd.app,
        upd.playing,
        upd.visible,
        upd.idle,
        upd.private,
        upd.show_cover,
        cover_url,
        upd.buttons_enabled,
        upd.button1_label,
        upd.button1_url,
        upd.button2_label,
        upd.button2_url,
        upd.show_elapsed,
        upd.show_app
    )
}

fn send_current(
    file: &mut Option<File>,
    connected_client: &mut String,
    current: &Option<DiscordUpdate>,
    cover_url: &str,
    last_sent_sig: &mut String,
    last_sent_at: &mut Option<Instant>,
) -> bool {
    let Some(upd) = current.as_ref() else {
        return true;
    };
    if upd.client_id.is_empty() {
        return true;
    }
    let sig = signature(upd, cover_url);
    if sig == *last_sent_sig {
        return true;
    }
    if file.is_some() && *connected_client != upd.client_id {
        *file = None;
    }
    if file.is_none() {
        match connect(&upd.client_id) {
            Some(f) => {
                *file = Some(f);
                *connected_client = upd.client_id.clone();
            }
            None => return false,
        }
    }
    let res = if !upd.visible {
        write_clear(file.as_mut().unwrap())
    } else {
        write_activity(file.as_mut().unwrap(), &build_activity(upd, cover_url))
    };
    if res.is_err() {
        *file = None;
        return false;
    }
    *last_sent_sig = sig;
    *last_sent_at = Some(Instant::now());
    true
}

fn write_frame(f: &mut File, opcode: u32, payload: &str) -> std::io::Result<()> {
    let mut header = [0u8; 8];
    header[0..4].copy_from_slice(&opcode.to_le_bytes());
    header[4..8].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    f.write_all(&header)?;
    f.write_all(payload.as_bytes())?;
    f.flush()
}

fn connect(client_id: &str) -> Option<File> {
    let mut f = OpenOptions::new()
        .read(true)
        .write(true)
        .open(r"\\.\pipe\discord-ipc-0")
        .ok()?;
    let payload = serde_json::json!({ "v": 1, "client_id": client_id }).to_string();
    write_frame(&mut f, 0, &payload).ok()?;
    let mut header = [0u8; 8];
    f.read_exact(&mut header).ok()?;
    let len = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
    if len > 0 && len <= 65536 {
        let mut buf = vec![0u8; len];
        f.read_exact(&mut buf).ok()?;
    }
    Some(f)
}

/// Types d'activité Discord Rich Presence (champ `type` de SET_ACTIVITY).
pub const ACTIVITY_PLAYING: u32 = 0;
pub const ACTIVITY_LISTENING: u32 = 2;
pub const ACTIVITY_WATCHING: u32 = 3;

/// Choisit le verbe Discord selon l'application et le média en cours :
/// musique -> Listening (2), vidéo / navigateur / flux vidéo -> Watching (3).
pub fn activity_type_for(title: &str, artist: &str, app: &str) -> u32 {
    let app_l = app.to_lowercase();
    let title_l = title.to_lowercase();
    let hay = format!("{} {}", app_l, title_l);
    let has = |keys: &[&str]| keys.iter().any(|k| app_l.contains(k));
    const MUSIC_APPS: &[&str] = &[
        "spotify",
        "applemusic",
        "apple music",
        "itunes",
        "deezer",
        "tidal",
        "qobuz",
        "soundcloud",
        "musicbee",
        "aimp",
        "foobar",
        "winamp",
        "cider",
        "youtube music",
        "youtubemusic",
        "amazon music",
        "amazonmusic",
        "zunemusic",
        "groovemusic",
    ];
    const MUSIC_SERVICES: &[&str] = &[
        "spotify",
        "deezer",
        "soundcloud",
        "music.youtube",
        "youtube music",
        "apple music",
        "tidal",
        "qobuz",
        "amazon music",
        "radio",
    ];
    const MEDIA_PLAYERS: &[&str] = &[
        "vlc",
        "mpc-hc",
        "mpc-be",
        "potplayer",
        "kmplayer",
        "mpv",
        "smplayer",
        "wmplayer",
        "media player",
        "mediaplayer",
    ];
    const VIDEO_APPS: &[&str] = &[
        "netflix",
        "prime video",
        "primevideo",
        "disney",
        "hbo",
        "paramount",
        "apple tv",
        "appletv",
        "films & tv",
        "zunevideo",
        "movies",
        "youtube",
        "twitch",
    ];
    const BROWSERS: &[&str] = &[
        "chrome", "msedge", "edge", "firefox", "brave", "opera", "vivaldi", "arc.exe", "browser",
    ];
    if has(MUSIC_APPS) || MUSIC_SERVICES.iter().any(|k| hay.contains(k)) {
        return ACTIVITY_LISTENING;
    }
    if has(VIDEO_APPS) {
        return ACTIVITY_WATCHING;
    }
    if has(MEDIA_PLAYERS) {
        return if artist.trim().is_empty() {
            ACTIVITY_WATCHING
        } else {
            ACTIVITY_LISTENING
        };
    }
    if has(BROWSERS) {
        // Navigateur : ce qui n'est pas un service musical (testé au-dessus)
        // est assimilé à une vidéo ou un stream regardé.
        return ACTIVITY_WATCHING;
    }
    if artist.trim().is_empty() {
        ACTIVITY_WATCHING
    } else {
        ACTIVITY_LISTENING
    }
}

fn truncate(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

fn is_http_url(s: &str) -> bool {
    let t = s.trim();
    t.starts_with("http://") || t.starts_with("https://")
}

fn add_buttons(act: &mut serde_json::Value, upd: &DiscordUpdate) {
    if !upd.buttons_enabled {
        return;
    }
    let mut buttons: Vec<serde_json::Value> = Vec::new();
    for (label, url) in [
        (&upd.button1_label, &upd.button1_url),
        (&upd.button2_label, &upd.button2_url),
    ] {
        let l = label.trim();
        let u = url.trim();
        if l.is_empty() || !is_http_url(u) || buttons.len() >= 2 {
            continue;
        }
        buttons.push(serde_json::json!({ "label": truncate(l, 32), "url": u }));
    }
    if !buttons.is_empty() {
        act["buttons"] = serde_json::json!(buttons);
    }
}

fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Construit l'objet activity envoyé à Discord. Discord ignore/retire le champ
/// `name` en RPC local et affiche le nom de l'application (« Palisades ») ;
/// `status_display_type = 2` (Details) force la ligne de statut à afficher
/// `details`, qui contient donc « Titre • Artiste ».
fn build_activity(upd: &DiscordUpdate, cover_url: &str) -> serde_json::Value {
    let title = upd.title.trim();
    let artist = upd.artist.trim();
    let has_track = !title.is_empty() || !artist.is_empty();

    if upd.idle || !has_track {
        let mut act = serde_json::json!({
            "details": "No music playing",
            "status_display_type": 2,
            "assets": { "large_image": "palisades", "large_text": "Now Playing" }
        });
        add_buttons(&mut act, upd);
        return act;
    }

    let kind = activity_type_for(title, artist, &upd.app);

    if upd.private {
        let visible = match kind {
            ACTIVITY_WATCHING => "Watching",
            _ => "Listening to music",
        };
        let mut act = serde_json::json!({
            "type": kind,
            "status_display_type": 2,
            "details": visible,
            "assets": { "large_image": "palisades", "large_text": "Now Playing" }
        });
        add_buttons(&mut act, upd);
        return act;
    }

    let paused = !upd.playing;
    let status_text = match (title.is_empty(), artist.is_empty()) {
        (false, false) => format!("{} • {}", title, artist),
        (false, true) => title.to_string(),
        (true, false) => artist.to_string(),
        (true, true) => "Now Playing".to_string(),
    };
    let mut act = serde_json::json!({
        "type": kind,
        "status_display_type": 2,
        "name": truncate(&status_text, 120),
        "details": truncate(&status_text, 120)
    });
    if paused {
        let state = if artist.is_empty() {
            "⏸ Paused".to_string()
        } else {
            format!("⏸ Paused • {}", artist)
        };
        act["state"] = serde_json::json!(truncate(&state, 120));
    }

    let app_text = if upd.show_app && !upd.app.is_empty() {
        upd.app.clone()
    } else {
        "Now Playing".to_string()
    };
    let cover = cover_url.trim();
    let assets = if upd.show_cover && !cover.is_empty() {
        // Le RPC local n'accepte les URL externes que pour `large_image` ;
        // on n'ajoute pas de `small_image` ici pour ne pas dependre d'un asset
        // uploade dans le portail (source du cover invisible).
        serde_json::json!({
            "large_image": cover,
            "large_text": truncate(&app_text, 120)
        })
    } else {
        serde_json::json!({
            "large_image": "palisades",
            "large_text": truncate(&app_text, 120)
        })
    };
    act["assets"] = assets;

    if upd.playing && upd.show_elapsed {
        let pos = if upd.position_s.is_finite() {
            upd.position_s.max(0.0)
        } else {
            0.0
        };
        let start = now_unix_secs() - pos.round() as i64;
        act["timestamps"] = serde_json::json!({ "start": start });
    }
    add_buttons(&mut act, upd);
    act
}

fn build_payload(upd: &DiscordUpdate, cover_url: &str, nonce: &str) -> serde_json::Value {
    let activity = if !upd.visible {
        serde_json::Value::Null
    } else {
        build_activity(upd, cover_url)
    };
    serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": std::process::id(), "activity": activity },
        "nonce": nonce
    })
}

fn write_activity(f: &mut File, activity: &serde_json::Value) -> std::io::Result<()> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
        .to_string();
    let payload = serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": std::process::id(), "activity": activity },
        "nonce": nonce
    })
    .to_string();
    write_frame(f, 1, &payload)
}

fn write_clear(f: &mut File) -> std::io::Result<()> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
        .to_string();
    let payload = serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": std::process::id(), "activity": serde_json::Value::Null },
        "nonce": nonce
    })
    .to_string();
    write_frame(f, 1, &payload)
}

// ----- Résolution de couverture (mêmes sources que l'ancien .NET) -----

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(4))
        .timeout_read(Duration::from_secs(6))
        .timeout_write(Duration::from_secs(4))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Palisades/1.0")
        .build()
}

fn http_get_body(agent: &ureq::Agent, url: &str) -> Option<String> {
    let resp = agent.get(url).call().ok()?;
    resp.into_string().ok()
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn is_browser_app(app: &str) -> bool {
    let s = app.to_lowercase();
    const BROWSERS: &[&str] = &[
        "chrome", "edge", "msedge", "brave", "firefox", "opera", "vivaldi", "whale", "arc",
    ];
    BROWSERS.iter().any(|m| s.contains(m))
}

fn extract_youtube_id(watch_url: &str) -> Option<String> {
    let raw = watch_url.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_lowercase();
    let mut id = match lower.find("v=") {
        Some(i) => &raw[i + 2..],
        None => raw,
    };
    if let Some(i) = id.find('&') {
        id = &id[..i];
    }
    if let Some(i) = id.find('?') {
        id = &id[..i];
    }
    let id = id.trim().trim_matches('/');
    if !(5..=20).contains(&id.len()) {
        return None;
    }
    if id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        Some(id.to_string())
    } else {
        None
    }
}

fn parse_piped_thumbnail(body: &str) -> Option<String> {
    let root: serde_json::Value = serde_json::from_str(body).ok()?;
    let items = root.get("items")?.as_array()?;
    for it in items {
        if let Some(url) = it.get("url").and_then(|v| v.as_str()) {
            if let Some(id) = extract_youtube_id(url) {
                return Some(format!("https://i.ytimg.com/vi/{}/hqdefault.jpg", id));
            }
        }
    }
    None
}

/// Extrait le premier videoId d'une page de résultats YouTube (recherche HTML).
fn parse_youtube_search_thumbnail(body: &str) -> Option<String> {
    let marker = "\"videoId\":\"";
    let start = body.find(marker)? + marker.len();
    let rest = &body[start..];
    let end = rest.find('"')?;
    let id = &rest[..end];
    if id.len() == 11 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        Some(format!("https://i.ytimg.com/vi/{}/hqdefault.jpg", id))
    } else {
        None
    }
}

fn resolve_youtube_search(agent: &ureq::Agent, title: &str) -> Option<String> {
    let url = format!(
        "https://www.youtube.com/results?search_query={}",
        url_encode(title.trim())
    );
    let body = http_get_body(agent, &url)?;
    parse_youtube_search_thumbnail(&body)
}

fn parse_itunes_artwork(body: &str) -> Option<String> {
    let root: serde_json::Value = serde_json::from_str(body).ok()?;
    let results = root.get("results")?.as_array()?;
    for r in results {
        if let Some(art) = r.get("artworkUrl600").and_then(|v| v.as_str()) {
            if art.starts_with("http") {
                return Some(art.to_string());
            }
        }
        if let Some(art) = r.get("artworkUrl100").and_then(|v| v.as_str()) {
            if art.starts_with("http") {
                return Some(art.replace("100x100bb", "600x600bb"));
            }
        }
    }
    None
}

fn parse_deezer_cover(body: &str) -> Option<String> {
    let root: serde_json::Value = serde_json::from_str(body).ok()?;
    let data = root.get("data")?.as_array()?;
    for r in data {
        let album = r.get("album")?;
        for key in ["cover_xl", "cover_big", "cover_medium"] {
            if let Some(u) = album.get(key).and_then(|v| v.as_str()) {
                if u.starts_with("http") {
                    return Some(u.to_string());
                }
            }
        }
    }
    None
}

fn resolve_deezer_cover(agent: &ureq::Agent, title: &str, artist: &str) -> Option<String> {
    let query = format!("{} {}", artist.trim(), title.trim()).trim().to_string();
    if query.chars().count() < 2 {
        return None;
    }
    let url = format!(
        "https://api.deezer.com/search?q={}&limit=1",
        url_encode(&query)
    );
    let body = http_get_body(agent, &url)?;
    parse_deezer_cover(&body)
}

fn resolve_youtube_thumbnail(agent: &ureq::Agent, title: &str) -> Option<String> {
    const INSTANCES: &[&str] = &[
        "https://pipedapi.adminforge.de",
        "https://pipedapi.kavin.rocks",
        "https://pipedapi.reallyaweso.me",
        "https://pipedapi.leptons.xyz",
        "https://api.piped.private.coffee",
    ];
    let query = url_encode(title.trim());
    if query.is_empty() {
        return None;
    }
    for inst in INSTANCES {
        let url = format!("{}/search?q={}&filter=videos", inst, query);
        if let Some(body) = http_get_body(agent, &url) {
            if let Some(thumb) = parse_piped_thumbnail(&body) {
                return Some(thumb);
            }
        }
    }
    None
}

fn resolve_itunes_artwork(agent: &ureq::Agent, title: &str, artist: &str) -> Option<String> {
    let query = format!("{} {}", artist.trim(), title.trim()).trim().to_string();
    if query.chars().count() < 2 {
        return None;
    }
    let url = format!(
        "https://itunes.apple.com/search?term={}&media=music&entity=song&limit=5",
        url_encode(&query)
    );
    let body = http_get_body(agent, &url)?;
    parse_itunes_artwork(&body)
}

fn resolve_cover_url(title: &str, artist: &str, app: &str) -> Option<String> {
    let title = title.trim();
    if title.chars().count() < 2 {
        return None;
    }
    let agent = http_agent();
    if is_browser_app(app) {
        if let Some(url) = resolve_youtube_search(&agent, title) {
            return Some(url);
        }
        if let Some(url) = resolve_youtube_thumbnail(&agent, title) {
            return Some(url);
        }
    }
    resolve_itunes_artwork(&agent, title, artist)
        .or_else(|| resolve_deezer_cover(&agent, title, artist))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upd(title: &str, artist: &str, app: &str) -> DiscordUpdate {
        DiscordUpdate {
            client_id: "1".into(),
            title: title.into(),
            artist: artist.into(),
            app: app.into(),
            playing: true,
            position_s: 0.0,
            visible: true,
            idle: false,
            private: false,
            show_cover: true,
            buttons_enabled: false,
            button1_label: String::new(),
            button1_url: String::new(),
            button2_label: String::new(),
            button2_url: String::new(),
            show_elapsed: true,
            show_app: true,
        }
    }

    #[test]
    fn activity_type_follows_media_kind() {
        assert_eq!(activity_type_for("Song", "Artist", "Spotify.exe"), ACTIVITY_LISTENING);
        assert_eq!(activity_type_for("Track", "Band", "Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic"), ACTIVITY_LISTENING);
        assert_eq!(activity_type_for("Video", "", "chrome.exe"), ACTIVITY_WATCHING);
        assert_eq!(activity_type_for("Song - YouTube Music", "Artist", "msedge.exe"), ACTIVITY_LISTENING);
        assert_eq!(activity_type_for("Movie", "", "vlc.exe"), ACTIVITY_WATCHING);
        assert_eq!(activity_type_for("Song", "Artist", "vlc.exe"), ACTIVITY_LISTENING);
        assert_eq!(activity_type_for("Show", "", "Netflix.exe"), ACTIVITY_WATCHING);
        assert_eq!(activity_type_for("Track", "Band", "SomePlayer.exe"), ACTIVITY_LISTENING);
        assert_eq!(activity_type_for("Clip", "", "SomePlayer.exe"), ACTIVITY_WATCHING);
    }

    #[test]
    fn activity_payload_matches_legacy_layout() {
        let music = build_activity(&upd("Song", "Artist", "Spotify"), "");
        assert_eq!(music["type"], ACTIVITY_LISTENING);
        assert_eq!(music["status_display_type"], 2);
        assert_eq!(music["name"], "Song • Artist");
        assert_eq!(music["details"], "Song • Artist");
        assert!(music.get("state").is_none());
        assert_eq!(music["assets"]["large_image"], "palisades");
        assert_eq!(music["assets"]["large_text"], "Spotify");
        assert!(music["timestamps"]["start"].is_i64());
        assert!(!music.to_string().contains("Palisades"));

        let video = build_activity(&upd("Video", "Channel", "msedge"), "");
        assert_eq!(video["type"], ACTIVITY_WATCHING);
        assert_eq!(video["status_display_type"], 2);
        assert_eq!(video["name"], "Video • Channel");
        assert_eq!(video["details"], "Video • Channel");
        assert!(video.get("state").is_none());

        let mut cover_upd = upd("Song", "Artist", "Spotify");
        cover_upd.position_s = 42.0;
        let with_cover = build_activity(&cover_upd, "https://itunes.apple.com/art.jpg");
        assert_eq!(with_cover["assets"]["large_image"], "https://itunes.apple.com/art.jpg");
        assert_eq!(with_cover["assets"]["large_text"], "Spotify");
        assert!(with_cover["assets"].get("small_image").is_none());
        assert!(with_cover["assets"].get("small_text").is_none());
        assert!(!with_cover.to_string().contains("Palisades"));
        let start = with_cover["timestamps"]["start"].as_i64().unwrap();
        assert!((start - (now_unix_secs() - 42)).abs() <= 2);

        let mut paused = upd("Song", "Artist", "Spotify");
        paused.playing = false;
        let p = build_activity(&paused, "");
        assert_eq!(p["details"], "Song • Artist");
        assert_eq!(p["state"], "⏸ Paused • Artist");
        assert!(p.get("timestamps").is_none());
    }

    #[test]
    fn private_idle_clear_and_buttons_payloads() {
        let mut priv_upd = upd("Video", "", "chrome");
        priv_upd.private = true;
        let private = build_activity(&priv_upd, "https://example.com/cover.jpg");
        assert_eq!(private["type"], ACTIVITY_WATCHING);
        assert!(private.get("name").is_none());
        assert_eq!(private["details"], "Watching");
        assert_eq!(private["status_display_type"], 2);
        assert_eq!(private["assets"]["large_image"], "palisades");
        assert!(private.get("state").is_none());
        assert!(private.get("timestamps").is_none());
        assert!(!private.to_string().contains("Palisades"));

        let mut idle = upd("", "", "");
        idle.idle = true;
        let idle_act = build_activity(&idle, "");
        assert_eq!(idle_act["details"], "No music playing");
        assert_eq!(idle_act["status_display_type"], 2);
        assert!(idle_act.get("name").is_none());
        assert!(!idle_act.to_string().contains("Palisades"));

        let mut clear = upd("Song", "Artist", "Spotify");
        clear.visible = false;
        let payload = build_payload(&clear, "", "n");
        assert!(payload["args"]["activity"].is_null());

        let mut btn = upd("Song", "Artist", "Spotify");
        btn.buttons_enabled = true;
        btn.button1_label = "GitHub".into();
        btn.button1_url = "https://github.com/Walkoud/Palisades".into();
        btn.button2_label = "Bad".into();
        btn.button2_url = "javascript:alert(1)".into();
        let b = build_activity(&btn, "");
        assert_eq!(b["buttons"].as_array().unwrap().len(), 1);
        assert_eq!(b["buttons"][0]["label"], "GitHub");
    }

    #[test]
    #[ignore]
    fn live_cover_resolution_returns_public_url() {
        let url = resolve_cover_url("Get Lucky", "Daft Punk", "Spotify.exe").expect("cover");
        assert!(url.starts_with("https://"), "cover url: {url}");
    }

    #[test]
    fn cover_resolution_parsers_and_url_encoding() {
        let piped = r#"{"items":[{"url":"/watch?v=dQw4w9WgXcQ"}]}"#;
        assert_eq!(
            parse_piped_thumbnail(piped).as_deref(),
            Some("https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg")
        );
        let deezer = r#"{"data":[{"album":{"cover_xl":"https://cdn-images.deezer.com/cover.jpg"}}]}"#;
        assert_eq!(
            parse_deezer_cover(deezer).as_deref(),
            Some("https://cdn-images.deezer.com/cover.jpg")
        );
        let itunes600 = r#"{"results":[{"artworkUrl600":"https://is1-ssl.mzstatic.com/600.jpg","artworkUrl100":"https://is1-ssl.mzstatic.com/100x100bb.jpg"}]}"#;
        assert_eq!(
            parse_itunes_artwork(itunes600).as_deref(),
            Some("https://is1-ssl.mzstatic.com/600.jpg")
        );
        let search_html = r#"<script>{"videoRenderer":{"videoId":"5NV6Rdv1a3I"}}</script>"#;
        assert_eq!(
            parse_youtube_search_thumbnail(search_html).as_deref(),
            Some("https://i.ytimg.com/vi/5NV6Rdv1a3I/hqdefault.jpg")
        );
        assert!(parse_youtube_search_thumbnail("<html></html>").is_none());
        assert_eq!(extract_youtube_id("/watch?v=abcDEF12345&t=1").as_deref(), Some("abcDEF12345"));
        assert!(extract_youtube_id("/watch?v=bad/<>").is_none());
        let itunes = r#"{"results":[{"artworkUrl100":"https://is1.mzstatic.com/image/100x100bb.jpg"}]}"#;
        assert_eq!(
            parse_itunes_artwork(itunes).as_deref(),
            Some("https://is1.mzstatic.com/image/600x600bb.jpg")
        );
        assert!(parse_itunes_artwork(r#"{"results":[]}"#).is_none());
        assert_eq!(url_encode("Daft Punk - Get Lucky"), "Daft%20Punk%20-%20Get%20Lucky");
        assert!(is_browser_app("msedge"));
        assert!(!is_browser_app("Spotify"));
    }
}
