use egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2,
};
use std::sync::mpsc::Sender;

#[derive(Clone, Debug, Default)]
pub struct MediaState {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub app: String,
    pub playing: bool,
    pub position_s: f64,
    pub duration_s: f64,
    pub thumbnail: Option<Vec<u8>>,
    /// Applications SMTC actives (AUMID) et source épinglée éventuelle.
    pub sources: Vec<String>,
    pub pinned: String,
    /// Palette de la pochette courante (couleurs adaptatives du widget).
    pub palette: Option<NpPalette>,
}

#[derive(Clone, Debug)]
pub enum MediaCmd {
    Toggle,
    Next,
    Previous,
    PinSource(Option<String>),
    Seek(f64),
}

impl MediaState {
    pub fn is_empty(&self) -> bool {
        self.title.is_empty()
    }
}

/// 5 layouts Now Playing (noms du .NET : Classic, Compact, Fluent, Taskbar, TaskbarSlim).
pub const LAYOUTS: [&str; 5] = ["Classic", "Compact", "Fluent", "Taskbar", "TaskbarSlim"];

/// Surfaces disponibles pour la carte Now Playing.
pub const STYLES: [&str; 4] = ["Glass", "Mica", "Transparent", "Minimal"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NpStyle {
    Glass,
    Mica,
    Transparent,
    Minimal,
}

impl NpStyle {
    pub fn from_name(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "mica" | "acrylic" => Self::Mica,
            "transparent" | "clear" => Self::Transparent,
            "minimal" | "flat" => Self::Minimal,
            _ => Self::Glass,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Glass => "Glass",
            Self::Mica => "Mica",
            Self::Transparent => "Transparent",
            Self::Minimal => "Minimal",
        }
    }
}

/// Palette neutre (blanc/gris/anthracite) propre a chaque surface ; l'accent
/// reste clair pour un rendu sobre, sans rose/bleu criards.
fn neutral_palette(style: NpStyle) -> (Color32, Color32, Color32, Color32) {
    match style {
        NpStyle::Glass => (
            Color32::from_rgba_unmultiplied(13, 16, 21, 246),
            Color32::from_rgb(244, 246, 249),
            Color32::from_rgb(226, 232, 240),
            Color32::from_rgba_unmultiplied(236, 240, 245, 210),
        ),
        NpStyle::Mica => (
            Color32::from_rgba_unmultiplied(28, 30, 35, 250),
            Color32::from_rgb(241, 243, 246),
            Color32::from_rgb(204, 212, 223),
            Color32::from_rgba_unmultiplied(224, 229, 237, 215),
        ),
        NpStyle::Transparent => (
            Color32::from_rgba_unmultiplied(8, 10, 14, 60),
            Color32::WHITE,
            Color32::from_rgb(240, 243, 247),
            Color32::from_rgba_unmultiplied(255, 255, 255, 210),
        ),
        NpStyle::Minimal => (
            Color32::from_rgba_unmultiplied(0, 0, 0, 0),
            Color32::from_rgb(250, 250, 252),
            Color32::from_rgb(240, 243, 247),
            Color32::from_rgba_unmultiplied(255, 255, 255, 220),
        ),
    }
}

/// Resout la surface, le mode de couleurs et la palette effective.
pub fn resolve_style(
    style_name: &str,
    neutral: bool,
    dark: bool,
    bg_hex: &str,
    fg_hex: &str,
    accent_hex: &str,
    buttons_hex: &str,
) -> (NpStyle, Color32, Color32, Color32, Color32) {
    let style = NpStyle::from_name(style_name);
    if neutral {
        let (bg, fg, accent, buttons) = neutral_palette(style);
        return (style, bg, fg, accent, buttons);
    }
    let bg = if dark {
        Color32::from_rgb(8, 12, 18)
    } else {
        crate::core::theme::parse_color(bg_hex, 0.95)
    };
    let fg = if dark {
        Color32::WHITE
    } else {
        crate::core::theme::parse_color(fg_hex, 1.0)
    };
    let accent = crate::core::theme::parse_color(accent_hex, 1.0);
    let buttons = crate::core::theme::parse_color(buttons_hex, 1.0);
    (style, bg, fg, accent, buttons)
}

/// Palette extraite de la pochette de l'album (couleurs moyenne, dominante,
/// vive, douce, sombre, claire) pour l'adaptation automatique des couleurs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpPalette {
    pub average: Color32,
    pub dominant: Color32,
    pub vibrant: Color32,
    pub muted: Color32,
    pub dark: Color32,
    pub light: Color32,
}

