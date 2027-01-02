use crate::core::theme;
use crate::icons::cache::texture_from_bytes;
use crate::net::radio_browser::{self, RadioCmd, RadioEvent};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Station {
    #[serde(default)]
    pub uuid: String,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub tags: String,
    #[serde(default)]
    pub bitrate: i64,
    #[serde(default)]
    pub homepage: String,
    #[serde(default)]
    pub favicon: String,
    #[serde(default)]
    pub codec: String,
}

impl Station {
    pub fn same_station(&self, other: &Station) -> bool {
        if !self.uuid.is_empty() && !other.uuid.is_empty() {
            self.uuid == other.uuid
        } else {
            self.url == other.url
        }
    }
}

pub struct RadioOptions {
    pub accent_hex: String,
    pub card_opacity: f32,
}

impl Default for RadioOptions {
    fn default() -> Self {
        RadioOptions {
            accent_hex: "#7DD3FC".to_string(),
            card_opacity: 1.0,
        }
    }
}

pub struct RadioState {
    pub query: String,
    pub stations: Vec<Station>,
    pub favorites: Vec<Station>,
    pub now_playing: String,
    /// Volume 0..1 (le slider .NET affiche 0..0.5 × 2).
    pub volume: f32,
    pub status: String,
    /// Statut de la recherche (fenêtre séparée), indépendant de la lecture.
    pub search_status: String,
    pub playing: bool,
    pub paused: bool,
    /// Une reconnexion automatique est en cours (flux coupé/gelé).
    pub reconnecting: bool,
    pub current_url: String,
    pub current: Option<Station>,
    pub show_search: bool,
    /// Demande de focus du champ de recherche à la prochaine frame.
    pub search_focus: bool,
    pub last_query_empty: bool,
    search_dirty_at: Option<Instant>,
    search_sent_at: Option<Instant>,
    icon_tx: Option<Sender<RadioEvent>>,
    favicon_bytes: HashMap<String, Vec<u8>>,
    favicon_tex: HashMap<String, egui::TextureHandle>,
    favicons_requested: HashSet<String>,
}

impl Default for RadioState {
    fn default() -> Self {
        RadioState {
            query: String::new(),
            stations: Vec::new(),
            favorites: Vec::new(),
            now_playing: String::new(),
            volume: 0.8,
            status: "Stopped".to_string(),
            search_status: String::new(),
            playing: false,
            paused: false,
            reconnecting: false,
            current_url: String::new(),
            current: None,
            show_search: false,
            search_focus: false,
            last_query_empty: true,
            search_dirty_at: None,
            search_sent_at: None,
            icon_tx: None,
            favicon_bytes: HashMap::new(),
            favicon_tex: HashMap::new(),
            favicons_requested: HashSet::new(),
        }
    }
}

#[derive(Default)]
struct Actions {
    play: Option<Station>,
    toggle_play: bool,
    step_fav: i32,
    volume: Option<f32>,
    open_search: bool,
    close_search: bool,
    search_go: Option<String>,
    toggle_favorite: Option<Station>,
    remove_favorite: Option<String>,
    open_google: Option<String>,
}

impl RadioState {
    pub fn set_icon_tx(&mut self, tx: Sender<RadioEvent>) {
        self.icon_tx = Some(tx);
    }

    pub fn apply_event(&mut self, ev: RadioEvent) {
        match ev {
            RadioEvent::Stations(list) => {
                self.stations = list;
                self.search_status = if self.last_query_empty {
                    crate::i18n::tr("Top stations")
                } else {
                    crate::i18n::tr_fmt("{} result(s)", &[self.stations.len().to_string()])
                };
            }
            RadioEvent::Playing(name) => {
                self.playing = true;
                self.paused = false;
                self.reconnecting = false;
                self.now_playing = name;
                self.status = "Playing".to_string();
            }
            RadioEvent::Reconnecting(name) => {
                // Le flux est coupé mais on veut toujours écouter : le worker
                // relance automatiquement, on garde le bouton en mode "pause".
                self.playing = true;
                self.paused = false;
                self.reconnecting = true;
                if !name.is_empty() {
                    self.now_playing = name;
                }
                self.status = "Reconnecting...".to_string();
            }
            RadioEvent::Stopped => {
                self.playing = false;
                self.paused = false;
                self.reconnecting = false;
                self.now_playing.clear();
                self.status = "Stopped".to_string();
            }
            RadioEvent::SearchError(e) => {
                self.search_status = e;
            }
            RadioEvent::Icon { url, bytes } => {
                if !bytes.is_empty() {
                    self.favicon_bytes.insert(url, bytes);
                }
            }
        }
    }

    pub fn is_favorite(&self, st: &Station) -> bool {
        self.favorites.iter().any(|f| f.same_station(st))
    }

    pub fn set_favorite(&mut self, st: &Station, follow: bool) {
        if follow {
            if !self.is_favorite(st) {
                self.favorites.push(st.clone());
            }
        } else {
            self.favorites.retain(|f| !f.same_station(st));
        }
    }

    fn ensure_favicon(&mut self, url: &str) {
        if url.is_empty()
            || self.favicon_bytes.contains_key(url)
            || self.favicons_requested.contains(url)
        {
            return;
        }
        if let Some(tx) = self.icon_tx.clone() {
            self.favicons_requested.insert(url.to_string());
            let u = url.to_string();
            std::thread::spawn(move || {
                let bytes = radio_browser::download_favicon(&u);
                if !bytes.is_empty() {
                    let _ = tx.send(RadioEvent::Icon { url: u, bytes });
                }
            });
        }
    }

    /// Demande + met en cache les textures des favicons utiles cette frame.
    fn prepare_textures(&mut self, ctx: &egui::Context) {
        let mut urls: Vec<String> = Vec::new();
        if let Some(c) = &self.current {
            if !c.favicon.is_empty() {
                urls.push(c.favicon.clone());
            }
        }
        for f in &self.favorites {
            if !f.favicon.is_empty() {
                urls.push(f.favicon.clone());
            }
        }
        if self.show_search {
            for s in &self.stations {
                if !s.favicon.is_empty() {
                    urls.push(s.favicon.clone());
                }
            }
        }
        urls.sort();
        urls.dedup();
        for u in &urls {
            self.ensure_favicon(u);
        }
        for u in urls {
            if self.favicon_tex.contains_key(&u) {
                continue;
            }
            if let Some(bytes) = self.favicon_bytes.get(&u).cloned() {
                let _ = texture_from_bytes(ctx, &u, &bytes, &mut self.favicon_tex);
            }
        }
    }

    pub fn draw(&mut self, ui: &mut Ui, cmd: &Sender<RadioCmd>, opts: &RadioOptions) {
        let ctx = ui.ctx().clone();
        self.prepare_textures(&ctx);
        // texture_from_bytes utilise la clé sanitisée comme clé de map : on
        // reconstruit l'accès par URL via cette petite table locale.
        let fav_tex: HashMap<String, egui::TextureHandle> = self
            .favicon_tex
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let mut actions = Actions::default();
        let accent = theme::parse_color(
            if opts.accent_hex.trim().is_empty() {
                "#7DD3FC"
            } else {
                opts.accent_hex.trim()
            },
            1.0,
        );
        let card_opacity = opts.card_opacity.clamp(0.15, 1.0);
        paint_main(
            ui,
            &self.favorites,
            self.current.as_ref(),
            self.playing,
            self.paused,
            self.reconnecting,
            &self.status,
            self.volume,
            &fav_tex,
            accent,
            card_opacity,
            &mut actions,
        );
        self.apply_actions(&ctx, cmd, actions);
    }

