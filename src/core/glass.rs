//! Rendu verre / acrylique / liquid glass partagé par tous les éléments de
//! l'interface (conteneurs, gadgets, îlot, barre Now Playing, dashboard, menus).
//! Concepts repris de Wacisland (GEORGEWWWU/Wacisland) : fond de verre peu
//! opaque, reflet haut, ombre basse, dispersion chromatique cyan/magenta,
//! biseau lumineux (refraction), spéculaire + point de lumière, brillance au
//! survol. Aucune dépendance ni shader : peinture egui + flou OS pour les
//! fenêtres dédiées.

use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};

#[derive(Clone, Copy, Debug)]
pub struct GlassParams {
    pub bg_opacity: f32,
    pub specular: f32,
    pub refraction: f32,
    pub magnify: f32,
}

impl Default for GlassParams {
    fn default() -> Self {
        GlassParams {
            bg_opacity: 0.15,
            specular: 0.70,
            refraction: 0.80,
            magnify: 1.12,
        }
    }
}

pub const MAT_SOLID: u8 = 0;
pub const MAT_ACRYLIC: u8 = 1;
pub const MAT_LIQUID: u8 = 2;

pub fn material_id(name: &str) -> u8 {
    match name {
        "Acrylic" => MAT_ACRYLIC,
        "Liquid Glass" => MAT_LIQUID,
        _ => MAT_SOLID,
    }
}

// Style actif global (mis à jour par l'app à chaque frame) : permet aux cartes
// du dashboard et aux menus (fonctions libres sans config) de suivre le
// matériau choisi.
static ACTIVE_MAT: AtomicU8 = AtomicU8::new(MAT_LIQUID);
static ACTIVE_BG: AtomicU32 = AtomicU32::new(0x3E19_999A); // 0.15f32
static ACTIVE_SPEC: AtomicU32 = AtomicU32::new(0x3F33_3333); // 0.70f32
static ACTIVE_REFR: AtomicU32 = AtomicU32::new(0x3F4C_CCCD); // 0.80f32
static ACTIVE_MAG: AtomicU32 = AtomicU32::new(0x3F8F_5C29); // 1.12f32

pub fn set_active(material: &str, params: GlassParams) {
    ACTIVE_MAT.store(material_id(material), Ordering::Relaxed);
    ACTIVE_BG.store(params.bg_opacity.to_bits(), Ordering::Relaxed);
    ACTIVE_SPEC.store(params.specular.to_bits(), Ordering::Relaxed);
    ACTIVE_REFR.store(params.refraction.to_bits(), Ordering::Relaxed);
    ACTIVE_MAG.store(params.magnify.to_bits(), Ordering::Relaxed);
}

pub fn active_material() -> u8 {
    ACTIVE_MAT.load(Ordering::Relaxed)
}

pub fn active_params() -> GlassParams {
    GlassParams {
        bg_opacity: f32::from_bits(ACTIVE_BG.load(Ordering::Relaxed)),
        specular: f32::from_bits(ACTIVE_SPEC.load(Ordering::Relaxed)),
        refraction: f32::from_bits(ACTIVE_REFR.load(Ordering::Relaxed)),
        magnify: f32::from_bits(ACTIVE_MAG.load(Ordering::Relaxed)),
    }
}

fn with_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a.clamp(0.0, 255.0) as u8)
}