impl Default for NpPalette {
    fn default() -> Self {
        Self {
            average: Color32::from_rgb(40, 44, 54),
            dominant: Color32::from_rgb(40, 44, 54),
            vibrant: Color32::from_rgb(125, 211, 252),
            muted: Color32::from_rgb(90, 96, 110),
            dark: Color32::from_rgb(16, 18, 24),
            light: Color32::from_rgb(230, 232, 238),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpColorSource {
    Average,
    Dominant,
    Vibrant,
    Muted,
    Dark,
    Light,
}

impl NpColorSource {
    pub const ALL: [NpColorSource; 6] = [
        Self::Average,
        Self::Dominant,
        Self::Vibrant,
        Self::Muted,
        Self::Dark,
        Self::Light,
    ];
    pub fn from_name(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "dominant" => Self::Dominant,
            "vibrant" => Self::Vibrant,
            "muted" => Self::Muted,
            "dark" => Self::Dark,
            "light" => Self::Light,
            _ => Self::Average,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Average => "Average",
            Self::Dominant => "Dominant",
            Self::Vibrant => "Vibrant",
            Self::Muted => "Muted",
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpButtonStyle {
    Glass,
    Solid,
    Outline,
    Flat,
    Neon,
}

impl NpButtonStyle {
    pub const ALL: [NpButtonStyle; 5] = [
        Self::Glass,
        Self::Solid,
        Self::Outline,
        Self::Flat,
        Self::Neon,
    ];
    pub fn from_name(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "solid" => Self::Solid,
            "outline" => Self::Outline,
            "flat" => Self::Flat,
            "neon" => Self::Neon,
            _ => Self::Glass,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Glass => "Glass",
            Self::Solid => "Solid",
            Self::Outline => "Outline",
            Self::Flat => "Flat",
            Self::Neon => "Neon",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpAdaptive {
    pub enabled: bool,
    pub source: NpColorSource,
    /// Intensité de la couleur de l'album dans les couleurs du widget (0..1).
    pub strength: f32,
    /// Assombrissement du fond tiré de l'album (0..1).
    pub darken: f32,
    pub bg: bool,
    pub text: bool,
    pub accent: bool,
    pub buttons: bool,
    pub border: bool,
    pub glow: bool,
}

impl Default for NpAdaptive {
    fn default() -> Self {
        Self {
            enabled: false,
            source: NpColorSource::Average,
            strength: 0.7,
            darken: 0.5,
            bg: true,
            text: true,
            accent: true,
            buttons: true,
            border: true,
            glow: true,
        }
    }
}

impl NpPalette {
    pub fn pick(&self, source: NpColorSource) -> Color32 {
        match source {
            NpColorSource::Average => self.average,
            NpColorSource::Dominant => self.dominant,
            NpColorSource::Vibrant => self.vibrant,
            NpColorSource::Muted => self.muted,
            NpColorSource::Dark => self.dark,
            NpColorSource::Light => self.light,
        }
    }

    /// Échantillonne la pochette (sous-échantillonnage ~64x64) et calcule les
    /// couleurs représentatives.
    pub fn from_rgba(img: &image::RgbaImage) -> Self {
        let (w, h) = img.dimensions();
        if w == 0 || h == 0 {
            return Self::default();
        }
        let step_x = (w / 64).max(1);
        let step_y = (h / 64).max(1);
        let mut sum = (0u64, 0u64, 0u64);
        let mut n = 0u64;
        let mut bins: std::collections::HashMap<u16, (u64, u64, u64, u64)> =
            std::collections::HashMap::new();
        let mut dark = (f32::MAX, Color32::BLACK);
        let mut light = (-1.0f32, Color32::WHITE);
        let mut y = 0u32;
        while y < h {
            let mut x = 0u32;
            while x < w {
                let px = img.get_pixel(x, y);
                let [r, g, b, a] = px.0;
                if a >= 128 {
                    sum.0 += r as u64;
                    sum.1 += g as u64;
                    sum.2 += b as u64;
                    let key = (((r >> 4) as u16) << 8) | (((g >> 4) as u16) << 4) | ((b >> 4) as u16);
                    let e = bins.entry(key).or_insert((0, 0, 0, 0));
                    e.0 += r as u64;
                    e.1 += g as u64;
                    e.2 += b as u64;
                    e.3 += 1;
                    let l = 0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32;
                    if l < dark.0 {
                        dark = (l, Color32::from_rgb(r, g, b));
                    }
                    if l > light.0 {
                        light = (l, Color32::from_rgb(r, g, b));
                    }
                    n += 1;
                }
                x += step_x;
            }
            y += step_y;
        }
        if n == 0 {
            return Self::default();
        }
        let average = Color32::from_rgb(
            (sum.0 / n) as u8,
            (sum.1 / n) as u8,
            (sum.2 / n) as u8,
        );
        let mut dominant = average;
        let mut dom_count = 0u64;
        let mut vibrant = average;
        let mut vib_score = -1.0f32;
        let mut muted = average;
        let mut muted_sat = 2.0f32;
        let total = n as f32;
        for e in bins.values() {
            let c = e.3.max(1);
            let r = (e.0 / c) as u8;
            let g = (e.1 / c) as u8;
            let b = (e.2 / c) as u8;
            if c > dom_count {
                dom_count = c;
                dominant = Color32::from_rgb(r, g, b);
            }
            let mx = r.max(g).max(b) as f32;
            let mn = r.min(g).min(b) as f32;
            let sat = if mx > 1.0 { (mx - mn) / mx } else { 0.0 };
            let luma = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32) / 255.0;
            let weight = if luma < 0.10 { 0.35 } else { 1.0 };
            let score = (c as f32 / total) * (0.20 + sat * sat) * weight;
            if score > vib_score {
                vib_score = score;
                vibrant = Color32::from_rgb(r, g, b);
            }
            if c as f32 >= total * 0.03 && sat < muted_sat {
                muted_sat = sat;
                muted = Color32::from_rgb(r, g, b);
            }
        }
        let vibrant = brighten_color(vibrant, 1.15);
        Self {
            average,
            dominant,
            vibrant,
            muted,
            dark: dark.1,
            light: light.1,
        }
    }
}

/// Mélange les canaux RVB de `base` vers `target` sans toucher l'alpha de base.
fn mix_rgb_keep_alpha(base: Color32, target: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        l(base.r(), target.r()),
        l(base.g(), target.g()),
        l(base.b(), target.b()),
        base.a(),
    )
}

fn brighten_color(c: Color32, k: f32) -> Color32 {
    let ch = |v: u8| ((v as f32 * k).clamp(0.0, 255.0)).round() as u8;
    Color32::from_rgb(ch(c.r()), ch(c.g()), ch(c.b()))
}

fn darken_color(c: Color32, amount: f32) -> Color32 {
    let k = (1.0 - amount.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let ch = |v: u8| (v as f32 * k).clamp(0.0, 255.0).round() as u8;
    Color32::from_rgb(ch(c.r()), ch(c.g()), ch(c.b()))
}

/// Apparence d'un widget Now Playing du bureau, avec surcharges stockées dans
/// son `custom` (propres au widget) et repli sur les réglages de la barre de
/// tâches tant qu'une option n'a pas été modifiée individuellement.
#[derive(Clone, Debug, PartialEq)]
pub struct NpAppearance {
    pub layout: String,
    pub style: String,
    pub neutral_colors: bool,
    pub dark_mode: bool,
    pub show_seek_bar: bool,
    pub show_controls: bool,
    pub play_between: bool,
    pub show_prev: bool,
    pub show_play: bool,
    pub show_next: bool,
    pub show_app_label: bool,
    pub show_cover: bool,
    pub bg_color: String,
    pub text_color: String,
    pub accent_color: String,
    pub buttons_color: String,
    // Couleurs adaptatives depuis la pochette.
    pub adaptive: NpAdaptive,
    // Pochette.
    pub cover_full: bool,
    pub cover_scale: f32,
    pub cover_aspect: f32,
    pub cover_radius: f32,
    pub cover_glow: f32,
    pub cover_glow_color: String,
    pub cover_border_width: f32,
    pub cover_border_color: String,
    pub cover_shadow: bool,
    // Boutons, texte, progression.
    pub button_style: String,
    pub button_scale: f32,
    pub text_scale: f32,
    pub seek_scale: f32,
}

impl NpAppearance {
    pub fn from_settings(s: &crate::core::config::Settings) -> Self {
        Self {
            layout: s.nowplaying_layout.clone(),
            style: s.nowplaying_style.clone(),
            neutral_colors: s.nowplaying_neutral_colors,
            dark_mode: s.nowplaying_dark_mode,
            show_seek_bar: s.nowplaying_show_seek_bar,
            show_controls: s.nowplaying_show_controls,
            play_between: true,
            show_prev: true,
            show_play: true,
            show_next: true,
            show_app_label: s.nowplaying_show_app_label,
            show_cover: s.nowplaying_show_cover,
            bg_color: s.nowplaying_bg_color.clone(),
            text_color: s.nowplaying_text_color.clone(),
            accent_color: s.nowplaying_accent_color.clone(),
            buttons_color: s.nowplaying_buttons_color.clone(),
            adaptive: NpAdaptive::default(),
            cover_full: false,
            cover_scale: 1.0,
            cover_aspect: 1.0,
            cover_radius: -1.0,
            cover_glow: 100.0,
            cover_glow_color: String::new(),
            cover_border_width: 1.0,
            cover_border_color: String::new(),
            cover_shadow: true,
            button_style: "Glass".to_string(),
            button_scale: 1.0,
            text_scale: 1.0,
            seek_scale: 1.0,
        }
    }

    /// Apparence effective d'un widget : `custom` prime, sinon réglages globaux
    /// (utilisés par la barre de tâches et servant de valeurs par défaut).
    pub fn resolve(custom: &serde_json::Value, s: &crate::core::config::Settings) -> Self {
        let mut a = Self::from_settings(s);
        let str_of = |k: &str| custom.get(k).and_then(|v| v.as_str());
        let bool_of = |k: &str| custom.get(k).and_then(|v| v.as_bool());
        let f32_of = |k: &str| custom.get(k).and_then(|v| v.as_f64()).map(|v| v as f32);
        if let Some(v) = str_of("layout") {
            a.layout = v.to_string();
        }
        if let Some(v) = str_of("style") {
            a.style = v.to_string();
        }
        if let Some(v) = bool_of("neutral_colors") {
            a.neutral_colors = v;
        }
        if let Some(v) = bool_of("dark_mode") {
            a.dark_mode = v;
        }
        if let Some(v) = bool_of("show_seek_bar") {
            a.show_seek_bar = v;
        }
        if let Some(v) = bool_of("show_controls") {
            a.show_controls = v;
        }
        if let Some(v) = bool_of("play_between") {
            a.play_between = v;
        }
        if let Some(v) = bool_of("show_prev") {
            a.show_prev = v;
        }
        if let Some(v) = bool_of("show_play") {
            a.show_play = v;
        }
        if let Some(v) = bool_of("show_next") {
            a.show_next = v;
        }
        if let Some(v) = bool_of("show_app_label") {
            a.show_app_label = v;
        }
        if let Some(v) = bool_of("show_cover") {
            a.show_cover = v;
        }
        if let Some(v) = str_of("bg_color").filter(|v| !v.is_empty()) {
            a.bg_color = v.to_string();
        }
        if let Some(v) = str_of("text_color").filter(|v| !v.is_empty()) {
            a.text_color = v.to_string();
        }
        if let Some(v) = str_of("accent_color").filter(|v| !v.is_empty()) {
            a.accent_color = v.to_string();
        }
        if let Some(v) = str_of("buttons_color").filter(|v| !v.is_empty()) {
            a.buttons_color = v.to_string();
        }
        if let Some(v) = bool_of("adaptive") {
            a.adaptive.enabled = v;
        }
        if let Some(v) = str_of("adaptive_source") {
            a.adaptive.source = NpColorSource::from_name(v);
        }
        if let Some(v) = f32_of("adaptive_strength") {
            a.adaptive.strength = (v / 100.0).clamp(0.0, 1.0);
        }
        if let Some(v) = f32_of("adaptive_darken") {
            a.adaptive.darken = (v / 100.0).clamp(0.0, 1.0);
        }
        for (key, slot) in [
            ("adaptive_bg", &mut a.adaptive.bg),
            ("adaptive_text", &mut a.adaptive.text),
            ("adaptive_accent", &mut a.adaptive.accent),
            ("adaptive_buttons", &mut a.adaptive.buttons),
            ("adaptive_border", &mut a.adaptive.border),
            ("adaptive_glow", &mut a.adaptive.glow),
        ] {
            if let Some(v) = bool_of(key) {
                *slot = v;
            }
        }
        if let Some(v) = bool_of("cover_full") {
            a.cover_full = v;
        }
        if let Some(v) = f32_of("cover_scale") {
            a.cover_scale = v.clamp(0.4, 2.5);
        }
        if let Some(v) = f32_of("cover_aspect") {
            a.cover_aspect = v.clamp(0.4, 2.5);
        }
        if let Some(v) = f32_of("cover_radius") {
            a.cover_radius = v.clamp(-1.0, 64.0);
        }
        if let Some(v) = f32_of("cover_glow") {
            a.cover_glow = v.clamp(0.0, 150.0);
        }
        if let Some(v) = str_of("cover_glow_color") {
            a.cover_glow_color = v.to_string();
        }
        if let Some(v) = f32_of("cover_border_width") {
            a.cover_border_width = v.clamp(0.0, 8.0);
        }
        if let Some(v) = str_of("cover_border_color") {
            a.cover_border_color = v.to_string();
        }
        if let Some(v) = bool_of("cover_shadow") {
            a.cover_shadow = v;
        }
        if let Some(v) = str_of("button_style") {
            a.button_style = NpButtonStyle::from_name(v).name().to_string();
        }
        if let Some(v) = f32_of("button_scale") {
            a.button_scale = v.clamp(0.6, 1.6);
        }
        if let Some(v) = f32_of("text_scale") {
            a.text_scale = v.clamp(0.6, 1.8);
        }
        if let Some(v) = f32_of("seek_scale") {
            a.seek_scale = v.clamp(0.5, 2.5);
        }
        a
    }
}

/// Enregistre l'apparence dans le `custom` du widget (toutes les clés, pour
/// que le widget soit indépendant des réglages de la barre de tâches).
pub fn store_appearance(custom: &mut serde_json::Value, a: &NpAppearance) {
    if !custom.is_object() {
        *custom = serde_json::json!({});
    }
    if let Some(obj) = custom.as_object_mut() {
        obj.insert("layout".into(), serde_json::json!(a.layout));
        obj.insert("style".into(), serde_json::json!(a.style));
        obj.insert("neutral_colors".into(), serde_json::json!(a.neutral_colors));
        obj.insert("dark_mode".into(), serde_json::json!(a.dark_mode));
        obj.insert("show_seek_bar".into(), serde_json::json!(a.show_seek_bar));
        obj.insert("show_controls".into(), serde_json::json!(a.show_controls));
        obj.insert("play_between".into(), serde_json::json!(a.play_between));
        obj.insert("show_prev".into(), serde_json::json!(a.show_prev));
        obj.insert("show_play".into(), serde_json::json!(a.show_play));
        obj.insert("show_next".into(), serde_json::json!(a.show_next));
        obj.insert("show_app_label".into(), serde_json::json!(a.show_app_label));
        obj.insert("show_cover".into(), serde_json::json!(a.show_cover));
        obj.insert("bg_color".into(), serde_json::json!(a.bg_color));
        obj.insert("text_color".into(), serde_json::json!(a.text_color));
        obj.insert("accent_color".into(), serde_json::json!(a.accent_color));
        obj.insert("buttons_color".into(), serde_json::json!(a.buttons_color));
        obj.insert("adaptive".into(), serde_json::json!(a.adaptive.enabled));
        obj.insert("adaptive_source".into(), serde_json::json!(a.adaptive.source.name()));
        obj.insert("adaptive_strength".into(), serde_json::json!((a.adaptive.strength * 100.0).round()));
        obj.insert("adaptive_darken".into(), serde_json::json!((a.adaptive.darken * 100.0).round()));
        obj.insert("adaptive_bg".into(), serde_json::json!(a.adaptive.bg));
        obj.insert("adaptive_text".into(), serde_json::json!(a.adaptive.text));
        obj.insert("adaptive_accent".into(), serde_json::json!(a.adaptive.accent));
        obj.insert("adaptive_buttons".into(), serde_json::json!(a.adaptive.buttons));
        obj.insert("adaptive_border".into(), serde_json::json!(a.adaptive.border));
        obj.insert("adaptive_glow".into(), serde_json::json!(a.adaptive.glow));
        obj.insert("cover_full".into(), serde_json::json!(a.cover_full));
        obj.insert("cover_scale".into(), serde_json::json!(a.cover_scale));
        obj.insert("cover_aspect".into(), serde_json::json!(a.cover_aspect));
        obj.insert("cover_radius".into(), serde_json::json!(a.cover_radius));
        obj.insert("cover_glow".into(), serde_json::json!(a.cover_glow));
        obj.insert("cover_glow_color".into(), serde_json::json!(a.cover_glow_color));
        obj.insert("cover_border_width".into(), serde_json::json!(a.cover_border_width));
        obj.insert("cover_border_color".into(), serde_json::json!(a.cover_border_color));
        obj.insert("cover_shadow".into(), serde_json::json!(a.cover_shadow));
        obj.insert("button_style".into(), serde_json::json!(a.button_style));
        obj.insert("button_scale".into(), serde_json::json!(a.button_scale));
        obj.insert("text_scale".into(), serde_json::json!(a.text_scale));
        obj.insert("seek_scale".into(), serde_json::json!(a.seek_scale));
    }
}

/// Enregistre uniquement les options avancées de la barre des tâches
/// (adaptatif, pochette, boutons, texte, progression) sans figer layout,
/// style et couleurs, qui restent pilotés par les réglages globaux.
pub fn store_bar_extras(custom: &mut serde_json::Value, a: &NpAppearance) {
    if !custom.is_object() {
        *custom = serde_json::json!({});
    }
    if let Some(obj) = custom.as_object_mut() {
        obj.insert("adaptive".into(), serde_json::json!(a.adaptive.enabled));
        obj.insert("adaptive_source".into(), serde_json::json!(a.adaptive.source.name()));
        obj.insert("adaptive_strength".into(), serde_json::json!((a.adaptive.strength * 100.0).round()));
        obj.insert("adaptive_darken".into(), serde_json::json!((a.adaptive.darken * 100.0).round()));
        obj.insert("adaptive_bg".into(), serde_json::json!(a.adaptive.bg));
        obj.insert("adaptive_text".into(), serde_json::json!(a.adaptive.text));
        obj.insert("adaptive_accent".into(), serde_json::json!(a.adaptive.accent));
        obj.insert("adaptive_buttons".into(), serde_json::json!(a.adaptive.buttons));
        obj.insert("adaptive_border".into(), serde_json::json!(a.adaptive.border));
        obj.insert("adaptive_glow".into(), serde_json::json!(a.adaptive.glow));
        obj.insert("cover_full".into(), serde_json::json!(a.cover_full));
        obj.insert("cover_scale".into(), serde_json::json!(a.cover_scale));
        obj.insert("cover_aspect".into(), serde_json::json!(a.cover_aspect));
        obj.insert("cover_radius".into(), serde_json::json!(a.cover_radius));
        obj.insert("cover_glow".into(), serde_json::json!(a.cover_glow));
        obj.insert("cover_glow_color".into(), serde_json::json!(a.cover_glow_color));
        obj.insert("cover_border_width".into(), serde_json::json!(a.cover_border_width));
        obj.insert("cover_border_color".into(), serde_json::json!(a.cover_border_color));
        obj.insert("cover_shadow".into(), serde_json::json!(a.cover_shadow));
        obj.insert("button_style".into(), serde_json::json!(a.button_style));
        obj.insert("button_scale".into(), serde_json::json!(a.button_scale));
        obj.insert("play_between".into(), serde_json::json!(a.play_between));
        obj.insert("show_prev".into(), serde_json::json!(a.show_prev));
        obj.insert("show_play".into(), serde_json::json!(a.show_play));
        obj.insert("show_next".into(), serde_json::json!(a.show_next));
        obj.insert("text_scale".into(), serde_json::json!(a.text_scale));
        obj.insert("seek_scale".into(), serde_json::json!(a.seek_scale));
    }
}

/// Applique une action de menu `wnp_*` (réglages du widget bureau uniquement)
/// à son `custom`. Renvoie false si l'action n'est pas reconnue.
pub fn apply_custom_menu_action(
    custom: &mut serde_json::Value,
    id: &str,
    s: &crate::core::config::Settings,
) -> bool {
    let cur = NpAppearance::resolve(custom, s);
    let mut a = cur.clone();
    let handled = if let Some(v) = id.strip_prefix("wnp_layout:") {
        a.layout = v.to_string();
        true
    } else if let Some(v) = id.strip_prefix("wnp_style:") {
        a.style = v.to_string();
        true
    } else if let Some(hex) = id.strip_prefix("wnp_accent:") {
        a.accent_color = hex.to_string();
        true
    } else if let Some(hex) = id.strip_prefix("wnp_buttons:") {
        a.buttons_color = hex.to_string();
        true
    } else if let Some(hex) = id.strip_prefix("wnp_text:") {
        a.text_color = hex.to_string();
        true
    } else {
        match id {
            "wnp_show_seek" => a.show_seek_bar = !cur.show_seek_bar,
            "wnp_show_controls" => a.show_controls = !cur.show_controls,
            "wnp_show_app" => a.show_app_label = !cur.show_app_label,
            "wnp_show_cover" => a.show_cover = !cur.show_cover,
            "wnp_neutral" => a.neutral_colors = !cur.neutral_colors,
            "wnp_dark" => a.dark_mode = !cur.dark_mode,
            "wnp_adaptive" => a.adaptive.enabled = !cur.adaptive.enabled,
            _ => return false,
        }
        true
    };
    if handled {
        store_appearance(custom, &a);
    }
    handled
}

/// Couleur hexadécimale optionnelle (`""` = automatique).
fn opt_hex(s: &str) -> Option<Color32> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(crate::core::theme::parse_color(t, 1.0))
    }
}

impl NpAppearance {
    /// Recopie les options d'apparence (options d'affichage, couleurs
    /// adaptatives, pochette, boutons, échelle du texte/progression) dans les
    /// options de rendu. Les couleurs finales (style, fond, bordure) sont
    /// résolues par l'appelant.
    pub fn apply_to_options(&self, mut opts: NpOptions) -> NpOptions {
        opts.show_seek_bar = self.show_seek_bar;
        opts.show_controls = self.show_controls;
        opts.play_between = self.play_between;
        opts.show_prev = self.show_prev;
        opts.show_play = self.show_play;
        opts.show_next = self.show_next;
        opts.show_app_label = self.show_app_label;
        opts.show_cover = self.show_cover;
        opts.adaptive = self.adaptive;
        opts.cover_full = self.cover_full;
        opts.cover_scale = self.cover_scale;
        opts.cover_aspect = self.cover_aspect;
        opts.cover_radius = self.cover_radius;
        opts.cover_glow = self.cover_glow;
        opts.cover_glow_color = opt_hex(&self.cover_glow_color);
        opts.cover_border_width = self.cover_border_width;
        opts.cover_border_color = opt_hex(&self.cover_border_color);
        opts.cover_shadow = self.cover_shadow;
        opts.button_style = NpButtonStyle::from_name(&self.button_style);
        opts.button_scale = self.button_scale;
        opts.text_scale = self.text_scale;
        opts.seek_scale = self.seek_scale;
        opts
    }
}

/// Apparence résolue passée au rendu (couleurs finales + options visuelles).
#[derive(Clone, Copy)]
pub struct NpOptions {
    pub show_seek_bar: bool,
    pub show_controls: bool,
    pub play_between: bool,
    pub show_prev: bool,
    pub show_play: bool,
    pub show_next: bool,
    pub show_app_label: bool,
    pub show_cover: bool,
    pub buttons: egui::Color32,
    pub style: NpStyle,
    /// Rayon des coins (0..=60) ; valeur négative = rayon auto de la surface.
    pub corner_radius: f32,
    /// Opacité du fond de la carte (0..=1), pilotée par « Bg Opacity ».
    /// Le texte et les contrôles restent lisibles même à 0.
    pub opacity: f32,
    /// Couleur de fond personnalisée du widget (surcharge le style).
    pub bg_override: Option<egui::Color32>,
    /// Bordure personnalisée du widget : `Some((couleur, épaisseur))` remplace
    /// le liseré du style (épaisseur 0 = aucun liseré).
    pub border_override: Option<(egui::Color32, f32)>,
    /// Palette de la pochette pour les couleurs adaptatives.
    pub palette: Option<NpPalette>,
    pub adaptive: NpAdaptive,
    // Pochette personnalisable.
    pub cover_full: bool,
    pub cover_scale: f32,
    pub cover_aspect: f32,
    pub cover_radius: f32,
    pub cover_glow: f32,
    pub cover_glow_color: Option<egui::Color32>,
    pub cover_border_width: f32,
    pub cover_border_color: Option<egui::Color32>,
    pub cover_shadow: bool,
    // Contrôles, texte, progression.
    pub button_style: NpButtonStyle,
    pub button_scale: f32,
    pub text_scale: f32,
    pub seek_scale: f32,
}

impl Default for NpOptions {
    fn default() -> Self {
        Self {
            show_seek_bar: true,
            show_controls: true,
            play_between: true,
            show_prev: true,
            show_play: true,
            show_next: true,
            show_app_label: true,
            show_cover: true,
            buttons: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 160),
            style: NpStyle::Glass,
            corner_radius: -1.0,
            opacity: 1.0,
            bg_override: None,
            border_override: None,
            palette: None,
            adaptive: NpAdaptive::default(),
            cover_full: false,
            cover_scale: 1.0,
            cover_aspect: 1.0,
            cover_radius: -1.0,
            cover_glow: 100.0,
            cover_glow_color: None,
            cover_border_width: 1.0,
            cover_border_color: None,
            cover_shadow: true,
            button_style: NpButtonStyle::Glass,
            button_scale: 1.0,
            text_scale: 1.0,
            seek_scale: 1.0,
        }
    }
}

/// Wrapper historique (layout Classic, couleurs d'origine).
#[allow(dead_code)]
pub fn draw(
    ui: &mut egui::Ui,
    state: &MediaState,
    cmd: &Sender<MediaCmd>,
    thumb: Option<&egui::TextureHandle>,
    bar_enabled: &mut bool,
) {
    draw_styled(
        ui,
        state,
        cmd,
        thumb,
        bar_enabled,
        "Classic",
        egui::Color32::from_rgb(16, 20, 24),
        egui::Color32::from_rgb(0xF0, 0xF0, 0xF0),
        egui::Color32::from_rgb(125, 211, 252),
        &NpOptions::default(),
    );
}

fn with_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * a.clamp(0.0, 1.0)) as u8)
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

pub(crate) fn ink_on(c: Color32) -> Color32 {
    let luma = (0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32) / 255.0;
    if luma > 0.55 {
        Color32::from_rgb(11, 16, 24)
    } else {
        Color32::WHITE
    }
}

fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

/// Nom lisible pour une appli SMTC : les AUMID (`Brave.UserData.Profile1`,
/// `Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic`, `Spotify.exe`) sont
/// ramenés à un nom court et propre.
pub(crate) fn pretty_app(app: &str) -> String {
    let raw = app.trim();
    if raw.is_empty() {
        return String::new();
    }
    let lower = raw.to_ascii_lowercase();
    let known = [
        ("zunemusic", "Media Player"),
        ("zunevideo", "Movies & TV"),
        ("spotify", "Spotify"),
        ("msedge", "Edge"),
        ("chrome", "Chrome"),
        ("firefox", "Firefox"),
        ("brave", "Brave"),
        ("vlc", "VLC"),
        ("foobar", "foobar2000"),
        ("musicbee", "MusicBee"),
        ("applemusic", "Apple Music"),
        ("itunes", "iTunes"),
        ("amazonmusic", "Amazon Music"),
        ("deezer", "Deezer"),
        ("tidal", "TIDAL"),
        ("youtube", "YouTube"),
    ];
    for (needle, label) in known {
        if lower.contains(needle) {
            return label.to_string();
        }
    }
    let before_bang = raw.split('!').next().unwrap_or(raw);
    let no_exe = before_bang
        .strip_suffix(".exe")
        .or_else(|| before_bang.strip_suffix(".EXE"))
        .unwrap_or(before_bang);
    let first = no_exe.split('.').next().unwrap_or(no_exe).trim();
    let first = first.split('_').next().unwrap_or(first).trim();
    if first.is_empty() {
        raw.to_string()
    } else {
        first.to_string()
    }
}

fn measure(p: &Painter, text: &str, font: &FontId) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    p.layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE).size().x
}

