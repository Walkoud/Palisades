use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};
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

/// Options d'affichage pilotées par le menu contextuel (Widget_Ctx_Np*).
#[derive(Clone, Copy)]
pub struct NpOptions {
    pub show_seek_bar: bool,
    pub show_controls: bool,
    pub show_app_label: bool,
    pub show_cover: bool,
    pub buttons: egui::Color32,
}

impl Default for NpOptions {
    fn default() -> Self {
        Self {
            show_seek_bar: true,
            show_controls: true,
            show_app_label: true,
            show_cover: true,
            buttons: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 160),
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

fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

#[derive(Clone, Copy)]
enum BtnKind {
    Prev,
    Play,
    Next,
}

fn draw_transport(
    ui: &mut Ui,
    state: &MediaState,
    cmd: &Sender<MediaCmd>,
    opts: &NpOptions,
    right: f32,
    center_y: f32,
    scale: f32,
    accent: Color32,
    fg: Color32,
    tag: &'static str,
) {
    if !opts.show_controls {
        return;
    }
    let btn_c = if opts.buttons.a() == 0 { fg } else { opts.buttons };
    let next_w = 28.0 * scale;
    let play_w = 32.0 * scale;
    let prev_w = 28.0 * scale;
    let next = Rect::from_center_size(Pos2::new(right - next_w * 0.5, center_y), Vec2::new(next_w, 28.0 * scale));
    let play = Rect::from_center_size(Pos2::new(next.left() - 4.0 * scale - play_w * 0.5, center_y), Vec2::new(play_w, 32.0 * scale));
    let prev = Rect::from_center_size(Pos2::new(play.left() - 4.0 * scale - prev_w * 0.5, center_y), Vec2::new(prev_w, 28.0 * scale));
    for (kind, rect) in [(BtnKind::Prev, prev), (BtnKind::Play, play), (BtnKind::Next, next)] {
        let id = ui.id().with(("np_btn", tag, match kind { BtnKind::Prev => 0, BtnKind::Play => 1, BtnKind::Next => 2 }));
        let resp = ui.interact(rect, id, Sense::click());
        let p = ui.painter().clone();
        let cs = if kind as u8 == 1 { 1.0 } else { 1.0 };
        let _ = cs;
        if resp.clicked() {
            match kind {
                BtnKind::Prev => {
                    let _ = cmd.send(MediaCmd::Previous);
                }
                BtnKind::Play => {
                    let _ = cmd.send(MediaCmd::Toggle);
                }
                BtnKind::Next => {
                    let _ = cmd.send(MediaCmd::Next);
                }
            }
        }
        if resp.hovered() {
            p.circle_filled(rect.center(), rect.width().min(rect.height()) * 0.5, Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
        }
        match kind {
            BtnKind::Prev => {
                let s = 5.0 * scale;
                let cx = rect.center().x;
                let cy = rect.center().y;
                p.add(Shape::convex_polygon(vec![Pos2::new(cx - s, cy), Pos2::new(cx, cy - s), Pos2::new(cx, cy + s)], btn_c, Stroke::NONE));
                p.add(Shape::convex_polygon(vec![Pos2::new(cx, cy), Pos2::new(cx + s, cy - s), Pos2::new(cx + s, cy + s)], btn_c, Stroke::NONE));
            }
            BtnKind::Next => {
                let s = 5.0 * scale;
                let cx = rect.center().x;
                let cy = rect.center().y;
                p.add(Shape::convex_polygon(vec![Pos2::new(cx + s, cy), Pos2::new(cx, cy - s), Pos2::new(cx, cy + s)], btn_c, Stroke::NONE));
                p.add(Shape::convex_polygon(vec![Pos2::new(cx, cy), Pos2::new(cx - s, cy - s), Pos2::new(cx - s, cy + s)], btn_c, Stroke::NONE));
            }
            BtnKind::Play => {
                p.circle_filled(rect.center(), rect.width().min(rect.height()) * 0.5, accent);
                let cx = rect.center().x;
                let cy = rect.center().y;
                let s = 5.5 * scale;
                if state.playing {
                    let bar_w = 2.4 * scale;
                    let h = 6.0 * scale;
                    p.rect_filled(Rect::from_center_size(Pos2::new(cx - 3.0 * scale, cy), Vec2::new(bar_w, h)), CornerRadius::ZERO, Color32::from_rgb(0x14, 0x14, 0x14));
                    p.rect_filled(Rect::from_center_size(Pos2::new(cx + 3.0 * scale, cy), Vec2::new(bar_w, h)), CornerRadius::ZERO, Color32::from_rgb(0x14, 0x14, 0x14));
                } else {
                    p.add(Shape::convex_polygon(
                        vec![Pos2::new(cx - s * 0.6, cy - s), Pos2::new(cx + s, cy), Pos2::new(cx - s * 0.6, cy + s)],
                        Color32::from_rgb(0x14, 0x14, 0x14),
                        Stroke::NONE,
                    ));
                }
            }
        }
    }
}

fn draw_art(ui: &mut Ui, state: &MediaState, thumb: Option<&egui::TextureHandle>, rect: Rect, accent: Color32, fg: Color32) {
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(8), Color32::from_rgba_unmultiplied(255, 255, 255, 0x30));
    if let Some(t) = thumb {
        let img = egui::Image::from_texture(egui::load::SizedTexture::from_handle(t))
            .fit_to_exact_size(rect.size());
        ui.put(rect, img);
    } else {
        p.text(rect.center(), Align2::CENTER_CENTER, "♪", FontId::proportional((rect.width() * 0.42).clamp(12.0, 28.0)), with_alpha(if accent.a() > 0 { fg } else { fg }, 0.25));
        let _ = state;
    }
}

fn draw_seek(ui: &mut Ui, state: &MediaState, left: f32, right: f32, center_y: f32, accent: Color32, fg: Color32, h: f32, labels: bool) {
    let p = ui.painter().clone();
    let pos_c = with_alpha(fg, 96.0 / 255.0);
    let text_c = with_alpha(fg, 96.0 / 255.0);
    let (bar_l, bar_r) = if labels {
        p.text(Pos2::new(left, center_y), Align2::LEFT_CENTER, fmt_time(state.position_s), FontId::proportional(10.0), pos_c);
        p.text(Pos2::new(right, center_y), Align2::RIGHT_CENTER, fmt_time(state.duration_s), FontId::proportional(10.0), text_c);
        (left + 40.0, right - 40.0)
    } else {
        (left, right)
    };
    let bar = Rect::from_min_max(Pos2::new(bar_l, center_y - h * 0.5), Pos2::new(bar_r, center_y + h * 0.5));
    p.rect_filled(bar, CornerRadius::same((h * 0.5) as u8), Color32::from_rgba_unmultiplied(255, 255, 255, 0x30));
    let frac = if state.duration_s > 0.0 { (state.position_s / state.duration_s).clamp(0.0, 1.0) as f32 } else { 0.0 };
    if frac > 0.0 {
        let mut filled = bar;
        filled.set_width(bar.width() * frac);
        p.rect_filled(filled, CornerRadius::same((h * 0.5) as u8), accent);
    }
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
    _bg: Color32,
    fg: Color32,
    accent: Color32,
    opts: &NpOptions,
) {
    let rect = ui.available_rect_before_wrap();
    let _ = ui.allocate_rect(rect, Sense::hover());
    let p = ui.painter().clone();
    let artist_c = with_alpha(fg, 0.5);
    let app_c = with_alpha(fg, 80.0 / 255.0);
    let dim = with_alpha(fg, 0.5);
    if state.is_empty() {
        p.text(
            Pos2::new(rect.center().x, rect.center().y),
            Align2::CENTER_CENTER,
            &crate::i18n::tr("No media playing"),
            semibold(12.0),
            fg,
        );
        return;
    }
    let title_text = |max_chars: usize| truncate(&state.title, max_chars);
    let layout_name = match layout {
        "Compact" => "Compact",
        "Fluent" => "Fluent",
        "Taskbar" => "Taskbar",
        "TaskbarSlim" => "TaskbarSlim",
        "Minimal" | "Card" | "Bar" => "Taskbar",
        _ => "Classic",
    };
    match layout_name {
        "Compact" => {
            let left = rect.left() + 8.0;
            let right = rect.right() - 8.0;
            let cy = rect.center().y;
            let mut info_left = left;
            if opts.show_cover {
                let art = Rect::from_min_size(Pos2::new(left, cy - 20.0), Vec2::new(40.0, 40.0));
                draw_art(ui, state, thumb, art, accent, fg);
                info_left = art.right() + 8.0;
            }
            draw_transport(ui, state, cmd, opts, right, cy, 1.0, accent, fg, "compact");
            let controls_w = if opts.show_controls { 100.0 } else { 0.0 };
            let max_w = (right - info_left - controls_w - 4.0).max(30.0);
            let chars = ((max_w / 6.5) as usize).clamp(6, 30);
            p.text(Pos2::new(info_left, cy - 8.0), Align2::LEFT_CENTER, title_text(chars), semibold(12.0), fg);
            p.text(Pos2::new(info_left, cy + 8.0), Align2::LEFT_CENTER, truncate(&state.artist, chars), FontId::proportional(12.0), artist_c);
        }
        "Fluent" => {
            let left = rect.left() + 12.0;
            let right = rect.right() - 12.0;
            let mut info_left = left;
            if opts.show_cover {
                let art = Rect::from_min_size(Pos2::new(left, rect.top() + 10.0), Vec2::new(96.0, 96.0)).intersect(rect);
                draw_art(ui, state, thumb, art, accent, fg);
                info_left = left + 96.0 + 14.0;
            }
            let chars = (((right - info_left) / 8.0) as usize).clamp(8, 40);
            let mut y = rect.top() + 10.0;
            p.text(Pos2::new(info_left, y), Align2::LEFT_TOP, title_text(chars), semibold(16.0), fg);
            y += 22.0;
            p.text(Pos2::new(info_left, y), Align2::LEFT_TOP, truncate(&state.artist, chars), FontId::proportional(12.0), artist_c);
            y += 18.0;
            if opts.show_app_label && !state.app.is_empty() {
                p.text(Pos2::new(info_left, y), Align2::LEFT_TOP, truncate(&state.app, chars), FontId::proportional(10.0), app_c);
                y += 15.0;
            }
            if opts.show_controls {
                let cy = y + 16.0;
                for (kind, cx) in [(0u8, 14.0f32), (1u8, 46.0f32), (2u8, 78.0f32)] {
                    let w = if kind == 1 { 32.0 } else { 28.0 };
                    let r = Rect::from_center_size(Pos2::new(info_left + cx, cy), Vec2::new(w, 32.0));
                    draw_one_control(ui, state, cmd, kind, r, accent, opts.buttons, "fluent");
                }
            }
            if opts.show_seek_bar {
                draw_seek(ui, state, left, right, rect.bottom() - 16.0, accent, fg, 4.0, true);
            }
        }
        "Taskbar" | "TaskbarSlim" => {
            let slim = layout_name == "TaskbarSlim";
            let scale = if slim { 0.7 } else { 1.0 };
            let (mx, my) = if slim { (6.0, 3.0) } else { (6.0, 4.0) };
            let left = rect.left() + mx;
            let right = rect.right() - mx;
            let cy = (rect.top() + my + (rect.bottom() - rect.top() - my) * 0.5).min(rect.center().y);
            let art_sz = if slim { 22.0 } else { 32.0 };
            let mut info_left = left;
            if opts.show_cover {
                let art = Rect::from_min_size(Pos2::new(left, cy - art_sz * 0.5), Vec2::new(art_sz, art_sz));
                draw_art(ui, state, thumb, art, accent, fg);
                info_left = art.right() + 6.0;
            }
            let controls_w = if opts.show_controls { 104.0 * scale } else { 0.0 };
            let chars = (((right - info_left - controls_w) / (if slim { 5.0 } else { 6.2 })) as usize).clamp(6, 34);
            let (ts, asz) = if slim { (9.0, 8.0) } else { (11.0, 9.0) };
            p.text(Pos2::new(info_left, cy - asz * 0.65), Align2::LEFT_CENTER, title_text(chars), semibold(ts), fg);
            p.text(Pos2::new(info_left, cy + asz * 0.8 + 1.0), Align2::LEFT_CENTER, truncate(&state.artist, chars), FontId::proportional(asz), artist_c);
            draw_transport(ui, state, cmd, opts, right, cy, scale, accent, fg, if slim { "slim" } else { "taskbar" });
            if opts.show_seek_bar {
                draw_seek(ui, state, rect.left(), rect.right(), rect.bottom() - 1.0, accent, fg, 2.0, false);
            }
        }
        _ => {
            // Classic : art 72, marges contenu 10,8,10,4, barre de progression 10,0,10,8.
            let left = rect.left() + 10.0;
            let right = rect.right() - 10.0;
            let top = rect.top() + 8.0;
            let art_sz = 72.0f32.min((rect.height() - 16.0).max(24.0));
            let mut info_left = left;
            if opts.show_cover {
                let art = Rect::from_min_size(Pos2::new(left, top), Vec2::new(art_sz, art_sz));
                draw_art(ui, state, thumb, art, accent, fg);
                info_left = left + 82.0;
            }
            let chars = (((right - info_left) / 7.0) as usize).clamp(8, 40);
            let mut y = top;
            p.text(Pos2::new(info_left, y), Align2::LEFT_TOP, title_text(chars), semibold(13.0), fg);
            y += 18.0;
            p.text(Pos2::new(info_left, y), Align2::LEFT_TOP, truncate(&state.artist, chars), FontId::proportional(12.0), artist_c);
            y += 16.0;
            if opts.show_app_label && !state.app.is_empty() {
                p.text(Pos2::new(info_left, y), Align2::LEFT_TOP, truncate(&state.app, chars), FontId::proportional(9.0), app_c);
                y += 12.0;
            }
            if opts.show_controls {
                let cy = y + 4.0 + 16.0;
                let max_x = (info_left + 104.0).min(right);
                draw_transport_left(ui, state, cmd, opts, info_left, cy, accent, fg);
                let _ = max_x;
            }
            if opts.show_seek_bar {
                let sy = rect.bottom() - 8.0 - 7.0;
                draw_seek(ui, state, left, right, sy, accent, fg, 4.0, true);
            }
            let _ = dim;
        }
    }
}

fn draw_one_control(
    ui: &mut Ui,
    state: &MediaState,
    cmd: &Sender<MediaCmd>,
    kind: u8,
    rect: Rect,
    accent: Color32,
    buttons: Color32,
    tag: &'static str,
) {
    let resp = ui.interact(rect, ui.id().with(("np_one", tag, kind)), Sense::click());
    let p = ui.painter().clone();
    if resp.clicked() {
        match kind {
            0 => {
                let _ = cmd.send(MediaCmd::Previous);
            }
            1 => {
                let _ = cmd.send(MediaCmd::Toggle);
            }
            _ => {
                let _ = cmd.send(MediaCmd::Next);
            }
        }
    }
    if resp.hovered() {
        p.circle_filled(rect.center(), rect.width().min(rect.height()) * 0.5, Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
    }
    let cx = rect.center().x;
    let cy = rect.center().y;
    let btn_c = if buttons.a() == 0 { Color32::WHITE } else { buttons };
    match kind {
        1 => {
            p.circle_filled(rect.center(), rect.width().min(rect.height()) * 0.5, accent);
            if state.playing {
                p.rect_filled(Rect::from_center_size(Pos2::new(cx - 3.0, cy), Vec2::new(2.4, 6.0)), CornerRadius::ZERO, Color32::from_rgb(0x14, 0x14, 0x14));
                p.rect_filled(Rect::from_center_size(Pos2::new(cx + 3.0, cy), Vec2::new(2.4, 6.0)), CornerRadius::ZERO, Color32::from_rgb(0x14, 0x14, 0x14));
            } else {
                p.add(Shape::convex_polygon(
                    vec![Pos2::new(cx - 3.0, cy - 5.5), Pos2::new(cx + 5.5, cy), Pos2::new(cx - 3.0, cy + 5.5)],
                    Color32::from_rgb(0x14, 0x14, 0x14),
                    Stroke::NONE,
                ));
            }
        }
        0 => {
            p.add(Shape::convex_polygon(vec![Pos2::new(cx - 5.0, cy), Pos2::new(cx, cy - 5.0), Pos2::new(cx, cy + 5.0)], btn_c, Stroke::NONE));
            p.add(Shape::convex_polygon(vec![Pos2::new(cx, cy), Pos2::new(cx + 5.0, cy - 5.0), Pos2::new(cx + 5.0, cy + 5.0)], btn_c, Stroke::NONE));
        }
        _ => {
            p.add(Shape::convex_polygon(vec![Pos2::new(cx + 5.0, cy), Pos2::new(cx, cy - 5.0), Pos2::new(cx, cy + 5.0)], btn_c, Stroke::NONE));
            p.add(Shape::convex_polygon(vec![Pos2::new(cx, cy), Pos2::new(cx - 5.0, cy - 5.0), Pos2::new(cx - 5.0, cy + 5.0)], btn_c, Stroke::NONE));
        }
    }
}

fn draw_transport_left(
    ui: &mut Ui,
    state: &MediaState,
    cmd: &Sender<MediaCmd>,
    opts: &NpOptions,
    left: f32,
    center_y: f32,
    accent: Color32,
    fg: Color32,
) {
    if !opts.show_controls {
        return;
    }
    let btn_c = if opts.buttons.a() == 0 { fg } else { opts.buttons };
    let prev = Rect::from_min_size(Pos2::new(left, center_y - 14.0), Vec2::new(28.0, 28.0));
    let play = Rect::from_min_size(Pos2::new(left + 32.0, center_y - 16.0), Vec2::new(32.0, 32.0));
    let next = Rect::from_min_size(Pos2::new(left + 68.0, center_y - 14.0), Vec2::new(28.0, 28.0));
    for (kind, rect) in [(BtnKind::Prev, prev), (BtnKind::Play, play), (BtnKind::Next, next)] {
        let id = ui.id().with(("npl", match kind { BtnKind::Prev => 0, BtnKind::Play => 1, BtnKind::Next => 2 }));
        let resp = ui.interact(rect, id, Sense::click());
        if resp.clicked() {
            match kind {
                BtnKind::Prev => {
                    let _ = cmd.send(MediaCmd::Previous);
                }
                BtnKind::Play => {
                    let _ = cmd.send(MediaCmd::Toggle);
                }
                BtnKind::Next => {
                    let _ = cmd.send(MediaCmd::Next);
                }
            }
        }
        let p = ui.painter().clone();
        if resp.hovered() {
            p.circle_filled(rect.center(), rect.width().min(rect.height()) * 0.5, Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
        }
        let cx = rect.center().x;
        let cy = rect.center().y;
        match kind {
            BtnKind::Prev => {
                p.add(Shape::convex_polygon(vec![Pos2::new(cx - 5.0, cy), Pos2::new(cx, cy - 5.0), Pos2::new(cx, cy + 5.0)], btn_c, Stroke::NONE));
                p.add(Shape::convex_polygon(vec![Pos2::new(cx, cy), Pos2::new(cx + 5.0, cy - 5.0), Pos2::new(cx + 5.0, cy + 5.0)], btn_c, Stroke::NONE));
            }
            BtnKind::Play => {
                p.circle_filled(rect.center(), rect.width().min(rect.height()) * 0.5, accent);
                if state.playing {
                    p.rect_filled(Rect::from_center_size(Pos2::new(cx - 3.0, cy), Vec2::new(2.4, 6.0)), CornerRadius::ZERO, Color32::from_rgb(0x14, 0x14, 0x14));
                    p.rect_filled(Rect::from_center_size(Pos2::new(cx + 3.0, cy), Vec2::new(2.4, 6.0)), CornerRadius::ZERO, Color32::from_rgb(0x14, 0x14, 0x14));
                } else {
                    p.add(Shape::convex_polygon(
                        vec![Pos2::new(cx - 3.0, cy - 5.5), Pos2::new(cx + 5.5, cy), Pos2::new(cx - 3.0, cy + 5.5)],
                        Color32::from_rgb(0x14, 0x14, 0x14),
                        Stroke::NONE,
                    ));
                }
            }
            BtnKind::Next => {
                p.add(Shape::convex_polygon(vec![Pos2::new(cx + 5.0, cy), Pos2::new(cx, cy - 5.0), Pos2::new(cx, cy + 5.0)], btn_c, Stroke::NONE));
                p.add(Shape::convex_polygon(vec![Pos2::new(cx, cy), Pos2::new(cx - 5.0, cy - 5.0), Pos2::new(cx - 5.0, cy + 5.0)], btn_c, Stroke::NONE));
            }
        }
    }
}

fn fmt_time(sec: f64) -> String {
    let s = sec.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn truncate(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() > max {
        let mut out: String = chars.iter().take(max).collect();
        out.push('…');
        out
    } else {
        s.to_string()
    }
}
