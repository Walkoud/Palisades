//! Plugin Ambient : scene procedurale plein ecran (pluie, orage, brouillard,
//! aurore boreale, neige, etoiles, braises) + textes libres + carte media.
//! Dessine en mode `overlay` (derriere les containers/icones du bureau) ou
//! dans une fenetre plein ecran dediee sur le moniteur choisi.

use crate::core::config::{AmbientText, Settings};
use crate::core::theme;
use crate::gadgets::nowplaying::{MediaCmd, MediaState};
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use std::sync::mpsc::Sender;

pub const SCENES: [(&str, &str); 9] = [
    ("rain", "Rain"),
    ("rain2", "Rain 2"),
    ("thunderstorm", "Thunderstorm"),
    ("thunderstorm2", "Thunderstorm 2"),
    ("fog", "Fog"),
    ("aurora", "Aurora"),
    ("snow", "Snow"),
    ("starfield", "Starfield"),
    ("embers", "Embers"),
];

pub fn scene_label(key: &str) -> &'static str {
    SCENES
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, l)| *l)
        .unwrap_or("Aurora")
}

pub fn scene_key(key: &str) -> &'static str {
    SCENES
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(k, _)| *k)
        .unwrap_or("aurora")
}

/// Parse "HH:MM" (ou "H", "HHhMM") vers (heure, minute).
pub fn parse_hhmm(raw: &str) -> Option<(u32, u32)> {
    let t = raw.trim().replace(['h', 'H'], ":");
    let (hs, ms) = if let Some((a, b)) = t.split_once(':') {
        (a.trim(), b.trim())
    } else if t.len() == 4 && t.chars().all(|c| c.is_ascii_digit()) {
        (&t[..2], &t[2..])
    } else if !t.is_empty() && t.len() <= 2 && t.chars().all(|c| c.is_ascii_digit()) {
        (t.as_str(), "0")
    } else {
        return None;
    };
    let h: u32 = hs.parse().ok()?;
    let m: u32 = if ms.is_empty() { 0 } else { ms.parse().ok()? };
    if h > 23 || m > 59 {
        return None;
    }
    Some((h, m))
}

/// Cle de scene speciale "aucune scene" (masque l'ambiance).
pub const SCENE_NONE: &str = "none";

/// Plafond de cadence du rendu Ambient : le cout dominant est la composition
/// Windows d'une fenetre transparente plein ecran (~4-5 % d'un GPU haut de
/// gamme a 60 fps, meme scene vide) ; 30 fps divise cette charge par deux tout
/// en gardant une animation fluide.
pub const MAX_AMBIENT_FPS: f32 = 30.0;

pub fn effective_fps(s: &Settings) -> f32 {
    s.ambient_fps.clamp(10.0, MAX_AMBIENT_FPS)
}

/// Au-dela de ce temps sans entree utilisateur (ms), la cadence Ambient est
/// plafonnee a `IDLE_AMBIENT_FPS` : session inactive, l'animation ne justifie
/// plus 30 compositions plein ecran par seconde.
pub const IDLE_THROTTLE_MS: u64 = 60_000;
pub const IDLE_AMBIENT_FPS: f32 = 10.0;

/// Intervalle entre deux frames Ambient (microsecondes), plafonne quand la
/// session est inactive.
pub fn frame_interval_us(s: &Settings, idle_ms: u64) -> u64 {
    let fps = if idle_ms >= IDLE_THROTTLE_MS {
        effective_fps(s).min(IDLE_AMBIENT_FPS)
    } else {
        effective_fps(s)
    };
    (1_000_000.0 / fps.max(1.0)).max(1000.0) as u64
}

/// Resolution interne de la source Ambient etiree par le DWM : 1/5 par axe
/// (1/25 des pixels rendus par Palisades). Assez doux pour un fond d'ecran
/// anime, tout en divisant par ~5 le cout CPU du rendu logiciel.
pub const THUMB_SOURCE_SCALE: f32 = 0.2;

pub fn thumbnail_source_size(width: f32, height: f32) -> (f32, f32) {
    (
        (width * THUMB_SOURCE_SCALE).round().max(64.0),
        (height * THUMB_SOURCE_SCALE).round().max(64.0),
    )
}

pub fn is_none_scene(scene_ref: &str) -> bool {
    let t = scene_ref.trim();
    t.is_empty() || t.eq_ignore_ascii_case(SCENE_NONE) || t.eq_ignore_ascii_case("off")
}

/// Scene personnalisee designee par `custom:<id>`.
pub fn custom_scene<'a>(
    s: &'a Settings,
    scene_ref: &str,
) -> Option<&'a crate::core::config::CustomAmbientScene> {
    let id = scene_ref.trim().strip_prefix("custom:")?;
    s.ambient_custom_scenes.iter().find(|c| c.id == id)
}

pub fn custom_scene_index(s: &Settings, scene_ref: &str) -> Option<usize> {
    let id = scene_ref.trim().strip_prefix("custom:")?;
    s.ambient_custom_scenes.iter().position(|c| c.id == id)
}

/// Libelle lisible d'une reference de scene (integree, custom ou none).
pub fn scene_ref_label(s: &Settings, scene_ref: &str) -> String {
    if is_none_scene(scene_ref) {
        return crate::i18n::tr("None").to_string();
    }
    if let Some(c) = custom_scene(s, scene_ref) {
        if c.name.trim().is_empty() {
            return scene_label(&c.base).to_string();
        }
        return c.name.clone();
    }
    scene_label(scene_key(scene_ref)).to_string()
}

/// Scene active a `hour:minute` pour une liste de creneaux : dernier creneau
/// dont l'heure est <= maintenant, sinon le dernier de la journee (report de
/// la veille, donc un creneau `none` a 23:30 masque jusqu'au matin).
pub fn resolve_schedule_scene(s: &Settings, hour: u32, minute: u32) -> String {
    if s.ambient_schedule.is_empty() {
        return s.ambient_scene.clone();
    }
    let now = hour.saturating_mul(60).saturating_add(minute);
    let mut best: Option<(u32, &str)> = None;
    let mut last: Option<(u32, &str)> = None;
    for e in &s.ambient_schedule {
        let Some((h, m)) = parse_hhmm(&e.time) else {
            continue;
        };
        let mins = h * 60 + m;
        let scene = e.scene.trim();
        if last.map_or(true, |(lm, _)| mins >= lm) {
            last = Some((mins, scene));
        }
        if mins <= now && best.map_or(true, |(bm, _)| mins >= bm) {
            best = Some((mins, scene));
        }
    }
    let chosen = best.or(last).map(|(_, sc)| sc).unwrap_or("");
    if chosen.is_empty() {
        return s.ambient_scene.clone();
    }
    if is_none_scene(chosen) {
        SCENE_NONE.to_string()
    } else {
        chosen.to_string()
    }
}

/// Reference de scene reellement active maintenant (planning ou selection
/// manuelle de `ambient_scene`).
pub fn resolve_active_scene(s: &Settings) -> String {
    if s.ambient_schedule_enabled && !s.ambient_schedule.is_empty() {
        let (h, m, _) = local_now_hms();
        resolve_schedule_scene(s, h, m)
    } else {
        s.ambient_scene.clone()
    }
}

/// Copie des reglages avec les surcharges de la scene custom demandee (ou la
/// scene integree) pour le rendu.
pub fn apply_scene_ref(base: &Settings, scene_ref: &str) -> Settings {
    let mut eff = base.clone();
    if let Some(c) = custom_scene(base, scene_ref) {
        eff.ambient_scene = scene_key(&c.base).to_string();
        eff.ambient_backdrop_color = c.backdrop_color.clone();
        eff.ambient_backdrop_opacity = c.backdrop_opacity;
        eff.ambient_intensity = c.intensity;
        eff.ambient_speed = c.speed;
        eff.ambient_wind = c.wind;
        eff.ambient_tint_color = c.tint_color.clone();
        eff.ambient_secondary_color = c.secondary_color.clone();
        eff.ambient_show_clouds = c.show_clouds;
        eff.ambient_show_stars = c.show_stars;
        eff.ambient_transparent_bg = c.transparent_bg;
        eff.ambient_aurora_ribbons = c.aurora_ribbons;
        eff.ambient_vignette = c.vignette;
        eff.ambient_fx_x = c.fx_x;
        eff.ambient_fx_y = c.fx_y;
        eff.ambient_fx_w = c.fx_w;
        eff.ambient_fx_h = c.fx_h;
    } else {
        eff.ambient_scene = scene_key(scene_ref).to_string();
    }
    eff
}

/// Resultat d'une etape de fondu : couches (scene_ref, opacite) a dessiner
/// de l'arriere vers l'avant.
#[derive(Clone, Debug, Default)]
pub struct AmbientFrame {
    pub layers: Vec<(String, f32)>,
    pub animating: bool,
}

/// Fondu en transition entre la scene courante et la suivante : l'ancienne
/// reste opaque dessous tant que la nouvelle apparait par-dessus (opacite
/// 0 -> 1), ou s'efface progressivement vers/depuis `none` (transparence).
#[derive(Clone, Debug, Default)]
pub struct AmbientFade {
    shown: String,
    target: String,
    animating: bool,
    started: f64,
}

impl AmbientFade {
    /// Avance le fondu jusqu'a `now` (secondes) vers `target`.
    pub fn step(&mut self, now: f64, target: &str, fade_secs: f32) -> AmbientFrame {
        let fade = fade_secs.max(0.0) as f64;
        if self.shown.is_empty() && self.target.is_empty() {
            self.shown = target.to_string();
            self.target = target.to_string();
        }
        if target != self.target {
            self.target = target.to_string();
            if target == self.shown || fade <= 0.0 {
                self.shown = target.to_string();
                self.animating = false;
            } else {
                self.animating = true;
                self.started = now;
            }
        }
        if self.animating && fade <= 0.0 {
            self.shown = self.target.clone();
            self.animating = false;
        }
        if self.animating {
            let p = ((now - self.started) / fade).clamp(0.0, 1.0) as f32;
            if p >= 1.0 {
                self.shown = self.target.clone();
                self.animating = false;
            } else {
                let from = self.shown.clone();
                let to = self.target.clone();
                let from_op = if p > 0.85 { (1.0 - (p - 0.85) / 0.15).clamp(0.0, 1.0) } else { 1.0 };
                let layers = match (is_none_scene(&from), is_none_scene(&to)) {
                    (true, true) => Vec::new(),
                    (false, true) => vec![(from, 1.0 - p)],
                    (true, false) => vec![(to, p)],
                    (false, false) => vec![(from, from_op), (to, p)],
                };
                return AmbientFrame {
                    layers,
                    animating: true,
                };
            }
        }
        let layers = if is_none_scene(&self.shown) {
            Vec::new()
        } else {
            vec![(self.shown.clone(), 1.0)]
        };
        AmbientFrame {
            layers,
            animating: false,
        }
    }
}

pub fn local_now_hms() -> (u32, u32, u32) {
    let st = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    (st.wHour as u32, st.wMinute as u32, st.wSecond as u32)
}

pub fn seconds_until_next_minute() -> u64 {
    let (_, _, s) = local_now_hms();
    ((60u32.saturating_sub(s)).max(1)) as u64
}

fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

fn font_for(name: &str, size: f32) -> FontId {
    match name.to_ascii_lowercase().as_str() {
        "semibold" => semibold(size),
        "light" => FontId::new(size, FontFamily::Name("light".into())),
        "monospace" => FontId::new(size, FontFamily::Monospace),
        _ => FontId::proportional(size),
    }
}

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(2654435761).wrapping_add(0x9E3779B9);
    x ^= x >> 13;
    x = x.wrapping_mul(1274126177);
    x ^= x >> 16;
    (x & 0x00FF_FFFF) as f32 / 16_777_215.0
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}

fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * a.clamp(0.0, 1.0)) as u8)
}

/// Rectangle (points egui) occupe par la carte media dans un ecran donne.
pub fn media_rect(screen: Rect, s: &Settings) -> Rect {
    let scale = (screen.height() / 1080.0).clamp(0.55, 1.6);
    let w = (s.ambient_media_width * scale).clamp(240.0, screen.width() - 20.0);
    let h = 104.0 * scale;
    let x = screen.left() + screen.width() * (s.ambient_media_x.clamp(0.0, 100.0) / 100.0);
    let y = screen.top() + screen.height() * (s.ambient_media_y.clamp(0.0, 100.0) / 100.0);
    let x = x.clamp(screen.left() + 4.0, (screen.right() - w - 4.0).max(screen.left() + 4.0));
    let y = y.clamp(screen.top() + 4.0, (screen.bottom() - h - 4.0).max(screen.top() + 4.0));
    Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
}

