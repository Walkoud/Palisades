use crate::gadgets::radio::Station;
use serde_json::Value;
use std::io::{BufReader, Read};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub enum RadioCmd {
    Search(String),
    Play { url: String, name: String },
    #[allow(dead_code)]
    Stop,
    Volume(f32),
    TogglePause,
}

#[derive(Clone, Debug)]
pub enum RadioEvent {
    Stations(Vec<Station>),
    Playing(String),
    /// Le flux s'est coupé ou n'a pas pu démarrer : relance automatique
    /// programmée tant que l'utilisateur veut écouter la station.
    Reconnecting(String),
    Stopped,
    SearchError(String),
    Icon { url: String, bytes: Vec<u8> },
}

/// Délais entre deux tentatives de reconnexion (ms). Le dernier est répété
/// indéfiniment tant que la station est en lecture.
const RETRY_DELAYS_MS: [u64; 5] = [1500, 3000, 5000, 8000, 12000];
/// Sans aucune donnée reçue du flux pendant ce délai, on considère le flux
/// bloqué et on relance la connexion (les radios envoient en continu ou par
/// segments HLS de quelques secondes).
const STALL_TIMEOUT: Duration = Duration::from_secs(15);
const TICK: Duration = Duration::from_millis(300);

/// Marqueur de progression d'un flux : mis à jour à chaque lecture de données
/// par le décodeur, lu par le worker pour détecter les flux gelés.
#[derive(Clone)]
struct StreamProbe {
    origin: Instant,
    last_read_ms: Arc<AtomicU64>,
}

impl StreamProbe {
    fn new() -> Self {
        StreamProbe {
            origin: Instant::now(),
            last_read_ms: Arc::new(AtomicU64::new(0)),
        }
    }

    fn mark(&self) {
        let ms = self.origin.elapsed().as_millis().min(u64::MAX as u128) as u64 + 1;
        self.last_read_ms.store(ms, Ordering::Relaxed);
    }

    fn last_read(&self) -> Option<Instant> {
        let ms = self.last_read_ms.load(Ordering::Relaxed);
        if ms == 0 {
            None
        } else {
            Some(self.origin + Duration::from_millis(ms - 1))
        }
    }

    fn wrap<R: Read>(&self, inner: R) -> ActivityReader<R> {
        ActivityReader {
            inner,
            probe: self.clone(),
        }
    }
}

struct ActivityReader<R> {
    inner: R,
    probe: StreamProbe,
}

impl<R: Read> Read for ActivityReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n > 0 {
            self.probe.mark();
        }
        Ok(n)
    }
}

/// Session de lecture en cours (vraie sortie rodio ou fausse session de test).
trait PlaybackSession {
    fn empty(&self) -> bool;
    fn is_paused(&self) -> bool;
    fn set_volume(&self, volume: f32);
    fn pause(&self);
    fn play(&self);
    fn stop(&self);
    fn last_activity(&self, started: Instant) -> Instant;
}

struct RodioSession {
    player: rodio::Player,
    probe: StreamProbe,
}

impl PlaybackSession for RodioSession {
    fn empty(&self) -> bool {
        self.player.empty()
    }
    fn is_paused(&self) -> bool {
        self.player.is_paused()
    }
    fn set_volume(&self, volume: f32) {
        self.player.set_volume(volume);
    }
    fn pause(&self) {
        self.player.pause();
    }
    fn play(&self) {
        self.player.play();
    }
    fn stop(&self) {
        self.player.stop();
    }
    fn last_activity(&self, started: Instant) -> Instant {
        self.probe.last_read().unwrap_or(started)
    }
}

struct RetryPolicy {
    delays_ms: Vec<u64>,
    stall_timeout: Duration,
    tick: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        RetryPolicy {
            delays_ms: RETRY_DELAYS_MS.to_vec(),
            stall_timeout: STALL_TIMEOUT,
            tick: TICK,
        }
    }
}

/// Backoff des tentatives de reconnexion.
struct Backoff {
    delays_ms: Vec<u64>,
    attempt: usize,
}