    /// Fenêtre de recherche Radio (viewport dédié "Palisades Radio Search",
    /// comme le RadioSearchWindow du .NET : utilisable depuis l'îlot sans être
    /// rognée par la taille du viewport de l'îlot).
    pub fn draw_search_viewport(
        &mut self,
        ctx: &egui::Context,
        cmd: &Sender<RadioCmd>,
        opts: &RadioOptions,
    ) {
        self.prepare_textures(ctx);
        let fav_tex: HashMap<String, egui::TextureHandle> = self
            .favicon_tex
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let accent = theme::parse_color(
            if opts.accent_hex.trim().is_empty() {
                "#7DD3FC"
            } else {
                opts.accent_hex.trim()
            },
            1.0,
        );
        let mut actions = Actions::default();
        let focus = std::mem::take(&mut self.search_focus);
        paint_search(
            ctx,
            &self.query,
            &self.stations,
            &self.search_status,
            self.current.as_ref(),
            &fav_tex,
            &self.favorites,
            accent,
            focus,
            &mut actions,
        );
        self.apply_actions(ctx, cmd, actions);
    }

    /// Applique les actions collectées pendant le dessin (après le rendu pour
    /// ne pas garder d'emprunt actif sur self).
    fn apply_actions(&mut self, ctx: &egui::Context, cmd: &Sender<RadioCmd>, actions: Actions) {
        if actions.toggle_play {
            self.toggle_play(cmd);
        }
        if let Some(st) = actions.play {
            self.play_station(st, cmd, "Buffering…");
        }
        if actions.step_fav != 0 {
            self.step_favorite(actions.step_fav, cmd);
        }
        if let Some(v) = actions.volume {
            self.volume = v.clamp(0.0, 1.0);
            let _ = cmd.send(RadioCmd::Volume(self.volume));
        }
        if actions.open_search {
            self.show_search = true;
            self.search_focus = true;
            self.search_dirty_at = None;
            self.query.clear();
            self.search_status = "Loading top stations…".to_string();
            self.last_query_empty = true;
            let _ = cmd.send(RadioCmd::Search(String::new()));
            ctx.request_repaint();
        }
        if actions.close_search {
            self.show_search = false;
            self.search_focus = false;
            self.search_dirty_at = None;
        }
        if let Some(q) = actions.search_go {
            if q != self.query {
                self.query = q;
                self.search_dirty_at = Some(Instant::now());
                ctx.request_repaint_after(Duration::from_millis(350));
            }
        }
        if let Some(st) = actions.toggle_favorite {
            let follow = !self.is_favorite(&st);
            self.set_favorite(&st, follow);
        }
        if let Some(url) = actions.remove_favorite {
            self.favorites.retain(|f| f.url != url);
        }
        if let Some(q) = actions.open_google {
            let enc = radio_browser::percent_encode(&q);
            let _ = crate::platform::shell::launch(&format!(
                "https://www.google.com/search?q={}",
                enc
            ));
        }
        // Debounce de la recherche (350 ms comme le RadioSearchWindow .NET).
        if self.show_search {
            if let Some(t) = self.search_dirty_at {
                let elapsed = t.elapsed();
                if elapsed >= Duration::from_millis(350) {
                    self.search_dirty_at = None;
                    self.search_sent_at = Some(Instant::now());
                    self.last_query_empty = self.query.trim().is_empty();
                    let _ = cmd.send(RadioCmd::Search(self.query.clone()));
                    ctx.request_repaint();
                } else {
                    ctx.request_repaint_after(Duration::from_millis(350) - elapsed);
                }
            }
        }
    }

    pub fn toggle_play(&mut self, cmd: &Sender<RadioCmd>) {
        if self.current.is_none() {
            if let Some(first) = self.favorites.first().cloned() {
                self.play_station(first, cmd, "Buffering…");
            }
            return;
        }
        if self.playing {
            self.playing = false;
            self.paused = true;
            self.reconnecting = false;
            self.status = "Paused".to_string();
            let _ = cmd.send(RadioCmd::TogglePause);
        } else if self.paused {
            // TogglePause reprend le flux live en pause (ou le relance s'il
            // s'est terminé pendant la pause, côté worker).
            self.playing = true;
            self.paused = false;
            self.reconnecting = false;
            self.status = "Buffering…".to_string();
            let _ = cmd.send(RadioCmd::TogglePause);
        } else if let Some(cur) = self.current.clone() {
            let _ = cmd.send(RadioCmd::Play {
                url: cur.url.clone(),
                name: cur.name.clone(),
            });
            self.playing = true;
            self.reconnecting = false;
            self.status = "Buffering…".to_string();
        }
    }

    pub fn play_station(&mut self, st: Station, cmd: &Sender<RadioCmd>, status: &str) {
        if st.url.is_empty() {
            return;
        }
        self.current = Some(st.clone());
        self.current_url = st.url.clone();
        self.now_playing = st.name.clone();
        self.playing = true;
        self.paused = false;
        self.reconnecting = false;
        self.status = status.to_string();
        let _ = cmd.send(RadioCmd::Play {
            url: st.url.clone(),
            name: st.name.clone(),
        });
    }

    /// Passe au favori précédent/suivant (boucle) ; si la station en cours
    /// n'est pas un favori, part du premier/dernier.
    fn step_favorite(&mut self, delta: i32, cmd: &Sender<RadioCmd>) {
        let n = self.favorites.len();
        if n == 0 {
            return;
        }
        let cur = self
            .current
            .as_ref()
            .and_then(|c| self.favorites.iter().position(|f| f.same_station(c)));
        let idx = match cur {
            Some(i) => ((i as i32 + delta).rem_euclid(n as i32)) as usize,
            None => {
                if delta < 0 {
                    n - 1
                } else {
                    0
                }
            }
        };
        let st = self.favorites[idx].clone();
        self.play_station(st, cmd, "Buffering…");
    }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

fn white(a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, a)
}

fn font_width(ui: &Ui, text: &str, font: FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_string(), font, Color32::WHITE)
        .size()
        .x
}

/// Tronque un texte avec une ellipse pour tenir dans `max_w` pixels.
fn fit_text(ui: &Ui, text: &str, font: FontId, max_w: f32) -> String {
    if text.is_empty() || max_w <= 6.0 {
        return String::new();
    }
    let full = font_width(ui, text, font.clone());
    if full <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let mut s: String = chars[..mid].iter().collect();
        s.push('…');
        if font_width(ui, &s, font.clone()) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut s: String = chars[..lo].iter().collect();
    s.push('…');
    s
}

