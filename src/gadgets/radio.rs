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
    pub playing: bool,
    pub paused: bool,
    pub current_url: String,
    pub current: Option<Station>,
    pub show_search: bool,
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
            playing: false,
            paused: false,
            current_url: String::new(),
            current: None,
            show_search: false,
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
                self.status = if self.last_query_empty {
                    "Top stations".to_string()
                } else {
                    format!("{} result(s)", self.stations.len())
                };
            }
            RadioEvent::Playing(name) => {
                self.playing = true;
                self.paused = false;
                self.now_playing = name;
                self.status = "Playing".to_string();
            }
            RadioEvent::Stopped => {
                self.playing = false;
                self.paused = false;
                self.now_playing.clear();
                self.status = "Stopped".to_string();
            }
            RadioEvent::Error(e) => {
                self.playing = false;
                self.status = e;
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
        paint_search(
            ctx,
            &self.query,
            &self.stations,
            &self.status,
            &fav_tex,
            &self.favorites,
            accent,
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
            self.search_dirty_at = None;
            self.query.clear();
            self.status = "Loading top stations…".to_string();
            self.last_query_empty = true;
            let _ = cmd.send(RadioCmd::Search(String::new()));
            ctx.request_repaint();
        }
        if actions.close_search {
            self.show_search = false;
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
            self.status = "Paused".to_string();
            let _ = cmd.send(RadioCmd::TogglePause);
        } else if self.paused {
            // TogglePause reprend le flux live en pause.
            self.playing = true;
            self.paused = false;
            self.status = "Playing".to_string();
            let _ = cmd.send(RadioCmd::TogglePause);
        } else if let Some(cur) = self.current.clone() {
            let _ = cmd.send(RadioCmd::Play {
                url: cur.url.clone(),
                name: cur.name.clone(),
            });
            self.playing = true;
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

fn trunc(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() > max {
        let mut out: String = chars.iter().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    } else {
        s.to_string()
    }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

fn font_w(ui: &Ui, text: &str, size: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_string(), FontId::proportional(size), Color32::WHITE)
        .size()
        .x
}

fn glyph_icon(
    ui: &mut Ui,
    id: egui::Id,
    r: Rect,
    tex: Option<&egui::TextureHandle>,
    glyph: &str,
    placeholder_size: f32,
    img_size: f32,
) {
    let p = ui.painter().clone();
    if let Some(t) = tex {
        p.image(
            t.id(),
            Rect::from_center_size(r.center(), Vec2::splat(img_size)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            glyph,
            FontId::proportional(placeholder_size),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0x90),
        );
    }
    let _ = id;
}

fn paint_main(
    ui: &mut Ui,
    favorites: &[Station],
    current: Option<&Station>,
    playing: bool,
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
        Pos2::new(full.left() + 10.0, full.top() + 8.0),
        Pos2::new(full.right() - 10.0, full.bottom() - 8.0),
    );
    if rect.width() < 40.0 || rect.height() < 40.0 {
        return;
    }
    let p = ui.painter().clone();
    const TEXT: Color32 = Color32::from_rgb(0xF0, 0xF0, 0xF0);
    let dim = Color32::from_rgba_unmultiplied(255, 255, 255, 0x80);
    let faint = Color32::from_rgba_unmultiplied(255, 255, 255, 0x50);
    let muted = Color32::from_rgb(0x8A, 0x8E, 0x96);
    let live = Color32::from_rgb(0x4A, 0xF6, 0x26);
    let chip = Color32::from_rgb(0x1E, 0x1F, 0x22);
    let chip_border = Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x30);
    let semibold = FontId::new(13.0, egui::FontFamily::Name("semibold".into()));

    // ---------- header : 📻 Radio | pill statut | 🔍 ----------
    let header_h = 24.0f32;
    let hy = rect.top() + header_h * 0.5;
    p.text(
        Pos2::new(rect.left(), hy),
        Align2::LEFT_CENTER,
        "📻 Radio",
        semibold.clone(),
        TEXT,
    );
    // Bouton recherche (pill 8 radius, bord #30FFFFFF, padding 7,3).
    let search_w = 13.0 + 14.0; // glyphe 13 px + padding horizontal
    let search_rect = Rect::from_center_size(
        Pos2::new(rect.right() - search_w * 0.5, hy),
        Vec2::new(search_w, header_h),
    );
    let r_search = ui.interact(search_rect, ui.id().with("radio_search_btn"), Sense::click());
    p.rect_filled(
        search_rect,
        CornerRadius::same(8),
        if r_search.hovered() {
            Color32::from_rgba_unmultiplied(255, 255, 255, 0x28)
        } else {
            Color32::TRANSPARENT
        },
    );
    p.rect_stroke(
        search_rect,
        CornerRadius::same(8),
        Stroke::new(1.0, chip_border),
        egui::StrokeKind::Inside,
    );
    p.text(
        search_rect.center(),
        Align2::CENTER_CENTER,
        "🔍",
        FontId::proportional(12.0),
        if r_search.hovered() { TEXT } else { muted },
    );
    if r_search.clicked() {
        actions.open_search = true;
    }
    if r_search.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    // Pilule statut.
    let st_text = status.to_string();
    let st_w = font_w(ui, &st_text, 10.0);
    let pill_w = 8.0 + 9.0 + 4.0 + st_w + 8.0;
    let pill_rect = Rect::from_center_size(
        Pos2::new(search_rect.left() - 6.0 - pill_w * 0.5, hy),
        Vec2::new(pill_w, 20.0),
    );
    p.rect_filled(
        pill_rect,
        CornerRadius::same(9),
        Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x1A),
    );
    p.text(
        Pos2::new(pill_rect.left() + 8.0, hy),
        Align2::LEFT_CENTER,
        "●",
        FontId::proportional(9.0),
        if playing { live } else { dim },
    );
    p.text(
        Pos2::new(pill_rect.left() + 8.0 + 9.0 + 4.0, hy),
        Align2::LEFT_CENTER,
        &st_text,
        FontId::proportional(10.0),
        dim,
    );

    // ---------- carte now playing ----------
    let card_top = rect.top() + header_h + 6.0;
    let card_h = 64.0f32;
    let card = Rect::from_min_size(
        Pos2::new(rect.left(), card_top),
        Vec2::new(rect.width(), card_h),
    );
    let a = (255.0 * card_opacity) as u8;
    let c_top = Color32::from_rgba_unmultiplied(0x22, 0x24, 0x28, a);
    let c_bot = Color32::from_rgba_unmultiplied(0x14, 0x15, 0x18, a);
    let cr = CornerRadius::same(10);
    // Dégradé vertical de la carte (LinearGradientBrush #222428 → #141518).
    p.rect_filled(card, cr, c_top);
    p.rect_filled(
        Rect::from_min_max(
            Pos2::new(card.left() + 1.0, card.top() + card.height() * 0.45),
            Pos2::new(card.right() - 1.0, card.bottom() - 1.0),
        ),
        CornerRadius { nw: 0, ne: 0, sw: 9, se: 9 },
        c_bot,
    );
    p.rect_stroke(
        card,
        cr,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x28)),
        egui::StrokeKind::Inside,
    );

    // Logo 46x46.
    let logo_box = Rect::from_min_size(
        Pos2::new(card.left() + 10.0, card.top() + 9.0),
        Vec2::new(46.0, 46.0),
    );
    p.rect_filled(logo_box, CornerRadius::same(8), chip);
    p.rect_stroke(
        logo_box,
        CornerRadius::same(8),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x22)),
        egui::StrokeKind::Inside,
    );
    glyph_icon(
        ui,
        ui.id().with("radio_logo"),
        logo_box,
        current.and_then(|c| fav_tex.get(&c.favicon)),
        "📻",
        22.0,
        44.0,
    );

    // Play 42x42 + étoile favori.
    let play_rect = Rect::from_min_size(
        Pos2::new(card.right() - 10.0 - 42.0, card.top() + (card.height() - 42.0) * 0.5),
        Vec2::new(42.0, 42.0),
    );
    let r_play = ui.interact(play_rect, ui.id().with("radio_play"), Sense::click());
    let play_top = mix(accent, Color32::WHITE, 0.28);
    let play_bot = mix(accent, Color32::BLACK, 0.16);
    p.rect_filled(play_rect, CornerRadius::same(21), play_top);
    let lower = Rect::from_min_max(
        Pos2::new(play_rect.left() + 1.0, play_rect.center().y),
        Pos2::new(play_rect.right() - 1.0, play_rect.bottom() - 1.0),
    );
    p.rect_filled(lower, CornerRadius { nw: 0, ne: 0, sw: 20, se: 20 }, play_bot);
    p.rect_stroke(
        play_rect,
        CornerRadius::same(21),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x66)),
        egui::StrokeKind::Inside,
    );
    let glyph = if playing { "⏸" } else { "▶" };
    let gx = if playing { play_rect.center().x } else { play_rect.center().x + 2.0 };
    p.text(
        Pos2::new(gx, play_rect.center().y),
        Align2::CENTER_CENTER,
        glyph,
        FontId::new(15.0, egui::FontFamily::Name("semibold".into())),
        Color32::from_rgb(0x0B, 0x1C, 0x26),
    );
    if r_play.clicked() {
        actions.toggle_play = true;
    }
    if r_play.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let fav_rect = Rect::from_center_size(
        Pos2::new(play_rect.left() - 23.0, card.center().y),
        Vec2::new(28.0, 34.0),
    );
    let r_fav = ui.interact(fav_rect, ui.id().with("radio_fav"), Sense::click());
    let is_fav = current.map(|c| favorites.iter().any(|f| f.same_station(c))).unwrap_or(false);
    p.text(
        fav_rect.center(),
        Align2::CENTER_CENTER,
        if is_fav { "★" } else { "☆" },
        FontId::proportional(22.0),
        if is_fav {
            Color32::from_rgb(0xFF, 0xC9, 0x3C)
        } else {
            muted
        },
    );
    if r_fav.clicked() {
        if let Some(c) = current {
            actions.toggle_favorite = Some(c.clone());
        }
    }
    if r_fav.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // Meta : nom, tags, égaliseur statique (5 barres).
    let meta_left = logo_box.right() + 10.0;
    let meta_right = fav_rect.left() - 6.0;
    let meta_w = (meta_right - meta_left).max(20.0);
    let name = current.map(|c| c.name.as_str()).unwrap_or("Pick a station");
    let tags = current
        .map(|c| c.tags.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(if current.is_none() { "Tap 🔍 to browse" } else { "" });
    let name_area = Rect::from_min_size(
        Pos2::new(meta_left, card.top() + 9.0),
        Vec2::new(meta_w, 24.0),
    );
    let r_name = ui.interact(name_area, ui.id().with("radio_name"), Sense::click());
    let name_str = {
        let c: Vec<char> = name.chars().collect();
        let maxc = ((meta_w / 7.2) as usize).max(4);
        if c.len() > maxc {
            let mut s: String = c.iter().take(maxc.saturating_sub(1)).collect();
            s.push('…');
            s
        } else {
            name.to_string()
        }
    };
    p.text(
        Pos2::new(meta_left, card.top() + 22.0),
        Align2::LEFT_CENTER,
        name_str,
        FontId::new(15.0, egui::FontFamily::Name("semibold".into())),
        TEXT,
    );
    if r_name.clicked() {
        if let Some(c) = current {
            actions.open_google = Some(format!("{} radio", c.name));
        }
    }
    if r_name.hovered() && current.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    p.text(
        Pos2::new(meta_left, card.top() + 22.0 + 14.0),
        Align2::LEFT_CENTER,
        trunc(tags, ((meta_w / 5.2) as usize).max(4)),
        FontId::proportional(10.0),
        muted,
    );
    if playing {
        let bars = [5.0f32, 11.0, 7.0, 13.0, 6.0];
        let mut bx = meta_left;
        let bot = card.top() + 22.0 + 14.0 + 6.0 + 7.0;
        for h in bars {
            p.rect_filled(
                Rect::from_min_size(Pos2::new(bx, bot - h), Vec2::new(3.0, h)),
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 217),
            );
            bx += 5.5;
        }
    }

    // ---------- contrôles : ⏮ ⏭ [slider volume] 🔊 ----------
    let ctrl_top = card.bottom() + 6.0;
    let ctrl_h = 18.0f32;
    let cy = ctrl_top + ctrl_h * 0.5;
    let prev_r = Rect::from_center_size(Pos2::new(rect.left() + 2.0 + 7.0, cy), Vec2::new(18.0, 18.0));
    let next_r = Rect::from_center_size(Pos2::new(prev_r.right() + 2.0 + 7.0, cy), Vec2::new(18.0, 18.0));
    let r_prev = ui.interact(prev_r, ui.id().with("radio_prev"), Sense::click());
    let r_next = ui.interact(next_r, ui.id().with("radio_next"), Sense::click());
    p.text(prev_r.center(), Align2::CENTER_CENTER, "⏮", FontId::proportional(13.0), muted);
    p.text(next_r.center(), Align2::CENTER_CENTER, "⏭", FontId::proportional(13.0), muted);
    if r_prev.clicked() || r_next.clicked() || r_prev.hovered() || r_next.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if r_prev.clicked() {
        actions.step_fav -= 1;
    }
    if r_next.clicked() {
        actions.step_fav += 1;
    }
    let vol_icon_w = 14.0f32;
    let vol_icon_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 2.0 - vol_icon_w * 0.5, cy),
        Vec2::new(vol_icon_w, ctrl_h),
    );
    p.text(
        vol_icon_rect.center(),
        Align2::CENTER_CENTER,
        "🔊",
        FontId::proportional(12.0),
        muted,
    );
    let slider_left = next_r.right() + 2.0 + 8.0;
    let slider_right = vol_icon_rect.left() - 6.0 - 4.0;
    let slider = Rect::from_min_max(
        Pos2::new(slider_left, cy - 9.0),
        Pos2::new(slider_right.max(slider_left + 20.0), cy + 9.0),
    );
    let r_slider = ui.interact(slider, ui.id().with("radio_volume"), Sense::click_and_drag());
    let track = Rect::from_center_size(slider.center(), Vec2::new(slider.width(), 4.0));
    p.rect_filled(track, CornerRadius::same(2), Color32::from_rgba_unmultiplied(255, 255, 255, 0x26));
    let t = (volume * 0.5).clamp(0.0, 0.5) / 0.5;
    let fill_w = track.width() * t;
    if fill_w > 1.0 {
        p.rect_filled(
            Rect::from_min_size(track.min, Vec2::new(fill_w, 4.0)),
            CornerRadius::same(2),
            accent,
        );
    }
    let thumb_x = track.left() + fill_w;
    p.circle_filled(Pos2::new(thumb_x, cy), 6.0, accent);
    if r_slider.clicked() || r_slider.dragged() {
        if let Some(pos) = r_slider.interact_pointer_pos() {
            let nt = ((pos.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0);
            actions.volume = Some(nt * 1.0);
        }
    }
    if r_slider.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // ---------- liste : puces favoris ou hint ----------
    let list_top = ctrl_top + ctrl_h + 4.0;
    let list = Rect::from_min_max(Pos2::new(rect.left(), list_top), rect.right_bottom());
    if list.height() > 12.0 {
        if favorites.is_empty() {
            let hint = "No favorites yet — tap 🔍, then ★ to save a station.";
            let gal = ui.painter().layout(
                hint.to_string(),
                FontId::proportional(10.0),
                faint,
                list.width().max(20.0) - 4.0,
            );
            ui.painter().galley(
                Pos2::new(list.left() + 2.0, list.top() + 2.0),
                gal,
                faint,
            );
        } else {
            let mut x = list.left();
            let mut y = list.top();
            for fav in favorites {
                let active = current.map(|c| c.same_station(fav)).unwrap_or(false);
                let label = trunc(&fav.name, 18);
                let tw = font_w(ui, &label, 10.0);
                let has_icon = !fav.favicon.is_empty() && fav_tex.contains_key(&fav.favicon);
                let chip_w = 7.0 + if has_icon { 14.0 + 4.0 } else { 0.0 } + tw + 7.0;
                let chip_h = 22.0f32;
                if x + chip_w > list.right() && x > list.left() {
                    x = list.left();
                    y += chip_h + 4.0;
                }
                if y + chip_h > list.bottom() + 2.0 {
                    break;
                }
                let cr = Rect::from_min_size(Pos2::new(x, y), Vec2::new(chip_w, chip_h));
                let resp = ui.interact(
                    cr,
                    ui.id().with(("radio_chip", &fav.url)),
                    Sense::click(),
                );
                let bg = if active {
                    Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 0x40)
                } else if resp.hovered() {
                    Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x28)
                } else {
                    chip
                };
                p.rect_filled(cr, CornerRadius::same(10), bg);
                p.rect_stroke(
                    cr,
                    CornerRadius::same(10),
                    Stroke::new(1.0, if active { accent } else { chip_border }),
                    egui::StrokeKind::Inside,
                );
                let mut tx = cr.left() + 7.0;
                if has_icon {
                    if let Some(t) = fav_tex.get(&fav.favicon) {
                        p.image(
                            t.id(),
                            Rect::from_center_size(
                                Pos2::new(tx + 7.0, cr.center().y),
                                Vec2::splat(14.0),
                            ),
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    tx += 18.0;
                }
                p.text(
                    Pos2::new(tx, cr.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(10.0),
                    if active { Color32::WHITE } else { muted },
                );
                if resp.clicked() {
                    actions.play = Some(fav.clone());
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                x += chip_w + 4.0;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_search(
    ctx: &egui::Context,
    query: &str,
    stations: &[Station],
    status: &str,
    fav_tex: &HashMap<String, egui::TextureHandle>,
    favorites: &[Station],
    accent: Color32,
    actions: &mut Actions,
) {
    let screen = ctx.content_rect();
    let w = 340.0f32.min(screen.width() - 16.0).max(220.0);
    let h = 460.0f32.min(screen.height() - 16.0).max(200.0);
    let pos = Pos2::new(screen.center().x - w * 0.5, screen.center().y - h * 0.5);
    egui::Area::new(egui::Id::new("radio_search_window"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(0x1E, 0x1E, 0x1E))
                .stroke(Stroke::new(1.0, Color32::from_rgb(0x44, 0x44, 0x44)))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(w - 24.0);
                    ui.set_min_height(h - 24.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Search stations")
                                .font(FontId::new(14.0, egui::FontFamily::Name("semibold".into())))
                                .color(Color32::WHITE),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(egui::RichText::new("✕").color(Color32::WHITE))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                )
                                .clicked()
                            {
                                actions.close_search = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    let mut q = query.to_string();
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x2D, 0x2D, 0x2D))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0x44, 0x44, 0x44)))
                        .inner_margin(egui::Margin::symmetric(6, 4))
                        .show(ui, |ui| {
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut q)
                                    .frame(egui::Frame::NONE)
                                    .text_color(Color32::WHITE)
                                    .desired_width(f32::INFINITY)
                                    .hint_text("Search stations"),
                            );
                            crate::app::textedit::context_menu(ui, &resp, &mut q, false);
                        });
                    // Le debounce est géré par RadioState via query (on renvoie
                    // la nouvelle valeur tout de suite dans le champ).
                    if q != query {
                        actions.search_go = Some(q);
                    }
                    ui.add_space(8.0);
                    let list_h = (h - 24.0 - 28.0 - 14.0 - 28.0 - 28.0 - 16.0).max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("radio_search_list")
                        .max_height(list_h)
                        .show(ui, |ui| {
                            for (i, st) in stations.iter().take(40).enumerate() {
                                let is_fav = favorites.iter().any(|f| f.same_station(st));
                                let row_w = ui.available_width();
                                let (row, resp) = ui.allocate_exact_size(
                                    Vec2::new(row_w, 44.0),
                                    Sense::click(),
                                );
                                let row_rect = row.shrink2(Vec2::new(0.0, 2.0));
                                let row_bg = if resp.hovered() {
                                    Color32::from_rgb(0x2E, 0x2E, 0x2E)
                                } else {
                                    Color32::from_rgb(0x24, 0x24, 0x24)
                                };
                                ui.painter().rect_filled(row_rect, CornerRadius::same(6), row_bg);
                                // icône 26x26
                                let icon_rect = Rect::from_min_size(
                                    Pos2::new(row_rect.left() + 6.0, row_rect.center().y - 13.0),
                                    Vec2::new(26.0, 26.0),
                                );
                                if let Some(t) = fav_tex.get(&st.favicon) {
                                    ui.painter().image(
                                        t.id(),
                                        icon_rect,
                                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                        Color32::WHITE,
                                    );
                                } else {
                                    ui.painter().text(
                                        icon_rect.center(),
                                        Align2::CENTER_CENTER,
                                        "📻",
                                        FontId::proportional(14.0),
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 0x70),
                                    );
                                }
                                let star_rect = Rect::from_center_size(
                                    Pos2::new(row_rect.right() - 18.0, row_rect.center().y),
                                    Vec2::new(24.0, 24.0),
                                );
                                let star_resp = ui.interact(
                                    star_rect,
                                    ui.id().with(("radio_srch_star", i, &st.url)),
                                    Sense::click(),
                                );
                                ui.painter().text(
                                    star_rect.center(),
                                    Align2::CENTER_CENTER,
                                    if is_fav { "★" } else { "☆" },
                                    FontId::proportional(14.0),
                                    if is_fav {
                                        accent
                                    } else {
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 0x80)
                                    },
                                );
                                let meta_x = icon_rect.right() + 8.0;
                                let meta_w = (star_rect.left() - 6.0 - meta_x).max(30.0);
                                let name_max = ((meta_w / 6.2) as usize).max(4);
                                ui.painter().text(
                                    Pos2::new(meta_x, row_rect.center().y - 7.0),
                                    Align2::LEFT_CENTER,
                                    trunc(&st.name, name_max),
                                    FontId::proportional(12.0),
                                    Color32::WHITE,
                                );
                                let sub_parts: Vec<String> = [
                                    st.country.clone(),
                                    st.tags.clone(),
                                    if st.codec.is_empty() {
                                        if st.bitrate > 0 {
                                            format!("{}k", st.bitrate)
                                        } else {
                                            String::new()
                                        }
                                    } else if st.bitrate > 0 {
                                        format!("{} {}k", st.codec, st.bitrate)
                                    } else {
                                        st.codec.clone()
                                    },
                                ]
                                .into_iter()
                                .filter(|s| !s.trim().is_empty())
                                .collect();
                                let sub = sub_parts.join(" · ");
                                ui.painter().text(
                                    Pos2::new(meta_x, row_rect.center().y + 8.0),
                                    Align2::LEFT_CENTER,
                                    trunc(&sub, ((meta_w / 5.0) as usize).max(4)),
                                    FontId::proportional(10.0),
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 0x80),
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
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(status)
                            .size(10.0)
                            .color(Color32::from_rgba_unmultiplied(255, 255, 255, 0x80)),
                    );
                    ui.add_space(8.0);
                    let close = ui.add_sized(
                        Vec2::new(ui.available_width(), 28.0),
                        egui::Button::new(
                            egui::RichText::new("Close")
                                .color(Color32::WHITE)
                                .font(FontId::new(12.0, egui::FontFamily::Name("semibold".into()))),
                        )
                        .fill(Color32::from_rgb(0x3B, 0x82, 0xF6))
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(4)),
                    );
                    if close.clicked() {
                        actions.close_search = true;
                    }
                });
        });
}