/// Tronque avec `…` pour tenir dans `max_w` pixels.
fn fit_text(p: &Painter, text: &str, font: &FontId, max_w: f32) -> String {
    if text.is_empty() || max_w <= 4.0 {
        return String::new();
    }
    if measure(p, text, font) <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let mut s: String = chars[..mid].iter().collect();
        s.push('…');
        if measure(p, &s, font) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut s: String = chars[..lo].iter().collect();
    s.push('…');
    s
}

fn put_text(p: &Painter, pos: Pos2, align: Align2, text: &str, font: FontId, color: Color32, shadow: bool) {
    if shadow {
        let sa = (color.a() as f32 * 0.6).clamp(40.0, 160.0) as u8;
        p.text(
            pos + Vec2::new(0.0, 1.2),
            align,
            text,
            font.clone(),
            Color32::from_black_alpha(sa),
        );
    }
    p.text(pos, align, text, font, color);
}

fn draw_note(p: &Painter, c: Pos2, s: f32, color: Color32) {
    p.circle_filled(Pos2::new(c.x - s * 0.18, c.y + s * 0.22), s * 0.115, color);
    p.circle_filled(Pos2::new(c.x + s * 0.235, c.y + s * 0.14), s * 0.115, color);
    p.rect_filled(
        Rect::from_min_size(Pos2::new(c.x - s * 0.10, c.y - s * 0.26), Vec2::new(s * 0.05, s * 0.48)),
        CornerRadius::same(1),
        color,
    );
    p.rect_filled(
        Rect::from_min_size(Pos2::new(c.x + s * 0.30, c.y - s * 0.34), Vec2::new(s * 0.05, s * 0.48)),
        CornerRadius::same(1),
        color,
    );
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(c.x - s * 0.10, c.y - s * 0.30),
            Pos2::new(c.x + s * 0.35, c.y - s * 0.38),
            Pos2::new(c.x + s * 0.35, c.y - s * 0.27),
            Pos2::new(c.x - s * 0.10, c.y - s * 0.19),
        ],
        color,
        Stroke::NONE,
    ));
}

fn draw_ghost_art(p: &Painter, rect: Rect, accent: Color32, fg: Color32) {
    let rr = CornerRadius::same((rect.width() * 0.19).clamp(6.0, 16.0) as u8);
    p.rect_filled(rect, rr, with_alpha(fg, 0.06));
    p.circle_filled(rect.center(), rect.width() * 0.30, with_alpha(accent, 0.08));
    p.rect_stroke(rect, rr, Stroke::new(1.0, with_alpha(fg, 0.14)), egui::StrokeKind::Inside);
    draw_note(p, rect.center(), rect.width() * 0.62, with_alpha(accent, 0.82));
}

#[derive(Clone, Copy)]
pub(crate) struct CoverOpts {
    /// Rayon des coins ; négatif = rayon auto.
    pub(crate) radius: f32,
    /// Intensité du halo autour de la pochette en pourcentage (100 = normal).
    pub(crate) glow: f32,
    pub(crate) glow_color: Color32,
    pub(crate) border_width: f32,
    pub(crate) border_color: Option<Color32>,
    pub(crate) shadow: bool,
}

impl CoverOpts {
    fn for_thumb(accent: Color32) -> Self {
        Self {
            radius: -1.0,
            glow: 100.0,
            glow_color: accent,
            border_width: 1.0,
            border_color: None,
            shadow: true,
        }
    }
    pub(crate) fn from_appearance(a: &NpAppearance, glow_color: Color32) -> Self {
        Self {
            radius: a.cover_radius,
            glow: a.cover_glow,
            glow_color: opt_hex(&a.cover_glow_color).unwrap_or(glow_color),
            border_width: a.cover_border_width,
            border_color: opt_hex(&a.cover_border_color),
            shadow: a.cover_shadow,
        }
    }
}

/// Couleurs finales après adaptation éventuelle à la palette de la pochette.
pub(crate) struct NpAdapted {
    pub bg: Color32,
    pub fg: Color32,
    pub accent: Color32,
    pub buttons: Color32,
    pub custom_bg: bool,
    pub border_override: Option<(Color32, f32)>,
    pub glow_color: Color32,
}