/// Initiales d'une station (badge quand aucun favicon n'est disponible).
fn station_initials(name: &str) -> String {
    let mut out = String::new();
    for w in name.split_whitespace() {
        if let Some(c) = w.chars().find(|c| c.is_alphanumeric()) {
            out.extend(c.to_uppercase());
            if out.chars().count() >= 2 {
                break;
            }
        }
    }
    if out.is_empty() {
        if let Some(c) = name.chars().find(|c| c.is_alphanumeric()) {
            out.extend(c.to_uppercase());
        }
    }
    if out.is_empty() {
        "FM".to_string()
    } else {
        out
    }
}

// ---------- Icônes vectorielles (pas d'emoji : rendu net à tous les DPI) ----------

fn icon_radio(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let w = s;
    let h = s * 0.72;
    let stroke = Stroke::new((s * 0.085).max(1.2), color);
    let body = Rect::from_center_size(Pos2::new(c.x, c.y + s * 0.10), Vec2::new(w, h));
    p.rect_stroke(
        body,
        CornerRadius::same((s * 0.20).max(1.0) as u8),
        stroke,
        egui::StrokeKind::Inside,
    );
    p.line_segment(
        [
            Pos2::new(body.left() + w * 0.22, body.top()),
            Pos2::new(body.left() + w * 0.58, body.top() - h * 0.42),
        ],
        stroke,
    );
    p.circle_stroke(
        Pos2::new(body.left() + w * 0.28, body.center().y + h * 0.08),
        w * 0.11,
        stroke,
    );
    for i in 0..3 {
        let y = body.center().y - h * 0.14 + i as f32 * h * 0.16;
        p.line_segment(
            [
                Pos2::new(body.left() + w * 0.52, y),
                Pos2::new(body.right() - w * 0.16, y),
            ],
            Stroke::new((s * 0.065).max(1.0), color),
        );
    }
}

fn icon_search(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let r = s * 0.31;
    let sc = Pos2::new(c.x - s * 0.07, c.y - s * 0.07);
    let st = Stroke::new((s * 0.11).max(1.2), color);
    p.circle_stroke(sc, r, st);
    p.line_segment(
        [
            Pos2::new(sc.x + r * 0.72, sc.y + r * 0.72),
            Pos2::new(c.x + s * 0.38, c.y + s * 0.38),
        ],
        Stroke::new((s * 0.125).max(1.3), color),
    );
}

fn icon_chevron(p: &egui::Painter, c: Pos2, dir: f32, s: f32, color: Color32) {
    let st = Stroke::new((s * 0.15).max(1.4), color);
    let back_x = c.x - dir * s * 0.18;
    let tip_x = c.x + dir * s * 0.22;
    let dy = s * 0.36;
    p.line_segment(
        [Pos2::new(back_x, c.y - dy), Pos2::new(tip_x, c.y)],
        st,
    );
    p.line_segment(
        [Pos2::new(tip_x, c.y), Pos2::new(back_x, c.y + dy)],
        st,
    );
}

fn star_points(c: Pos2, r: f32) -> Vec<Pos2> {
    (0..10)
        .map(|i| {
            let ang = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.44 };
            Pos2::new(c.x + ang.cos() * rr, c.y + ang.sin() * rr)
        })
        .collect()
}

fn icon_star(p: &egui::Painter, c: Pos2, r: f32, filled: bool, color: Color32) {
    let pts = star_points(c, r);
    if filled {
        p.circle_filled(
            c,
            r * 1.35,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 30),
        );
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            p.add(egui::Shape::convex_polygon(vec![c, a, b], color, Stroke::NONE));
        }
    } else {
        let mut line = pts.clone();
        line.push(pts[0]);
        p.add(egui::Shape::line(
            line,
            Stroke::new((r * 0.16).max(1.2), color),
        ));
    }
}

