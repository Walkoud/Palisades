use crate::gadgets::nowplaying::{MediaCmd, MediaState};
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionMediaProperties,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::core::Interface;
use windows::Storage::Streams::DataReader;

pub fn spawn_worker(cmd_rx: Receiver<MediaCmd>, ev_tx: Sender<MediaState>) {
    std::thread::spawn(move || {
        let manager = match GlobalSystemMediaTransportControlsSessionManager::RequestAsync() {
            Ok(op) => match pollster::block_on(op) {
                Ok(m) => m,
                Err(_) => return,
            },
            Err(_) => return,
        };
        let mut last_key = String::new();
        let mut pinned: Option<String> = None;
        let mut thumb_cache: Option<(String, Vec<u8>)> = None;
        loop {
            match cmd_rx.recv_timeout(Duration::from_secs(2)) {
                Ok(MediaCmd::Toggle) => {
                    if let Ok(session) = manager.GetCurrentSession() {
                        let playing = session
                            .GetPlaybackInfo()
                            .and_then(|i| i.PlaybackStatus())
                            .map(|p| p == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
                            .unwrap_or(false);
                        if playing {
                            if let Ok(op) = session.TryPauseAsync() {
                                let _ = pollster::block_on(op);
                            }
                        } else if let Ok(op) = session.TryPlayAsync() {
                            let _ = pollster::block_on(op);
                        }
                    }
                }
                Ok(MediaCmd::Next) => {
                    if let Ok(session) = manager.GetCurrentSession() {
                        if let Ok(op) = session.TrySkipNextAsync() {
                            let _ = pollster::block_on(op);
                        }
                    }
                }
                Ok(MediaCmd::Previous) => {
                    if let Ok(session) = manager.GetCurrentSession() {
                        if let Ok(op) = session.TrySkipPreviousAsync() {
                            let _ = pollster::block_on(op);
                        }
                    }
                }
                Ok(MediaCmd::PinSource(src)) => {
                    pinned = src;
                    last_key.clear();
                }
                Ok(MediaCmd::Seek(secs)) => {
                    if let Ok(session) = manager.GetCurrentSession() {
                        if let Ok(op) = session
                            .TryChangePlaybackPositionAsync((secs.max(0.0) * 10_000_000.0) as i64)
                        {
                            let _ = pollster::block_on(op);
                        }
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
            if let Some(st) = read_state(&manager, &mut thumb_cache, pinned.as_deref()) {
                let key = format!("{}|{}|{}|{}", st.title, st.artist, st.playing, st.app);
                if key != last_key {
                    last_key = key;
                    let _ = ev_tx.send(st);
                }
            }
        }
    });
}

fn read_state(
    manager: &GlobalSystemMediaTransportControlsSessionManager,
    thumb_cache: &mut Option<(String, Vec<u8>)>,
    pinned: Option<&str>,
) -> Option<MediaState> {
    let session = if let Some(p) = pinned {
        let mut found = None;
        if let Ok(list) = manager.GetSessions() {
            let n = list.Size().unwrap_or(0);
            for i in 0..n {
                if let Ok(s) = list.GetAt(i) {
                    let app = s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
                    if app == p {
                        found = Some(s);
                        break;
                    }
                }
            }
        }
        match found {
            Some(s) => s,
            None => manager.GetCurrentSession().ok()?,
        }
    } else {
        manager.GetCurrentSession().ok()?
    };
    let op = session.TryGetMediaPropertiesAsync().ok()?;
    let props = pollster::block_on(op).ok()?;
    let playing = session
        .GetPlaybackInfo()
        .and_then(|i| i.PlaybackStatus())
        .map(|p| p == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);
    let (position_s, duration_s) = match session.GetTimelineProperties() {
        Ok(t) => {
            let pos = t.Position().ok().map(|v| v.Duration as f64 / 10_000_000.0).unwrap_or(0.0);
            let dur = t.EndTime().ok().map(|v| v.Duration as f64 / 10_000_000.0).unwrap_or(0.0);
            (pos, dur)
        }
        Err(_) => (0.0, 0.0),
    };
    let title = props.Title().map(|h| h.to_string()).unwrap_or_default();
    let artist = props.Artist().map(|h| h.to_string()).unwrap_or_default();
    let album = props.AlbumTitle().map(|h| h.to_string()).unwrap_or_default();
    let app = session.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
    let thumb_key = format!("{}|{}", title, artist);
    let thumbnail = if thumb_cache.as_ref().map(|(k, _)| k == &thumb_key).unwrap_or(false) {
        thumb_cache.as_ref().map(|(_, b)| b.clone())
    } else {
        let t = fetch_thumbnail(&props);
        if let Some(bytes) = &t {
            *thumb_cache = Some((thumb_key.clone(), bytes.clone()));
        }
        t
    };
    let mut sources: Vec<String> = Vec::new();
    if let Ok(list) = manager.GetSessions() {
        let n = list.Size().unwrap_or(0);
        for i in 0..n {
            if let Ok(s) = list.GetAt(i) {
                let a = s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
                if !a.is_empty() && !sources.contains(&a) {
                    sources.push(a);
                }
            }
        }
    }
    Some(MediaState {
        title,
        artist,
        album,
        app,
        playing,
        position_s,
        duration_s,
        thumbnail,
        sources,
        pinned: pinned.unwrap_or("").to_string(),
    })
}

fn fetch_thumbnail(props: &GlobalSystemMediaTransportControlsSessionMediaProperties) -> Option<Vec<u8>> {
    let thumb_ref = props.Thumbnail().ok()?;
    let stream_op = thumb_ref.OpenReadAsync().ok()?;
    let stream = pollster::block_on(stream_op).ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > 2_000_000 {
        return None;
    }
    let input: windows::Storage::Streams::IInputStream = stream.cast().ok()?;
    let reader = DataReader::CreateDataReader(&input).ok()?;
    let load_op = reader.LoadAsync(size as u32).ok()?;
    pollster::block_on(load_op).ok()?;
    let mut buf = vec![0u8; size as usize];
    reader.ReadBytes(&mut buf).ok()?;
    Some(buf)
}