pub(crate) fn adapt_colors(
    base_shell_bg: Color32,
    fg: Color32,
    accent: Color32,
    buttons: Color32,
    border_override: Option<(Color32, f32)>,
    glow_color: Color32,
    opts: &NpOptions,
    minimal: bool,
) -> NpAdapted {
    let mut out = NpAdapted {
        bg: base_shell_bg,
        fg,
        accent,
        buttons,
        custom_bg: opts.bg_override.is_some(),
        border_override,
        glow_color,
    };
    if opts.adaptive.enabled {
        if let Some(pal) = opts.palette {
            let picked = pal.pick(opts.adaptive.source);
            let s = opts.adaptive.strength.clamp(0.0, 1.0);
            let ad_bg = darken_color(picked, opts.adaptive.darken);
            if opts.adaptive.bg {
                out.bg = mix_rgb_keep_alpha(base_shell_bg, ad_bg, s);
                out.custom_bg = true;
            }
            let ref_bg = if out.custom_bg {
                out.bg
            } else if minimal {
                Color32::from_rgb(16, 18, 24)
            } else {
                base_shell_bg
            };
            let ink = ink_on(Color32::from_rgb(ref_bg.r(), ref_bg.g(), ref_bg.b()));
            if opts.adaptive.text {
                out.fg = mix_rgb_keep_alpha(out.fg, ink, s);
            }
            if opts.adaptive.accent {
                let acc_target = if minimal {
                    picked
                } else {
                    brighten_color(picked, 1.25)
                };
                out.accent = mix_rgb_keep_alpha(out.accent, acc_target, s);
            }
            if opts.adaptive.buttons {
                out.buttons = mix_rgb_keep_alpha(out.buttons, ink, s);
            }
            let acc_now = out.accent;
            if opts.adaptive.border {
                out.border_override = out
                    .border_override
                    .map(|(bc, bw)| (mix_rgb_keep_alpha(bc, acc_now, s), bw));
            }
            if opts.adaptive.glow {
                out.glow_color = mix_rgb_keep_alpha(out.glow_color, acc_now, s);
            }
        }
    }
    out
}

/// Pochette avec les options de style (halo, coins, bordure, ombre).
pub(crate) fn draw_cover_opts(
    ui: &mut Ui,
    state: &MediaState,
    thumb: Option<&egui::TextureHandle>,
    rect: Rect,
    accent: Color32,
    fg: Color32,
    glow_style: f32,
    cover: &CoverOpts,
) {
    draw_art(ui, state, thumb, rect, accent, fg, glow_style, cover);
}

fn draw_art(
    ui: &mut Ui,
    state: &MediaState,
    thumb: Option<&egui::TextureHandle>,
    rect: Rect,
    accent: Color32,
    fg: Color32,
    glow_style: f32,
    cover: &CoverOpts,
) {
    if rect.width() < 8.0 || rect.height() < 8.0 {
        return;
    }
    let p = ui.painter().clone();
    let min_dim = rect.width().min(rect.height());
    let auto_r = (min_dim * 0.17).clamp(6.0, 18.0);
    let rr_f = if cover.radius >= 0.0 {
        cover.radius.min(min_dim * 0.5).max(0.0)
    } else {
        auto_r
    };
    let rr = CornerRadius::same(rr_f.round() as u8);
    // Halo (couleur + intensité réglables) autour de la pochette.
    let glow = (glow_style * (cover.glow / 100.0)).clamp(0.0, 1.5);
    let glow_c = cover.glow_color;
    if glow > 0.01 {
        p.rect_filled(
            rect.expand(5.0),
            CornerRadius::same((rr_f + 4.0).round() as u8),
            with_alpha(glow_c, 0.10 * glow),
        );
        p.rect_filled(
            rect.expand(2.5),
            CornerRadius::same((rr_f + 2.0).round() as u8),
            with_alpha(glow_c, 0.17 * glow),
        );
    }
    if cover.shadow {
        p.rect_filled(rect.translate(Vec2::new(0.0, 3.0)), rr, Color32::from_black_alpha(85));
    }
    p.rect_filled(rect, rr, Color32::from_rgba_unmultiplied(16, 22, 32, 235));
    if let Some(t) = thumb {
        let img = egui::Image::from_texture(egui::load::SizedTexture::from_handle(t))
            .fit_to_exact_size(rect.size())
            .corner_radius(rr);
        ui.put(rect, img);
    } else {
        // Pochette degradee stylisee + initiale.
        let top = mix(Color32::from_rgb(20, 28, 44), accent, 0.38);
        p.rect_filled(rect, rr, mix(Color32::from_rgb(13, 18, 28), accent, 0.16));
        let mut upper = rect;
        upper.set_height(rect.height() * 0.58);
        p.rect_filled(
            upper,
            CornerRadius { nw: rr.nw, ne: rr.ne, sw: 0, se: 0 },
            with_alpha(top, 0.72),
        );
        p.circle_filled(
            Pos2::new(rect.center().x + rect.width() * 0.20, rect.center().y - rect.height() * 0.20),
            rect.width() * 0.34,
            with_alpha(accent, 0.26),
        );
        p.circle_filled(
            Pos2::new(rect.center().x - rect.width() * 0.24, rect.center().y + rect.height() * 0.26),
            rect.width() * 0.26,
            with_alpha(accent, 0.14),
        );
        let init = state.title.chars().next().unwrap_or('?').to_uppercase().to_string();
        if init.is_empty() || init == "?" {
            draw_note(&p, rect.center(), rect.width() * 0.58, with_alpha(fg, 0.86));
        } else {
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                init,
                semibold((rect.width() * 0.36).clamp(11.0, 34.0)),
                with_alpha(fg, 0.94),
            );
        }
    }
    // Reflet haut + ombre bas leger pour donner du volume, puis liseres.
    let mut gloss = rect;
    gloss.set_height((rect.height() * 0.40).max(1.0));
    p.rect_filled(
        gloss,
        CornerRadius { nw: rr.nw, ne: rr.ne, sw: 0, se: 0 },
        Color32::from_white_alpha(16),
    );
    let sh = (rect.height() * 0.26).max(1.0);
    let shade = Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - sh), rect.max);
    p.rect_filled(
        shade,
        CornerRadius { nw: 0, ne: 0, sw: rr.sw, se: rr.se },
        Color32::from_black_alpha(34),
    );
    if cover.border_width > 0.0 {
        let bc = cover.border_color.unwrap_or_else(|| with_alpha(fg, 0.20));
        p.rect_stroke(
            rect,
            rr,
            Stroke::new(cover.border_width.clamp(0.0, 8.0), bc),
            egui::StrokeKind::Inside,
        );
    }
    if glow > 0.01 {
        p.rect_stroke(
            rect.expand(1.0),
            CornerRadius::same((rr_f + 1.0).round() as u8),
            Stroke::new(1.0, with_alpha(glow_c, 0.26 * glow)),
            egui::StrokeKind::Inside,
        );
    }
}

/// Pochette publique (reutilisee par la barre Now Playing epinglee).
pub(crate) fn draw_cover(
    ui: &mut Ui,
    state: &MediaState,
    thumb: Option<&egui::TextureHandle>,
    rect: Rect,
    accent: Color32,
    fg: Color32,
) {
    draw_art(ui, state, thumb, rect, accent, fg, 1.0, &CoverOpts::for_thumb(accent));
}

fn draw_glass_shell(
    p: &Painter,
    card: Rect,
    radius: u8,
    bg: Color32,
    accent: Color32,
    fg: Color32,
    top_cap: bool,
    opacity: f32,
    custom_border: bool,
    custom_bg: bool,
) {
    let rr = CornerRadius::same(radius);
    let op = opacity.clamp(0.0, 1.0);
    p.rect_filled(card.translate(Vec2::new(0.0, 3.0)), rr, Color32::from_black_alpha((85.0 * op) as u8));
    p.rect_filled(card.expand(1.5), CornerRadius::same(radius.saturating_add(2)), with_alpha(accent, 0.10 * op));
    if bg.a() > 0 && op > 0.0 {
        // Fond personnalisé (ou adaptatif) : on respecte sa couleur/alpha tels
        // quels ; sinon le fond du style est appliqué à 84 %.
        let fill = if custom_bg { with_alpha(bg, op) } else { with_alpha(bg, 0.84 * op) };
        p.rect_filled(card, rr, fill);
        p.rect_filled(card, rr, with_alpha(accent, 0.035 * op));
        let mut gloss = card;
        gloss.set_height((card.height() * 0.50).max(1.0));
        p.rect_filled(
            gloss,
            CornerRadius { nw: radius, ne: radius, sw: 0, se: 0 },
            Color32::from_white_alpha((10.0 * op) as u8),
        );
    }
    if !custom_border {
        p.rect_stroke(card, rr, Stroke::new(1.0, with_alpha(accent, 0.42)), egui::StrokeKind::Inside);
        if card.height() > 34.0 {
            p.rect_stroke(
                card.shrink(1.5),
                CornerRadius::same(radius.saturating_sub(2)),
                Stroke::new(1.0, with_alpha(fg, 0.07)),
                egui::StrokeKind::Inside,
            );
        }
    }
    if top_cap && op > 0.0 {
        let cw = (card.width() * 0.20).clamp(28.0, 96.0);
        let cap = Rect::from_center_size(Pos2::new(card.center().x, card.top() + 1.5), Vec2::new(cw, 2.0));
        p.rect_filled(cap, CornerRadius::same(1), with_alpha(accent, 0.85 * op));
    }
}

/// Rayon effectif de la carte : surcharge utilisateur si fournie, sinon auto.
fn effective_radius(style: NpStyle, card: Rect, override_r: f32) -> u8 {
    let auto = match style {
        NpStyle::Glass => (card.height() * 0.14).clamp(10.0, 18.0),
        NpStyle::Mica => 12.0,
        NpStyle::Transparent => 20.0,
        NpStyle::Minimal => 0.0,
    };
    let r = if override_r >= 0.0 { override_r } else { auto };
    let max_r = (card.height() * 0.5).min(card.width() * 0.5).max(0.0);
    r.clamp(0.0, max_r).round() as u8
}

/// Surface Mica : carte opaque et mate, grain fin, voiles doux.
fn draw_mica_shell(
    p: &Painter,
    card: Rect,
    radius: u8,
    bg: Color32,
    fg: Color32,
    accent: Color32,
    opacity: f32,
    custom_border: bool,
    custom_bg: bool,
) {
    let rr = radius;
    let rad = CornerRadius::same(rr);
    let op = opacity.clamp(0.0, 1.0);
    p.rect_filled(card.translate(Vec2::new(0.0, 4.0)), rad, Color32::from_black_alpha((105.0 * op) as u8));
    p.rect_filled(card.expand(1.0), CornerRadius::same(rr + 1), Color32::from_black_alpha((80.0 * op) as u8));
    let base = if custom_bg {
        bg
    } else {
        mix(with_alpha(bg, 0.985), Color32::from_rgb(52, 56, 64), 0.38)
    };
    p.rect_filled(card, rad, with_alpha(base, op));
    let mut top = card;
    top.set_height((card.height() * 0.5).max(1.0));
    p.rect_filled(
        top,
        CornerRadius { nw: rr, ne: rr, sw: 0, se: 0 },
        Color32::from_white_alpha((9.0 * op) as u8),
    );
    let inner = card.shrink2(Vec2::new(10.0, 8.0));
    if op > 0.01 && inner.width() > 20.0 && inner.height() > 16.0 {
        // Nuages Mica tres doux (paliers 1/255 pour un degrade lisse), avec marges sures.
        let cloud1 = Pos2::new(card.left() + 46.0, card.top() + 48.0);
        for i in 0..10 {
            let r = 42.0 - i as f32 * 3.3;
            p.circle_filled(cloud1, r, with_alpha(Color32::from_white_alpha(1), op));
        }
        let cloud2 = Pos2::new(card.right() - 58.0, card.bottom() - 46.0);
        for i in 0..10 {
            let r = 42.0 - i as f32 * 3.3;
            p.circle_filled(
                cloud2,
                r,
                with_alpha(Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 1), op),
            );
        }
        // Grain Mica deterministe, confine au coeur de la carte (jamais hors coins).
        let mut seed: u32 = 0x9E37_79B9u32 ^ ((inner.width() as u32) << 16) ^ (inner.height() as u32);
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((seed >> 8) & 0xffff) as f32 / 65535.0
        };
        for i in 0..110 {
            let fx = next();
            let fy = next();
            let r = 0.6 + next() * 1.6;
            let pos = Pos2::new(inner.left() + fx * inner.width(), inner.top() + fy * inner.height());
            if i % 3 == 0 {
                let a = 16 + (next() * 16.0) as u8;
                p.circle_filled(pos, r, with_alpha(Color32::from_black_alpha(a), op));
            } else {
                let a = 7 + (next() * 11.0) as u8;
                p.circle_filled(pos, r, with_alpha(Color32::from_white_alpha(a), op));
            }
        }
        let veil = Rect::from_min_size(
            Pos2::new(inner.left(), inner.top()),
            Vec2::new(inner.width() * 0.55, inner.height() * 0.42),
        );
        p.rect_filled(veil, CornerRadius::same(10), Color32::from_white_alpha((4.0 * op) as u8));
    }
    // Fines aretes lumineuses (haut/gauche) pour l'effet materiau Windows 11.
    p.line_segment(
        [
            Pos2::new(card.left() + rr as f32 + 4.0, card.top() + 1.0),
            Pos2::new(card.right() - rr as f32 - 4.0, card.top() + 1.0),
        ],
        Stroke::new(1.0, with_alpha(Color32::from_white_alpha(34), op)),
    );
    if !custom_border {
        p.rect_stroke(card, rad, Stroke::new(1.0, Color32::from_white_alpha(30)), egui::StrokeKind::Inside);
        p.rect_stroke(
            card.shrink(1.0),
            CornerRadius::same(rr.saturating_sub(1)),
            Stroke::new(1.0, Color32::from_black_alpha(90)),
            egui::StrokeKind::Inside,
        );
    }
    let _ = fg;
}

