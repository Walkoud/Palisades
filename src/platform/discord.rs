use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::mpsc::Receiver;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
pub struct DiscordUpdate {
    pub client_id: String,
    pub title: String,
    pub artist: String,
    pub app: String,
    pub playing: bool,
    pub private: bool,
    pub buttons_enabled: bool,
    pub button1_label: String,
    pub button1_url: String,
    pub button2_label: String,
    pub button2_url: String,
    pub show_elapsed: bool,
    pub show_app: bool,
}

pub fn spawn_worker(rx: Receiver<DiscordUpdate>) {
    std::thread::spawn(move || {
        let mut file: Option<File> = None;
        let mut last_key = String::new();
        for upd in rx {
            if upd.client_id.is_empty() {
                continue;
            }
            let key = format!(
                "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                upd.client_id,
                upd.title,
                upd.artist,
                upd.app,
                upd.playing,
                upd.private,
                upd.buttons_enabled,
                upd.button1_label,
                upd.button1_url,
                upd.button2_label,
                upd.button2_url,
                upd.show_elapsed
            );
            if key == last_key {
                continue;
            }
            last_key = key;
            if file.is_none() {
                file = connect(&upd.client_id);
            }
            if let Some(f) = file.as_mut() {
                if write_activity(f, &upd).is_err() {
                    file = None;
                }
            }
        }
    });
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

fn build_activity(upd: &DiscordUpdate) -> serde_json::Value {
    let kind = activity_type_for(&upd.title, &upd.artist, &upd.app);
    if upd.private {
        let state = match kind {
            ACTIVITY_WATCHING => "Watching",
            _ => "Listening to music",
        };
        return serde_json::json!({
            "type": kind,
            "details": "Palisades",
            "state": state,
            "assets": { "large_image": "palisades", "large_text": "Palisades" }
        });
    }
    let state_text = if upd.show_app && !upd.app.is_empty() {
        if upd.artist.is_empty() {
            upd.app.clone()
        } else {
            format!("{} • {}", upd.artist, upd.app)
        }
    } else {
        upd.artist.clone()
    };
    let details = if upd.title.is_empty() {
        if kind == ACTIVITY_WATCHING {
            "Watching".to_string()
        } else {
            "Listening to music".to_string()
        }
    } else {
        upd.title.clone()
    };
    let mut act = serde_json::json!({
        "type": kind,
        "details": details,
        "state": state_text,
        "assets": { "large_image": "palisades", "large_text": "Palisades" }
    });
    if upd.playing && upd.show_elapsed {
        let start = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        act["timestamps"] = serde_json::json!({ "start": start });
    }
    if upd.buttons_enabled {
        let mut buttons: Vec<serde_json::Value> = Vec::new();
        if !upd.button1_label.trim().is_empty() && !upd.button1_url.trim().is_empty() {
            buttons.push(serde_json::json!({ "label": upd.button1_label.trim(), "url": upd.button1_url.trim() }));
        }
        if !upd.button2_label.trim().is_empty() && !upd.button2_url.trim().is_empty() {
            buttons.push(serde_json::json!({ "label": upd.button2_label.trim(), "url": upd.button2_url.trim() }));
        }
        if !buttons.is_empty() {
            act["buttons"] = serde_json::json!(buttons);
        }
    }
    act
}

fn write_activity(f: &mut File, upd: &DiscordUpdate) -> std::io::Result<()> {
    let activity = build_activity(upd);
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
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
            private: false,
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
    fn activity_payload_sets_type_listening_or_watching() {
        let music = build_activity(&upd("Song", "Artist", "Spotify.exe"));
        assert_eq!(music["type"], ACTIVITY_LISTENING);
        assert_eq!(music["details"], "Song");
        let video = build_activity(&upd("Video", "Channel", "chrome.exe"));
        assert_eq!(video["type"], ACTIVITY_WATCHING);
        assert_eq!(video["details"], "Video");
        let mut priv_upd = upd("Video", "", "chrome.exe");
        priv_upd.private = true;
        let private = build_activity(&priv_upd);
        assert_eq!(private["type"], ACTIVITY_WATCHING);
        assert_eq!(private["details"], "Palisades");
        assert_eq!(private["state"], "Watching");
    }
}