impl Backoff {
    fn new(delays_ms: Vec<u64>) -> Self {
        Backoff {
            delays_ms,
            attempt: 0,
        }
    }
    fn reset(&mut self) {
        self.attempt = 0;
    }
    fn next_delay(&mut self) -> Duration {
        if self.delays_ms.is_empty() {
            return Duration::from_secs(3);
        }
        let idx = self.attempt.min(self.delays_ms.len() - 1);
        let ms = self.delays_ms[idx];
        self.attempt = (self.attempt + 1).min(self.delays_ms.len());
        Duration::from_millis(ms)
    }
}

/// État du worker de lecture : garde la station voulue et relance
/// automatiquement le flux quand il se termine, échoue ou gèle.
struct WorkerState<F> {
    start: F,
    ev: Sender<RadioEvent>,
    policy: RetryPolicy,
    backoff: Backoff,
    session: Option<Box<dyn PlaybackSession>>,
    volume: f32,
    url: String,
    name: String,
    want_play: bool,
    paused: bool,
    reconnecting: bool,
    retry_at: Option<Instant>,
    started_at: Option<Instant>,
}

impl<F> WorkerState<F>
where
    F: FnMut(&str, f32, &StreamProbe) -> Result<Box<dyn PlaybackSession>, String>,
{
    fn stop_session(&mut self) {
        if let Some(s) = self.session.take() {
            s.stop();
        }
        self.started_at = None;
    }

    fn handle(&mut self, cmd: RadioCmd, now: Instant) {
        match cmd {
            RadioCmd::Search(q) => {
                // Recherche hors du thread audio pour ne pas bloquer Play/Volume.
                let tx = self.ev.clone();
                std::thread::spawn(move || match search(&q) {
                    Ok(stations) => {
                        let _ = tx.send(RadioEvent::Stations(stations));
                    }
                    Err(e) => {
                        let _ = tx.send(RadioEvent::SearchError(format!(
                            "Offline - cannot reach Radio Browser ({})",
                            e
                        )));
                    }
                });
            }
            RadioCmd::Play { url, name } => {
                self.stop_session();
                self.url = url;
                self.name = name;
                self.want_play = true;
                self.paused = false;
                self.reconnecting = false;
                self.retry_at = None;
                self.backoff.reset();
                self.try_start();
            }
            RadioCmd::Stop => {
                self.stop_session();
                self.want_play = false;
                self.paused = false;
                self.reconnecting = false;
                self.retry_at = None;
                self.url.clear();
                self.name.clear();
                self.backoff.reset();
                let _ = self.ev.send(RadioEvent::Stopped);
            }
            RadioCmd::Volume(v) => {
                self.volume = v.clamp(0.0, 1.0);
                if let Some(s) = &self.session {
                    s.set_volume(self.volume);
                }
            }
            RadioCmd::TogglePause => {
                if !self.want_play {
                    return;
                }
                if self.paused {
                    self.paused = false;
                    let alive = self
                        .session
                        .as_ref()
                        .map(|s| !s.empty())
                        .unwrap_or(false);
                    if alive {
                        if let Some(s) = &self.session {
                            if s.is_paused() {
                                s.play();
                            }
                        }
                        self.backoff.reset();
                        self.reconnecting = false;
                        self.retry_at = None;
                        self.started_at = Some(now);
                        let _ = self.ev.send(RadioEvent::Playing(self.name.clone()));
                    } else {
                        self.stop_session();
                        self.retry_at = None;
                        self.try_start();
                    }
                } else {
                    // Pause utilisateur (ou annulation d'une reconnexion).
                    self.paused = true;
                    self.reconnecting = false;
                    self.retry_at = None;
                    if let Some(s) = &self.session {
                        if !s.empty() && !s.is_paused() {
                            s.pause();
                        }
                    }
                }
            }
        }
    }

    fn try_start(&mut self) {
        if !self.want_play || self.paused || self.url.is_empty() {
            return;
        }
        self.stop_session();
        let probe = StreamProbe::new();
        match (self.start)(&self.url, self.volume, &probe) {
            Ok(session) => {
                self.session = Some(session);
                self.started_at = Some(Instant::now());
                self.retry_at = None;
                self.reconnecting = false;
                self.backoff.reset();
                let _ = self.ev.send(RadioEvent::Playing(self.name.clone()));
            }
            Err(_) => {
                self.session = None;
                self.started_at = None;
                self.schedule_retry(Instant::now());
            }
        }
    }

    fn schedule_retry(&mut self, now: Instant) {
        let delay = self.backoff.next_delay();
        self.retry_at = Some(now + delay);
        if !self.reconnecting {
            self.reconnecting = true;
            if !self.name.is_empty() {
                let _ = self.ev.send(RadioEvent::Reconnecting(self.name.clone()));
            }
        }
    }

    /// Vérifie que le flux tourne encore et déclenche les reconnexions.
    fn check(&mut self, now: Instant) {
        if !self.want_play || self.paused {
            return;
        }
        if let Some(s) = self.session.as_ref() {
            let ended = s.empty();
            let stalled = self
                .started_at
                .map(|st| s.last_activity(st).max(st).elapsed() >= self.policy.stall_timeout)
                .unwrap_or(false);
            if ended || stalled {
                self.stop_session();
                self.schedule_retry(now);
                return;
            }
        }
        if self.session.is_none() {
            match self.retry_at {
                Some(at) if now >= at => {
                    self.retry_at = None;
                    self.try_start();
                }
                None => self.schedule_retry(now),
                _ => {}
            }
        }
    }
}