/// Voile de la surface Transparente : fond personnalisé du widget si fourni,
/// sinon voile sombre d'origine ; l'opacité (0..=1) ne touche que le fond.
fn transparent_veil(bg_override: Option<Color32>, opacity: f32) -> Color32 {
    let op = opacity.clamp(0.0, 1.0);
    match bg_override {
        // Couleur choisie : respectée telle quelle (alpha du hex × opacité).
        Some(c) => with_alpha(c, op),
        None => Color32::from_rgba_unmultiplied(8, 10, 14, (34.0 * op) as u8),
    }
}

/// Surface Transparente : simple voile sombre, liseré blanc, aucun fond opaque.
fn draw_transparent_shell(
    p: &Painter,
    card: Rect,
    radius: u8,
    bg: Color32,
    fg: Color32,
    opacity: f32,
    custom_border: bool,
    custom_bg: bool,
) {
    let rr = radius;
    let rad = CornerRadius::same(rr);
    let op = opacity.clamp(0.0, 1.0);
    p.rect_filled(card.translate(Vec2::new(0.0, 2.0)), rad, Color32::from_black_alpha((28.0 * op) as u8));
    let veil = transparent_veil(if custom_bg { Some(bg) } else { None }, op);
    if veil.a() > 0 {
        p.rect_filled(card, rad, veil);
    }
    let mut gloss = card;
    gloss.set_height((card.height() * 0.42).max(1.0));
    p.rect_filled(
        gloss,
        CornerRadius { nw: rr, ne: rr, sw: 0, se: 0 },
        Color32::from_white_alpha((4.0 * op) as u8),
    );
    if !custom_border {
        p.rect_stroke(card, rad, Stroke::new(1.0, Color32::from_white_alpha(52)), egui::StrokeKind::Inside);
        p.rect_stroke(
            card.shrink(2.0),
            CornerRadius::same(rr.saturating_sub(2)),
            Stroke::new(1.0, with_alpha(fg, 0.05)),
            egui::StrokeKind::Inside,
        );
    }
}

fn draw_shell_style(
    p: &Painter,
    card: Rect,
    style: NpStyle,
    bg: Color32,
    accent: Color32,
    fg: Color32,
    top_cap: bool,
    corner_override: f32,
    opacity: f32,
    custom_bg: bool,
    border_override: Option<(Color32, f32)>,
) {
    let radius = effective_radius(style, card, corner_override);
    let custom_border = border_override.is_some();
    let op = opacity.clamp(0.0, 1.0);
    match style {
        NpStyle::Glass => draw_glass_shell(p, card, radius, bg, accent, fg, top_cap, op, custom_border, custom_bg),
        NpStyle::Mica => draw_mica_shell(p, card, radius, bg, fg, accent, op, custom_border, custom_bg),
        NpStyle::Transparent => draw_transparent_shell(p, card, radius, bg, fg, op, custom_border, custom_bg),
        NpStyle::Minimal => return,
    }
    if let Some((bc, bw)) = border_override {
        if bw > 0.0 && bc.a() > 0 {
            p.rect_stroke(
                card,
                CornerRadius::same(radius),
                Stroke::new(bw.min(8.0), bc),
                egui::StrokeKind::Inside,
            );
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum BtnKind {
    Prev,
    Play,
    Next,
}

fn draw_pause_play_icon(p: &Painter, state: &MediaState, center: Pos2, radius: f32, ink: Color32) {
    if state.playing {
        let bw = (radius * 0.22).max(2.2);
        let bh = (radius * 0.72).max(6.5);
        let gap = (radius * 0.20).max(2.0);
        p.rect_filled(
            Rect::from_center_size(center + Vec2::new(-gap, 0.0), Vec2::new(bw, bh)),
            CornerRadius::same((bw * 0.45) as u8),
            ink,
        );
        p.rect_filled(
            Rect::from_center_size(center + Vec2::new(gap, 0.0), Vec2::new(bw, bh)),
            CornerRadius::same((bw * 0.45) as u8),
            ink,
        );
    } else {
        let s = radius * 0.52;
        p.add(Shape::convex_polygon(
            vec![
                center + Vec2::new(-s * 0.62, -s * 0.95),
                center + Vec2::new(s * 1.05, 0.0),
                center + Vec2::new(-s * 0.62, s * 0.95),
            ],
            ink,
            Stroke::NONE,
        ));
    }
}

fn draw_skip_icon(p: &Painter, kind: BtnKind, center: Pos2, radius: f32, col: Color32) {
    let s = radius * 0.42;
    let dir = if kind == BtnKind::Prev { -1.0 } else { 1.0 };
    let bar_x = center.x - dir * s * 1.15;
    p.rect_filled(
        Rect::from_center_size(Pos2::new(bar_x, center.y), Vec2::new((s * 0.34).max(1.6), s * 1.75)),
        CornerRadius::same(1),
        col,
    );
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(center.x + dir * s * 1.15, center.y),
            Pos2::new(center.x - dir * s * 0.75, center.y - s * 0.90),
            Pos2::new(center.x - dir * s * 0.75, center.y + s * 0.90),
        ],
        col,
        Stroke::NONE,
    ));
}

#[allow(clippy::too_many_arguments)]
fn draw_ctrl(
    ui: &mut Ui,
    state: &MediaState,
    cmd: &Sender<MediaCmd>,
    kind: BtnKind,
    center: Pos2,
    radius: f32,
    accent: Color32,
    fg: Color32,
    buttons: Color32,
    tag: &'static str,
    style: NpStyle,
    button_style: NpButtonStyle,
) {
    let hit = Rect::from_center_size(center, Vec2::splat((radius * 2.0 + 4.0).max(28.0)));
    let resp = ui.interact(hit, ui.id().with(("np_ctrl", tag, kind as u8)), Sense::click());
    if resp.clicked() {
        let _ = match kind {
            BtnKind::Prev => cmd.send(MediaCmd::Previous),
            BtnKind::Play => cmd.send(MediaCmd::Toggle),
            BtnKind::Next => cmd.send(MediaCmd::Next),
        };
    }
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let p = ui.painter().clone();
    let btn_c = if buttons.a() == 0 { with_alpha(fg, 0.92) } else { buttons };
    let ht = if hovered { 1.0 } else { 0.0 };
    match kind {
        BtnKind::Play => match button_style {
            NpButtonStyle::Glass => {
                let halo = match style {
                    NpStyle::Minimal => 0.0,
                    NpStyle::Mica => 0.45,
                    NpStyle::Transparent => 0.7,
                    NpStyle::Glass => 1.0,
                };
                p.circle_filled(center + Vec2::new(0.0, 2.0), radius + 1.0, Color32::from_black_alpha(70));
                if halo > 0.01 {
                    p.circle_filled(center, radius + 4.5, with_alpha(accent, (0.13 + 0.07 * ht) * halo));
                    p.circle_filled(center, radius + 1.5, with_alpha(accent, (0.20 + 0.08 * ht) * halo));
                }
                let base = mix(accent, Color32::WHITE, ht * 0.16);
                p.circle_filled(center, radius, base);
                p.circle_filled(
                    center + Vec2::new(0.0, -radius * 0.30),
                    radius * 0.68,
                    Color32::from_white_alpha(26),
                );
                let ink = ink_on(base);
                draw_pause_play_icon(&p, state, center, radius, ink);
            }
            NpButtonStyle::Solid => {
                let base = if hovered { mix(btn_c, accent, 0.65) } else { mix(btn_c, accent, 0.45) };
                let base = Color32::from_rgba_unmultiplied(
                    base.r(),
                    base.g(),
                    base.b(),
                    if hovered { 250 } else { 225 },
                );
                p.circle_filled(center + Vec2::new(0.0, 2.0), radius + 1.0, Color32::from_black_alpha(70));
                p.circle_filled(center, radius, base);
                p.circle_stroke(
                    center,
                    radius,
                    Stroke::new(1.0, Color32::from_white_alpha(if hovered { 80 } else { 42 })),
                );
                let ink = ink_on(base);
                draw_pause_play_icon(&p, state, center, radius, ink);
            }
            NpButtonStyle::Outline => {
                p.circle_filled(
                    center,
                    radius,
                    if hovered { with_alpha(accent, 0.24) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 40) },
                );
                p.circle_stroke(
                    center,
                    radius,
                    Stroke::new(if hovered { 2.0 } else { 1.5 }, accent),
                );
                draw_pause_play_icon(&p, state, center, radius, if hovered { Color32::WHITE } else { accent });
            }
            NpButtonStyle::Flat => {
                if hovered {
                    p.circle_filled(center, radius, with_alpha(fg, 0.14));
                }
                let ink = if hovered { mix(accent, Color32::WHITE, 0.35) } else { accent };
                draw_pause_play_icon(&p, state, center, radius, ink);
            }
            NpButtonStyle::Neon => {
                p.circle_filled(center, radius + 4.0, with_alpha(accent, if hovered { 0.30 } else { 0.15 }));
                p.circle_filled(center, radius, Color32::from_rgb(8, 10, 14));
                p.circle_stroke(
                    center,
                    radius,
                    Stroke::new(if hovered { 2.4 } else { 1.8 }, accent),
                );
                let ink = mix(accent, Color32::WHITE, if hovered { 0.55 } else { 0.15 });
                draw_pause_play_icon(&p, state, center, radius, ink);
            }
        },
        BtnKind::Prev | BtnKind::Next => match button_style {
            NpButtonStyle::Glass => {
                let idle = match style {
                    NpStyle::Minimal => Color32::TRANSPARENT,
                    NpStyle::Mica => Color32::from_white_alpha(12),
                    _ => Color32::from_white_alpha(15),
                };
                let plate = if hovered {
                    Color32::from_white_alpha(if style == NpStyle::Minimal { 44 } else { 46 })
                } else {
                    idle
                };
                if plate.a() > 0 {
                    p.circle_filled(center, radius, plate);
                }
                if hovered {
                    let ring_a = if style == NpStyle::Minimal { 0.35 } else { 0.50 };
                    p.circle_stroke(center, radius, Stroke::new(1.0, with_alpha(accent, ring_a)));
                }
                let col = if hovered { mix(btn_c, Color32::WHITE, 0.45) } else { btn_c };
                draw_skip_icon(&p, kind, center, radius, col);
            }
            NpButtonStyle::Solid => {
                let base = Color32::from_rgba_unmultiplied(
                    btn_c.r(),
                    btn_c.g(),
                    btn_c.b(),
                    if hovered { 245 } else { 190 },
                );
                p.circle_filled(center, radius, base);
                let col = ink_on(base);
                draw_skip_icon(&p, kind, center, radius, col);
            }
            NpButtonStyle::Outline => {
                if hovered {
                    p.circle_filled(center, radius, with_alpha(accent, 0.22));
                }
                p.circle_stroke(center, radius, Stroke::new(1.2, with_alpha(accent, if hovered { 1.0 } else { 0.75 })));
                draw_skip_icon(&p, kind, center, radius, if hovered { Color32::WHITE } else { btn_c });
            }
            NpButtonStyle::Flat => {
                let col = if hovered { mix(accent, Color32::WHITE, 0.35) } else { btn_c };
                draw_skip_icon(&p, kind, center, radius, col);
            }
            NpButtonStyle::Neon => {
                if hovered {
                    p.circle_filled(center, radius + 3.0, with_alpha(accent, 0.22));
                }
                p.circle_filled(center, radius, Color32::from_rgb(8, 10, 14));
                p.circle_stroke(center, radius, Stroke::new(1.2, with_alpha(accent, if hovered { 1.0 } else { 0.7 })));
                draw_skip_icon(&p, kind, center, radius, mix(accent, Color32::WHITE, if hovered { 0.5 } else { 0.1 }));
            }
        },
    }
}

