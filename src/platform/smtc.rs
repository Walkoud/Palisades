use crate::gadgets::nowplaying::{MediaCmd, MediaState};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession,
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionMediaProperties,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::core::Interface;
use windows::Storage::Streams::DataReader;

type WakeSlot = Arc<Mutex<Option<egui::Context>>>;

pub fn spawn_worker(cmd_rx: Receiver<MediaCmd>, ev_tx: Sender<MediaState>, wake: WakeSlot) {
    std::thread::spawn(move || {
        crate::platform::dwm::log_line("smtc worker start");
        // WinRT (SMTC) exige l'initialisation Windows Runtime sur ce thread.
        let init = unsafe {
            windows::Win32::System::WinRT::RoInitialize(
                windows::Win32::System::WinRT::RO_INIT_MULTITHREADED,
            )
        };
        crate::platform::dwm::log_line(&format!("smtc RoInitialize: {:?}", init.is_ok()));
        // RequestAsync peut ne jamais repondre (service SMTC fige) : chaque
        // Cancel + nouvelle requete laissait un thread RPC WinRT bloque cote
        // processus (fuite mesuree : ~790 threads, +190 Mo prives). On garde
        // donc une seule operation en vol et on l'attend avec pollster (thread
        // parque, aucun polling) ; seul un echec immediat est retente, avec
        // backoff exponentiel.
        let mut backoff = Duration::from_secs(2);
        let manager = loop {
            crate::platform::dwm::log_line("smtc manager wait");
            match GlobalSystemMediaTransportControlsSessionManager::RequestAsync() {
                Ok(op) => match pollster::block_on(op) {
                    Ok(m) => {
                        crate::platform::dwm::log_line("smtc manager ready");
                        break m;
                    }
                    Err(e) => {
                        crate::platform::dwm::log_line(&format!("smtc results err: {:?}", e));
                    }
                },
                Err(e) => {
                    crate::platform::dwm::log_line(&format!("smtc request err: {:?}", e));
                }
            }
            std::thread::sleep(backoff);
            backoff = (backoff * 2).min(Duration::from_secs(60));
        };
        let send_state = |st: MediaState| {
            let _ = ev_tx.send(st);
            if let Ok(g) = wake.lock() {
                if let Some(ctx) = g.as_ref() {
                    ctx.request_repaint();
                }
            }
        };
        let mut last_key = String::new();
        let mut pinned: Option<String> = None;
        let mut thumb_cache: Option<(String, Vec<u8>)> = None;
        // Apres une commande (play/pause, next...), l'etat SMTC peut mettre
        // quelques dizaines de ms a se mettre a jour : on repolle vite pendant
        // ~1 s pour afficher le nouvel etat quasi instantanement.
        let mut quick_until: Option<Instant> = None;
        loop {
            let wait = if quick_until.is_some() {
                Duration::from_millis(70)
            } else {
                Duration::from_secs(2)
            };
            let mut handled_cmd = false;
            match cmd_rx.recv_timeout(wait) {
                Ok(MediaCmd::Toggle) => {
                    if let Some(session) = session_for(&manager, pinned.as_deref()) {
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
                    handled_cmd = true;
                }
                Ok(MediaCmd::Next) => {
                    if let Some(session) = session_for(&manager, pinned.as_deref()) {
                        if let Ok(op) = session.TrySkipNextAsync() {
                            let _ = pollster::block_on(op);
                        }
                    }
                    handled_cmd = true;
                }
                Ok(MediaCmd::Previous) => {
                    if let Some(session) = session_for(&manager, pinned.as_deref()) {
                        if let Ok(op) = session.TrySkipPreviousAsync() {
                            let _ = pollster::block_on(op);
                        }
                    }
                    handled_cmd = true;
                }
                Ok(MediaCmd::PinSource(src)) => {
                    pinned = src;
                    last_key.clear();
                    handled_cmd = true;
                }
                Ok(MediaCmd::Seek(secs)) => {
                    if let Some(session) = session_for(&manager, pinned.as_deref()) {
                        if let Ok(op) = session
                            .TryChangePlaybackPositionAsync((secs.max(0.0) * 10_000_000.0) as i64)
                        {
                            let _ = pollster::block_on(op);
                        }
                    }
                    handled_cmd = true;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
            if handled_cmd {
                quick_until = Some(Instant::now() + Duration::from_millis(900));
            }
            match read_state(&manager, &mut thumb_cache, pinned.as_deref()) {
                Some(st) => {
                    // La position (arrondie a la seconde) fait partie de la cle :
                    // la progression continue d'avancer pendant la lecture, et un
                    // changement de piste/etat est pousse immediatement.
                    let pos_key = (st.position_s * 2.0) as i64;
                    let key = format!(
                        "{}|{}|{}|{}|{}",
                        st.title, st.artist, st.playing, st.app, pos_key
                    );
                    if key != last_key {
                        if last_key.is_empty() && !st.title.is_empty() {
                            crate::platform::dwm::log_line(&format!(
                                "smtc media: {} - {} ({})",
                                st.title, st.artist, st.app
                            ));
                        }
                        last_key = key;
                        send_state(st);
                    }
                }
                None => {
                    // Plus aucune session media : vider l'etat affiche.
                    if !last_key.is_empty() {
                        last_key.clear();
                        send_state(MediaState::default());
                    }
                }
            }
            if let Some(until) = quick_until {
                if Instant::now() >= until {
                    quick_until = None;
                }
            }
        }
    });
}

/// Session media cible : si une source est epinglee, uniquement celle-la
/// (aucun repli sur une autre app), sinon la session active.
fn session_for(
    manager: &GlobalSystemMediaTransportControlsSessionManager,
    pinned: Option<&str>,
) -> Option<GlobalSystemMediaTransportControlsSession> {
    if let Some(p) = pinned.filter(|p| !p.trim().is_empty()) {
        if let Ok(list) = manager.GetSessions() {
            let n = list.Size().unwrap_or(0);
            for i in 0..n {
                if let Ok(s) = list.GetAt(i) {
                    let app = s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
                    if app == p {
                        return Some(s);
                    }
                }
            }
        }
        return None;
    }
    manager.GetCurrentSession().ok()
}

fn read_state(
    manager: &GlobalSystemMediaTransportControlsSessionManager,
    thumb_cache: &mut Option<(String, Vec<u8>)>,
    pinned: Option<&str>,
) -> Option<MediaState> {
    let session = session_for(manager, pinned)?;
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
        palette: None,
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
