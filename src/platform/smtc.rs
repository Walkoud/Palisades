use crate::gadgets::nowplaying::{MediaCmd, MediaState};
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};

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
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
            if let Some(st) = read_state(&manager) {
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
) -> Option<MediaState> {
    let session = manager.GetCurrentSession().ok()?;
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
    Some(MediaState {
        title: props.Title().map(|h| h.to_string()).unwrap_or_default(),
        artist: props.Artist().map(|h| h.to_string()).unwrap_or_default(),
        album: props.AlbumTitle().map(|h| h.to_string()).unwrap_or_default(),
        app: session.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default(),
        playing,
        position_s,
        duration_s,
    })
}