fn scene_rect(screen: Rect, s: &Settings) -> Rect {
    let x = screen.width() * (s.ambient_fx_x.clamp(-50.0, 100.0) / 100.0);
    let y = screen.height() * (s.ambient_fx_y.clamp(-50.0, 100.0) / 100.0);
    let w = (screen.width() * (s.ambient_fx_w.clamp(5.0, 200.0) / 100.0)).max(20.0);
    let h = (screen.height() * (s.ambient_fx_h.clamp(5.0, 200.0) / 100.0)).max(20.0);
    Rect::from_min_size(screen.min + Vec2::new(x, y), Vec2::new(w, h))
}

fn draw_rain(p: &Painter, r: Rect, t: f32, speed: f32, wind: f32, tint: Color32, heavy: bool) {
    let n = if heavy { 220 } else { 140 };
    let slant = wind * 0.22;
    for i in 0..n {
        let hx = hash(i * 5 + 1);
        let phase = hash(i * 5 + 2);
        let len = 0.03 + hash(i * 5 + 3) * 0.06;
        let sp = 0.55 + hash(i * 5 + 4) * 0.7;
        let yf = (phase + t * speed * sp) % 1.0;
        let xf = (hx + yf * slant).rem_euclid(1.0);
        let x = r.left() + xf * r.width();
        let y = r.top() + yf * r.height();
        let l = len * r.height();
        let col = mix(Color32::from_rgb(186, 220, 255), tint, 0.25);
        let a = 0.18 + hash(i * 5 + 5) * 0.42;
        p.line_segment(
            [Pos2::new(x, y), Pos2::new(x + slant * l, y + l)],
            Stroke::new(if heavy { 1.4 } else { 1.1 }, alpha(col, a)),
        );
    }
    // Quelques eclaboussures au sol.
    for i in 0..26 {
        let x = r.left() + hash(i * 7 + 900) * r.width();
        let phase = hash(i * 7 + 901);
        let cyc = ((t * speed * 0.9 + phase) % 1.0);
        if cyc < 0.18 {
            let f = cyc / 0.18;
            let y = r.top() + (0.72 + hash(i * 7 + 902) * 0.26) * r.height();
            p.circle_stroke(
                Pos2::new(x, y),
                2.0 + f * 8.0,
                Stroke::new(1.0, alpha(tint, (1.0 - f) * 0.35)),
            );
        }
    }
}

fn draw_scene(p: &Painter, screen: Rect, s: &Settings, t: f32) {
    let r = scene_rect(screen, s).intersect(screen);
    if r.width() < 4.0 || r.height() < 4.0 {
        return;
    }
    let intensity = (s.ambient_intensity / 100.0).clamp(0.0, 1.0);
    let speed = (s.ambient_speed / 100.0).clamp(0.0, 4.0) * 0.5;
    let wind = (s.ambient_wind / 100.0).clamp(-2.0, 2.0);
    let tint = theme::parse_color(&s.ambient_tint_color, 1.0);
    let scene = scene_key(&s.ambient_scene);
    let mut p = p.clone();
    let clip_old = p.clip_rect();
    p.set_clip_rect(r);
    match scene {
        "rain" => {
            // Lege voile froid + reflets.
            p.rect_filled(r, CornerRadius::ZERO, alpha(mix(Color32::from_rgb(10, 22, 40), tint, 0.25), 0.18 * intensity));
            draw_rain(&p, r, t, speed, wind, tint, false);
        }
        "thunderstorm" => {
            p.rect_filled(r, CornerRadius::ZERO, alpha(Color32::from_rgb(5, 9, 18), 0.45 * intensity));
            // Nuages sombres qui glissent.
            for i in 0..16 {
                let cx = r.left() + ((hash(i * 11 + 3) + t * speed * 0.02 * (0.4 + hash(i * 11 + 4))) % 1.0) * r.width();
                let cy = r.top() + r.height() * (0.02 + hash(i * 11 + 5) * 0.2);
                let rad = r.width() * (0.07 + hash(i * 11 + 6) * 0.11);
                p.circle_filled(Pos2::new(cx, cy), rad, alpha(Color32::from_rgb(24, 32, 48), 0.5 * intensity + 0.15));
            }
            draw_rain(&p, r, t * 1.25, speed * 1.3, wind * 1.4, tint, true);
            // Eclairs pseudo-aleatoires.
            let cyc = t * speed * 0.9;
            let slot = cyc.floor() as u32;
            let frac = cyc - cyc.floor();
            let flash_at = 0.1 + hash(slot.wrapping_mul(17) + 5) * 0.6;
            if frac > flash_at && frac < flash_at + 0.045 && hash(slot.wrapping_mul(31) + 9) > 0.35 {
                let a = 1.0 - ((frac - flash_at) / 0.045);
                p.rect_filled(r, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(220, 232, 255, (a * 70.0 * intensity) as u8));
                let bx = r.left() + hash(slot.wrapping_mul(13) + 2) * r.width();
                let mut pts = vec![Pos2::new(bx, r.top())];
                let mut x = bx;
                let mut y = r.top();
                for k in 0..6 {
                    x += (hash(slot.wrapping_mul(7) + k) - 0.5) * r.width() * 0.08;
                    y += r.height() * 0.09;
                    pts.push(Pos2::new(x, y));
                }
                for k in 0..pts.len() - 1 {
                    p.line_segment([pts[k], pts[k + 1]], Stroke::new(2.4, Color32::from_rgba_unmultiplied(225, 238, 255, (a * 235.0) as u8)));
                    p.line_segment([pts[k], pts[k + 1]], Stroke::new(7.0, Color32::from_rgba_unmultiplied(150, 190, 255, (a * 50.0) as u8)));
                }
            }
        }
        "fog" => {
            let base = mix(Color32::from_rgb(150, 168, 190), tint, 0.4);
            for i in 0..10 {
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                let xf = ((hash(i * 9 + 1) + t * speed * 0.035 * dir + 0.1) % 1.15) - 0.075;
                let yf = 0.12 + (i as f32 / 10.0) * 0.76 + (t * speed * 0.2 + i as f32).sin() * 0.02;
                let c = Pos2::new(r.left() + xf * r.width(), r.top() + yf * r.height());
                let size = Vec2::new(r.width() * (0.34 + hash(i * 9 + 2) * 0.24), r.height() * (0.08 + hash(i * 9 + 3) * 0.07));
                p.add(egui::Shape::ellipse_filled(c, size, alpha(base, (0.07 + hash(i * 9 + 4) * 0.09) * (0.4 + intensity) * 1.4)));
            }
            for i in 0..7 {
                let x = r.left() + ((hash(i * 5 + 500) + t * speed * 0.018 * if i % 2 == 0 { 1.0 } else { -1.0 }) % 1.0 + 1.0) % 1.0 * r.width();
                let y = r.top() + hash(i * 5 + 501) * r.height();
                p.circle_filled(Pos2::new(x, y), r.width() * 0.06, alpha(base, 0.035 * intensity));
            }
        }
        "aurora" => {
            // Ciel etoile.
            for i in 0..120 {
                let x = r.left() + hash(i * 3 + 1) * r.width();
                let y = r.top() + hash(i * 3 + 2) * r.height() * 0.72;
                let tw = 0.45 + 0.55 * ((t * speed * 1.4 + hash(i * 3 + 3) * 6.28).sin() * 0.5 + 0.5);
                p.circle_filled(Pos2::new(x, y), 0.7 + hash(i * 3 + 4) * 1.1, alpha(Color32::from_rgb(226, 238, 255), 0.25 + tw * 0.55 * (0.4 + intensity)));
            }
            // Rubans.
            let green = scroll_color(tint);
            let violet = mix(Color32::from_rgb(148, 108, 255), tint, 0.3);
            let teal = Color32::from_rgb(56, 236, 200);
            for rb in 0..4 {
                let n = 30;
                let base_y = 0.16 + rb as f32 * 0.06;
                let peak = r.height() * (0.24 + hash(rb as u32 + 40) * 0.2);
                let mut prev: Option<Pos2> = None;
                for i in 0..=n {
                    let u = i as f32 / n as f32;
                    let x = r.left() + u * r.width();
                    let wave = (u * 5.2 + t * speed * 0.55 + rb as f32 * 1.7).sin() * 0.085
                        + (u * 11.0 - t * speed * 0.35 + rb as f32).sin() * 0.035;
                    let y = r.top() + r.height() * (base_y + wave);
                    if let Some(pp) = prev {
                        let mid = ((i as f32 - 0.5) / n as f32 * 4.0 + rb as f32 * 0.7).fract().abs();
                        let col = if rb % 3 == 0 {
                            mix(green, teal, u)
                        } else if rb % 3 == 1 {
                            mix(green, violet, mid)
                        } else {
                            mix(teal, violet, u)
                        };
                        let a = (0.09 + 0.1 * ((u * 6.0 + t * speed * 0.4).sin() * 0.5 + 0.5)) * (0.35 + intensity);
                        // Colonnes verticales douces puis coeur lumineux.
                        for s in 0..5 {
                            let sf = s as f32 / 4.0;
                            let hgt = peak * (0.55 + hash(rb as u32 * 10 + i as u32 + s * 37) * 0.55);
                            p.line_segment(
                                [Pos2::new(x, y), Pos2::new(x, y + hgt)],
                                Stroke::new(r.width() / n as f32 * 1.6, alpha(col, a * (1.0 - sf * 0.72) * 0.9)),
                            );
                        }
                        p.line_segment([pp, Pos2::new(x, y)], Stroke::new(2.6, alpha(mix(col, Color32::WHITE, 0.25), (0.35 + 0.3 * intensity) * 0.8)));
                    }
                    prev = Some(Pos2::new(x, y));
                }
            }
        }
        "snow" => {
            for i in 0..150 {
                let hx = hash(i * 7 + 1);
                let phase = hash(i * 7 + 2);
                let sp = 0.12 + hash(i * 7 + 3) * 0.22;
                let size = 1.1 + hash(i * 7 + 4) * 3.2;
                let yf = (phase + t * speed * sp) % 1.0;
                let sway = (t * speed * 0.8 + i as f32 * 0.7).sin() * 0.025 * (1.0 + wind.abs());
                let xf = (hx + sway + (t * speed * 0.015 * wind)).rem_euclid(1.0);
                let c = Pos2::new(r.left() + xf * r.width(), r.top() + yf * r.height());
                let col = mix(Color32::from_rgb(236, 244, 255), tint, 0.25);
                p.circle_filled(c, size * 2.1, alpha(col, 0.08 * (0.4 + intensity)));
                p.circle_filled(c, size, alpha(col, 0.45 + hash(i * 7 + 5) * 0.5));
            }
        }
        "starfield" => {
            // Nebuleuses douces.
            for i in 0..6 {
                let c = Pos2::new(
                    r.left() + hash(i * 13 + 1) * r.width(),
                    r.top() + hash(i * 13 + 2) * r.height(),
                );
                let rad = r.width() * (0.12 + hash(i * 13 + 3) * 0.2);
                let ncol = mix(tint, Color32::from_rgb(120, 90, 220), hash(i * 13 + 4));
                for k in 0..3 {
                    p.circle_filled(c, rad * (1.0 - k as f32 * 0.28), alpha(ncol, (0.022 + k as f32 * 0.014) * (0.4 + intensity)));
                }
            }
            for i in 0..190 {
                let x = r.left() + hash(i * 3 + 11) * r.width();
                let y = r.top() + hash(i * 3 + 12) * r.height();
                let tw = (t * speed * (0.8 + hash(i * 3 + 13) * 2.2) + hash(i * 3 + 14) * 6.28).sin() * 0.5 + 0.5;
                let sz = 0.6 + hash(i * 3 + 15) * 1.7;
                let col = mix(Color32::WHITE, tint, hash(i * 3 + 16) * 0.5);
                p.circle_filled(Pos2::new(x, y), sz * 2.4, alpha(col, 0.05 + tw * 0.08));
                p.circle_filled(Pos2::new(x, y), sz, alpha(col, 0.25 + tw * 0.7 * (0.4 + intensity)));
            }
            // Etoile filante periodique.
            let cyc = (t * speed * 0.28) % 1.0;
            if cyc < 0.14 {
                let f = cyc / 0.14;
                let x0 = r.left() + r.width() * (0.15 + 0.5 * f);
                let y0 = r.top() + r.height() * (0.12 + 0.3 * f);
                let tail = Vec2::new(-70.0, -30.0);
                let a = (1.0 - f) * 0.85 * (0.4 + intensity);
                p.line_segment([Pos2::new(x0, y0) + tail, Pos2::new(x0, y0)], Stroke::new(2.0, Color32::from_rgba_unmultiplied(230, 240, 255, (a * 255.0) as u8)));
                p.line_segment([Pos2::new(x0, y0) + tail * 0.5, Pos2::new(x0, y0)], Stroke::new(5.0, Color32::from_rgba_unmultiplied(160, 200, 255, (a * 60.0) as u8)));
            }
        }
        "embers" => {
            // Lueur de base.
            let glow = mix(Color32::from_rgb(255, 120, 40), tint, 0.2);
            for k in 0..3 {
                let c = Pos2::new(r.center().x, r.bottom());
                let rad = r.width() * (0.55 - k as f32 * 0.14);
                p.add(egui::Shape::ellipse_filled(c, Vec2::new(rad * 2.0, r.height() * (0.42 - k as f32 * 0.09)), alpha(glow, (0.05 + k as f32 * 0.02) * (0.4 + intensity))));
            }
            for i in 0..140 {
                let hx = hash(i * 5 + 21);
                let phase = hash(i * 5 + 22);
                let sp = 0.14 + hash(i * 5 + 23) * 0.3;
                let sz = 1.0 + hash(i * 5 + 24) * 2.8;
                let yf = 1.0 - ((phase + t * speed * sp) % 1.0);
                let sway = (t * speed * 1.1 + phase * 6.0).sin() * 0.035 * (1.0 + wind.abs() * 0.5)
                    + t * speed * 0.02 * wind;
                let xf = (hx + sway).rem_euclid(1.0);
                let fade = (yf).clamp(0.0, 1.0);
                let col = mix(Color32::from_rgb(255, 196, 90), glow, hash(i * 5 + 25));
                let a = (0.15 + fade * 0.75) * (0.35 + intensity);
                let c = Pos2::new(r.left() + xf * r.width(), r.top() + yf * r.height());
                p.circle_filled(c, sz * 2.6, alpha(col, a * 0.16));
                p.circle_filled(c, sz, alpha(col, a));
            }
        }
        _ => {}
    }
    p.set_clip_rect(clip_old);
}

