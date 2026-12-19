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

fn write_activity(f: &mut File, upd: &DiscordUpdate) -> std::io::Result<()> {
    let activity = if upd.private {
        serde_json::json!({
            "details": "Palisades",
            "state": "Listening to music",
            "assets": { "large_image": "palisades", "large_text": "Palisades" }
        })
    } else {
        let state_text = if upd.show_app && !upd.app.is_empty() {
            if upd.artist.is_empty() {
                upd.app.clone()
            } else {
                format!("{} • {}", upd.artist, upd.app)
            }
        } else {
            upd.artist.clone()
        };
        let mut act = serde_json::json!({
            "details": if upd.title.is_empty() { "Listening to music" } else { &upd.title },
            "state": state_text,
            "assets": { "large_image": "palisades", "large_text": "Palisades" }
        });
        if upd.playing && upd.show_elapsed {
            let start = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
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
    };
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