/// Peint un fond selon le matériau : Solid = aplat, Acrylic = fond dépoli
/// adouci + reflet, Liquid Glass = verre (fond peu opaque, reflet, ombre,
/// dispersion, biseau, spéculaire, point de lumière).
#[allow(clippy::too_many_arguments)]
pub fn paint_glass(
    p: &Painter,
    rect: Rect,
    corner: CornerRadius,
    radius: f32,
    base: Color32,
    border: Color32,
    mat: u8,
    params: &GlassParams,
    hover_t: f32,
) {
    let spec = params.specular.clamp(0.05, 1.0);
    let refr = params.refraction.clamp(0.05, 1.0);
    let mag = params.magnify.clamp(1.0, 1.5);
    let op_scale = (base.a() as f32 / 255.0).clamp(0.0, 1.0);
    match mat {
        MAT_ACRYLIC => {
            let a = op_scale * 0.88;
            p.rect_filled(rect, corner, with_alpha(base, a * 255.0));
            let top_h = (rect.height() * 0.45).max(6.0);
            p.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(rect.width(), top_h)),
                CornerRadius { nw: corner.nw, ne: corner.ne, sw: 0, se: 0 },
                Color32::from_white_alpha(((10.0 + 12.0 * spec + 10.0 * hover_t) * op_scale) as u8),
            );
            p.rect_stroke(
                rect.shrink(1.0),
                CornerRadius::same((radius - 1.0).max(0.0) as u8),
                Stroke::new(1.0, Color32::from_white_alpha((26.0 * op_scale) as u8)),
                StrokeKind::Inside,
            );
        }
        MAT_LIQUID => {
            let gbg = (params.bg_opacity.clamp(0.0, 0.8) * 1.6).clamp(0.0, 1.0);
            p.rect_filled(rect, corner, with_alpha(base, op_scale * gbg * 255.0));
            let top_h = (rect.height() * (0.42 + 0.06 * (mag - 1.0) / 0.5)).max(8.0);
            p.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(rect.width(), top_h)),
                CornerRadius { nw: corner.nw, ne: corner.ne, sw: 0, se: 0 },
                Color32::from_white_alpha(
                    ((20.0 + 40.0 * spec) * (1.0 + 0.45 * hover_t) * op_scale)
                        .clamp(0.0, 130.0) as u8,
                ),
            );
            let bot_h = (rect.height() * 0.35).max(6.0);
            p.rect_filled(
                Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - bot_h), rect.max),
                CornerRadius { nw: 0, ne: 0, sw: corner.sw, se: corner.se },
                Color32::from_black_alpha(((16.0 + 24.0 * refr) * op_scale) as u8),
            );
            let disp = ((10.0 + 24.0 * refr) * op_scale) as u8;
            p.rect_stroke(
                rect.shrink(0.5),
                corner,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(0x7D, 0xF3, 0xFF, disp)),
                StrokeKind::Inside,
            );
            p.rect_stroke(
                rect.shrink(1.5),
                CornerRadius::same((radius - 1.5).max(0.0) as u8),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0x9A, 0xD8, (disp as f32 * 0.55) as u8)),
                StrokeKind::Inside,
            );
            let bevel = 1.0 + refr * 3.0;
            let rim_a = ((55.0 + 110.0 * spec) * (1.0 + 0.35 * hover_t) * op_scale)
                .clamp(0.0, 220.0) as u8;
            let mut p_top = p.with_clip_rect(Rect::from_min_max(
                rect.min,
                Pos2::new(rect.max.x, rect.center().y),
            ));
            p_top.rect_stroke(
                rect.shrink(bevel),
                CornerRadius::same((radius - bevel).max(1.0) as u8),
                Stroke::new(1.2, Color32::from_white_alpha(rim_a)),
                StrokeKind::Inside,
            );
            if rect.width() > 40.0 && rect.height() > 18.0 {
                let glint_c = Pos2::new(rect.left() + 18.0, rect.top() + 4.5);
                let glint_r = (5.0 + 10.0 * spec * (1.0 + 0.4 * hover_t))
                    * (rect.width() / 400.0).clamp(0.5, 1.3);
                p.circle_filled(glint_c, glint_r, Color32::from_white_alpha((rim_a / 2).min(100)));
            }
            let _ = border;
        }
        _ => {
            p.rect_filled(rect, corner, base);
        }
    }
}

/// Couleur de fond adoucie pour les thèmes de verre (dashboard, menus, barres).
pub fn glass_fill(base: Color32, mat: u8, fallback_alpha: u8) -> Color32 {
    match mat {
        MAT_LIQUID => with_alpha(base, 205.0),
        MAT_ACRYLIC => with_alpha(base, 225.0),
        _ => with_alpha(base, fallback_alpha as f32),
    }
}