fn icon_play(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let pts = vec![
        Pos2::new(c.x - s * 0.30, c.y - s * 0.42),
        Pos2::new(c.x + s * 0.46, c.y),
        Pos2::new(c.x - s * 0.30, c.y + s * 0.42),
    ];
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

fn icon_pause(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let w = s * 0.27;
    let h = s * 0.84;
    let gap = s * 0.18;
    for sx in [-1.0f32, 1.0] {
        let x = c.x + sx * (w * 0.5 + gap * 0.5);
        p.rect_filled(
            Rect::from_center_size(Pos2::new(x, c.y), Vec2::new(w, h)),
            CornerRadius::same((w * 0.4) as u8),
            color,
        );
    }
}

fn icon_speaker(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let pts = vec![
        Pos2::new(c.x - s * 0.52, c.y - s * 0.17),
        Pos2::new(c.x - s * 0.24, c.y - s * 0.17),
        Pos2::new(c.x + s * 0.02, c.y - s * 0.43),
        Pos2::new(c.x + s * 0.02, c.y + s * 0.43),
        Pos2::new(c.x - s * 0.24, c.y + s * 0.17),
        Pos2::new(c.x - s * 0.52, c.y + s * 0.17),
    ];
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
    for (radius, alpha) in [(s * 0.36, 0xB0u8), (s * 0.58, 0x70u8)] {
        let mut wave = Vec::new();
        for k in 0..=8 {
            let t = -0.62 + 1.24 * k as f32 / 8.0;
            wave.push(Pos2::new(
                c.x + s * 0.16 + t.cos() * radius,
                c.y + t.sin() * radius,
            ));
        }
        p.add(egui::Shape::line(
            wave,
            Stroke::new(
                (s * 0.09).max(1.1),
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
            ),
        ));
    }
}

fn icon_close(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let st = Stroke::new((s * 0.15).max(1.3), color);
    p.line_segment(
        [
            Pos2::new(c.x - s * 0.30, c.y - s * 0.30),
            Pos2::new(c.x + s * 0.30, c.y + s * 0.30),
        ],
        st,
    );
    p.line_segment(
        [
            Pos2::new(c.x + s * 0.30, c.y - s * 0.30),
            Pos2::new(c.x - s * 0.30, c.y + s * 0.30),
        ],
        st,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_main(
    ui: &mut Ui,
    favorites: &[Station],
    current: Option<&Station>,
    playing: bool,
    paused: bool,
    reconnecting: bool,
    status: &str,
    volume: f32,
    fav_tex: &HashMap<String, egui::TextureHandle>,
    accent: Color32,
    card_opacity: f32,
    actions: &mut Actions,
) {
    let full = ui.available_rect_before_wrap();
    let _ = ui.allocate_rect(full, Sense::hover());
    let rect = Rect::from_min_max(
        Pos2::new(full.left() + 10.0, full.top() + 7.0),
        Pos2::new(full.right() - 10.0, full.bottom() - 7.0),
    );
    if rect.width() < 44.0 || rect.height() < 44.0 {
        return;
    }
    let p = ui.painter().clone();
    const TEXT: Color32 = Color32::from_rgb(0xF2, 0xF4, 0xF7);
    const SUBTLE: Color32 = Color32::from_rgb(0xB4, 0xBE, 0xCB);
    let faint = white(0x60);
    let muted = Color32::from_rgb(0x8A, 0x8E, 0x96);
    let live = Color32::from_rgb(0x4A, 0xF6, 0x26);
    let amber = Color32::from_rgb(0xF5, 0xB0, 0x42);
    let danger = Color32::from_rgb(0xF8, 0x71, 0x71);
    let chip = Color32::from_rgb(0x1B, 0x1D, 0x22);
    let chip_border = white(0x1A);
    let semibold = FontId::new(13.0, egui::FontFamily::Name("semibold".into()));

    // ---------- En-tête : icône radio + titre | pilule statut | recherche ----------
    let header_h = 22.0f32;
    let hy = rect.top() + header_h * 0.5;
    icon_radio(&p, Pos2::new(rect.left() + 7.5, hy), 15.0, accent);
    p.text(
        Pos2::new(rect.left() + 21.0, hy),
        Align2::LEFT_CENTER,
        "Radio",
        semibold.clone(),
        TEXT,
    );
    let title_w = 21.0 + font_width(ui, "Radio", semibold.clone());

    let search_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 11.0, hy),
        Vec2::new(24.0, 20.0),
    );
    let r_search = ui
        .interact(search_rect, ui.scope_id().with("radio_search_btn"), Sense::click())
        .on_hover_text(crate::i18n::tr("Find stations"));
    p.rect_filled(
        search_rect,
        CornerRadius::same(8),
        if r_search.hovered() {
            white(0x2A)
        } else {
            white(0x0E)
        },
    );
    p.rect_stroke(
        search_rect,
        CornerRadius::same(8),
        Stroke::new(
            1.0,
            if r_search.hovered() {
                white(0x3A)
            } else {
                chip_border
            },
        ),
        egui::StrokeKind::Inside,
    );
    icon_search(
        &p,
        search_rect.center(),
        12.5,
        if r_search.hovered() { TEXT } else { SUBTLE },
    );
    if r_search.clicked() {
        actions.open_search = true;
    }
    if r_search.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // Pilule statut : point coloré + libellé (vert live, ambre reconnexion).
    let status_error = status.starts_with("Offline")
        || status.to_lowercase().contains("error")
        || status.to_lowercase().contains("erreur");
    let (dot_col, label, label_col) = if reconnecting {
        (amber, "Reconnecting…", Color32::from_rgb(0xFD, 0xE6, 0x8A))
    } else if status.starts_with("Buffering") {
        (amber, "Buffering…", Color32::from_rgb(0xFD, 0xE6, 0x8A))
    } else if playing {
        (live, "Playing", TEXT)
    } else if paused {
        (amber, "Paused", SUBTLE)
    } else if status_error {
        (danger, status, Color32::from_rgb(0xFC, 0xA5, 0xA5))
    } else if status.is_empty() || status == "Stopped" {
        (white(0x55), "Stopped", muted)
    } else {
        (amber, status, SUBTLE)
    };
    let pill_right = search_rect.left() - 6.0;
    let max_pill_w = (pill_right - (rect.left() + title_w + 8.0) - 10.0).max(0.0);
    if max_pill_w > 46.0 {
        let dot_w = 6.0;
        let pad_l = 7.0;
        let pad_r = 7.0;
        let gap = 5.0;
        let pill_font = FontId::proportional(10.0);
        let max_text_w = (max_pill_w - dot_w - pad_l - pad_r - gap - 1.0).max(8.0);
        let label_shown = fit_text(ui, label, pill_font.clone(), max_text_w);
        let tw = font_width(ui, &label_shown, pill_font.clone());
        let pill_w = (dot_w + gap + tw + pad_l + pad_r + 1.0).min(max_pill_w);
        let pill_rect = Rect::from_min_max(
            Pos2::new(pill_right - pill_w, hy - 10.0),
            Pos2::new(pill_right, hy + 10.0),
        );
        p.rect_filled(
            pill_rect,
            CornerRadius::same(10),
            Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, if reconnecting { 0x12 } else { 0x0D }),
        );
        let border_a = if playing || reconnecting || paused { 0x55 } else { 0x22 };
        p.rect_stroke(
            pill_rect,
            CornerRadius::same(10),
            Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(dot_col.r(), dot_col.g(), dot_col.b(), border_a),
            ),
            egui::StrokeKind::Inside,
        );
        let dot_c = Pos2::new(pill_rect.left() + pad_l + dot_w * 0.5, hy);
        if playing && !reconnecting {
            p.circle_filled(
                dot_c,
                4.6,
                Color32::from_rgba_unmultiplied(live.r(), live.g(), live.b(), 48),
            );
        } else if reconnecting {
            p.circle_filled(
                dot_c,
                4.6,
                Color32::from_rgba_unmultiplied(amber.r(), amber.g(), amber.b(), 48),
            );
        }
        p.circle_filled(dot_c, 3.0, dot_col);
        p.text(
            Pos2::new(dot_c.x + dot_w * 0.5 + gap, hy),
            Align2::LEFT_CENTER,
            &label_shown,
            pill_font,
            label_col,
        );
    }

    // ---------- Carte now playing ----------
    let card_top = rect.top() + header_h + 5.0;
    let card_h = 64.0f32;
    let card = Rect::from_min_size(
        Pos2::new(rect.left(), card_top),
        Vec2::new(rect.width(), card_h),
    );
    let cr = CornerRadius::same(12);
    let a = (255.0 * card_opacity).round().clamp(0.0, 255.0) as u8;
    let c_top = Color32::from_rgba_unmultiplied(0x24, 0x27, 0x2E, a);
    let c_bot = Color32::from_rgba_unmultiplied(0x14, 0x16, 0x1A, a);
    p.rect_filled(card, cr, c_top);
    p.rect_filled(
        Rect::from_min_max(
            Pos2::new(card.left() + 1.0, card.top() + card.height() * 0.45),
            Pos2::new(card.right() - 1.0, card.bottom() - 1.0),
        ),
        CornerRadius { nw: 0, ne: 0, sw: 11, se: 11 },
        c_bot,
    );
    // Liseré accent en haut de la carte quand la radio est active.
    if playing && card.width() > 44.0 {
        let glow = if reconnecting { amber } else { accent };
        p.rect_filled(
            Rect::from_min_max(
                Pos2::new(card.left() + 14.0, card.top()),
                Pos2::new(card.right() - 14.0, card.top() + 1.5),
            ),
            CornerRadius::same(1),
            Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), if reconnecting { 190 } else { 130 }),
        );
    }
    let card_border = if reconnecting {
        Color32::from_rgba_unmultiplied(amber.r(), amber.g(), amber.b(), 0x78)
    } else if playing {
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 0x4C)
    } else {
        white(0x22)
    };
    p.rect_stroke(
        card,
        cr,
        Stroke::new(1.0, card_border),
        egui::StrokeKind::Inside,
    );

    // Logo / badge station 46x46.
    let logo_sz = 46.0;
    let logo_box = Rect::from_min_size(
        Pos2::new(card.left() + 10.0, card.top() + (card_h - logo_sz) * 0.5),
        Vec2::splat(logo_sz),
    );
    let lr = CornerRadius::same(10);
    p.rect_filled(logo_box, lr, Color32::from_rgb(0x19, 0x1C, 0x21));
    p.rect_filled(
        Rect::from_min_size(logo_box.min, Vec2::new(logo_sz, logo_sz * 0.5)),
        CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 },
        Color32::from_rgb(0x23, 0x27, 0x2F),
    );
    p.rect_stroke(
        logo_box,
        lr,
        Stroke::new(
            1.0,
            if playing {
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 0x55)
            } else {
                white(0x1C)
            },
        ),
        egui::StrokeKind::Inside,
    );
    if let Some(t) = current.and_then(|c| fav_tex.get(&c.favicon)) {
        let img = Rect::from_center_size(logo_box.center(), Vec2::splat(38.0));
        p.image(
            t.id(),
            img,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else if let Some(c) = current {
        p.text(
            logo_box.center(),
            Align2::CENTER_CENTER,
            station_initials(&c.name),
            FontId::new(17.0, egui::FontFamily::Name("semibold".into())),
            if playing {
                mix(accent, Color32::WHITE, 0.20)
            } else {
                SUBTLE
            },
        );
    } else {
        icon_radio(&p, logo_box.center(), 22.0, white(0x55));
    }

    // Bouton lecture 42x42 (cercle dégradé accent).
    let play_sz = 42.0f32;
    let play_rect = Rect::from_center_size(
        Pos2::new(card.right() - 10.0 - play_sz * 0.5, card.center().y),
        Vec2::splat(play_sz),
    );
    let r_play = ui
        .interact(play_rect, ui.scope_id().with("radio_play"), Sense::click())
        .on_hover_text(if playing { "Pause" } else { "Play" });
    p.circle_filled(
        Pos2::new(play_rect.center().x, play_rect.center().y + 1.5),
        play_sz * 0.5,
        Color32::from_rgba_unmultiplied(0, 0, 0, 72),
    );
    let play_top = mix(
        accent,
        Color32::WHITE,
        if r_play.hovered() { 0.38 } else { 0.26 },
    );
    let play_bot = mix(accent, Color32::BLACK, 0.18);
    p.circle_filled(play_rect.center(), play_sz * 0.5, play_bot);
    p.circle_filled(
        Pos2::new(play_rect.center().x, play_rect.center().y - 0.8),
        play_sz * 0.5 - 0.6,
        play_top,
    );
    p.circle_stroke(
        play_rect.center(),
        play_sz * 0.5 - 0.5,
        Stroke::new(
            1.0,
            white(if r_play.hovered() { 0xAA } else { 0x55 }),
        ),
    );
    if r_play.hovered() {
        p.circle_stroke(
            play_rect.center(),
            play_sz * 0.5 + 2.6,
            Stroke::new(1.4, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 0x55)),
        );
    }
    let glyph_col = Color32::from_rgb(0x0A, 0x1A, 0x24);
    if playing {
        icon_pause(&p, play_rect.center(), 15.0, glyph_col);
    } else {
        icon_play(
            &p,
            Pos2::new(play_rect.center().x + 1.2, play_rect.center().y),
            15.0,
            glyph_col,
        );
    }
    if r_play.clicked() {
        actions.toggle_play = true;
    }
    if r_play.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // Étoile favori (remplie dorée si suivie).
    let fav_rect = Rect::from_center_size(
        Pos2::new(play_rect.left() - 21.0, card.center().y),
        Vec2::new(28.0, 30.0),
    );
    let is_fav = current
        .map(|c| favorites.iter().any(|f| f.same_station(c)))
        .unwrap_or(false);
    let r_fav = ui
        .interact(fav_rect, ui.scope_id().with("radio_fav"), Sense::click())
        .on_hover_text(if is_fav {
            "Remove from favorites"
        } else {
            "Add to favorites"
        });
    if r_fav.hovered() {
        p.circle_filled(fav_rect.center(), 13.0, white(0x14));
    }
    let star_col = if current.is_none() {
        white(0x30)
    } else if is_fav {
        Color32::from_rgb(0xFF, 0xC9, 0x3C)
    } else if r_fav.hovered() {
        TEXT
    } else {
        white(0x66)
    };
    icon_star(&p, fav_rect.center(), 8.5, is_fav, star_col);
    if r_fav.clicked() {
        if let Some(c) = current {
            actions.toggle_favorite = Some(c.clone());
        }
    }
    if r_fav.hovered() && current.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // Meta : nom, tags, égaliseur animé pendant la lecture.
    let meta_left = logo_box.right() + 10.0;
    let meta_right = fav_rect.left() - 6.0;
    let meta_w = (meta_right - meta_left).max(24.0);
    let name = current.map(|c| c.name.as_str()).unwrap_or("Pick a station");
    let name_font = FontId::new(15.0, egui::FontFamily::Name("semibold".into()));
    let name_area = Rect::from_min_size(
        Pos2::new(meta_left, card.top() + 7.0),
        Vec2::new(meta_w, 22.0),
    );
    let r_name = ui.interact(name_area, ui.scope_id().with("radio_name"), Sense::click());
    let name_shown = fit_text(ui, name, name_font.clone(), meta_w);
    p.text(
        Pos2::new(meta_left, card.top() + 17.0),
        Align2::LEFT_CENTER,
        &name_shown,
        name_font.clone(),
        if current.is_some() { TEXT } else { SUBTLE },
    );
    if r_name.hovered() && current.is_some() {
        let nw = font_width(ui, &name_shown, name_font);
        p.line_segment(
            [
                Pos2::new(meta_left, card.top() + 27.5),
                Pos2::new(meta_left + nw, card.top() + 27.5),
            ],
            Stroke::new(1.0, white(0x50)),
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if r_name.clicked() {
        if let Some(c) = current {
            actions.open_google = Some(format!("{} radio", c.name));
        }
    }
    let sub = if let Some(c) = current {
        let mut parts: Vec<String> = Vec::new();
        let tags: Vec<&str> = c
            .tags
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .take(3)
            .collect();
        if !tags.is_empty() {
            parts.push(tags.join(" · "));
        }
        if !c.country.trim().is_empty() {
            parts.push(c.country.trim().to_string());
        }
        parts.join(" · ")
    } else {
        crate::i18n::tr("Browse thousands of live stations")
    };
    let sub_font = FontId::proportional(10.0);
    if !sub.is_empty() {
        let sub_shown = fit_text(ui, &sub, sub_font.clone(), meta_w);
        p.text(
            Pos2::new(meta_left, card.top() + 32.5),
            Align2::LEFT_CENTER,
            sub_shown,
            sub_font,
            if current.is_some() { SUBTLE } else { muted },
        );
    }
    if playing {
        let no_anim = crate::core::anim::disabled();
        let t = if no_anim {
            0.0
        } else {
            ui.input(|i| i.time) as f32
        };
        let base = [5.0f32, 11.0, 7.0, 13.0, 6.0];
        let col = if reconnecting {
            Color32::from_rgba_unmultiplied(amber.r(), amber.g(), amber.b(), 220)
        } else {
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 225)
        };
        let bottom = card.bottom() - 6.0;
        let mut bx = meta_left;
        for (i, h) in base.iter().enumerate() {
            let phase = t * 5.4 + i as f32 * 0.95;
            let factor = if no_anim {
                0.72
            } else if reconnecting {
                0.45 + 0.15 * (phase * 0.7).sin()
            } else {
                0.55 + 0.45 * phase.sin()
            };
            let bh = (h * factor).clamp(2.5, 14.0);
            p.rect_filled(
                Rect::from_min_size(Pos2::new(bx, bottom - bh), Vec2::new(3.0, bh)),
                CornerRadius::same(2),
                col,
            );
            bx += 5.5;
        }
        if !no_anim {
            ui.ctx().request_repaint_after(Duration::from_millis(if reconnecting {
                180
            } else {
                110
            }));
        }
    }

    // ---------- Contrôles : favori précédent / suivant, volume ----------
    let ctrl_top = card.bottom() + 4.0;
    let ctrl_h = 20.0f32;
    let cy = ctrl_top + ctrl_h * 0.5;
    let nav_enabled = !favorites.is_empty();
    let prev_c = Pos2::new(rect.left() + 11.0, cy);
    let next_c = Pos2::new(rect.left() + 35.0, cy);
    let prev_r = Rect::from_center_size(prev_c, Vec2::splat(24.0));
    let next_r = Rect::from_center_size(next_c, Vec2::splat(24.0));
    let r_prev = ui
        .interact(prev_r, ui.scope_id().with("radio_prev"), Sense::click())
        .on_hover_text(crate::i18n::tr("Previous favorite"));
    let r_next = ui
        .interact(next_r, ui.scope_id().with("radio_next"), Sense::click())
        .on_hover_text(crate::i18n::tr("Next favorite"));
    for (rr, resp, dir) in [(prev_r, &r_prev, -1.0f32), (next_r, &r_next, 1.0f32)] {
        if nav_enabled && resp.hovered() {
            p.circle_filled(rr.center(), 12.0, white(0x14));
        }
        let col = if !nav_enabled {
            white(0x28)
        } else if resp.hovered() {
            TEXT
        } else {
            SUBTLE
        };
        icon_chevron(&p, rr.center(), dir, 12.0, col);
    }
    if nav_enabled && (r_prev.hovered() || r_next.hovered()) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if r_prev.clicked() && nav_enabled {
        actions.step_fav -= 1;
    }
    if r_next.clicked() && nav_enabled {
        actions.step_fav += 1;
    }

    let vol_icon_c = Pos2::new(rect.right() - 8.0, cy);
    icon_speaker(&p, vol_icon_c, 14.0, SUBTLE);
    let slider_left = rect.left() + 55.0;
    let slider_right = vol_icon_c.x - 9.0 - 6.0;
    if slider_right > slider_left + 16.0 {
        let slider = Rect::from_min_max(
            Pos2::new(slider_left, cy - 10.0),
            Pos2::new(slider_right, cy + 10.0),
        );
        let r_slider = ui
            .interact(slider, ui.scope_id().with("radio_volume"), Sense::click_and_drag())
            .on_hover_text(crate::i18n::tr_fmt("Volume {}%", &[((volume * 100.0).round() as i32).to_string()]));
        let track = Rect::from_center_size(slider.center(), Vec2::new(slider.width(), 4.0));
        p.rect_filled(track, CornerRadius::same(2), white(0x22));
        let t = volume.clamp(0.0, 1.0);
        let fill_w = track.width() * t;
        if fill_w > 1.0 {
            p.rect_filled(
                Rect::from_min_size(track.min, Vec2::new(fill_w, 4.0)),
                CornerRadius::same(2),
                accent,
            );
        }
        let active = r_slider.hovered() || r_slider.dragged();
        let thumb_r = if active { 6.2 } else { 5.4 };
        let thumb_c = Pos2::new((track.left() + fill_w).clamp(track.left(), track.right()), cy);
        if active {
            p.circle_filled(
                thumb_c,
                thumb_r + 4.0,
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 48),
            );
        }
        p.circle_filled(thumb_c, thumb_r, accent);
        p.circle_stroke(thumb_c, thumb_r, Stroke::new(1.0, white(0x99)));
        if r_slider.clicked() || r_slider.dragged() {
            if let Some(pos) = r_slider.interact_pointer_pos() {
                let nt = ((pos.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0);
                actions.volume = Some(nt);
            }
        }
        if active {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    // ---------- Favoris : puces défilantes, puce active en accent ----------
    let list_top = ctrl_top + ctrl_h + 4.0;
    let list = Rect::from_min_max(Pos2::new(rect.left(), list_top), rect.right_bottom());
    if list.height() > 10.0 {
        if favorites.is_empty() {
            let hint = "No favorites yet — tap search, then the star to save a station.";
            let gal = p.layout(
                hint.to_string(),
                FontId::proportional(10.0),
                faint,
                list.width().max(20.0),
            );
            p.galley(Pos2::new(list.left() + 2.0, list.top() + 2.0), gal, faint);
        } else {
            let fav_font = FontId::proportional(10.5);
            let max_label_w = (list.width() - 62.0).max(48.0);
            ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
                ui.set_clip_rect(list.intersect(ui.clip_rect()));
                egui::ScrollArea::vertical()
                    .id_salt("radio_fav_scroll")
                    .max_height(list.height())
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        ui.horizontal_wrapped(|ui| {
                            let cp = ui.painter().clone();
                            for fav in favorites {
                                let active = current
                                    .map(|c| c.same_station(fav))
                                    .unwrap_or(false);
                                let label = fit_text(ui, &fav.name, fav_font.clone(), max_label_w);
                                let tw = font_width(ui, &label, fav_font.clone());
                                let chip_w = 8.0 + 14.0 + 5.0 + tw + 8.0;
                                let (cr, resp) = ui.allocate_exact_size(
                                    Vec2::new(chip_w, 24.0),
                                    Sense::click(),
                                );
                                let resp = resp.on_hover_text(&fav.name);
                                let bg = if active {
                                    Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 0x30)
                                } else if resp.hovered() {
                                    white(0x16)
                                } else {
                                    chip
                                };
                                cp.rect_filled(cr, CornerRadius::same(9), bg);
                                let border = if active {
                                    Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 0xB0)
                                } else if resp.hovered() {
                                    white(0x30)
                                } else {
                                    chip_border
                                };
                                cp.rect_stroke(
                                    cr,
                                    CornerRadius::same(9),
                                    Stroke::new(1.0, border),
                                    egui::StrokeKind::Inside,
                                );
                                let icon_c = Pos2::new(cr.left() + 8.0 + 7.0, cr.center().y);
                                if let Some(t) = fav_tex.get(&fav.favicon) {
                                    let ir = Rect::from_center_size(icon_c, Vec2::splat(14.0));
                                    cp.image(
                                        t.id(),
                                        ir,
                                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                        Color32::WHITE,
                                    );
                                } else {
                                    let badge = if active {
                                        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 0x55)
                                    } else {
                                        white(0x18)
                                    };
                                    cp.circle_filled(icon_c, 7.0, badge);
                                    cp.text(
                                        icon_c,
                                        Align2::CENTER_CENTER,
                                        station_initials(&fav.name),
                                        FontId::new(7.5, egui::FontFamily::Name("semibold".into())),
                                        if active { TEXT } else { SUBTLE },
                                    );
                                }
                                cp.text(
                                    Pos2::new(icon_c.x + 7.0 + 5.0, cr.center().y),
                                    Align2::LEFT_CENTER,
                                    &label,
                                    fav_font.clone(),
                                    if active { TEXT } else { SUBTLE },
                                );
                                if resp.clicked() {
                                    actions.play = Some(fav.clone());
                                }
                                if resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                            }
                        });
                    });
            });
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_search(
    ctx: &egui::Context,
    query: &str,
    stations: &[Station],
    status: &str,
    current: Option<&Station>,
    fav_tex: &HashMap<String, egui::TextureHandle>,
    favorites: &[Station],
    accent: Color32,
    focus: bool,
    actions: &mut Actions,
) {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        actions.close_search = true;
    }
    let screen = ctx.content_rect();
    let w = 348.0f32.min(screen.width() - 8.0).max(240.0);
    let h = 476.0f32.min(screen.height() - 8.0).max(220.0);
    let pos = Pos2::new(screen.center().x - w * 0.5, screen.center().y - h * 0.5);
    const TEXT: Color32 = Color32::from_rgb(0xF2, 0xF4, 0xF7);
    const SUBTLE: Color32 = Color32::from_rgb(0xB4, 0xBE, 0xCB);
    let muted = Color32::from_rgb(0x8A, 0x8E, 0x96);
    let danger = Color32::from_rgb(0xF8, 0x71, 0x71);
    egui::Area::new(egui::Id::new("radio_search_window"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(0x15, 0x18, 0x1D))
                .stroke(Stroke::new(1.0, white(0x1E)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(w - 24.0);
                    ui.set_min_height(h - 24.0);

                    // En-tête : titre + fermeture.
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(crate::i18n::tr("Find stations"))
                                .font(FontId::new(14.0, egui::FontFamily::Name("semibold".into())))
                                .color(TEXT),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (cr, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                            let resp = resp.on_hover_text(crate::i18n::tr("Close (Esc)"));
                            let p = ui.painter();
                            if resp.hovered() {
                                p.rect_filled(cr, CornerRadius::same(7), white(0x1C));
                            }
                            icon_close(p, cr.center(), 12.0, if resp.hovered() { TEXT } else { SUBTLE });
                            if resp.clicked() {
                                actions.close_search = true;
                            }
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                        });
                    });
                    ui.add_space(8.0);

                    // Champ de recherche avec loupe vectorielle.
                    let mut q = query.to_string();
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x21, 0x26, 0x2E))
                        .stroke(Stroke::new(1.0, white(0x1E)))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(egui::Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                icon_search(ui.painter(), ir.center(), 13.0, SUBTLE);
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut q)
                                        .frame(egui::Frame::NONE)
                                        .text_color(TEXT)
                                        .desired_width(f32::INFINITY)
                                        .hint_text(&crate::i18n::tr("Search by name or tag...")),
                                );
                                if focus {
                                    resp.request_focus();
                                }
                                crate::app::textedit::context_menu(ui, &resp, &mut q, false);
                            });
                        });
                    if q != query {
                        actions.search_go = Some(q);
                    }
                    ui.add_space(8.0);

                    // Liste des stations (défilante) + pied de statut.
                    let footer_h = 18.0;
                    let list_h = (ui.available_height() - footer_h - 8.0).max(80.0);
                    if stations.is_empty() {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), list_h), Sense::hover());
                        let p = ui.painter();
                        icon_radio(p, Pos2::new(r.center().x, r.center().y - 12.0), 26.0, white(0x30));
                        p.text(
                            Pos2::new(r.center().x, r.center().y + 14.0),
                            Align2::CENTER_CENTER,
                            fit_text(ui, if status.is_empty() { "Searching..." } else { status }, FontId::proportional(11.0), r.width() - 20.0),
                            FontId::proportional(11.0),
                            muted,
                        );
                    } else {
                        egui::ScrollArea::vertical()
                            .id_salt("radio_search_list")
                            .max_height(list_h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(0.0, 4.0);
                                for (i, st) in stations.iter().take(40).enumerate() {
                                    let row_w = ui.available_width();
                                    let (row, resp) = ui.allocate_exact_size(
                                        Vec2::new(row_w, 46.0),
                                        Sense::click(),
                                    );
                                    let rr = row.shrink2(Vec2::new(0.0, 2.0));
                                    let is_current = current
                                        .map(|c| c.same_station(st))
                                        .unwrap_or(false);
                                    let is_fav = favorites.iter().any(|f| f.same_station(st));
                                    let p = ui.painter().clone();
                                    let bg = if is_current {
                                        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 0x22)
                                    } else if resp.hovered() {
                                        Color32::from_rgb(0x25, 0x2A, 0x32)
                                    } else {
                                        Color32::from_rgb(0x1D, 0x21, 0x27)
                                    };
                                    let border = if is_current {
                                        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 0x88)
                                    } else if resp.hovered() {
                                        white(0x2A)
                                    } else {
                                        white(0x0E)
                                    };
                                    p.rect_filled(rr, CornerRadius::same(9), bg);
                                    p.rect_stroke(
                                        rr,
                                        CornerRadius::same(9),
                                        Stroke::new(1.0, border),
                                        egui::StrokeKind::Inside,
                                    );
                                    if is_current {
                                        p.rect_filled(
                                            Rect::from_min_size(
                                                Pos2::new(rr.left() + 1.0, rr.top() + 11.0),
                                                Vec2::new(2.5, rr.height() - 22.0),
                                            ),
                                            CornerRadius::same(2),
                                            accent,
                                        );
                                    }
                                    let icon_rect = Rect::from_min_size(
                                        Pos2::new(rr.left() + 9.0, rr.center().y - 15.0),
                                        Vec2::splat(30.0),
                                    );
                                    p.rect_filled(icon_rect, CornerRadius::same(8), Color32::from_rgb(0x26, 0x2B, 0x33));
                                    if let Some(t) = fav_tex.get(&st.favicon) {
                                        let img = Rect::from_center_size(icon_rect.center(), Vec2::splat(26.0));
                                        p.image(
                                            t.id(),
                                            img,
                                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                            Color32::WHITE,
                                        );
                                    } else {
                                        p.text(
                                            icon_rect.center(),
                                            Align2::CENTER_CENTER,
                                            station_initials(&st.name),
                                            FontId::new(10.0, egui::FontFamily::Name("semibold".into())),
                                            if is_current { accent } else { SUBTLE },
                                        );
                                    }
                                    let star_rect = Rect::from_center_size(
                                        Pos2::new(rr.right() - 20.0, rr.center().y),
                                        Vec2::splat(28.0),
                                    );
                                    let star_resp = ui
                                        .interact(
                                            star_rect,
                                            ui.scope_id().with(("radio_srch_star", i, &st.url)),
                                            Sense::click(),
                                        )
                                        .on_hover_text(if is_fav {
                                            "Remove from favorites"
                                        } else {
                                            "Add to favorites"
                                        });
                                    if star_resp.hovered() {
                                        p.circle_filled(star_rect.center(), 12.0, white(0x14));
                                    }
                                    icon_star(
                                        &p,
                                        star_rect.center(),
                                        7.5,
                                        is_fav,
                                        if is_fav {
                                            accent
                                        } else if star_resp.hovered() {
                                            TEXT
                                        } else {
                                            white(0x66)
                                        },
                                    );
                                    let meta_x = icon_rect.right() + 10.0;
                                    let meta_w = (star_rect.left() - 8.0 - meta_x).max(30.0);
                                    let name_font = FontId::new(12.0, egui::FontFamily::Name("semibold".into()));
                                    let name_shown = fit_text(ui, &st.name, name_font.clone(), meta_w);
                                    p.text(
                                        Pos2::new(meta_x, rr.center().y - 7.0),
                                        Align2::LEFT_CENTER,
                                        name_shown,
                                        name_font,
                                        TEXT,
                                    );
                                    let codec = if st.codec.is_empty() {
                                        if st.bitrate > 0 {
                                            format!("{}k", st.bitrate)
                                        } else {
                                            String::new()
                                        }
                                    } else if st.bitrate > 0 {
                                        format!("{} {}k", st.codec, st.bitrate)
                                    } else {
                                        st.codec.clone()
                                    };
                                    let sub_parts: Vec<String> = [st.country.clone(), st.tags.clone(), codec]
                                        .into_iter()
                                        .filter(|s| !s.trim().is_empty())
                                        .collect();
                                    let sub = if sub_parts.is_empty() {
                                        crate::i18n::tr("Radio station")
                                    } else {
                                        sub_parts.join(" · ")
                                    };
                                    let sub_font = FontId::proportional(10.0);
                                    let sub_shown = fit_text(ui, &sub, sub_font.clone(), meta_w);
                                    p.text(
                                        Pos2::new(meta_x, rr.center().y + 8.0),
                                        Align2::LEFT_CENTER,
                                        sub_shown,
                                        sub_font,
                                        muted,
                                    );
                                    if star_resp.clicked() {
                                        actions.toggle_favorite = Some(st.clone());
                                    } else if resp.clicked() {
                                        actions.play = Some(st.clone());
                                    }
                                    if resp.hovered() || star_resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                }
                            });
                    }
                    ui.add_space(4.0);
                    let err = status.starts_with("Offline") || status.contains("error");
                    ui.label(
                        egui::RichText::new(if status.is_empty() { "Top stations" } else { status })
                            .size(10.0)
                            .color(if err { danger } else { muted }),
                    );
                });
        });
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    fn frame(ctx: &egui::Context, size: (f32, f32), mut f: impl FnMut(&mut Ui)) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(size.0, size.1))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| f(ui));
        out.textures_delta.clear();
        out
    }

    #[test]
    fn radio_events_keep_playing_intent_and_separate_search_status() {
        let mut r = RadioState::default();
        let st = Station {
            uuid: "u1".into(),
            name: "Test FM".into(),
            url: "http://x".into(),
            tags: "chill,lofi".into(),
            country: "FR".into(),
            ..Default::default()
        };
        r.current = Some(st.clone());
        r.playing = true;
        r.now_playing = st.name.clone();
        r.status = "Playing".into();
        r.apply_event(RadioEvent::SearchError("Offline".into()));
        assert!(r.playing, "une erreur de recherche ne coupe pas la lecture");
        assert_eq!(r.status, "Playing");
        assert_eq!(r.search_status, "Offline");
        r.apply_event(RadioEvent::Reconnecting("Test FM".into()));
        assert!(r.playing && r.reconnecting && !r.paused);
        assert_eq!(r.status, "Reconnecting...");
        r.apply_event(RadioEvent::Playing("Test FM".into()));
        assert!(r.playing && !r.reconnecting);
        assert_eq!(r.status, "Playing");
        r.apply_event(RadioEvent::Stations(vec![st]));
        assert_eq!(r.stations.len(), 1);
        assert_eq!(r.search_status, "Top stations");
    }

    #[test]
    fn radio_toggle_pause_resume_and_reconnect_pause() {
        let (tx, rx) = channel::<RadioCmd>();
        let mut r = RadioState::default();
        r.current = Some(Station {
            name: "Test FM".into(),
            url: "http://x".into(),
            ..Default::default()
        });
        r.playing = true;
        r.toggle_play(&tx);
        assert!(!r.playing && r.paused && !r.reconnecting);
        assert!(matches!(rx.try_recv(), Ok(RadioCmd::TogglePause)));
        r.toggle_play(&tx);
        assert!(r.playing && !r.paused);
        assert!(matches!(rx.try_recv(), Ok(RadioCmd::TogglePause)));
        r.apply_event(RadioEvent::Reconnecting("Test FM".into()));
        assert!(r.reconnecting && r.playing);
        r.toggle_play(&tx);
        assert!(!r.playing && r.paused && !r.reconnecting);
        assert!(matches!(rx.try_recv(), Ok(RadioCmd::TogglePause)));
    }

    #[test]
    fn radio_widget_and_search_render_headless() {
        let ctx = egui::Context::default();
        let mut r = RadioState::default();
        let st = Station {
            uuid: "u1".into(),
            name: "Turkuvaz Musiki".into(),
            url: "http://x/stream".into(),
            tags: "chill, lofi, relax".into(),
            country: "TR".into(),
            ..Default::default()
        };
        let st2 = Station {
            uuid: "u2".into(),
            name: "Lofi 24/7".into(),
            url: "http://y/stream".into(),
            tags: "lofi".into(),
            country: "US".into(),
            ..Default::default()
        };
        r.current = Some(st.clone());
        r.favorites = vec![st.clone(), st2.clone()];
        let (tx, _rx) = channel::<RadioCmd>();
        let opts = RadioOptions::default();
        for (playing, paused, reconnecting, status) in [
            (true, false, false, "Playing"),
            (true, false, true, "Reconnecting..."),
            (false, true, false, "Paused"),
            (false, false, false, "Stopped"),
        ] {
            r.playing = playing;
            r.paused = paused;
            r.reconnecting = reconnecting;
            r.status = status.into();
            let out = frame(&ctx, (320.0, 280.0), |ui| r.draw(ui, &tx, &opts));
            assert!(!out.shapes.is_empty(), "etat {status} doit peindre");
        }
        r.show_search = true;
        r.stations = vec![st.clone(), st2];
        r.search_status = "2 result(s)".into();
        r.search_focus = true;
        let out = frame(&ctx, (372.0, 492.0), |ui| {
            r.draw_search_viewport(ui.ctx(), &tx, &opts)
        });
        assert!(!out.shapes.is_empty());
        // Echap ferme la recherche.
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(372.0, 492.0))),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
            ..Default::default()
        };
        let _ = ctx.run_ui(input, |ui| r.draw_search_viewport(ui.ctx(), &tx, &opts));
        assert!(!r.show_search, "Echap ferme la fenetre de recherche");
    }
}