fn run_worker<F>(cmd_rx: Receiver<RadioCmd>, ev_tx: Sender<RadioEvent>, policy: RetryPolicy, start: F)
where
    F: FnMut(&str, f32, &StreamProbe) -> Result<Box<dyn PlaybackSession>, String>,
{
    let tick = policy.tick;
    let backoff = Backoff::new(policy.delays_ms.clone());
    let mut state = WorkerState {
        start,
        ev: ev_tx,
        policy,
        backoff,
        session: None,
        volume: 0.8,
        url: String::new(),
        name: String::new(),
        want_play: false,
        paused: false,
        reconnecting: false,
        retry_at: None,
        started_at: None,
    };
    loop {
        match cmd_rx.recv_timeout(tick) {
            Ok(cmd) => state.handle(cmd, Instant::now()),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
        state.check(Instant::now());
    }
    state.stop_session();
}

/// Agent HTTP pour les flux radio : pas de timeout global (qui couperait le
/// flux après N secondes), seulement connexion + lecture/écriture socket.
fn build_stream_agent(connect: Duration, read: Duration, write: Duration) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(connect)
        .timeout_read(read)
        .timeout_write(write)
        .user_agent("Palisades/1.0 (Windows; desktop-widget)")
        .build()
}

pub fn spawn_worker(cmd_rx: Receiver<RadioCmd>, ev_tx: Sender<RadioEvent>) {
    std::thread::spawn(move || {
        let mut stream: Option<rodio::MixerDeviceSink> = None;
        let agent = build_stream_agent(
            Duration::from_secs(6),
            Duration::from_secs(15),
            Duration::from_secs(10),
        );
        run_worker(
            cmd_rx,
            ev_tx,
            RetryPolicy::default(),
            move |url: &str, volume: f32, probe: &StreamProbe| -> Result<Box<dyn PlaybackSession>, String> {
                if stream.is_none() {
                    stream = Some(
                        rodio::DeviceSinkBuilder::open_default_sink()
                            .map_err(|e| e.to_string())?,
                    );
                }
                let resp = agent.get(url).call().map_err(|e| e.to_string())?;
                let reader = probe.wrap(BufReader::new(resp.into_reader()));
                let decoder = rodio::decoder::DecoderBuilder::new()
                    .with_data(NonSeekReader(reader))
                    .with_seekable(false)
                    .build()
                    .map_err(|e| e.to_string())?;
                let player = rodio::Player::connect_new(&stream.as_ref().unwrap().mixer());
                player.set_volume(volume);
                player.append(decoder);
                Ok(Box::new(RodioSession {
                    player,
                    probe: probe.clone(),
                }) as Box<dyn PlaybackSession>)
            },
        );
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize};
    use std::sync::Mutex;

    struct FakeSession {
        empty: Arc<AtomicBool>,
        paused: Arc<AtomicBool>,
        activity: Arc<Mutex<Instant>>,
    }

    impl PlaybackSession for FakeSession {
        fn empty(&self) -> bool {
            self.empty.load(Ordering::SeqCst)
        }
        fn is_paused(&self) -> bool {
            self.paused.load(Ordering::SeqCst)
        }
        fn set_volume(&self, _volume: f32) {}
        fn pause(&self) {
            self.paused.store(true, Ordering::SeqCst);
        }
        fn play(&self) {
            self.paused.store(false, Ordering::SeqCst);
        }
        fn stop(&self) {
            self.empty.store(true, Ordering::SeqCst);
        }
        fn last_activity(&self, _started: Instant) -> Instant {
            *self.activity.lock().unwrap()
        }
    }

    fn wait_event(ev: &Receiver<RadioEvent>, timeout: Duration) -> Option<RadioEvent> {
        let deadline = Instant::now() + timeout;
        loop {
            let left = deadline.checked_duration_since(Instant::now())?;
            match ev.recv_timeout(left) {
                Ok(e) => return Some(e),
                Err(_) => return None,
            }
        }
    }

    fn wait_for(ev: &Receiver<RadioEvent>, timeout: Duration, pred: impl Fn(&RadioEvent) -> bool) -> Vec<RadioEvent> {
        let deadline = Instant::now() + timeout;
        let mut seen = Vec::new();
        while Instant::now() < deadline {
            let left = deadline.saturating_duration_since(Instant::now());
            match ev.recv_timeout(left.min(Duration::from_millis(40))) {
                Ok(e) => {
                    let ok = pred(&e);
                    seen.push(e);
                    if ok {
                        return seen;
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(_) => break,
            }
        }
        seen
    }

    #[test]
    fn backoff_progresses_and_caps() {
        let mut b = Backoff::new(vec![10, 20, 30]);
        assert_eq!(b.next_delay(), Duration::from_millis(10));
        assert_eq!(b.next_delay(), Duration::from_millis(20));
        assert_eq!(b.next_delay(), Duration::from_millis(30));
        assert_eq!(b.next_delay(), Duration::from_millis(30));
        b.reset();
        assert_eq!(b.next_delay(), Duration::from_millis(10));
    }

    #[test]
    fn worker_auto_restarts_when_stream_ends_or_stalls() {
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<RadioCmd>();
        let (ev_tx, ev_rx) = std::sync::mpsc::channel::<RadioEvent>();
        let attempts = Arc::new(AtomicUsize::new(0));
        let empties: Arc<Mutex<Vec<Arc<AtomicBool>>>> = Arc::new(Mutex::new(Vec::new()));
        let activities: Arc<Mutex<Vec<Arc<Mutex<Instant>>>>> = Arc::new(Mutex::new(Vec::new()));
        let attempts2 = attempts.clone();
        let empties2 = empties.clone();
        let activities2 = activities.clone();
        let policy = RetryPolicy {
            delays_ms: vec![25, 25],
            stall_timeout: Duration::from_millis(80),
            tick: Duration::from_millis(10),
        };
        let starter = move |_url: &str, _vol: f32, _probe: &StreamProbe| -> Result<Box<dyn PlaybackSession>, String> {
            let n = attempts2.fetch_add(1, Ordering::SeqCst);
            if n == 0 {
                // Première tentative en échec : le worker doit réessayer seul.
                return Err("offline".to_string());
            }
            let empty = Arc::new(AtomicBool::new(false));
            let paused = Arc::new(AtomicBool::new(false));
            let activity = Arc::new(Mutex::new(Instant::now()));
            empties2.lock().unwrap().push(empty.clone());
            activities2.lock().unwrap().push(activity.clone());
            Ok(Box::new(FakeSession {
                empty,
                paused,
                activity,
            }))
        };
        std::thread::spawn(move || run_worker(cmd_rx, ev_tx, policy, starter));
        cmd_tx
            .send(RadioCmd::Play {
                url: "http://example.test/stream".to_string(),
                name: "Test FM".to_string(),
            })
            .unwrap();
        // 1er échec -> Reconnecting, puis 2e tentative OK -> Playing.
        let seen = wait_for(&ev_rx, Duration::from_millis(600), |e| {
            matches!(e, RadioEvent::Playing(n) if n == "Test FM")
        });
        assert!(
            seen.iter().any(|e| matches!(e, RadioEvent::Reconnecting(n) if n == "Test FM")),
            "Reconnecting attendu avant la relance : {:?}",
            seen
        );
        assert!(seen.iter().any(|e| matches!(e, RadioEvent::Playing(n) if n == "Test FM")));
        assert!(attempts.load(Ordering::SeqCst) >= 2);
        // Le flux se termine : le worker relance tout seul et émet Playing.
        {
            let list = empties.lock().unwrap();
            list[0].store(true, Ordering::SeqCst);
        }
        let seen = wait_for(&ev_rx, Duration::from_millis(600), |e| {
            matches!(e, RadioEvent::Playing(n) if n == "Test FM")
        });
        assert!(seen.iter().any(|e| matches!(e, RadioEvent::Playing(n) if n == "Test FM")));
        assert!(attempts.load(Ordering::SeqCst) >= 3);
        // Gel du flux (plus aucune donnée) : relance automatique aussi.
        {
            let list = activities.lock().unwrap();
            let last = list.len() - 1;
            *list[last].lock().unwrap() = Instant::now() - Duration::from_millis(500);
        }
        let seen = wait_for(&ev_rx, Duration::from_millis(600), |e| {
            matches!(e, RadioEvent::Reconnecting(n) if n == "Test FM")
        });
        assert!(seen.iter().any(|e| matches!(e, RadioEvent::Reconnecting(n) if n == "Test FM")));
        let seen = wait_for(&ev_rx, Duration::from_millis(600), |e| {
            matches!(e, RadioEvent::Playing(n) if n == "Test FM")
        });
        assert!(seen.iter().any(|e| matches!(e, RadioEvent::Playing(n) if n == "Test FM")));
        // Pause utilisateur : plus de reconnexion automatique pendant la pause.
        cmd_tx.send(RadioCmd::TogglePause).unwrap();
        std::thread::sleep(Duration::from_millis(40));
        {
            let list = empties.lock().unwrap();
            let last = list.len() - 1;
            list[last].store(true, Ordering::SeqCst);
        }
        let attempts_before = attempts.load(Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(180));
        assert_eq!(
            attempts.load(Ordering::SeqCst),
            attempts_before,
            "aucune relance ne doit se faire en pause"
        );
        // Reprise : le flux est vide, le worker redémarre la station.
        cmd_tx.send(RadioCmd::TogglePause).unwrap();
        let seen = wait_for(&ev_rx, Duration::from_millis(600), |e| {
            matches!(e, RadioEvent::Playing(n) if n == "Test FM")
        });
        assert!(seen.iter().any(|e| matches!(e, RadioEvent::Playing(n) if n == "Test FM")));
        assert!(attempts.load(Ordering::SeqCst) > attempts_before);
        cmd_tx.send(RadioCmd::Stop).unwrap();
        let _ = wait_event(&ev_rx, Duration::from_millis(200));
    }

    #[test]
    fn stream_agent_has_no_global_timeout() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        let server = std::thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let _ = sock.write_all(b"HTTP/1.0 200 OK\r\nContent-Type: audio/mpeg\r\n\r\n");
            while !stop2.load(Ordering::SeqCst) {
                if sock.write_all(&[0x55]).is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(40));
            }
        });
        let agent = build_stream_agent(
            Duration::from_millis(300),
            Duration::from_millis(250),
            Duration::from_millis(250),
        );
        let resp = agent
            .get(&format!("http://{}/stream", addr))
            .call()
            .unwrap();
        let mut reader = resp.into_reader();
        let start = Instant::now();
        let mut total = 0usize;
        let mut buf = [0u8; 64];
        while start.elapsed() < Duration::from_millis(450) {
            let n = reader
                .read(&mut buf)
                .expect("le flux doit rester lisible au-dela du timeout de connexion");
            if n == 0 {
                break;
            }
            total += n;
        }
        let elapsed = start.elapsed();
        stop.store(true, Ordering::SeqCst);
        let _ = server.join();
        assert!(elapsed >= Duration::from_millis(400));
        assert!(
            total >= 8,
            "les octets doivent continuer a arriver apres 300 ms: {total}"
        );
    }
}