fn smoothstep01(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn vnoise(x: f32, seed: u32) -> f32 {
    let i = x.floor();
    let f = smoothstep01(x - i);
    let h = |n: i32| -> f32 {
        let mut v = (n as u32)
            .wrapping_mul(0x9E37_79B1)
            .wrapping_add(seed.wrapping_mul(0x85EB_CA6B));
        v ^= v >> 13;
        v = v.wrapping_mul(0xC2B2_AE35);
        v ^= v >> 16;
        (v & 0x00FF_FFFF) as f32 / 16_777_215.0
    };
    let a = h(i as i32);
    let b = h(i as i32 + 1);
    a + (b - a) * f
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, (a.clamp(0.0, 1.0) * 255.0) as u8)
}

fn fade(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

fn vgrad(p: &Painter, r: Rect, top: Color32, bottom: Color32, _steps: usize) {
    // Un seul quad en mesh : interpolation lisse des couleurs/alpha par
    // sommet, sans bandes horizontales (plus de marches visibles).
    let mut mesh = Mesh::default();
    let mk = |pos, color| Vertex {
        pos,
        uv: WHITE_UV,
        color,
    };
    mesh.vertices.push(mk(r.left_top(), top));
    mesh.vertices.push(mk(r.right_top(), top));
    mesh.vertices.push(mk(r.right_bottom(), bottom));
    mesh.vertices.push(mk(r.left_bottom(), bottom));
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    p.add(egui::Shape::mesh(mesh));
}

/// Ajoute un disque radial lisse (centre opaque -> anneaux -> bord transparent)
/// dans un mesh existant : nuages/brumes sans anneaux concentriques ni bords.
fn add_soft_blob(
    mesh: &mut Mesh,
    c: Pos2,
    rad: Vec2,
    col: Color32,
    a: f32,
    seg: usize,
) {
    if a <= 0.002 || rad.x <= 0.05 || rad.y <= 0.05 {
        return;
    }
    let seg = seg.max(8);
    let base = mesh.vertices.len() as u32;
    mesh.vertices.push(Vertex {
        pos: c,
        uv: WHITE_UV,
        color: fade(col, a),
    });
    // Deux anneaux (centre opaque -> mi-teinte -> bord transparent) : rendu
    // radial lisse avec ~1/3 de triangles en moins pour les gros nuages.
    const RINGS: [(f32, f32); 2] = [(0.52, 0.56), (1.0, 0.0)];
    for (rf, af) in RINGS {
        for i in 0..seg {
            let th = i as f32 / seg as f32 * std::f32::consts::TAU;
            let pos = c + Vec2::new(th.cos() * rad.x * rf, th.sin() * rad.y * rf);
            mesh.vertices.push(Vertex {
                pos,
                uv: WHITE_UV,
                color: fade(col, a * af),
            });
        }
    }
    let su = seg as u32;
    for i in 0..su {
        let a0 = base + 1 + i;
        let a1 = base + 1 + (i + 1) % su;
        mesh.indices.extend_from_slice(&[base, a0, a1]);
    }
    for ring in 0..(RINGS.len() as u32 - 1) {
        let b0 = base + 1 + ring * su;
        let b1 = base + 1 + (ring + 1) * su;
        for i in 0..su {
            let i1 = (i + 1) % su;
            let v00 = b0 + i;
            let v01 = b0 + i1;
            let v10 = b1 + i;
            let v11 = b1 + i1;
            mesh.indices
                .extend_from_slice(&[v00, v10, v11, v00, v11, v01]);
        }
    }
}

fn soft_ellipse(p: &Painter, c: Pos2, rad: Vec2, col: Color32, a: f32, _layers: u32) {
    if a <= 0.002 || rad.x <= 0.05 || rad.y <= 0.05 {
        return;
    }
    let seg = if rad.x.max(rad.y) > 220.0 { 40 } else { 28 };
    let mut mesh = Mesh::default();
    add_soft_blob(&mut mesh, c, rad, col, a, seg);
    p.add(egui::Shape::mesh(mesh));
}

fn draw_rainfield(
    p: &Painter,
    r: Rect,
    t: f32,
    speed: f32,
    wind: f32,
    tint: Color32,
    k: f32,
    heavy: bool,
) {
    let slant = wind * 0.24 + 0.06;
    let count_far = if heavy { 190 } else { 140 };
    let count_near = if heavy { 110 } else { 70 };
    for i in 0..count_far {
        let hx = hash(i * 11 + 1);
        let phase = hash(i * 11 + 2);
        let sp = 0.9 + hash(i * 11 + 3) * 0.9;
        let len = (0.022 + hash(i * 11 + 4) * 0.04) * r.height();
        let yf = (phase + t * speed * sp) % 1.0;
        let xf = (hx + yf * slant).rem_euclid(1.0);
        let x = r.left() + xf * r.width();
        let y = r.top() + yf * r.height();
        let col = mix(Color32::from_rgb(150, 190, 235), tint, 0.35);
        let a = (0.10 + hash(i * 11 + 5) * 0.18) * (0.5 + k * 0.7);
        p.line_segment(
            [Pos2::new(x, y), Pos2::new(x + slant * len, y + len)],
            Stroke::new(1.0, fade(col, a)),
        );
    }
    for i in 0..count_near {
        let idx = i + 1000;
        let hx = hash(idx * 13 + 1);
        let phase = hash(idx * 13 + 2);
        let sp = 1.4 + hash(idx * 13 + 3) * 0.8;
        let len = (0.045 + hash(idx * 13 + 4) * 0.055) * r.height();
        let yf = (phase + t * speed * sp) % 1.0;
        let xf = (hx + yf * slant).rem_euclid(1.0);
        let x = r.left() + xf * r.width();
        let y = r.top() + yf * r.height();
        let col = mix(Color32::from_rgb(205, 228, 255), tint, 0.22);
        let a = (0.20 + hash(idx * 13 + 5) * 0.28) * (0.5 + k * 0.65);
        p.line_segment(
            [Pos2::new(x, y), Pos2::new(x + slant * len, y + len)],
            Stroke::new(1.5, fade(col, a * 0.35)),
        );
        p.line_segment(
            [Pos2::new(x, y), Pos2::new(x + slant * len, y + len)],
            Stroke::new(0.9, fade(col, a)),
        );
    }
}

/// Ruban d'aurore fluide : bande verticale graduee construite en mesh
/// (aucune colonne/"brosse" visible), avec ourlet lumineux et halo.
#[allow(clippy::too_many_arguments)]
fn aurora_ribbon(
    p: &Painter,
    r: Rect,
    t: f32,
    speed: f32,
    k: f32,
    base: Color32,
    top_col: Color32,
    y_center: f32,
    amp: f32,
    thick: f32,
    phase: f32,
    seed: u32,
    alpha: f32,
) {
    const N: usize = 96;
    const STOPS: [f32; 5] = [0.0, 0.14, 0.36, 0.68, 1.0];
    const PROF: [f32; 5] = [1.0, 0.88, 0.56, 0.26, 0.015];
    let d = t * speed;
    let mut mesh = Mesh::default();
    let mut cols: Vec<[(Pos2, Color32); 5]> = Vec::with_capacity(N + 1);
    let mut hem: Vec<(Pos2, f32)> = Vec::with_capacity(N + 1);
    for i in 0..=N {
        let u = i as f32 / N as f32;
        let env = (u * std::f32::consts::PI).sin().max(0.0).powf(0.55);
        let wave = (u * 2.6 - d * 0.055 + phase).sin() * 0.60
            + (u * 6.1 + d * 0.035 + phase * 1.7).sin() * 0.24
            + (vnoise(u * 3.0 + d * 0.03, seed) - 0.5) * 0.42;
        let yc = r.top() + r.height() * (y_center + amp * wave);
        let breath = 0.58
            + 0.42
                * ((u * 4.4 - d * 0.08 + phase * 2.3).sin() * 0.5 + 0.5);
        let h = r.height() * thick * breath * (0.35 + 0.65 * env);
        let glow = (0.58
            + 0.26 * (u * 5.2 - d * 0.10 + phase * 1.3).sin()
            + 0.16 * (u * 11.0 + d * 0.06 + seed as f32 * 0.37).sin())
        .clamp(0.16, 1.0);
        let aa = env * glow * alpha * (0.35 + 0.65 * k);
        let x = r.left() + u * r.width();
        let bottom = yc + h * 0.35;
        let mut col_arr = [(Pos2::ZERO, Color32::TRANSPARENT); 5];
        for (j, s) in STOPS.iter().enumerate() {
            let y = bottom - h * *s;
            let mut col = mix(base, top_col, smoothstep01(s * 1.1));
            if j == 0 {
                col = mix(col, Color32::WHITE, 0.22);
            }
            col_arr[j] = (Pos2::new(x, y), fade(col, aa * PROF[j]));
        }
        cols.push(col_arr);
        hem.push((Pos2::new(x, bottom), aa));
    }
    for i in 0..N {
        for j in 0..4 {
            let (p0, c0) = cols[i][j];
            let (p1, c1) = cols[i][j + 1];
            let (p2, c2) = cols[i + 1][j + 1];
            let (p3, c3) = cols[i + 1][j];
            let base_idx = mesh.vertices.len() as u32;
            for (pos, color) in [(p0, c0), (p1, c1), (p2, c2), (p3, c3)] {
                mesh.vertices.push(Vertex {
                    pos,
                    uv: WHITE_UV,
                    color,
                });
            }
            mesh.indices
                .extend_from_slice(&[base_idx, base_idx + 1, base_idx + 2, base_idx, base_idx + 2, base_idx + 3]);
        }
    }
    p.add(egui::Shape::mesh(mesh));
    // Ourlet lumineux doux le long du bas du rideau.
    let hem_col = mix(base, Color32::WHITE, 0.35);
    for i in 0..N {
        let (a, a_alpha) = hem[i];
        let (b, b_alpha) = hem[i + 1];
        let av = (a_alpha + b_alpha) * 0.5;
        p.line_segment([a, b], Stroke::new(5.0, fade(base, av * 0.10)));
        p.line_segment([a, b], Stroke::new(1.4, fade(hem_col, av * 0.55)));
    }
}

/// Banc de nuages volumiques : amas de plusieurs disques doux (sombre en bas,
/// lumiere sur le dessus) composes dans un seul mesh par couche.
#[allow(clippy::too_many_arguments)]
fn draw_cloud_deck(
    p: &Painter,
    r: Rect,
    t: f32,
    speed: f32,
    wind: f32,
    k: f32,
    seed_base: u32,
    count: usize,
    y_band: (f32, f32),
    size: (f32, f32),
    dark: Color32,
    light: Color32,
    alpha: f32,
    drift: f32,
) {
    let mut mesh = Mesh::default();
    let spanw = 1.38f32;
    for i in 0..count {
        let seed = seed_base + i as u32 * 131;
        let dir = if hash(seed + 9) > 0.5 { 1.0 } else { -1.0 };
        let adv = t * speed * drift * (1.0 + wind * 0.22) * dir;
        let xf = ((hash(seed + 1) + adv) % spanw + spanw) % spanw - 0.19;
        let yf = y_band.0 + hash(seed + 2) * (y_band.1 - y_band.0);
        let cx = r.left() + xf * r.width();
        let cy = r.top() + yf * r.height();
        let bw = r.width() * size.0 * (0.65 + hash(seed + 3) * 0.75);
        let bh = r.height() * size.1 * (0.65 + hash(seed + 4) * 0.70);
        let a_base = alpha * (0.65 + hash(seed + 5) * 0.55) * (0.45 + 0.55 * k);
        let seg = if bw > r.width() * 0.24 { 14 } else { 10 };
        // Masse sombre principale (elargie pour garder la silhouette du lobe
        // lateral) + crete eclairee : 2 blobs par nuage au lieu de 3, soit
        // moitie moins de transparence plein ecran.
        add_soft_blob(
            &mut mesh,
            Pos2::new(cx + bw * 0.06, cy + bh * 0.04),
            Vec2::new(bw * 1.12, bh),
            dark,
            a_base,
            seg,
        );
        // Crete eclairee par le haut pour donner du volume.
        add_soft_blob(
            &mut mesh,
            Pos2::new(cx - bw * 0.18, cy - bh * 0.34),
            Vec2::new(bw * 0.55, bh * 0.52),
            light,
            a_base * 0.52,
            seg,
        );

    }
    p.add(egui::Shape::mesh(mesh));
}

/// Pluie dense en 4 plans de profondeur + rideaux lointains + eclaboussures.
#[allow(clippy::too_many_arguments)]
fn draw_rain2_precip(
    p: &Painter,
    r: Rect,
    t: f32,
    speed: f32,
    wind: f32,
    tint: Color32,
    k: f32,
) {
    let slant = wind * 0.30 + 0.07;
    // Rideaux de pluie lointains (voiles verticaux doux).
    for i in 0..5 {
        let seed = 6100 + i as u32 * 37;
        let xf = ((hash(seed + 1) + t * speed * 0.006 * (0.6 + wind * 0.15)) % 1.2 + 1.2) % 1.2
            - 0.1;
        let w = r.width() * (0.055 + hash(seed + 2) * 0.07);
        let h = r.height() * (0.42 + hash(seed + 3) * 0.26);
        let c = Pos2::new(
            r.left() + xf * r.width(),
            r.top() + r.height() * 0.10 + h * 0.5,
        );
        let col = mix(Color32::from_rgb(128, 158, 196), tint, 0.30);
        soft_ellipse(
            p,
            c,
            Vec2::new(w * 0.50, h * 0.50),
            col,
            0.065 * (0.4 + k),
            4,
        );
        soft_ellipse(
            p,
            c + Vec2::new(-slant * h * 0.08, 0.0),
            Vec2::new(w * 0.28, h * 0.42),
            col,
            0.045 * (0.4 + k),
            4,
        );
    }
    // 4 plans de gouttes : fine bruine -> grosses gouttes proches.
    let layers: [(usize, f32, f32, f32, f32); 4] = [
        (96, 0.018, 1.05, 0.75, 0.30),
        (64, 0.032, 1.50, 0.95, 0.46),
        (32, 0.052, 2.00, 1.30, 0.64),
        (12, 0.082, 2.50, 1.90, 0.80),
    ];
    for (li, (count, lenf, sp, width, am)) in layers.iter().enumerate() {
        let col = mix(
            Color32::from_rgb(188, 214, 246),
            tint,
            0.24 + li as f32 * 0.035,
        );
        for i in 0..*count {
            let idx = 6300u32 + li as u32 * 1009 + i as u32 * 13;
            let hx = hash(idx + 1);
            let phase = hash(idx + 2);
            let var = hash(idx + 3);
            let len = r.height() * lenf * (0.70 + var * 0.70);
            let vel = sp * (0.75 + hash(idx + 4) * 0.5);
            let yf = (phase + t * speed * vel) % 1.0;
            let xf = (hx + yf * slant).rem_euclid(1.0);
            let x = r.left() + xf * r.width();
            let y = r.top() + yf * r.height() * 0.94;
            let head = Pos2::new(x, y);
            let tail = Pos2::new(x - slant * len, y - len);
            let a = am * (0.14 + hash(idx + 5) * 0.24) * (0.45 + k * 0.70);
            // Trainee large tres douce + coeur net.
            p.line_segment(
                [tail, head],
                Stroke::new(width * 2.6, fade(col, a * 0.22)),
            );
            p.line_segment(
                [tail, head],
                Stroke::new(width * 0.85, fade(col, a)),
            );
        }
    }
    // Eclaboussures / ondes sur le sol mouille.
    let ground_y = r.top() + r.height() * 0.88;
    let col = mix(Color32::from_rgb(200, 222, 248), tint, 0.28);
    for i in 0..36 {
        let idx = 7100u32 + i * 17;
        let x = r.left() + hash(idx + 1) * r.width();
        let y = ground_y + hash(idx + 2) * r.height() * 0.10;
        let phase = (t * speed * (0.8 + hash(idx + 3) * 1.2) + hash(idx + 4)) % 1.0;
        if phase < 0.52 {
            let f = phase / 0.52;
            let rad = 2.0 + f * 15.0;
            let a = (1.0 - f).powf(1.5) * 0.48 * (0.4 + k * 0.75);
            p.add(egui::Shape::ellipse_stroke(
                Pos2::new(x, y),
                Vec2::new(rad * 1.9, rad * 0.50),
                Stroke::new(0.9 + (1.0 - f) * 0.8, fade(col, a)),
            ));
        }
    }
}

fn draw_scene_modern(p: &Painter, _screen: Rect, s: &Settings, t: f32) {
    let screen = _screen;
    let r = scene_rect(screen, s).intersect(screen);
    if r.width() < 4.0 || r.height() < 4.0 {
        return;
    }
    let k = (s.ambient_intensity / 100.0).clamp(0.0, 1.0);
    let speed = (s.ambient_speed / 100.0).clamp(0.0, 4.0);
    let wind = (s.ambient_wind / 100.0).clamp(-2.0, 2.0);
    let tint = theme::parse_color(&s.ambient_tint_color, 1.0);
    let secondary = theme::parse_color(&s.ambient_secondary_color, 1.0);
    let show_clouds = s.ambient_show_clouds;
    let show_stars = s.ambient_show_stars;
    let ribbons = (s.ambient_aurora_ribbons.round() as i32).clamp(1, 5) as usize;
    let transparent = s.ambient_transparent_bg;
    let scene = scene_key(&s.ambient_scene);
    let mut p = p.clone();
    let old = p.clip_rect();
    p.set_clip_rect(r);

    match scene {
        "rain" => {
            if !transparent {
                vgrad(
                    &p,
                    r,
                    rgba(7, 12, 22, 0.86),
                    mix(rgba(15, 26, 40, 0.82), tint, 0.18),
                    22,
                );
            }
            // Bancs de nuages de pluie qui glissent lentement.
            if show_clouds {
                for i in 0..8 {
                    let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let xf = ((hash(i * 17 + 1) + t * speed * 0.012 * dir) % 1.2 + 1.2) % 1.2 - 0.1;
                    let yf = 0.02 + hash(i * 17 + 2) * 0.28;
                    let c = Pos2::new(r.left() + xf * r.width(), r.top() + yf * r.height());
                    let rad = Vec2::new(
                        r.width() * (0.18 + hash(i * 17 + 3) * 0.22),
                        r.height() * (0.08 + hash(i * 17 + 4) * 0.09),
                    );
                    let col = mix(rgba(38, 50, 68, 1.0), tint, 0.22);
                    soft_ellipse(&p, c, rad, col, 0.20 * (0.45 + k * 0.7), 4);
                }
            }
            draw_rainfield(&p, r, t, speed, wind, tint, k, false);
            // Brume et reflets sur sol mouille.
            let ground = Rect::from_min_max(
                Pos2::new(r.left(), r.top() + r.height() * 0.78),
                r.max,
            );
            vgrad(&p, ground, rgba(120, 160, 210, 0.0), rgba(90, 140, 200, 0.10 + k * 0.04), 8);
            for i in 0..24 {
                let idx = 2000 + i;
                let x = r.left() + hash(idx * 5 + 1) * r.width();
                let base_y = r.top() + r.height() * (0.80 + hash(idx * 5 + 2) * 0.18);
                let phase = (t * speed * (0.55 + hash(idx * 5 + 3) * 0.6) + hash(idx * 5 + 4)) % 1.0;
                if phase < 0.55 {
                    let f = phase / 0.55;
                    let col = mix(Color32::from_rgb(190, 220, 255), tint, 0.3);
                    let rad = 2.0 + f * 10.0;
                    p.add(egui::Shape::ellipse_stroke(
                        Pos2::new(x, base_y),
                        Vec2::new(rad * 1.5, rad * 0.45),
                        Stroke::new(1.0, fade(col, (1.0 - f) * 0.35 * (0.4 + k * 0.6))),
                    ));
                }
            }
        }
        "thunderstorm2" => {
            let top = rgba(3, 6, 14, 0.97);
            let bottom = mix(rgba(26, 38, 56, 0.94), tint, 0.16);
            if !transparent {
                vgrad(&p, r, top, bottom, 26);
            }
            // Lueur lointaine a l'horizon.
            soft_ellipse(
                &p,
                Pos2::new(r.center().x, r.top() + r.height() * 0.76),
                Vec2::new(r.width() * 0.68, r.height() * 0.22),
                mix(Color32::from_rgb(86, 120, 160), tint, 0.38),
                if transparent { 0.08 } else { 0.16 } * (0.4 + k),
                4,
            );
            if show_clouds {
                let far_dark = mix(Color32::from_rgb(54, 70, 94), tint, 0.22);
                let far_light = mix(Color32::from_rgb(138, 162, 192), secondary, 0.14);
                draw_cloud_deck(
                    &p, r, t, speed, wind, k, 8200, 8, (0.0, 0.26), (0.24, 0.11),
                    far_dark, far_light, 0.24, 0.011,
                );
                let mid_dark = mix(Color32::from_rgb(26, 36, 52), secondary, 0.14);
                let mid_light = mix(Color32::from_rgb(108, 132, 164), tint, 0.28);
                draw_cloud_deck(
                    &p, r, t, speed, wind, k, 8400, 9, (-0.02, 0.27), (0.31, 0.14),
                    mid_dark, mid_light, 0.40, 0.017,
                );
                let near_dark = mix(Color32::from_rgb(10, 15, 25), secondary, 0.16);
                let near_light = mix(Color32::from_rgb(62, 82, 110), tint, 0.24);
                draw_cloud_deck(
                    &p, r, t, speed, wind, k, 8600, 6, (-0.03, 0.24), (0.39, 0.17),
                    near_dark, near_light, 0.56, 0.024,
                );
                // Franges de pluie sous les nuages proches.
                for i in 0..7 {
                    let seed = 8800 + i as u32 * 43;
                    let x = r.left()
                        + (((hash(seed + 1) + t * speed * 0.009 * if i % 2 == 0 { 1.0 } else { -1.0 }) % 1.2 + 1.2) % 1.2 - 0.1)
                            * r.width();
                    let y = r.top() + r.height() * (0.24 + hash(seed + 2) * 0.24);
                    soft_ellipse(
                        &p,
                        Pos2::new(x, y),
                        Vec2::new(r.width() * 0.10, r.height() * 0.21),
                        mix(Color32::from_rgb(48, 66, 92), tint, 0.22),
                        0.11 * (0.4 + k),
                        4,
                    );
                }
            }
            // Eclair : cycle rapide, double flash, fourche ramifiee.
            let cyc = t * speed * 0.62 + 4.2;
            let slot = cyc.floor() as u32;
            let frac = cyc - cyc.floor();
            let at = 0.10 + hash(slot * 47 + 3) * 0.55;
            let dur = 0.16;
            if frac > at && frac < at + dur {
                let f = (frac - at) / dur;
                let flick = (0.45 + 0.55 * (f * 33.0).sin().abs()) * (1.0 - f * 0.55);
                let flash = flick * (0.55 + 0.45 * k);
                let ox = 0.14 + hash(slot * 53 + 5) * 0.72;
                // Lueur d'orage dans les nuages + flash plein ecran.
                soft_ellipse(
                    &p,
                    Pos2::new(r.left() + r.width() * ox, r.top() + r.height() * 0.18),
                    Vec2::new(r.width() * 0.48, r.height() * 0.30),
                    Color32::from_rgb(196, 220, 255),
                    0.24 * flash,
                    3,
                );
                if !transparent {
                    p.rect_filled(r, CornerRadius::ZERO, rgba(205, 224, 255, 0.17 * flash));
                }
                if hash(slot * 59 + 1) > 0.18 {
                    let mut x = r.left() + r.width() * ox;
                    let mut y = r.top() + r.height() * 0.05;
                    let mut pts = vec![Pos2::new(x, y)];
                    for step in 0..11 {
                        let seed_i = slot * 151 + step * 19;
                        x += (hash(seed_i + 1) - 0.5) * r.width() * 0.07;
                        y += r.height() * 0.064 * (0.72 + hash(seed_i + 2) * 0.55);
                        pts.push(Pos2::new(x, y));
                    }
                    let draw_seg = |a: Pos2, b: Pos2, scale: f32, a0: f32| {
                        p.line_segment([a, b], Stroke::new(8.0 * scale, rgba(140, 175, 255, 0.16 * a0)));
                        p.line_segment([a, b], Stroke::new(2.6 * scale, rgba(225, 238, 255, 0.62 * a0)));
                        p.line_segment([a, b], Stroke::new(1.0 * scale, rgba(255, 255, 255, 0.88 * a0)));
                    };
                    for w in 0..pts.len().saturating_sub(1) {
                        draw_seg(pts[w], pts[w + 1], 1.0, flash);
                    }
                    // Branches secondaires depuis plusieurs noeuds de l'axe.
                    for br in 0..3usize {
                        let node = 2 + br * 3;
                        if let Some(&a) = pts.get(node) {
                            let side = if (slot as usize + br) % 2 == 0 { 1.0 } else { -1.0 };
                            let mut bx = a.x;
                            let mut by = a.y;
                            let mut prev = a;
                            for step in 0..4 {
                                let seed_i = slot * 211 + br as u32 * 71 + step * 23;
                                bx += side * (0.25 + hash(seed_i + 1) * 0.65) * r.width() * 0.062;
                                by += r.height() * 0.050 * (0.7 + hash(seed_i + 2) * 0.5);
                                let np = Pos2::new(bx, by);
                                p.line_segment([prev, np], Stroke::new(4.5, rgba(140, 175, 255, 0.12 * flash)));
                                p.line_segment([prev, np], Stroke::new(1.5, rgba(215, 232, 255, 0.48 * flash)));
                                prev = np;
                            }
                        }
                    }
                }
            }
            draw_rain2_precip(&p, r, t, speed * 1.08, wind * 1.25, tint, k);
            // Sol mouille avec reflets froids.
            let ground = Rect::from_min_max(
                Pos2::new(r.left(), r.top() + r.height() * 0.78),
                r.max,
            );
            let ground_alpha = if transparent { 0.10 + k * 0.04 } else { 0.32 + k * 0.13 };
            vgrad(
                &p,
                ground,
                rgba(34, 52, 72, 0.0),
                fade(mix(rgba(14, 24, 38, 1.0), tint, 0.14), ground_alpha),
                10,
            );
            for i in 0..12 {
                let seed = 8900 + i as u32 * 29;
                let x = r.left()
                    + (((hash(seed + 1) + t * speed * 0.005 * if i % 2 == 0 { 1.0 } else { -1.0 }) % 1.0 + 1.0) % 1.0)
                        * r.width();
                let y = r.top() + r.height() * (0.80 + hash(seed + 2) * 0.17);
                let shimmer = 0.5 + 0.5 * (t * speed * 1.1 + seed as f32).sin();
                soft_ellipse(
                    &p,
                    Pos2::new(x, y),
                    Vec2::new(r.width() * (0.06 + hash(seed + 3) * 0.13), r.height() * 0.011),
                    mix(Color32::from_rgb(170, 200, 238), tint, 0.30),
                    0.10 * shimmer * (0.35 + k * 0.75),
                    4,
                );
            }
        }
        "rain2" => {
            let storm_top = rgba(4, 8, 16, 0.96);
            let storm_bottom = mix(rgba(30, 46, 64, 0.92), tint, 0.16);
            if !transparent {
                vgrad(&p, r, storm_top, storm_bottom, 24);
            }
            // Lueur froide a l'horizon derriere la pluie.
            soft_ellipse(
                &p,
                Pos2::new(r.center().x, r.top() + r.height() * 0.74),
                Vec2::new(r.width() * 0.62, r.height() * 0.24),
                mix(Color32::from_rgb(112, 146, 184), tint, 0.35),
                if transparent { 0.10 } else { 0.16 } * (0.4 + k),
                4,
            );
            if show_clouds {
                let far_dark = mix(Color32::from_rgb(66, 84, 108), tint, 0.24);
                let far_light = mix(Color32::from_rgb(132, 154, 182), secondary, 0.14);
                draw_cloud_deck(
                    &p,
                    r,
                    t,
                    speed,
                    wind,
                    k,
                    5200,
                    8,
                    (0.02, 0.26),
                    (0.24, 0.105),
                    far_dark,
                    far_light,
                    0.22,
                    0.010,
                );
                let mid_dark = mix(Color32::from_rgb(34, 46, 64), secondary, 0.12);
                let mid_light = mix(Color32::from_rgb(102, 126, 156), tint, 0.26);
                draw_cloud_deck(
                    &p,
                    r,
                    t,
                    speed,
                    wind,
                    k,
                    5400,
                    8,
                    (-0.01, 0.27),
                    (0.30, 0.135),
                    mid_dark,
                    mid_light,
                    0.36,
                    0.016,
                );
                let near_dark = mix(Color32::from_rgb(15, 22, 34), secondary, 0.14);
                let near_light = mix(Color32::from_rgb(66, 86, 112), tint, 0.22);
                draw_cloud_deck(
                    &p,
                    r,
                    t,
                    speed,
                    wind,
                    k,
                    5600,
                    6,
                    (-0.03, 0.23),
                    (0.38, 0.165),
                    near_dark,
                    near_light,
                    0.50,
                    0.023,
                );
                // Franges de pluie sous les nuages proches.
                for i in 0..6 {
                    let seed = 5800 + i as u32 * 41;
                    let x = r.left()
                        + (((hash(seed + 1)
                            + t * speed * 0.008 * if i % 2 == 0 { 1.0 } else { -1.0 })
                            % 1.2
                            + 1.2)
                            % 1.2
                            - 0.1)
                            * r.width();
                    let y = r.top() + r.height() * (0.24 + hash(seed + 2) * 0.26);
                    soft_ellipse(
                        &p,
                        Pos2::new(x, y),
                        Vec2::new(r.width() * 0.10, r.height() * 0.20),
                        mix(Color32::from_rgb(52, 72, 98), tint, 0.22),
                        0.10 * (0.4 + k),
                        4,
                    );
                }
            }
            draw_rain2_precip(&p, r, t, speed, wind, tint, k);
            // Reflets et sol mouille (plus discret si le fond d'ecran est garde).
            let ground = Rect::from_min_max(
                Pos2::new(r.left(), r.top() + r.height() * 0.78),
                r.max,
            );
            let ground_alpha = if transparent {
                0.10 + k * 0.04
            } else {
                0.30 + k * 0.12
            };
            vgrad(
                &p,
                ground,
                rgba(40, 58, 78, 0.0),
                fade(mix(rgba(18, 30, 44, 1.0), tint, 0.15), ground_alpha),
                10,
            );
            for i in 0..12 {
                let seed = 5900 + i as u32 * 23;
                let x = r.left()
                    + (((hash(seed + 1) + t * speed * 0.004 * if i % 2 == 0 { 1.0 } else { -1.0 })
                        % 1.0
                        + 1.0)
                        % 1.0)
                        * r.width();
                let y = r.top() + r.height() * (0.80 + hash(seed + 2) * 0.17);
                let shimmer = 0.55 + 0.45 * (t * speed * 0.9 + seed as f32).sin();
                soft_ellipse(
                    &p,
                    Pos2::new(x, y),
                    Vec2::new(r.width() * (0.06 + hash(seed + 3) * 0.12), r.height() * 0.010),
                    mix(Color32::from_rgb(176, 204, 238), tint, 0.30),
                    0.10 * shimmer * (0.4 + k * 0.7),
                    4,
                );
            }
        }
        "thunderstorm" => {
            if !transparent {
                vgrad(
                    &p,
                    r,
                    rgba(3, 6, 13, 0.93),
                    mix(rgba(10, 16, 30, 0.88), tint, 0.12),
                    22,
                );
            }
            // Nuages d'orage multicouches.
            if show_clouds {
                for i in 0..18 {
                    let dir = if i % 3 == 0 { -1.0 } else { 1.0 };
                    let xf = ((hash(i * 19 + 1) + t * speed * 0.009 * dir) % 1.25 + 1.25) % 1.25 - 0.12;
                    let yf = 0.02 + hash(i * 19 + 2) * 0.34;
                    let c = Pos2::new(r.left() + xf * r.width(), r.top() + yf * r.height());
                    let rad = Vec2::new(
                        r.width() * (0.16 + hash(i * 19 + 3) * 0.24),
                        r.height() * (0.08 + hash(i * 19 + 4) * 0.10),
                    );
                    let col = mix(rgba(24, 30, 44, 1.0), tint, 0.16);
                    soft_ellipse(&p, c, rad, col, 0.26 * (0.45 + k * 0.7), 4);
                }
            }
            draw_rainfield(&p, r, t * 1.15, speed * 1.2, wind * 1.35, tint, k, true);
            // Eclairs : double scintillement + trainee ramifiee.
            let cyc = t * speed * 0.52 + 2.5;
            let slot = cyc.floor() as u32;
            let frac = cyc - cyc.floor();
            let at = 0.16 + hash(slot * 29 + 3) * 0.55;
            let dur = 0.13;
            if frac > at && frac < at + dur {
                let f = (frac - at) / dur;
                let flick = (0.55 + 0.45 * (f * 31.0).sin().abs()) * (1.0 - f * 0.65);
                let flash = flick * (0.5 + 0.5 * k);
                // Lueur d'orage sur les nuages.
                let c = Pos2::new(
                    r.left() + r.width() * (0.2 + hash(slot * 23 + 5) * 0.6),
                    r.top() + r.height() * 0.20,
                );
                soft_ellipse(
                    &p,
                    c,
                    Vec2::new(r.width() * 0.42, r.height() * 0.26),
                    Color32::from_rgb(190, 214, 255),
                    0.18 * flash,
                    3,
                );
                p.rect_filled(r, CornerRadius::ZERO, rgba(205, 224, 255, 0.14 * flash));
                if hash(slot * 37 + 1) > 0.22 {
                    let mut x = r.left() + r.width() * (0.18 + hash(slot * 41 + 2) * 0.64);
                    let mut y = r.top() + r.height() * 0.06;
                    let mut pts = vec![Pos2::new(x, y)];
                    for step in 0..8 {
                        let seed_i = slot * 131 + step * 17;
                        x += (hash(seed_i + 1) - 0.5) * r.width() * 0.075;
                        y += r.height() * 0.082 * (0.75 + hash(seed_i + 2) * 0.5);
                        pts.push(Pos2::new(x, y));
                    }
                    for w in 0..pts.len().saturating_sub(1) {
                        let a = pts[w];
                        let b = pts[w + 1];
                        p.line_segment([a, b], Stroke::new(7.0, rgba(140, 175, 255, 0.15 * flash)));
                        p.line_segment([a, b], Stroke::new(2.4, rgba(225, 238, 255, 0.62 * flash)));
                        p.line_segment([a, b], Stroke::new(0.9, rgba(255, 255, 255, 0.85 * flash)));
                    }
                    // Fourche secondaire.
                    if pts.len() > 4 {
                        let a = pts[4];
                        let mut bx = a.x;
                        let mut by = a.y;
                        let mut prev = a;
                        for step in 0..4 {
                            let seed_i = slot * 173 + step * 23;
                            bx += (0.25 + hash(seed_i + 1) * 0.55) * r.width() * 0.075;
                            by += r.height() * 0.055 * (0.7 + hash(seed_i + 2) * 0.4);
                            let np = Pos2::new(bx, by);
                            p.line_segment([prev, np], Stroke::new(4.5, rgba(140, 175, 255, 0.10 * flash)));
                            p.line_segment([prev, np], Stroke::new(1.4, rgba(215, 232, 255, 0.45 * flash)));
                            prev = np;
                        }
                    }
                }
            }
            let ground = Rect::from_min_max(
                Pos2::new(r.left(), r.top() + r.height() * 0.80),
                r.max,
            );
            vgrad(&p, ground, rgba(100, 130, 170, 0.0), rgba(60, 90, 130, 0.12 + k * 0.05), 8);
        }
        "fog" => {
            if !transparent {
                vgrad(
                    &p,
                    r,
                    mix(rgba(108, 126, 148, 0.80), tint, 0.38),
                    mix(rgba(48, 62, 82, 0.86), tint, 0.22),
                    22,
                );
            }
            // Volumes de brouillard en profondeur.
            if show_clouds {
                for i in 0..18 {
                    let seed = 300 + i as u32 * 13;
                    let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let drift = t * speed * (0.012 + hash(seed + 1) * 0.018) * dir;
                    let xf = ((hash(seed + 2) + drift) % 1.3 + 1.3) % 1.3 - 0.15;
                    let yf = 0.10 + (i as f32 / 18.0) * 0.78 + (t * speed * 0.12 + i as f32).sin() * 0.02;
                    let c = Pos2::new(r.left() + xf * r.width(), r.top() + yf * r.height());
                    let rad = Vec2::new(
                        r.width() * (0.24 + hash(seed + 3) * 0.26),
                        r.height() * (0.07 + hash(seed + 4) * 0.09),
                    );
                    let col = mix(
                        Color32::from_rgb(196, 210, 226),
                        tint,
                        0.20 + hash(seed + 5) * 0.25,
                    );
                    soft_ellipse(
                        &p,
                        c,
                        rad,
                        col,
                        (0.055 + hash(seed + 6) * 0.05) * (0.45 + k * 0.8),
                        5,
                    );
                }
                // Fines nappes horizontales.
                for i in 0..10 {
                    let seed = 500 + i as u32 * 7;
                    let y = r.top() + r.height() * (0.24 + i as f32 * 0.075);
                    let xf = ((t * speed * 0.009 * if i % 2 == 0 { 1.0 } else { -1.0 }
                        + hash(seed + 1))
                        % 1.0
                        + 1.0)
                        % 1.0;
                    let c = Pos2::new(r.left() + xf * r.width(), y);
                    soft_ellipse(
                        &p,
                        c,
                        Vec2::new(r.width() * 0.38, r.height() * 0.035),
                        mix(Color32::from_rgb(210, 222, 236), tint, 0.2),
                        0.035 * (0.4 + k),
                        3,
                    );
                }
            }
            // Poussiere en suspension.
            for i in 0..28 {
                let seed = 700 + i as u32 * 11;
                let x = r.left()
                    + (((hash(seed + 1) + t * speed * 0.006) % 1.0 + 1.0) % 1.0) * r.width();
                let y = r.top() + hash(seed + 2) * r.height();
                let tw = 0.5 + 0.5 * (t * speed * 0.6 + i as f32).sin();
                p.circle_filled(
                    Pos2::new(x, y),
                    1.0 + hash(seed + 3) * 1.2,
                    rgba(230, 238, 246, 0.10 + tw * 0.12 * k),
                );
            }
        }
        "aurora" => {
            if !transparent {
                vgrad(
                    &p,
                    r,
                    rgba(2, 5, 16, 0.96),
                    mix(rgba(6, 18, 38, 0.92), secondary, 0.12),
                    26,
                );
            }
            // Lueur d'horizon froide seulement sur fond opaque.
            if !transparent {
                soft_ellipse(
                    &p,
                    Pos2::new(r.center().x, r.bottom() + r.height() * 0.06),
                    Vec2::new(r.width() * 0.66, r.height() * 0.26),
                    mix(Color32::from_rgb(20, 70, 92), tint, 0.32),
                    0.28 * (0.4 + k),
                    4,
                );
            }
            // Ciel etoile dense.
            if show_stars {
                for i in 0..150 {
                    let seed = 900 + i as u32 * 5;
                    let x = r.left() + hash(seed + 1) * r.width();
                    let y = r.top() + hash(seed + 2).powf(1.25) * r.height() * 0.80;
                    let tw = 0.5
                        + 0.5
                            * (t * speed * (0.5 + hash(seed + 3) * 1.6) + hash(seed + 4) * 6.28)
                                .sin();
                    let sz = 0.55 + hash(seed + 4) * 1.3;
                    let col = mix(Color32::from_rgb(226, 236, 255), tint, hash(seed + 2) * 0.35);
                    if hash(seed + 1) > 0.90 {
                        p.circle_filled(Pos2::new(x, y), sz * 3.2, fade(col, 0.05 + tw * 0.05));
                    }
                    p.circle_filled(
                        Pos2::new(x, y),
                        sz,
                        fade(col, 0.26 + tw * 0.60 * (0.5 + k * 0.5)),
                    );
                }
            }
            // Rideaux d'aurore : plusieurs rubans fluides superposes, chacun
            // en degrade vertical (mesh) + ourlet lumineux, couleurs teinte +
            // couleur secondaire.
            let green = mix(Color32::from_rgb(64, 255, 170), tint, 0.10);
            let teal = mix(Color32::from_rgb(52, 224, 220), tint, 0.12);
            let pink = mix(Color32::from_rgb(255, 118, 196), secondary, 0.30);
            for c in 0..ribbons {
                let seed = 1200 + c as u32 * 97;
                let (base, top_col) = match c % 5 {
                    0 => (mix(green, teal, 0.25), mix(teal, secondary, 0.35)),
                    1 => (mix(teal, secondary, 0.28), mix(secondary, pink, 0.25)),
                    2 => (mix(secondary, green, 0.28), mix(pink, teal, 0.30)),
                    3 => (mix(pink, secondary, 0.35), mix(teal, green, 0.35)),
                    _ => (mix(tint, green, 0.35), mix(secondary, tint, 0.35)),
                };
                let y_center = 0.22 + c as f32 * 0.085 + (c % 2) as f32 * 0.025;
                let amp = 0.060 + hash(seed + 1) * 0.045;
                let thick = 0.28 + hash(seed + 2) * 0.10;
                let phase = hash(seed + 3) * 6.28;
                let alpha = 0.78 / (1.0 + c as f32 * 0.28);
                aurora_ribbon(
                    &p,
                    r,
                    t,
                    speed,
                    k,
                    base,
                    top_col,
                    y_center,
                    amp,
                    thick,
                    phase,
                    seed,
                    alpha,
                );
            }
            // Voile lumineux diffus au-dessus de l'horizon.
            soft_ellipse(
                &p,
                Pos2::new(r.center().x, r.top() + r.height() * 0.40),
                Vec2::new(r.width() * 0.58, r.height() * 0.22),
                mix(green, secondary, 0.35),
                0.055 * (0.4 + k),
                4,
            );
        }
        "snow" => {
            if !transparent {
                vgrad(
                    &p,
                    r,
                    rgba(12, 20, 36, 0.90),
                    mix(rgba(52, 70, 96, 0.86), tint, 0.20),
                    22,
                );
            }
            // Relief lointain enneige.
            for i in 0..3 {
                let c = Pos2::new(
                    r.left() + r.width() * (0.18 + i as f32 * 0.32),
                    r.top() + r.height() * (0.90 + i as f32 * 0.03),
                );
                soft_ellipse(
                    &p,
                    c,
                    Vec2::new(r.width() * 0.42, r.height() * 0.18),
                    mix(rgba(180, 200, 226, 1.0), tint, 0.25),
                    0.16 * (0.4 + k * 0.6),
                    4,
                );
            }
            // Flocons en 3 plans de profondeur.
            let layers: [(u32, f32, f32, f32, f32); 3] = [
                (150, 0.12, 0.55, 0.8, 0.50),
                (85, 0.24, 0.85, 1.5, 0.78),
                (36, 0.40, 1.10, 2.5, 1.0),
            ];
            for (li, (count, sp_base, sp_span, sz_base, alpha_mul)) in layers.iter().enumerate() {
                for i in 0..*count {
                    let seed = 2000 + (li as u32) * 1000 + i * 7;
                    let hx = hash(seed + 1);
                    let phase = hash(seed + 2);
                    let sp = sp_base + hash(seed + 3) * sp_span;
                    let size = sz_base + hash(seed + 4) * sz_base * 1.3;
                    let yf = (phase + t * speed * sp) % 1.0;
                    let sway = (t * speed * (0.55 + li as f32 * 0.2)
                        + phase * 6.28)
                        .sin()
                        * (0.018 + li as f32 * 0.022)
                        * (1.0 + wind.abs() * 0.8);
                    let xf = (hx + sway + t * speed * 0.018 * wind * (0.5 + li as f32 * 0.4))
                        .rem_euclid(1.0);
                    let c = Pos2::new(r.left() + xf * r.width(), r.top() + yf * r.height());
                    let col = mix(Color32::from_rgb(236, 244, 255), tint, 0.18);
                    let a = (0.35 + hash(seed + 5) * 0.5) * alpha_mul * (0.4 + k * 0.7);
                    p.circle_filled(c, size * 2.6, fade(col, a * 0.13));
                    p.circle_filled(c, size, fade(col, a));
                }
            }
            // Congere douce en bas.
            vgrad(
                &p,
                Rect::from_min_max(
                    Pos2::new(r.left(), r.top() + r.height() * 0.86),
                    r.max,
                ),
                rgba(200, 214, 236, 0.0),
                rgba(190, 208, 235, 0.12 * (0.4 + k * 0.6)),
                7,
            );
        }
        "starfield" => {
            if !transparent {
                vgrad(
                    &p,
                    r,
                    rgba(1, 3, 12, 0.95),
                    mix(rgba(8, 10, 32, 0.92), tint, 0.12),
                    24,
                );
            }
            // Voie lactee : bande diagonale de poussiere lumineuse.
            for i in 0..120 {
                let seed = 3100 + i as u32 * 5;
                let u = hash(seed + 1);
                let band_y = 0.14 + u * 0.62;
                let spread = (hash(seed + 2) - 0.5) * 0.22;
                let x = r.left() + u * r.width();
                let y = r.top() + r.height() * (band_y + spread);
                let rad = 14.0 + hash(seed + 3) * 46.0;
                let col = mix(rgba(150, 170, 235, 1.0), tint, 0.35);
                p.circle_filled(Pos2::new(x, y), rad, fade(col, 0.010 * (0.4 + k * 0.8)));
            }
            for i in 0..6 {
                let seed = 3300 + i as u32 * 19;
                let c = Pos2::new(
                    r.left() + hash(seed + 1) * r.width(),
                    r.top() + hash(seed + 2) * r.height(),
                );
                let rad = r.width() * (0.10 + hash(seed + 3) * 0.16);
                let ncol = mix(tint, secondary, hash(seed + 4));
                soft_ellipse(
                    &p,
                    c,
                    Vec2::new(rad * 1.6, rad),
                    ncol,
                    0.055 * (0.4 + k * 0.8),
                    5,
                );
            }
            if show_stars {
            // Etoiles normales + etoiles de la bande.
            for i in 0..320 {
                let seed = 3500 + i as u32 * 7;
                let (x, y) = if i < 140 {
                    let u = hash(seed + 1);
                    let yf = 0.14 + u * 0.62 + (hash(seed + 2) - 0.5) * 0.22;
                    (r.left() + u * r.width(), r.top() + yf * r.height())
                } else {
                    (
                        r.left() + hash(seed + 1) * r.width(),
                        r.top() + hash(seed + 2) * r.height(),
                    )
                };
                let tw = 0.5
                    + 0.5
                        * (t * speed * (0.4 + hash(seed + 3) * 2.0) + hash(seed + 4) * 6.28)
                            .sin();
                let sz = 0.5 + hash(seed + 5).powf(2.0) * 1.8;
                let col = mix(
                    Color32::WHITE,
                    mix(tint, Color32::from_rgb(255, 214, 170), hash(seed + 6)),
                    hash(seed + 2) * 0.55,
                );
                p.circle_filled(Pos2::new(x, y), sz * 2.8, fade(col, 0.035 + tw * 0.055));
                p.circle_filled(Pos2::new(x, y), sz, fade(col, 0.25 + tw * 0.72 * (0.4 + k * 0.6)));
            }
            // Etoiles filantes periodiques.
            let cyc = (t * speed * 0.22 + 0.37) % 1.0;
            if cyc < 0.11 {
                let f = cyc / 0.11;
                let x0 = r.left() + r.width() * (0.12 + 0.58 * f);
                let y0 = r.top() + r.height() * (0.10 + 0.32 * f);
                let tail = Vec2::new(-90.0 - r.width() * 0.02, -38.0);
                let a = (1.0 - f).powf(1.5) * (0.45 + k * 0.55);
                let p0 = Pos2::new(x0, y0);
                p.line_segment(
                    [p0 + tail, p0],
                    Stroke::new(5.0, rgba(160, 200, 255, a * 0.18)),
                );
                p.line_segment(
                    [p0 + tail * 0.55, p0],
                    Stroke::new(1.8, rgba(235, 244, 255, a)),
                );
                p.circle_filled(p0, 2.6, rgba(255, 255, 255, a));
            }
            }
        }
        "embers" => {
            if !transparent {
                vgrad(
                    &p,
                    r,
                    rgba(6, 4, 9, 0.94),
                    mix(rgba(34, 13, 8, 0.90), tint, 0.12),
                    22,
                );
            }
            // Lueur de braise au sol.
            for layer in 0..4 {
                let f = layer as f32 / 3.0;
                soft_ellipse(
                    &p,
                    Pos2::new(r.center().x, r.bottom() + r.height() * 0.04),
                    Vec2::new(r.width() * (0.58 - f * 0.11), r.height() * (0.30 - f * 0.055)),
                    mix(Color32::from_rgb(255, 108, 32), tint, 0.18),
                    (0.16 - f * 0.03) * (0.35 + k * 0.85),
                    4,
                );
            }
            // Fumees chaudes qui montent.
            for i in 0..8 {
                let seed = 4100 + i as u32 * 13;
                let x = r.left()
                    + (((hash(seed + 1) + t * speed * 0.012 * if i % 2 == 0 { 1.0 } else { -1.0 })
                        % 1.2
                        + 1.2)
                        % 1.2)
                        * r.width();
                let y = r.top() + r.height() * (0.18 + hash(seed + 2) * 0.55);
                soft_ellipse(
                    &p,
                    Pos2::new(x, y),
                    Vec2::new(r.width() * (0.18 + hash(seed + 3) * 0.2), r.height() * 0.12),
                    mix(rgba(90, 56, 42, 1.0), tint, 0.2),
                    0.06 * (0.35 + k),
                    4,
                );
            }
            // Braises montantes avec trainee, scintillement et halo.
            for i in 0..175 {
                let seed = 4300 + i as u32 * 9;
                let hx = hash(seed + 1);
                let phase = hash(seed + 2);
                let sp = 0.10 + hash(seed + 3) * 0.30;
                let size = 0.9 + hash(seed + 4) * 2.5;
                let life = (phase + t * speed * sp) % 1.0;
                let yf = 1.0 - life;
                let sway = (t * speed * (0.9 + hash(seed + 5) * 0.8) + phase * 6.28).sin()
                    * (0.012 + life * 0.035)
                    * (1.0 + wind.abs() * 0.5)
                    + t * speed * 0.025 * wind * life;
                let xf = (hx + sway).rem_euclid(1.0);
                let x = r.left() + xf * r.width();
                let y = r.top() + yf * r.height();
                let fade_life = (life * std::f32::consts::PI).sin().max(0.0).powf(0.55);
                let flick = 0.65 + 0.35 * (t * speed * 7.0 + i as f32 * 2.1).sin();
                let a = fade_life * flick * (0.35 + k * 0.75);
                let hot = mix(
                    Color32::from_rgb(255, 196, 96),
                    Color32::from_rgb(255, 92, 36),
                    hash(seed + 6) * 0.75,
                );
                let col = mix(hot, tint, 0.12);
                let pos = Pos2::new(x, y);
                // Trainee orientee vers le bas (mouvement ascendant).
                let tail = Pos2::new(
                    x - sway * 0.25,
                    y + r.height() * (0.012 + 0.035 * life),
                );
                p.line_segment(
                    [tail, pos],
                    Stroke::new(size * 0.9, fade(col, a * 0.16)),
                );
                p.circle_filled(pos, size * 3.0, fade(col, a * 0.16));
                p.circle_filled(pos, size, fade(col, a));
                if hash(seed + 7) > 0.90 {
                    p.circle_filled(pos, size * 0.45, rgba(255, 246, 220, a));
                }
            }
        }
        _ => {}
    }
    p.set_clip_rect(old);
}

fn scroll_color(tint: Color32) -> Color32 {
    mix(Color32::from_rgb(64, 245, 168), tint, 0.35)
}

fn draw_texts(p: &Painter, screen: Rect, texts: &[AmbientText]) {
    let scale = (screen.height() / 1080.0).clamp(0.6, 1.6);
    for t in texts {
        let raw = t.text.trim();
        if raw.is_empty() {
            continue;
        }
        let label = if t.uppercase { raw.to_uppercase() } else { raw.to_string() };
        let size = (t.size * scale).clamp(6.0, 400.0);
        let fid = font_for(&t.font, size);
        let col = theme::parse_color(&t.color, (t.opacity.clamp(0.0, 100.0) / 100.0) as f32);
        let pos = Pos2::new(
            screen.left() + screen.width() * (t.x.clamp(-20.0, 110.0) / 100.0),
            screen.top() + screen.height() * (t.y.clamp(-20.0, 110.0) / 100.0),
        );
        if t.shadow {
            p.text(pos + Vec2::new(2.0, 2.0), Align2::LEFT_TOP, &label, fid.clone(), Color32::from_black_alpha((col.a() as f32 * 0.6) as u8));
        }
        p.text(pos, Align2::LEFT_TOP, &label, fid, col);
    }
}

fn draw_media_card(
    ui: &mut Ui,
    rect: Rect,
    media: &MediaState,
    thumb: Option<&egui::TextureHandle>,
    cmd: Option<&Sender<MediaCmd>>,
    s: &Settings,
) {
    let p = ui.painter().clone();
    let op = (s.ambient_media_opacity.clamp(0.0, 100.0) / 100.0).max(0.05);
    let scale = (rect.height() / 104.0).clamp(0.7, 1.5);
    let accent = theme::parse_color(&s.nowplaying_accent_color, 1.0);
    let bg = Color32::from_rgba_unmultiplied(9, 14, 24, (op * 190.0) as u8);
    // Ombre + verre.
    p.rect_filled(rect.translate(Vec2::new(0.0, 4.0)), CornerRadius::same(18), Color32::from_black_alpha((op * 70.0) as u8));
    p.rect_filled(rect, CornerRadius::same(18), bg);
    p.rect_stroke(rect, CornerRadius::same(18), Stroke::new(1.0, Color32::from_white_alpha((op * 38.0) as u8)), egui::StrokeKind::Inside);
    // Halo accent en haut.
    let mut hl = rect;
    hl.set_height(2.0);
    p.rect_filled(hl.shrink2(Vec2::new(14.0, 0.0)), CornerRadius::same(2), alpha(accent, op * 0.9));
    if media.is_empty() {
        p.text(rect.center(), Align2::CENTER_CENTER, crate::i18n::tr("No media playing"), semibold(12.0), Color32::from_white_alpha((op * 190.0) as u8));
        return;
    }
    let pad = 12.0 * scale;
    let art_sz = rect.height() - pad * 2.0;
    let art = Rect::from_min_size(Pos2::new(rect.left() + pad, rect.top() + pad), Vec2::new(art_sz, art_sz));
    p.rect_filled(art, CornerRadius::same(12), Color32::from_rgba_unmultiplied(255, 255, 255, (op * 22.0) as u8));
    if let Some(t) = thumb {
        let img = egui::Image::from_texture(egui::load::SizedTexture::from_handle(t))
            .fit_to_exact_size(art.size())
            .corner_radius(CornerRadius::same(12));
        ui.put(art, img);
    } else {
        let init = media.title.chars().next().unwrap_or('?').to_uppercase().to_string();
        p.text(art.center(), Align2::CENTER_CENTER, init, semibold(art_sz * 0.4), alpha(accent, op * 0.85));
    }
    let left = art.right() + 12.0 * scale;
    let show_ctrl = s.ambient_media_controls && cmd.is_some();
    let ctrl_w = if show_ctrl { 108.0 * scale } else { 0.0 };
    let right = rect.right() - pad;
    let text_w = (right - left - ctrl_w - 6.0).max(50.0);
    let chars = ((text_w / (7.4 * scale)) as usize).clamp(8, 52);
    let title = truncate(&media.title, chars);
    let artist = truncate(&media.artist, chars);
    p.text(Pos2::new(left + 1.0, rect.top() + pad + 2.0), Align2::LEFT_TOP, &title, semibold(15.0 * scale), Color32::from_white_alpha((op * 245.0) as u8));
    p.text(Pos2::new(left, rect.top() + pad + 23.0 * scale), Align2::LEFT_TOP, &artist, FontId::proportional(12.5 * scale), Color32::from_white_alpha((op * 150.0) as u8));
    // Barre de progression.
    let seek_y = rect.bottom() - pad - 12.0 * scale;
    let bar = Rect::from_min_max(Pos2::new(left, seek_y - 2.0), Pos2::new(left + text_w, seek_y + 2.0));
    p.rect_filled(bar, CornerRadius::same(2), Color32::from_white_alpha((op * 46.0) as u8));
    let frac = if media.duration_s > 0.0 { (media.position_s / media.duration_s).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let mut fill = bar;
    fill.set_width(bar.width() * frac);
    p.rect_filled(fill, CornerRadius::same(2), alpha(accent, op));
    if s.ambient_media_seek && media.duration_s > 0.0 {
        p.circle_filled(Pos2::new(bar.left() + bar.width() * frac, seek_y), 4.2 * scale, alpha(accent, op));
        if let Some(c) = cmd {
            let hit = Rect::from_min_max(Pos2::new(bar.left(), seek_y - 9.0), Pos2::new(bar.right(), seek_y + 9.0));
            let resp = ui.interact(hit, ui.id().with(("ambient_seek", rect.left() as i32, rect.top() as i32)), Sense::click_and_drag());
            if resp.clicked() || resp.dragged() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let f = ((pos.x - bar.left()) / bar.width().max(1.0)).clamp(0.0, 1.0) as f64;
                    let _ = c.send(MediaCmd::Seek(f * media.duration_s));
                }
            }
        }
    }
    // Controles vectoriels.
    if show_ctrl {
        let c = cmd.unwrap();
        let cy = rect.center().y;
        let btn = 30.0 * scale;
        let cx_next = right - btn * 0.5;
        let cx_play = cx_next - btn - 4.0 * scale;
        let cx_prev = cx_play - btn - 4.0 * scale;
        for (kind, cx) in [(0u8, cx_prev), (1, cx_play), (2, cx_next)] {
            let r = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(btn, btn));
            let resp = ui.interact(r, ui.id().with(("ambient_ctrl", kind, rect.left() as i32)), Sense::click());
            let hovered = resp.hovered();
            if kind == 1 {
                p.circle_filled(r.center(), btn * 0.5, alpha(accent, if hovered { op } else { op * 0.85 }));
            } else if hovered {
                p.circle_filled(r.center(), btn * 0.46, Color32::from_white_alpha((op * 34.0) as u8));
            }
            let icon = if kind == 1 { Color32::from_rgba_unmultiplied(10, 16, 26, (op * 255.0) as u8) } else { Color32::from_white_alpha((op * 220.0) as u8) };
            match kind {
                0 => {
                    p.add(egui::Shape::convex_polygon(vec![Pos2::new(cx - 5.0 * scale, cy), Pos2::new(cx + 1.0 * scale, cy - 6.0 * scale), Pos2::new(cx + 1.0 * scale, cy + 6.0 * scale)], icon, Stroke::NONE));
                    p.rect_filled(Rect::from_center_size(Pos2::new(cx - 6.0 * scale, cy), Vec2::new(2.0 * scale, 11.0 * scale)), CornerRadius::ZERO, icon);
                }
                1 => {
                    if media.playing {
                        p.rect_filled(Rect::from_center_size(Pos2::new(cx - 3.2 * scale, cy), Vec2::new(3.0 * scale, 11.0 * scale)), CornerRadius::same(1), icon);
                        p.rect_filled(Rect::from_center_size(Pos2::new(cx + 3.2 * scale, cy), Vec2::new(3.0 * scale, 11.0 * scale)), CornerRadius::same(1), icon);
                    } else {
                        p.add(egui::Shape::convex_polygon(vec![Pos2::new(cx - 4.0 * scale, cy - 6.5 * scale), Pos2::new(cx + 6.5 * scale, cy), Pos2::new(cx - 4.0 * scale, cy + 6.5 * scale)], icon, Stroke::NONE));
                    }
                }
                _ => {
                    p.add(egui::Shape::convex_polygon(vec![Pos2::new(cx + 5.0 * scale, cy), Pos2::new(cx - 1.0 * scale, cy - 6.0 * scale), Pos2::new(cx - 1.0 * scale, cy + 6.0 * scale)], icon, Stroke::NONE));
                    p.rect_filled(Rect::from_center_size(Pos2::new(cx + 6.0 * scale, cy), Vec2::new(2.0 * scale, 11.0 * scale)), CornerRadius::ZERO, icon);
                }
            }
            if resp.clicked() {
                let _ = match kind {
                    0 => c.send(MediaCmd::Previous),
                    1 => c.send(MediaCmd::Toggle),
                    _ => c.send(MediaCmd::Next),
                };
            }
        }
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

/// Vignette douce : un seul mesh a couleurs par sommet (bords noirs, centre
/// transparent), interpolation lineaire continue donc aucun palier/anneau.
fn draw_smooth_vignette(p: &Painter, screen: Rect, strength: f32) {
    if strength <= 0.001 || screen.width() < 4.0 || screen.height() < 4.0 {
        return;
    }
    const COLS: usize = 48;
    const ROWS: usize = 27;
    let mut mesh = Mesh::default();
    for gy in 0..=ROWS {
        let v = gy as f32 / ROWS as f32;
        let y = screen.top() + v * screen.height();
        let ny = v * 2.0 - 1.0;
        for gx in 0..=COLS {
            let u = gx as f32 / COLS as f32;
            let x = screen.left() + u * screen.width();
            let nx = u * 2.0 - 1.0;
            let d = (nx.abs().powf(2.2) + ny.abs().powf(2.2)).powf(1.0 / 2.2);
            let t = ((d - 0.34) / 0.76).clamp(0.0, 1.0);
            let edge = t * t * (3.0 - 2.0 * t);
            let a = (edge * strength * 0.62 * 255.0).clamp(0.0, 255.0) as u8;
            mesh.vertices.push(Vertex {
                pos: Pos2::new(x, y),
                uv: WHITE_UV,
                color: Color32::from_black_alpha(a),
            });
        }
    }
    for gy in 0..ROWS {
        for gx in 0..COLS {
            let i0 = (gy * (COLS + 1) + gx) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + (COLS + 1) as u32;
            let i3 = i2 + 1;
            mesh.indices
                .extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

fn draw_scene_layer(p: &Painter, screen: Rect, s: &Settings, t: f32, opacity: f32) {
    let mut sp = p.clone();
    sp.set_clip_rect(screen);
    sp.set_opacity(opacity.clamp(0.0, 1.0));
    let bg = theme::parse_color(
        &s.ambient_backdrop_color,
        (s.ambient_backdrop_opacity.clamp(0.0, 100.0) / 100.0) as f32,
    );
    if !s.ambient_transparent_bg {
        sp.rect_filled(screen, CornerRadius::ZERO, bg);
    }
    draw_scene_modern(&sp, screen, s, t);
    // Vignette lisse (mesh degrade radial, aucun anneau visible).
    let v = (s.ambient_vignette / 100.0).clamp(0.0, 1.0);
    draw_smooth_vignette(&sp, screen, v);
}

/// Dessine la scene complete dans `rect` (coordonnees ecran), textes et carte
/// media. `prev` = scene precedente encore affichee sous `s` pendant un fondu
/// en transition (ancienne opaque, nouvelle par-dessus en opacite croissante).
/// `cmd` a None = carte media purement visuelle (pas de clics).
/// Retourne true si le bouton fermer a ete clique (mode plein ecran).
pub fn draw_ambient(
    ui: &mut Ui,
    screen: Rect,
    s: &Settings,
    prev: Option<(&Settings, f32)>,
    media: &MediaState,
    thumb: Option<&egui::TextureHandle>,
    cmd: Option<&Sender<MediaCmd>>,
    opacity: f32,
    show_close: bool,
) -> bool {
    // Allocation pour que l'Area prenne bien toute la surface.
    let _ = ui.allocate_rect(screen, Sense::hover());
    let mut p = ui.painter().clone();
    p.set_clip_rect(screen);
    let t = ui.input(|i| i.time) as f32;
    let fade_op = opacity.clamp(0.0, 1.0);
    if let Some((ps, pop)) = prev {
        draw_scene_layer(&p, screen, ps, t, pop);
    }
    draw_scene_layer(&p, screen, s, t, fade_op);
    // Textes dessines une seule fois (globaux) : opaques pendant un fondu
    // scene -> scene, fondus lors d'une transition vers/depuis None.
    p.set_opacity(if prev.is_some() { 1.0 } else { fade_op });
    draw_texts(&p, screen, &s.ambient_texts);
    p.set_opacity(1.0);
    let media_op = if prev.is_some() { 1.0 } else { fade_op };
    if s.ambient_media_enabled && media_op > 0.01 {
        let mr = media_rect(screen, s);
        ui.set_opacity(media_op);
        draw_media_card(ui, mr, media, thumb, cmd, s);
        ui.set_opacity(1.0);
    }
    let mut close = false;
    if show_close {
        // Indice Esc + bouton X.
        let hint = Rect::from_min_size(Pos2::new(screen.right() - 196.0, screen.top() + 16.0), Vec2::new(120.0, 30.0));
        p.rect_filled(hint, CornerRadius::same(15), Color32::from_rgba_unmultiplied(8, 12, 20, 150));
        p.text(hint.center(), Align2::CENTER_CENTER, crate::i18n::tr("Esc to close"), FontId::proportional(12.0), Color32::from_white_alpha(210));
        let xr = Rect::from_min_size(Pos2::new(screen.right() - 66.0, screen.top() + 16.0), Vec2::new(50.0, 30.0));
        let resp = ui.interact(xr, ui.id().with("ambient_close"), Sense::click());
        p.rect_filled(xr, CornerRadius::same(15), if resp.hovered() { Color32::from_rgba_unmultiplied(180, 60, 70, 210) } else { Color32::from_rgba_unmultiplied(8, 12, 20, 170) });
        let cx = xr.center();
        let ic = Color32::from_white_alpha(230);
        p.line_segment([cx + Vec2::new(-5.0, -5.0), cx + Vec2::new(5.0, 5.0)], Stroke::new(1.8, ic));
        p.line_segment([cx + Vec2::new(5.0, -5.0), cx + Vec2::new(-5.0, 5.0)], Stroke::new(1.8, ic));
        if resp.clicked() {
            close = true;
        }
    }
    close
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenes_and_helpers_are_stable() {
        for (k, _) in SCENES {
            assert_eq!(scene_key(k), k);
        }
        assert_eq!(scene_key("unknown"), "aurora");
        assert_eq!(scene_label("rain"), "Rain");
    }

    #[test]
    fn ambient_fps_is_capped_for_gpu() {
        let mut s = Settings::default();
        assert_eq!(MAX_AMBIENT_FPS, 30.0);
        s.ambient_fps = 240.0;
        assert_eq!(effective_fps(&s), 30.0);
        s.ambient_fps = 60.0;
        assert_eq!(effective_fps(&s), 30.0);
        s.ambient_fps = 5.0;
        assert_eq!(effective_fps(&s), 10.0);
        // Les sauvegardes existantes a 240 ou 60 sont ramenees a 30 au chargement.
        let mut old = Settings::default();
        old.ambient_fps = 240.0;
        old.migrate_ambient_schedule();
        assert_eq!(old.ambient_fps, 30.0);
        old.ambient_fps = 60.0;
        old.migrate_ambient_schedule();
        assert_eq!(old.ambient_fps, 30.0);
    }

    #[test]
    fn media_rect_stays_on_screen() {
        let mut s = Settings::default();
        s.ambient_media_x = 150.0;
        s.ambient_media_y = -20.0;
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        let r = media_rect(screen, &s);
        assert!(screen.contains_rect(r), "{:?} not in {:?}", r, screen);
    }

    #[test]
    fn schedule_window_and_vignette_helpers() {
        use crate::core::config::{AmbientScheduleEntry, CustomAmbientScene};
        let mut s = Settings::default();
        assert_eq!(parse_hhmm("20:00"), Some((20, 0)));
        assert_eq!(parse_hhmm("7h05"), Some((7, 5)));
        assert_eq!(parse_hhmm("25:00"), None);
        // Planning : plusieurs creneaux, passage de minuit et None.
        s.ambient_schedule_enabled = true;
        s.ambient_schedule = vec![
            AmbientScheduleEntry {
                time: "07:00".into(),
                scene: "rain".into(),
            },
            AmbientScheduleEntry {
                time: "20:00".into(),
                scene: "custom:custom-1".into(),
            },
            AmbientScheduleEntry {
                time: "23:30".into(),
                scene: "none".into(),
            },
        ];
        assert_eq!(resolve_schedule_scene(&s, 6, 59), "none");
        assert_eq!(resolve_schedule_scene(&s, 7, 0), "rain");
        assert_eq!(resolve_schedule_scene(&s, 19, 59), "rain");
        assert_eq!(resolve_schedule_scene(&s, 20, 0), "custom:custom-1");
        assert_eq!(resolve_schedule_scene(&s, 23, 29), "custom:custom-1");
        assert_eq!(resolve_schedule_scene(&s, 23, 30), "none");
        // Entrees invalides ignorees / liste vide = scene selectionnee.
        s.ambient_schedule = vec![AmbientScheduleEntry {
            time: "bad".into(),
            scene: "rain".into(),
        }];
        s.ambient_scene = "fog".into();
        assert_eq!(resolve_schedule_scene(&s, 12, 0), "fog");
        s.ambient_schedule_enabled = false;
        assert_eq!(resolve_active_scene(&s), "fog");
        // Scenes custom : base + surcharges de couleurs/reglages.
        let mut cs = CustomAmbientScene::default();
        cs.id = "c1".into();
        cs.name = "Blue Rain".into();
        cs.base = "rain".into();
        cs.tint_color = "#112233".into();
        cs.intensity = 77.0;
        s.ambient_custom_scenes.push(cs);
        let eff = apply_scene_ref(&s, "custom:c1");
        assert_eq!(eff.ambient_scene, "rain");
        assert_eq!(eff.ambient_tint_color, "#112233");
        assert!((eff.ambient_intensity - 77.0).abs() < 0.01);
        assert_eq!(scene_ref_label(&s, "custom:c1"), "Blue Rain");
        assert_eq!(scene_ref_label(&s, "none"), "None");
        // Fondu transitionnel : l'ancienne scene reste dessous (opaque), la
        // nouvelle apparait par-dessus en opacite croissante.
        let mut f = AmbientFade::default();
        let fr = f.step(0.0, "rain", 2.0);
        assert_eq!(fr.layers, vec![("rain".to_string(), 1.0)]);
        assert!(!fr.animating);
        let fr = f.step(1.0, "fog", 2.0);
        assert!(fr.animating);
        assert_eq!(fr.layers[0], ("rain".to_string(), 1.0));
        assert_eq!(fr.layers[1].0, "fog");
        assert!(fr.layers[1].1.abs() < 0.01);
        let fr = f.step(2.0, "fog", 2.0);
        assert!(fr.animating);
        assert_eq!(fr.layers[0], ("rain".to_string(), 1.0));
        assert!((fr.layers[1].1 - 0.5).abs() < 0.02);
        let fr = f.step(3.0, "fog", 2.0);
        assert!(!fr.animating);
        assert_eq!(fr.layers, vec![("fog".to_string(), 1.0)]);
        // Transition vers None : la scene s'efface progressivement.
        let fr = f.step(4.0, "none", 2.0);
        assert!(fr.animating);
        assert_eq!(fr.layers, vec![("fog".to_string(), 1.0)]);
        let fr = f.step(5.0, "none", 2.0);
        assert!(fr.animating);
        assert_eq!(fr.layers.len(), 1);
        assert!((fr.layers[0].1 - 0.5).abs() < 0.02);
        let fr = f.step(6.0, "none", 2.0);
        assert!(!fr.animating);
        assert!(fr.layers.is_empty());
        // Transition depuis None : la nouvelle scene apparait progressivement.
        let fr = f.step(7.0, "rain", 2.0);
        assert!(fr.animating);
        assert_eq!(fr.layers.len(), 1);
        assert_eq!(fr.layers[0].0, "rain");
        assert!(fr.layers[0].1.abs() < 0.01);
        let fr = f.step(8.0, "rain", 2.0);
        assert!(fr.animating);
        assert!((fr.layers[0].1 - 0.5).abs() < 0.02);
        // Fondu 0 = changement instantane (dont None).
        let mut f2 = AmbientFade::default();
        f2.step(0.0, "rain", 0.0);
        let fr = f2.step(0.1, "none", 0.0);
        assert!(fr.layers.is_empty());
        assert!(!fr.animating);
        // Migration ancien format (plage debut/fin 0.3.20) -> creneaux.
        let mut old = Settings::default();
        old.ambient_scene = "rain2".into();
        old.ambient_schedule_enabled = true;
        old.ambient_schedule_start = "20:00".into();
        old.ambient_schedule_end = "07:00".into();
        old.migrate_ambient_schedule();
        assert_eq!(old.ambient_schedule.len(), 2);
        assert_eq!(old.ambient_schedule[0].scene, "rain2");
        assert_eq!(old.ambient_schedule[1].time, "07:00");
        assert_eq!(old.ambient_schedule[1].scene, "none");
    }

    #[test]
    fn frame_interval_throttles_when_session_idle() {
        let mut s = Settings::default();
        s.ambient_fps = 30.0;
        assert_eq!(frame_interval_us(&s, 0), 33_333);
        assert_eq!(frame_interval_us(&s, IDLE_THROTTLE_MS - 1), 33_333);
        assert_eq!(frame_interval_us(&s, IDLE_THROTTLE_MS), 100_000);
        // Une cadence deja basse n'est jamais relevee par le plafonnement.
        s.ambient_fps = 15.0;
        assert_eq!(frame_interval_us(&s, IDLE_THROTTLE_MS), 100_000);
        s.ambient_fps = 10.0;
        assert_eq!(frame_interval_us(&s, IDLE_THROTTLE_MS), 100_000);
    }

    #[test]
    fn thumbnail_source_is_one_fifth_of_screen() {
        assert_eq!(thumbnail_source_size(4480.0, 1439.0), (896.0, 288.0));
        assert_eq!(thumbnail_source_size(2560.0, 1440.0), (512.0, 288.0));
        // Taille minimale protegee pour les petits ecrans/test.
        assert_eq!(thumbnail_source_size(12.0, 12.0), (64.0, 64.0));
    }
}
