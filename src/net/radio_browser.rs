use crate::gadgets::radio::Station;
use serde_json::Value;
use std::io::BufReader;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

#[derive(Clone, Debug)]
pub enum RadioCmd {
    Search(String),
    Play { url: String, name: String },
    Stop,
    Volume(f32),
    TogglePause,
}

#[derive(Clone, Debug)]
pub enum RadioEvent {
    Stations(Vec<Station>),
    Playing(String),
    Stopped,
    Error(String),
    Icon { url: String, bytes: Vec<u8> },
}

pub fn spawn_worker(cmd_rx: Receiver<RadioCmd>, ev_tx: Sender<RadioEvent>) {
    std::thread::spawn(move || {
        let mut stream: Option<rodio::MixerDeviceSink> = None;
        let mut sink: Option<rodio::Player> = None;
        let mut volume: f32 = 0.8;
        let mut playing_name = String::new();
        loop {
            match cmd_rx.recv_timeout(Duration::from_millis(300)) {
                Ok(RadioCmd::Search(q)) => {
                    // Recherche hors du thread audio pour ne pas bloquer Play/Volume.
                    let tx = ev_tx.clone();
                    std::thread::spawn(move || match search(&q) {
                        Ok(stations) => {
                            let _ = tx.send(RadioEvent::Stations(stations));
                        }
                        Err(e) => {
                            let _ = tx.send(RadioEvent::Error(format!(
                                "Offline — cannot reach Radio Browser ({})",
                                e
                            )));
                        }
                    });
                }
                Ok(RadioCmd::Play { url, name }) => {
                    match start_playback(&url, &mut stream, &mut sink, volume) {
                        Ok(()) => {
                            playing_name = name.clone();
                            let _ = ev_tx.send(RadioEvent::Playing(name));
                        }
                        Err(_) => {
                            let _ = ev_tx.send(RadioEvent::Error("Stream error".to_string()));
                        }
                    }
                }
                Ok(RadioCmd::Stop) => {
                    if let Some(s) = &sink {
                        s.stop();
                    }
                    sink = None;
                    playing_name.clear();
                    let _ = ev_tx.send(RadioEvent::Stopped);
                }
                Ok(RadioCmd::Volume(v)) => {
                    volume = v.clamp(0.0, 1.0);
                    if let Some(s) = &sink {
                        s.set_volume(volume);
                    }
                }
                Ok(RadioCmd::TogglePause) => {
                    if let Some(s) = &sink {
                        if s.is_paused() {
                            s.play();
                        } else {
                            s.pause();
                        }
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if !playing_name.is_empty()
                        && sink.as_ref().map(|s| s.empty()).unwrap_or(false)
                    {
                        sink = None;
                        playing_name.clear();
                        let _ = ev_tx.send(RadioEvent::Stopped);
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
    });
}

struct NonSeekReader<R>(R);

impl<R: std::io::Read> std::io::Read for NonSeekReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl<R: std::io::Read> std::io::Seek for NonSeekReader<R> {
    fn seek(&mut self, _pos: std::io::SeekFrom) -> std::io::Result<u64> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "stream radio",
        ))
    }
}

fn start_playback(
    url: &str,
    stream: &mut Option<rodio::MixerDeviceSink>,
    sink: &mut Option<rodio::Player>,
    volume: f32,
) -> Result<(), String> {
    if stream.is_none() {
        *stream = Some(
            rodio::DeviceSinkBuilder::open_default_sink().map_err(|e| e.to_string())?,
        );
    }
    let resp = ureq::get(url)
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| e.to_string())?;
    let reader = BufReader::new(resp.into_reader());
    let decoder = rodio::decoder::DecoderBuilder::new()
        .with_data(NonSeekReader(reader))
        .with_seekable(false)
        .build()
        .map_err(|e| e.to_string())?;
    let player = rodio::Player::connect_new(&stream.as_ref().unwrap().mixer());
    player.set_volume(volume);
    player.append(decoder);
    *sink = Some(player);
    Ok(())
}

/// Télécharge un favicon de station (borné à 300 Ko, timeout court).
pub fn download_favicon(url: &str) -> Vec<u8> {
    use std::io::Read;
    if url.trim().is_empty() {
        return Vec::new();
    }
    let Ok(resp) = ureq::get(url)
        .set("User-Agent", "Palisades/1.0 (Windows; desktop-widget)")
        .timeout(Duration::from_secs(6))
        .call()
    else {
        return Vec::new();
    };
    let mut buf = Vec::new();
    let _ = resp.into_reader().take(300_000).read_to_end(&mut buf);
    if image::load_from_memory(&buf).is_ok() {
        buf
    } else {
        Vec::new()
    }
}

fn fetch_stations(url: &str) -> Result<Vec<Station>, String> {
    let body = ureq::get(url)
        .set("User-Agent", "Palisades/1.0 (Windows; desktop-widget)")
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;
    let items: Vec<Value> = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    Ok(items
        .iter()
        .map(|v| {
            let get = |k: &str| {
                v.get(k)
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            let resolved = get("url_resolved");
            Station {
                uuid: get("stationuuid"),
                name: get("name"),
                url: if resolved.is_empty() { get("url") } else { resolved },
                country: get("country"),
                tags: get("tags"),
                bitrate: v.get("bitrate").and_then(|x| x.as_i64()).unwrap_or(0),
                homepage: get("homepage"),
                favicon: get("favicon"),
                codec: get("codec"),
            }
        })
        .filter(|s| !s.url.is_empty())
        .collect())
}

pub fn search(query: &str) -> Result<Vec<Station>, String> {
    let encoded = percent_encode(query.trim());
    if encoded.is_empty() {
        return fetch_stations(
            "https://de1.api.radio-browser.info/json/stations/topvote/40?hidebroken=true",
        );
    }
    // Recherche fusionnée nom + tag : le nom d'abord, puis fallback tag si vide.
    let by_name = fetch_stations(&format!(
        "https://de1.api.radio-browser.info/json/stations/search?name={}&limit=40&hidebroken=true&order=clickcount&reverse=true",
        encoded
    ))?;
    if !by_name.is_empty() {
        return Ok(by_name);
    }
    fetch_stations(&format!(
        "https://de1.api.radio-browser.info/json/stations/search?tag={}&limit=40&hidebroken=true&order=clickcount&reverse=true",
        encoded
    ))
}

pub fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}
