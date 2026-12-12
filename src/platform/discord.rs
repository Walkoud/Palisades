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
}

pub fn spawn_worker(rx: Receiver<DiscordUpdate>) {
    std::thread::spawn(move || {
        let mut file: Option<File> = None;
        let mut last_key = String::new();
        for upd in rx {
            if upd.client_id.is_empty() {
                continue;
            }
            let key = format!("{}|{}|{}|{}", upd.client_id, upd.title, upd.playing, upd.private);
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
            "state": "en écoute",
            "assets": { "large_image": "palisades", "large_text": "Palisades" }
        })
    } else {
        let mut act = serde_json::json!({
            "details": if upd.title.is_empty() { "En écoute" } else { &upd.title },
            "state": &upd.artist,
            "assets": { "large_image": "palisades", "large_text": "Palisades" }
        });
        if upd.playing {
            let start = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            act["timestamps"] = serde_json::json!({ "start": start });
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