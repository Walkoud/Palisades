//! Plugin Ambient : scene procedurale plein ecran (pluie, orage, brouillard,
//! aurore boreale, neige, etoiles, braises) + textes libres + carte media.
//! Dessine en mode `overlay` (derriere les containers/icones du bureau) ou
//! dans une fenetre plein ecran dediee sur le moniteur choisi.

use crate::core::config::{AmbientText, Settings};
use crate::core::theme;
use crate::gadgets::nowplaying::{MediaCmd, MediaState};
use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use std::sync::mpsc::Sender;

pub const SCENES: [(&str, &str); 7] = [
    ("rain", "Rain"),
    ("thunderstorm", "Thunderstorm"),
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

/// Dessine la scene complete dans `rect` (coordonnees ecran), textes et carte
/// media. `cmd` a None = carte media purement visuelle (pas de clics).
/// Retourne true si le bouton fermer a ete clique (mode plein ecran).
pub fn draw_ambient(
    ui: &mut Ui,
    screen: Rect,
    s: &Settings,
    media: &MediaState,
    thumb: Option<&egui::TextureHandle>,
    cmd: Option<&Sender<MediaCmd>>,
    show_close: bool,
) -> bool {
    // Allocation pour que l'Area prenne bien toute la surface.
    let _ = ui.allocate_rect(screen, Sense::hover());
    let mut p = ui.painter().clone();
    p.set_clip_rect(screen);
    let t = ui.input(|i| i.time) as f32;
    let bg = theme::parse_color(&s.ambient_backdrop_color, (s.ambient_backdrop_opacity.clamp(0.0, 100.0) / 100.0) as f32);
    p.rect_filled(screen, CornerRadius::ZERO, bg);
    draw_scene(&p, screen, s, t);
    // Vignette (anneaux sombres depuis les bords).
    let v = (s.ambient_vignette / 100.0).clamp(0.0, 1.0);
    if v > 0.01 {
        let steps = 14;
        let max_inset = screen.width().min(screen.height()) * 0.22;
        for i in 0..steps {
            let f = i as f32 / steps as f32;
            let inset = max_inset * f;
            let r = screen.shrink(inset);
            let a = ((1.0 - f) * (1.0 - f) * v * 90.0 / steps as f32 * 4.0) as u8;
            p.rect_stroke(r, CornerRadius::ZERO, Stroke::new(max_inset / steps as f32 * 1.6, Color32::from_black_alpha(a.min(60))), egui::StrokeKind::Inside);
        }
    }
    draw_texts(&p, screen, &s.ambient_texts);
    if s.ambient_media_enabled {
        let mr = media_rect(screen, s);
        draw_media_card(ui, mr, media, thumb, cmd, s);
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
    fn media_rect_stays_on_screen() {
        let mut s = Settings::default();
        s.ambient_media_x = 150.0;
        s.ambient_media_y = -20.0;
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        let r = media_rect(screen, &s);
        assert!(screen.contains_rect(r), "{:?} not in {:?}", r, screen);
    }
}