fn draw_seek(
    ui: &mut Ui,
    state: &MediaState,
    cmd: &Sender<MediaCmd>,
    left: f32,
    right: f32,
    center_y: f32,
    accent: Color32,
    fg: Color32,
    h: f32,
    labels: bool,
    tag: &'static str,
    shadow: bool,
) {
    let p = ui.painter().clone();
    let (bar_l, bar_r) = if labels && right - left > 150.0 {
        put_text(
            &p,
            Pos2::new(left, center_y),
            Align2::LEFT_CENTER,
            &fmt_time(state.position_s),
            semibold(9.5),
            with_alpha(fg, 0.84),
            shadow,
        );
        put_text(
            &p,
            Pos2::new(right, center_y),
            Align2::RIGHT_CENTER,
            &fmt_time(state.duration_s),
            FontId::proportional(9.5),
            with_alpha(fg, 0.42),
            shadow,
        );
        (left + 44.0, right - 44.0)
    } else {
        (left, right)
    };
    if bar_r <= bar_l + 4.0 {
        return;
    }
    let hit = Rect::from_min_max(Pos2::new(bar_l, center_y - 9.0), Pos2::new(bar_r, center_y + 9.0));
    let resp = ui.interact(
        hit,
        ui.id().with(("np_seek", tag, left as i32, center_y as i32)),
        Sense::click_and_drag(),
    );
    let active = resp.hovered() || resp.dragged();
    let hh = if active { h + 1.5 } else { h };
    let bar = Rect::from_min_max(
        Pos2::new(bar_l, center_y - hh * 0.5),
        Pos2::new(bar_r, center_y + hh * 0.5),
    );
    p.rect_filled(bar, CornerRadius::same((hh * 0.5).ceil() as u8), with_alpha(fg, 0.15));
    let frac = if state.duration_s > 0.0 {
        (state.position_s / state.duration_s).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    if frac > 0.0 {
        let filled = Rect::from_min_size(bar.min, Vec2::new((bar.width() * frac).max(hh), hh));
        if h >= 4.0 {
            p.rect_filled(
                filled.expand2(Vec2::new(0.0, 2.5)),
                CornerRadius::same((hh * 0.5 + 2.5).ceil() as u8),
                with_alpha(accent, 0.20),
            );
        }
        p.rect_filled(filled, CornerRadius::same((hh * 0.5).ceil() as u8), accent);
        let dot = Pos2::new(bar_l + bar.width() * frac, center_y);
        let dr = if active { 4.7 } else { 3.7 };
        p.circle_filled(dot, dr + 3.2, with_alpha(accent, 0.26));
        p.circle_filled(dot, dr, Color32::WHITE);
        p.circle_stroke(dot, dr, Stroke::new(1.2, with_alpha(accent, 0.85)));
    }
    if (resp.clicked() || resp.dragged()) && state.duration_s > 0.0 {
        if let Some(pos) = resp.interact_pointer_pos() {
            let f = ((pos.x - bar_l) / bar.width().max(1.0)).clamp(0.0, 1.0) as f64;
            let _ = cmd.send(MediaCmd::Seek(f * state.duration_s));
        }
    }
}

/// Pastille application (petites barres d'egaliseur + nom court) en haut a droite.
/// Retourne la largeur occupee (0 si aucune appli).
fn draw_app_chip(
    p: &Painter,
    app: &str,
    playing: bool,
    right: f32,
    center_y: f32,
    accent: Color32,
    max_total_w: f32,
    style: NpStyle,
    shadow: bool,
) -> f32 {
    let label = pretty_app(app);
    if label.is_empty() {
        return 0.0;
    }
    let up = label.to_uppercase();
    let cf = semibold(8.2);
    let max_chip_w = (max_total_w * 0.38).clamp(44.0, 116.0);
    let bars_w = 13.0f32;
    let inner_max = (max_chip_w - 16.0 - bars_w - 5.0).max(10.0);
    let label_fit = fit_text(p, &up, &cf, inner_max);
    let lw = measure(p, &label_fit, &cf);
    let chip_w = (16.0 + bars_w + 5.0 + lw).min(max_chip_w);
    if style == NpStyle::Minimal {
        let total_w = (bars_w + 5.0 + lw).min(max_chip_w);
        let x0 = right - total_w;
        let bx = x0;
        for (i, hh) in [5.0f32, 9.0, 6.5].iter().enumerate() {
            let bh = if playing { *hh } else { 3.0 };
            let br = Rect::from_center_size(
                Pos2::new(bx + i as f32 * 4.2 + 0.9, center_y),
                Vec2::new(1.8, bh),
            );
            p.rect_filled(
                br,
                CornerRadius::same(1),
                if playing { accent } else { with_alpha(accent, 0.55) },
            );
        }
        put_text(
            p,
            Pos2::new(x0 + bars_w + 5.0, center_y),
            Align2::LEFT_CENTER,
            &label_fit,
            cf,
            with_alpha(accent, 0.95),
            shadow,
        );
        return total_w;
    }
    let chip = Rect::from_min_size(Pos2::new(right - chip_w, center_y - 9.0), Vec2::new(chip_w, 18.0));
    let (chip_bg, chip_border) = match style {
        NpStyle::Glass => (with_alpha(accent, 0.14), with_alpha(accent, 0.34)),
        NpStyle::Mica => (Color32::from_white_alpha(16), Color32::from_white_alpha(30)),
        NpStyle::Transparent => (Color32::from_white_alpha(18), Color32::from_white_alpha(44)),
        NpStyle::Minimal => unreachable!(),
    };
    p.rect_filled(chip, CornerRadius::same(9), chip_bg);
    p.rect_stroke(
        chip,
        CornerRadius::same(9),
        Stroke::new(1.0, chip_border),
        egui::StrokeKind::Inside,
    );
    let bx = chip.left() + 8.0;
    for (i, hh) in [5.0f32, 9.0, 6.5].iter().enumerate() {
        let bh = if playing { *hh } else { 3.0 };
        let br = Rect::from_center_size(
            Pos2::new(bx + i as f32 * 4.2 + 0.9, chip.center().y),
            Vec2::new(1.8, bh),
        );
        p.rect_filled(
            br,
            CornerRadius::same(1),
            if playing { accent } else { with_alpha(accent, 0.55) },
        );
    }
    put_text(
        p,
        Pos2::new(chip.left() + 8.0 + bars_w + 5.0, chip.center().y),
        Align2::LEFT_CENTER,
        &label_fit,
        cf,
        with_alpha(accent, 0.95),
        shadow,
    );
    chip_w
}

/// Ligne artiste + album (l'album, s'il differe, est plus discret).
fn draw_artist_line(
    p: &Painter,
    state: &MediaState,
    x: f32,
    y: f32,
    max_w: f32,
    fg: Color32,
    size: f32,
    shadow: bool,
) -> f32 {
    let font = FontId::proportional(size);
    let primary = if state.artist.trim().is_empty() {
        state.album.trim()
    } else {
        state.artist.trim()
    };
    if primary.is_empty() {
        return 0.0;
    }
    let fit = fit_text(p, primary, &font, max_w);
    let w = measure(p, &fit, &font);
    put_text(p, Pos2::new(x, y), Align2::LEFT_CENTER, &fit, font.clone(), with_alpha(fg, 0.64), shadow);
    let album = state.album.trim();
    if !album.is_empty() && album != primary {
        let sep = "  ·  ";
        let sep_w = measure(p, sep, &font);
        if max_w - w - sep_w > 24.0 {
            put_text(
                p,
                Pos2::new(x + w, y),
                Align2::LEFT_CENTER,
                sep,
                font.clone(),
                with_alpha(fg, 0.28),
                shadow,
            );
            let album_fit = fit_text(p, album, &font, max_w - w - sep_w);
            put_text(
                p,
                Pos2::new(x + w + sep_w, y),
                Align2::LEFT_CENTER,
                &album_fit,
                font,
                with_alpha(fg, 0.40),
                shadow,
            );
        }
    }
    w
}

/// Rendu NowPlaying fidèle au NowPlayingView du .NET (5 layouts, couleurs
/// hiérarchisées titre/artiste/app, transport, barre de progression).
pub fn draw_styled(
    ui: &mut Ui,
    state: &MediaState,
    cmd: &Sender<MediaCmd>,
    thumb: Option<&egui::TextureHandle>,
    _bar_enabled: &mut bool,
    layout: &str,
    bg: Color32,
    fg: Color32,
    accent: Color32,
    opts: &NpOptions,
) {
    let rect = ui.available_rect_before_wrap();
    let _ = ui.allocate_rect(rect, Sense::hover());
    if rect.width() < 40.0 || rect.height() < 28.0 {
        return;
    }
    let p = ui.painter().clone();
    let card = rect.shrink(1.5);
    let style = opts.style;
    let base_shell_bg = opts.bg_override.unwrap_or(bg);
    let mut custom_bg = opts.bg_override.is_some();
    let shadow = matches!(style, NpStyle::Transparent | NpStyle::Minimal);
    let glow_style = match style {
        NpStyle::Glass => 1.0,
        NpStyle::Mica => 0.45,
        NpStyle::Transparent => 0.6,
        NpStyle::Minimal => 0.25,
    };
    let layout_name = match layout {
        "Compact" => "Compact",
        "Fluent" => "Fluent",
        "Taskbar" => "Taskbar",
        "TaskbarSlim" => "TaskbarSlim",
        "Minimal" | "Card" | "Bar" => "Taskbar",
        _ => "Classic",
    };

    // ----- Couleurs adaptatives tirées de la pochette -----
    let adapted = adapt_colors(
        base_shell_bg,
        fg,
        accent,
        opts.buttons,
        opts.border_override,
        opts.cover_glow_color.unwrap_or(accent),
        opts,
        style == NpStyle::Minimal,
    );
    let fg = adapted.fg;
    let accent = adapted.accent;
    let buttons = adapted.buttons;
    let shell_bg = adapted.bg;
    let custom_bg = adapted.custom_bg;
    let border_override = adapted.border_override;
    let cover_opts = CoverOpts {
        radius: opts.cover_radius,
        glow: opts.cover_glow,
        glow_color: adapted.glow_color,
        border_width: opts.cover_border_width,
        border_color: opts.cover_border_color,
        shadow: opts.cover_shadow,
    };

    let txt = opts.text_scale.clamp(0.6, 1.8);
    let btn = opts.button_scale.clamp(0.6, 1.6);
    let seek_mul = opts.seek_scale.clamp(0.5, 2.5);
    let aspect = opts.cover_aspect.clamp(0.4, 2.5);
    let cover_scale = opts.cover_scale.clamp(0.4, 2.5);
    let cover_full = opts.cover_full;
    let bi = opts.button_style;
    let play_between = opts.play_between;
    let show_prev = opts.show_prev;
    let show_play = opts.show_play;
    let show_next = opts.show_next;
    // Taille de pochette en pleine hauteur : hauteur utile × ratio largeur.
    let fit_cover = |max_h: f32, max_w: f32| -> (f32, f32) {
        let h = max_h.max(8.0);
        let w = (h * aspect).min(max_w.max(8.0));
        let h = (w / aspect).max(8.0);
        (w, h)
    };

    match layout_name {
        "Compact" => {
            draw_shell_style(&p, card, style, shell_bg, accent, fg, false, opts.corner_radius, opts.opacity, custom_bg, border_override);
            let left = card.left() + 10.0;
            let right = card.right() - 10.0;
            let cy = card.center().y;
            let mut text_left = left;
            if opts.show_cover {
                let (aw, ah) = if cover_full {
                    fit_cover(card.height() - 4.0, card.width() * 0.55)
                } else {
                    let h = (card.height() - 14.0).clamp(32.0, 48.0) * cover_scale;
                    fit_cover(h, card.width() * 0.55)
                };
                let art = Rect::from_min_size(Pos2::new(left, cy - ah * 0.5), Vec2::new(aw, ah));
                if state.is_empty() {
                    draw_ghost_art(&p, art, accent, fg);
                } else {
                    draw_art(ui, state, thumb, art, accent, fg, glow_style, &cover_opts);
                }
                text_left = art.right() + 10.0;
            }
            let mut text_right = right;
            if opts.show_controls && !state.is_empty() {
                let play_r = 15.5 * btn;
                let side_r = 12.0 * btn;
                let gap = 4.0 * btn;
                let order: [(BtnKind, f32, bool); 3] = if play_between {
                    [
                        (BtnKind::Prev, side_r, show_prev),
                        (BtnKind::Play, play_r, show_play),
                        (BtnKind::Next, side_r, show_next),
                    ]
                } else {
                    [
                        (BtnKind::Prev, side_r, show_prev),
                        (BtnKind::Next, side_r, show_next),
                        (BtnKind::Play, play_r, show_play),
                    ]
                };
                let visible = order.iter().filter(|(_, _, s)| *s).count();
                if visible > 0 {
                    let total_w: f32 = order
                        .iter()
                        .filter(|(_, _, s)| *s)
                        .map(|(_, r, _)| *r * 2.0)
                        .sum::<f32>()
                        + gap * (visible.saturating_sub(1)) as f32;
                    let mut x = right - total_w;
                    for (kind, radius, show) in order {
                        if !show {
                            continue;
                        }
                        let cx = x + radius;
                        draw_ctrl(ui, state, cmd, kind, Pos2::new(cx, cy), radius, accent, fg, buttons, "compact", style, bi);
                        x = cx + radius + gap;
                    }
                    text_right = (right - total_w - 8.0).max(text_left);
                }
            }
            let max_w = (text_right - text_left).max(24.0);
            if state.is_empty() {
                put_text(
                    &p,
                    Pos2::new(text_left, cy),
                    Align2::LEFT_CENTER,
                    &crate::i18n::tr("No media playing"),
                    semibold(12.5 * txt),
                    with_alpha(fg, 0.85),
                    shadow,
                );
            } else {
                let title_f = semibold(12.5 * txt);
                let title = fit_text(&p, &state.title, &title_f, max_w);
                put_text(&p, Pos2::new(text_left, cy - 7.5 * txt), Align2::LEFT_CENTER, &title, title_f, fg, shadow);
                draw_artist_line(&p, state, text_left, cy + 8.0 * txt, max_w, fg, 10.5 * txt, shadow);
            }
        }
        "Fluent" => {
            draw_shell_style(&p, card, style, shell_bg, accent, fg, true, opts.corner_radius, opts.opacity, custom_bg, border_override);
            let pad = 14.0f32;
            let left = card.left() + pad;
            let right = card.right() - pad;
            let info_top = card.top() + 11.0;
            let seek_y = card.bottom() - 15.0;
            let (aw, ah, art_y) = if cover_full {
                let (w, h) = fit_cover(card.height() - 14.0, card.width() * 0.5);
                (w, h, card.top() + (card.height() - h) * 0.5)
            } else {
                let h = (seek_y - 12.0 - info_top).clamp(44.0, 104.0)
                    * cover_scale
                    * (card.width() * 0.36 / 98.0).clamp(0.6, 1.0);
                let (w, h) = fit_cover(h.min((seek_y - 12.0 - info_top).max(28.0)), card.width() * 0.5);
                (w, h, info_top)
            };
            let art = Rect::from_min_size(Pos2::new(left, art_y), Vec2::new(aw, ah));
            if state.is_empty() {
                draw_ghost_art(&p, art, accent, fg);
                let tx = art.right() + 14.0;
                put_text(
                    &p,
                    Pos2::new(tx, art.center().y - 8.0),
                    Align2::LEFT_CENTER,
                    &crate::i18n::tr("No media playing"),
                    semibold(13.0 * txt),
                    with_alpha(fg, 0.88),
                    shadow,
                );
                put_text(
                    &p,
                    Pos2::new(tx, art.center().y + 10.0),
                    Align2::LEFT_CENTER,
                    &crate::i18n::tr("Play music or a video to see it here"),
                    FontId::proportional(10.5 * txt),
                    with_alpha(fg, 0.42),
                    shadow,
                );
                return;
            }
            draw_art(ui, state, thumb, art, accent, fg, glow_style, &cover_opts);
            let info_left = art.right() + 14.0;
            let info_w = (right - info_left).max(20.0);
            let st = (ah / 98.0).clamp(0.72, 1.0);
            let title_y = info_top + 10.0 * st.max(0.85) * txt;
            let artist_y = title_y + 20.0 * st.max(0.85) * txt;
            let mut title_max = info_w;
            if opts.show_app_label {
                let cw = draw_app_chip(&p, &state.app, state.playing, right, title_y, accent, info_w, style, shadow);
                if cw > 0.0 {
                    title_max = (info_w - cw - 8.0).max(20.0);
                }
            }
            let title_f = semibold(15.5 * st * txt);
            let title = fit_text(&p, &state.title, &title_f, title_max);
            put_text(&p, Pos2::new(info_left, title_y), Align2::LEFT_CENTER, &title, title_f, fg, shadow);
            draw_artist_line(&p, state, info_left, artist_y, info_w, fg, 11.5 * st.max(0.85) * txt, shadow);
            if opts.show_controls {
                let play_r = (ah * 0.19).clamp(12.5, 18.5) * btn;
                let side_r = (ah * 0.135).clamp(10.0, 13.2) * btn;
                let gap = 5.0 * btn;
                let cy = ((artist_y + 9.0) + (seek_y - 12.0)) * 0.5;
                let order: [(BtnKind, f32, bool); 3] = if play_between {
                    [
                        (BtnKind::Prev, side_r, show_prev),
                        (BtnKind::Play, play_r, show_play),
                        (BtnKind::Next, side_r, show_next),
                    ]
                } else {
                    [
                        (BtnKind::Prev, side_r, show_prev),
                        (BtnKind::Next, side_r, show_next),
                        (BtnKind::Play, play_r, show_play),
                    ]
                };
                let mut x = info_left + 1.0;
                for (kind, radius, show) in order {
                    if !show {
                        continue;
                    }
                    let cx = x + radius;
                    draw_ctrl(ui, state, cmd, kind, Pos2::new(cx, cy), radius, accent, fg, buttons, "fluent", style, bi);
                    x = cx + radius + gap;
                }
            }
            if opts.show_seek_bar {
                let bar_h = (if style == NpStyle::Minimal { 3.0 } else { 4.5 }) * seek_mul;
                draw_seek(ui, state, cmd, left, right, seek_y, accent, fg, bar_h, true, "fluent", shadow);
            }
        }
        "Taskbar" | "TaskbarSlim" => {
            let slim = layout_name == "TaskbarSlim";
            draw_shell_style(&p, card, style, shell_bg, accent, fg, false, opts.corner_radius, opts.opacity, custom_bg, border_override);
            let scale = if slim { 0.78 } else { 1.0 };
            let left = card.left() + 8.0;
            let right = card.right() - 8.0;
            let show_seek = opts.show_seek_bar && state.duration_s > 0.0;
            let cy = card.center().y - if show_seek { 1.0 } else { 0.0 };
            let mut text_left = left;
            if opts.show_cover {
                let (aw, ah) = if cover_full {
                    fit_cover(card.height() - 4.0, card.width() * 0.5)
                } else {
                    fit_cover((if slim { 24.0 } else { 32.0 }) * cover_scale, card.width() * 0.5)
                };
                let art = Rect::from_min_size(Pos2::new(left, cy - ah * 0.5), Vec2::new(aw, ah));
                if state.is_empty() {
                    draw_ghost_art(&p, art, accent, fg);
                } else {
                    draw_art(ui, state, thumb, art, accent, fg, glow_style, &cover_opts);
                }
                text_left = art.right() + 7.0;
            }
            let mut text_right = right;
            if opts.show_controls && !state.is_empty() {
                let play_r = 15.0 * scale * btn;
                let side_r = 11.5 * scale * btn;
                let gap = 4.0 * scale * btn;
                let order: [(BtnKind, f32, bool); 3] = if play_between {
                    [
                        (BtnKind::Prev, side_r, show_prev),
                        (BtnKind::Play, play_r, show_play),
                        (BtnKind::Next, side_r, show_next),
                    ]
                } else {
                    [
                        (BtnKind::Prev, side_r, show_prev),
                        (BtnKind::Next, side_r, show_next),
                        (BtnKind::Play, play_r, show_play),
                    ]
                };
                let visible = order.iter().filter(|(_, _, s)| *s).count();
                if visible > 0 {
                    let total_w: f32 = order
                        .iter()
                        .filter(|(_, _, s)| *s)
                        .map(|(_, r, _)| *r * 2.0)
                        .sum::<f32>()
                        + gap * (visible.saturating_sub(1)) as f32;
                    let mut x = right - total_w;
                    for (kind, radius, show) in order {
                        if !show {
                            continue;
                        }
                        let cx = x + radius;
                        draw_ctrl(ui, state, cmd, kind, Pos2::new(cx, cy), radius, accent, fg, buttons, "taskbar", style, bi);
                        x = cx + radius + gap;
                    }
                    text_right = (right - total_w - 8.0).max(text_left);
                }
            }
            let max_w = (text_right - text_left).max(24.0);
            if state.is_empty() {
                put_text(
                    &p,
                    Pos2::new(text_left, cy),
                    Align2::LEFT_CENTER,
                    &crate::i18n::tr("No media playing"),
                    semibold(12.5 * scale * txt),
                    with_alpha(fg, 0.85),
                    shadow,
                );
                return;
            }
            if slim {
                let tf = semibold(11.5 * txt);
                let title = fit_text(&p, &state.title, &tf, max_w);
                put_text(&p, Pos2::new(text_left, cy), Align2::LEFT_CENTER, &title, tf, fg, shadow);
            } else {
                let tf = semibold(12.0 * txt);
                let title = fit_text(&p, &state.title, &tf, max_w);
                put_text(&p, Pos2::new(text_left, cy - 7.0 * txt), Align2::LEFT_CENTER, &title, tf, fg, shadow);
                draw_artist_line(&p, state, text_left, cy + 8.5 * txt, max_w, fg, 10.0 * txt, shadow);
            }
            if show_seek {
                draw_seek(ui, state, cmd, card.left() + 10.0, card.right() - 10.0, card.bottom() - 5.0, accent, fg, 2.5 * seek_mul, false, "taskbar", shadow);
            }
        }
        _ => {
            // Classic : pochette a gauche, textes, transport, barre de progression.
            draw_shell_style(&p, card, style, shell_bg, accent, fg, true, opts.corner_radius, opts.opacity, custom_bg, border_override);
            let left = card.left() + 12.0;
            let right = card.right() - 12.0;
            let info_top = card.top() + 10.0;
            let seek_y = card.bottom() - 15.0;
            let (aw, ah, art_y) = if cover_full {
                let (w, h) = fit_cover(card.height() - 14.0, card.width() * 0.5);
                (w, h, card.top() + (card.height() - h) * 0.5)
            } else {
                let h = (seek_y - 12.0 - info_top).clamp(44.0, 96.0)
                    * cover_scale
                    * (card.width() * 0.36 / 92.0).clamp(0.6, 1.0);
                let (w, h) = fit_cover(h.min((seek_y - 12.0 - info_top).max(28.0)), card.width() * 0.5);
                (w, h, info_top)
            };
            let art = Rect::from_min_size(Pos2::new(left, art_y), Vec2::new(aw, ah));
            if state.is_empty() {
                draw_ghost_art(&p, art, accent, fg);
                let tx = art.right() + 12.0;
                put_text(
                    &p,
                    Pos2::new(tx, art.center().y - 7.0),
                    Align2::LEFT_CENTER,
                    &crate::i18n::tr("No media playing"),
                    semibold(12.5 * txt),
                    with_alpha(fg, 0.88),
                    shadow,
                );
                put_text(
                    &p,
                    Pos2::new(tx, art.center().y + 9.0),
                    Align2::LEFT_CENTER,
                    &crate::i18n::tr("Play music or a video to see it here"),
                    FontId::proportional(10.0 * txt),
                    with_alpha(fg, 0.42),
                    shadow,
                );
                return;
            }
            draw_art(ui, state, thumb, art, accent, fg, glow_style, &cover_opts);
            let info_left = art.right() + 12.0;
            let info_w = (right - info_left).max(20.0);
            let st = (ah / 96.0).clamp(0.72, 1.0);
            let title_y = info_top + 9.0 * st.max(0.85) * txt;
            let artist_y = title_y + 18.0 * st.max(0.85) * txt;
            let mut title_max = info_w;
            if opts.show_app_label {
                let cw = draw_app_chip(&p, &state.app, state.playing, right, title_y, accent, info_w, style, shadow);
                if cw > 0.0 {
                    title_max = (info_w - cw - 8.0).max(20.0);
                }
            }
            let title_f = semibold(14.0 * st * txt);
            let title = fit_text(&p, &state.title, &title_f, title_max);
            put_text(&p, Pos2::new(info_left, title_y), Align2::LEFT_CENTER, &title, title_f, fg, shadow);
            draw_artist_line(&p, state, info_left, artist_y, info_w, fg, 11.0 * st.max(0.85) * txt, shadow);
            if opts.show_controls {
                let play_r = (ah * 0.19).clamp(12.0, 16.5) * btn;
                let side_r = (ah * 0.135).clamp(9.5, 12.0) * btn;
                let gap = 5.0 * btn;
                let cy = ((artist_y + 9.0) + (seek_y - 12.0)) * 0.5;
                let order: [(BtnKind, f32, bool); 3] = if play_between {
                    [
                        (BtnKind::Prev, side_r, show_prev),
                        (BtnKind::Play, play_r, show_play),
                        (BtnKind::Next, side_r, show_next),
                    ]
                } else {
                    [
                        (BtnKind::Prev, side_r, show_prev),
                        (BtnKind::Next, side_r, show_next),
                        (BtnKind::Play, play_r, show_play),
                    ]
                };
                let mut x = info_left + 1.0;
                for (kind, radius, show) in order {
                    if !show {
                        continue;
                    }
                    let cx = x + radius;
                    draw_ctrl(ui, state, cmd, kind, Pos2::new(cx, cy), radius, accent, fg, buttons, "classic", style, bi);
                    x = cx + radius + gap;
                }
            }
            if opts.show_seek_bar {
                let bar_h = (if style == NpStyle::Minimal { 3.0 } else { 4.5 }) * seek_mul;
                draw_seek(ui, state, cmd, left, right, seek_y, accent, fg, bar_h, true, "classic", shadow);
            }
        }
    }
}

/// Largeur et bord gauche (relatif au moniteur principal) de la barre Now
/// Playing posée sur la barre des tâches. Largeur bornée à 240..=largeur
/// écran ; `pos_x == None` = centrée ; en pleine largeur, bord gauche à 0.
pub fn bar_layout(primary_w: f32, full_width: bool, width: f32, pos_x: Option<f32>) -> (f32, f32) {
    let pw = primary_w.max(1.0);
    if full_width {
        return (pw, 0.0);
    }
    let w = width.clamp(240.0, pw.max(240.0)).min(pw);
    let max_x = (pw - w).max(0.0);
    let left = pos_x.unwrap_or(max_x * 0.5).clamp(0.0, max_x);
    (w, left)
}

/// Hauteur de la barre Now Playing : 0 = hauteur réelle de la barre des
/// tâches (adaptée aux petites barres 24..=72, 48 si auto-masquée), sinon
/// hauteur personnalisée 24..=240 plafonnée à la hauteur de l'écran.
pub fn bar_height(primary_h: f32, taskbar_h: f32, custom_h: f32) -> f32 {
    let ph = primary_h.max(1.0);
    if custom_h > 1.0 {
        custom_h.clamp(24.0, 240.0).min(ph)
    } else if taskbar_h >= 18.0 {
        taskbar_h.clamp(24.0, 72.0)
    } else {
        48.0
    }
}

/// Échelle du contenu de la barre selon sa hauteur et le réglage utilisateur
/// (`nowplaying_bar_scale`), pour que texte/pochette/contrôles suivent toutes
/// les tailles (petite taskbar 32 px, barre étirée 140 px, DPI variable).
pub fn bar_content_k(bar_h: f32, user_scale: f32) -> f32 {
    (bar_h / 46.0).clamp(0.72, 2.4) * user_scale.clamp(0.6, 1.8)
}

fn fmt_time(sec: f64) -> String {
    let s = sec.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pretty_app_shortens_aumids() {
        assert_eq!(pretty_app("Brave.UserData.Profile1"), "Brave");
        assert_eq!(pretty_app("Spotify.exe"), "Spotify");
        assert_eq!(pretty_app("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic"), "Media Player");
        assert_eq!(pretty_app("vlc.exe"), "VLC");
        assert_eq!(pretty_app(""), "");
    }

    #[test]
    fn bar_layout_and_height_rules() {
        // Centrée par défaut, largeur libre bornée.
        assert_eq!(bar_layout(2560.0, false, 580.0, None), (580.0, 990.0));
        // Position explicite conservée si elle reste dans l'écran.
        assert_eq!(bar_layout(2560.0, false, 600.0, Some(120.0)), (600.0, 120.0));
        // Position et largeur hors bornes : ramenées dans le moniteur.
        assert_eq!(bar_layout(1920.0, false, 5000.0, Some(400.0)), (1920.0, 0.0));
        assert_eq!(bar_layout(2560.0, false, 100.0, Some(-50.0)), (240.0, 0.0));
        assert_eq!(bar_layout(2560.0, false, 580.0, Some(99999.0)), (580.0, 1980.0));
        // Pleine largeur : occupe tout le moniteur, bord gauche 0.
        assert_eq!(bar_layout(2560.0, true, 580.0, Some(300.0)), (2560.0, 0.0));
        // Hauteurs : auto = barre des tâches (petite barre incluse), custom bornée.
        assert_eq!(bar_height(1440.0, 48.0, 0.0), 48.0);
        assert_eq!(bar_height(1440.0, 10.0, 0.0), 48.0);
        assert_eq!(bar_height(1080.0, 48.0, 72.0), 72.0);
        assert_eq!(bar_height(100.0, 48.0, 120.0), 100.0);
        assert_eq!(bar_height(1440.0, 48.0, 500.0), 240.0);
        assert_eq!(bar_height(720.0, 32.0, 0.0), 32.0);
        assert_eq!(bar_height(720.0, 90.0, 0.0), 72.0);
        // Échelle du contenu : suit la hauteur puis le curseur utilisateur.
        assert!((bar_content_k(48.0, 1.0) - 48.0 / 46.0).abs() < 0.001);
        assert!(bar_content_k(32.0, 1.0) < bar_content_k(48.0, 1.0));
        assert!(bar_content_k(120.0, 1.0) > bar_content_k(48.0, 1.0));
        assert!((bar_content_k(48.0, 1.5) / bar_content_k(48.0, 1.0) - 1.5).abs() < 0.001);
    }

    #[test]
    fn bar_fits_every_resolution_and_dpi() {
        // (largeur, hauteur physique, ppp, hauteur barre des tâches physique)
        let modes = [
            (1024.0, 600.0, 1.0, 40.0),
            (1280.0, 720.0, 1.0, 40.0),
            (1366.0, 768.0, 1.0, 48.0),
            (1920.0, 1080.0, 1.0, 48.0),
            (1920.0, 1080.0, 1.25, 60.0),
            (1920.0, 1080.0, 1.5, 72.0),
            (2560.0, 1440.0, 1.0, 48.0),
            (2560.0, 1440.0, 1.25, 60.0),
            (3840.0, 2160.0, 1.5, 72.0),
            (3840.0, 2160.0, 2.0, 96.0),
            (3840.0, 2160.0, 1.0, 30.0),
        ];
        for (sw, sh, ppp, tb_px) in modes {
            let lw = sw / ppp;
            let lh = sh / ppp;
            let tb = tb_px / ppp;
            // Barre par défaut centrée : reste toujours entièrement dans l'écran.
            let (w, left) = bar_layout(lw, false, 580.0, Some(99999.0));
            assert!(w >= 240.0 && w <= lw, "largeur {w} hors écran {lw} @{ppp}");
            assert!(left >= 0.0 && left + w <= lw + 0.01, "barre déborde {left}+{w} > {lw}");
            let (w2, left2) = bar_layout(lw, false, 580.0, None);
            assert!(w2 >= 240.0 && w2 <= lw);
            assert!((left2 - (lw - w2) * 0.5).abs() < 0.01);
            // Pleine largeur = écran pile.
            assert_eq!(bar_layout(lw, true, 580.0, Some(10.0)), (lw, 0.0));
            // Hauteur auto = hauteur de barre des tâches en points, plafonnée.
            let h = bar_height(lh, tb, 0.0);
            assert!(h >= 24.0 && h <= lh && h <= 72.0, "hauteur {h} invalide ({lh}, tb {tb})");
            // Hauteur personnalisée ne dépasse jamais l'écran.
            for custom in [24.0, 48.0, 96.0, 240.0, 999.0] {
                let hc = bar_height(lh, tb, custom);
                assert!(hc <= lh && hc >= 24.0);
            }
            // Le contenu garde une échelle exploitable à toutes les tailles.
            let k = bar_content_k(h.min(lh), 1.0);
            assert!(k >= 0.72 * 0.95 && k <= 2.4 * 1.05, "k={k} h={h} @{ppp}");
        }
    }

    #[test]
    fn widget_bg_opacity_and_override_drive_transparent_veil() {
        // Opacité 0 : fond totalement transparent (texte/contrôles restent dessinés).
        assert_eq!(transparent_veil(None, 0.0).a(), 0);
        let full = transparent_veil(None, 1.0);
        assert_eq!(full, Color32::from_rgba_unmultiplied(8, 10, 14, 34));
        // Couleur personnalisée du widget : respectée telle quelle (alpha plein
        // à opacité 100 %), plus le voile de base à 34/255.
        let custom = transparent_veil(Some(Color32::from_rgb(200, 100, 50)), 1.0);
        assert_eq!(custom, Color32::from_rgba_unmultiplied(200, 100, 50, 255));
        let half = transparent_veil(Some(Color32::from_rgb(200, 100, 50)), 0.5);
        assert_eq!(half, Color32::from_rgba_unmultiplied(200, 100, 50, 127));
        assert_eq!(transparent_veil(Some(Color32::from_rgb(200, 100, 50)), 0.0).a(), 0);
        assert!(half.a() < custom.a() && half.a() > 0);
    }

    #[test]
    fn palette_samples_cover_and_picks_sources() {
        // Pochette unie rouge-orangé : toutes les sources ont la même teinte.
        let solid = image::RgbaImage::from_pixel(32, 32, image::Rgba([200, 100, 50, 255]));
        let p = NpPalette::from_rgba(&solid);
        assert_eq!(p.average, Color32::from_rgb(200, 100, 50));
        assert_eq!(p.dominant, Color32::from_rgb(200, 100, 50));
        assert_eq!(p.muted, Color32::from_rgb(200, 100, 50));
        assert_eq!(p.pick(NpColorSource::Average), p.average);
        // Moitié sombre / moitié vive : la moyenne se situe entre les deux,
        // la source Dark renvoie la zone sombre, Light la zone claire.
        let mut img = image::RgbaImage::new(32, 32);
        for (x, _y, px) in img.enumerate_pixels_mut() {
            *px = if x < 16 {
                image::Rgba([10, 12, 20, 255])
            } else {
                image::Rgba([240, 40, 40, 255])
            };
        }
        let p = NpPalette::from_rgba(&img);
        assert_eq!(p.dark, Color32::from_rgb(10, 12, 20));
        assert_eq!(p.light, Color32::from_rgb(240, 40, 40));
        assert!(p.average.r() > 100 && p.average.r() < 160);
        assert!(p.average.b() > 20 && p.average.b() < 60);
        // Pixel transparent ignoré : pas de plantage, repli sur le défaut.
        let empty = image::RgbaImage::from_pixel(8, 8, image::Rgba([0, 0, 0, 0]));
        assert_eq!(NpPalette::from_rgba(&empty), NpPalette::default());
    }

    #[test]
    fn appearance_exposes_cover_adaptive_and_button_options() {
        let s = crate::core::config::Settings::default();
        let custom = serde_json::json!({
            "cover_full": true,
            "cover_scale": 1.4,
            "cover_aspect": 1.8,
            "cover_radius": 6.0,
            "cover_glow": 150.0,
            "cover_glow_color": "#FF112233",
            "cover_border_width": 2.0,
            "button_style": "Neon",
            "button_scale": 1.2,
            "text_scale": 1.1,
            "seek_scale": 1.5,
            "adaptive": true,
            "adaptive_source": "Vibrant",
            "adaptive_strength": 80.0,
            "adaptive_darken": 40.0,
            "adaptive_bg": true,
            "adaptive_text": false,
        });
        let a = NpAppearance::resolve(&custom, &s);
        let o = a.apply_to_options(NpOptions::default());
        assert!(o.cover_full);
        assert!((o.cover_scale - 1.4).abs() < 0.01);
        assert!((o.cover_aspect - 1.8).abs() < 0.01);
        assert!((o.cover_radius - 6.0).abs() < 0.01);
        assert!((o.cover_glow - 150.0).abs() < 0.01);
        assert_eq!(o.cover_glow_color, Some(Color32::from_rgb(0x11, 0x22, 0x33)));
        assert_eq!(o.button_style, NpButtonStyle::Neon);
        assert!((o.button_scale - 1.2).abs() < 0.01);
        assert!((o.text_scale - 1.1).abs() < 0.01);
        assert!((o.seek_scale - 1.5).abs() < 0.01);
        assert!(o.adaptive.enabled);
        assert_eq!(o.adaptive.source, NpColorSource::Vibrant);
        assert!((o.adaptive.strength - 0.8).abs() < 0.01);
        assert!(o.adaptive.bg && !o.adaptive.text && o.adaptive.accent);
        // Non modifié sur le widget : valeurs par défaut de la barre.
        let base = NpAppearance::from_settings(&s).apply_to_options(NpOptions::default());
        assert_eq!(base.button_style, NpButtonStyle::Glass);
        assert!(!base.adaptive.enabled);
        assert!(!base.cover_full);
        assert!((base.cover_aspect - 1.0).abs() < 0.01);
    }

    #[test]
    fn style_names_and_neutral_palette() {
        assert_eq!(NpStyle::from_name("mica"), NpStyle::Mica);
        assert_eq!(NpStyle::from_name("Transparent"), NpStyle::Transparent);
        assert_eq!(NpStyle::from_name("minimal"), NpStyle::Minimal);
        assert_eq!(NpStyle::from_name("unknown"), NpStyle::Glass);
        let (st, bg, fg, accent, _) = resolve_style("Mica", true, false, "#FF0000", "#FF0000", "#FF0000", "#FF0000");
        assert_eq!(st, NpStyle::Mica);
        assert!(bg.r() < 80 && fg.r() > 200 && accent.r() > 150);
    }
}
