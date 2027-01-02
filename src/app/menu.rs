//! Menu contextuel style "Kali" du .NET d'origine (Ressources/KaliMenu.xaml) :
//! panneau sombre vitré #F2181E26, bord cyan #3D00E5FF, coins 12, padding 6,
//! items 30px min, survol #232D3B + bord #3300E5FF texte blanc, point de coche
//! cyan #00E5FF, séparateur #2A3340, sous-menus au survol avec flèche ›.

use egui::{Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Shape, Stroke, Vec2};

const FONT_SIZE: f32 = 12.5;
const TEXT: Color32 = Color32::from_rgb(0xE8, 0xEE, 0xF4);
const TEXT_HOVER: Color32 = Color32::WHITE;
const TEXT_DISABLED: Color32 = Color32::from_rgb(0x5D, 0x6B, 0x82);
const MENU_BG: Color32 = Color32::from_rgba_premultiplied(0x17, 0x1D, 0x24, 0xF2);
const MENU_BORDER: Color32 = Color32::from_rgba_premultiplied(0x00, 0x37, 0x3D, 0x3D);
const SEPARATOR: Color32 = Color32::from_rgb(0x2A, 0x33, 0x40);
const CYAN: Color32 = Color32::from_rgb(0x00, 0xE5, 0xFF);
const ARROW: Color32 = Color32::from_rgb(0x7D, 0x8C, 0xA3);
const HINT_SIZE: f32 = 10.5;
const HINT_COLOR: Color32 = Color32::from_rgb(0xA6, 0xB4, 0xC6);
const KEYCAP_BG: Color32 = Color32::from_rgb(0x21, 0x2A, 0x38);
const KEYCAP_BORDER: Color32 = Color32::from_rgb(0x30, 0x3E, 0x52);

#[derive(Clone)]
pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub icon: Option<&'static str>,
    pub hint: Option<String>,
    pub checked: Option<bool>,
    pub enabled: bool,
    pub children: Vec<Entry>,
}

#[derive(Clone)]
pub enum Entry {
    Separator,
    Item(MenuItem),
}

/// Taille extérieure nécessaire pour afficher le menu et un éventuel sous-menu
/// (utilisée par la fenêtre popup de l'Island, toujours au-dessus d'elle).
fn submenu_depth(entries: &[Entry]) -> usize {
    let mut depth = 0usize;
    for e in entries {
        if let Entry::Item(it) = e {
            if !it.children.is_empty() {
                depth = depth.max(1 + submenu_depth(&it.children));
            }
        }
    }
    depth
}

pub fn popup_size(ctx: &egui::Context, entries: &[Entry], min_content_w: f32) -> (f32, f32) {
    let (aw, h) = measure(ctx, entries);
    let content_w = aw.max(min_content_w);
    let extra_levels = submenu_depth(entries).saturating_sub(1) as f32;
    (content_w + 12.0 + 230.0 + 200.0 * extra_levels, h + 12.0 + 24.0)
}

impl Entry {
    pub fn item(id: &str, label: &str) -> Entry {
        Entry::Item(MenuItem {
            id: id.into(),
            label: label.into(),
            icon: None,
            hint: None,
            checked: None,
            enabled: true,
            children: Vec::new(),
        })
    }
    pub fn check(id: &str, label: &str, checked: bool) -> Entry {
        Entry::Item(MenuItem {
            id: id.into(),
            label: label.into(),
            icon: None,
            hint: None,
            checked: Some(checked),
            enabled: true,
            children: Vec::new(),
        })
    }
    pub fn sub(label: &str, children: Vec<Entry>) -> Entry {
        Entry::Item(MenuItem {
            id: String::new(),
            label: label.into(),
            icon: None,
            hint: None,
            checked: None,
            enabled: true,
            children,
        })
    }
    pub fn sep() -> Entry {
        Entry::Separator
    }
    pub fn with_icon(mut self, icon: &'static str) -> Entry {
        if let Entry::Item(it) = &mut self {
            it.icon = Some(icon);
        }
        self
    }
    pub fn with_hint(mut self, hint: &str) -> Entry {
        if let Entry::Item(it) = &mut self {
            it.hint = Some(hint.into());
        }
        self
    }
    pub fn disabled(mut self) -> Entry {
        if let Entry::Item(it) = &mut self {
            it.enabled = false;
        }
        self
    }
}

fn text_width(ctx: &egui::Context, text: &str, size: f32) -> f32 {
    ctx.fonts_mut(|f| {
        f.layout_no_wrap(text.to_owned(), FontId::proportional(size), Color32::WHITE)
            .size()
            .x
    })
}

/// Icônes vectorielles style Lucide (dessinées, aucun glyphe emoji requis).
fn draw_icon(p: &egui::Painter, name: &str, center: Pos2, size: f32, color: Color32) {
    let s = size / 16.0;
    let pt = |x: f32, y: f32| Pos2::new(center.x + (x - 8.0) * s, center.y + (y - 8.0) * s);
    let stroke = Stroke::new((1.5 * s).max(1.0), color);
    let line = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([pt(a.0, a.1), pt(b.0, b.1)], stroke);
    };
    let poly = |pts: &[(f32, f32)], closed: bool| {
        let mut v: Vec<Pos2> = pts.iter().map(|&(x, y)| pt(x, y)).collect();
        if closed {
            if let Some(&first) = v.first() {
                v.push(first);
            }
        }
        p.add(Shape::line(v, stroke));
    };
    let circle = |cx: f32, cy: f32, r: f32| {
        p.circle_stroke(pt(cx, cy), r * s, stroke);
    };
    let dot = |cx: f32, cy: f32, r: f32| {
        p.circle_filled(pt(cx, cy), r * s, color);
    };
    let rrect = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_stroke(
            Rect::from_min_max(pt(x0, y0), pt(x1, y1)),
            CornerRadius::same((2.0 * s).round() as u8),
            stroke,
            egui::StrokeKind::Inside,
        );
    };
    match name {
        "open" => {
            line((5.0, 13.0), (12.5, 5.5));
            poly(&[(7.5, 4.5), (13.5, 4.5), (13.5, 10.5)], false);
            poly(&[(3.0, 8.5), (3.0, 13.0), (7.5, 13.0)], false);
        }
        "folder" => {
            poly(
                &[
                    (2.0, 12.5),
                    (2.0, 4.0),
                    (6.0, 4.0),
                    (7.5, 5.8),
                    (14.0, 5.8),
                    (14.0, 12.5),
                ],
                true,
            );
        }
        "admin" => {
            poly(
                &[
                    (8.0, 2.0),
                    (13.0, 4.2),
                    (13.0, 8.5),
                    (8.0, 14.0),
                    (3.0, 8.5),
                    (3.0, 4.2),
                ],
                true,
            );
            poly(&[(5.6, 8.0), (7.3, 9.7), (10.6, 6.3)], false);
        }
        "openwith" => {
            rrect(2.5, 3.0, 13.5, 13.0);
            line((2.5, 6.5), (13.5, 6.5));
            line((5.5, 9.5), (8.5, 9.5));
            line((5.5, 11.2), (10.5, 11.2));
        }
        "cut" => {
            circle(4.3, 4.2, 2.0);
            circle(4.3, 11.8, 2.0);
            line((5.9, 5.3), (13.0, 12.8));
            line((5.9, 10.7), (13.0, 3.2));
        }
        "copy" => {
            rrect(2.5, 2.5, 10.0, 10.0);
            rrect(6.0, 6.0, 13.5, 13.5);
        }
        "paste" => {
            rrect(3.0, 3.5, 13.0, 14.0);
            rrect(5.5, 2.0, 10.5, 4.5);
            line((5.5, 8.0), (10.5, 8.0));
            line((5.5, 10.5), (10.0, 10.5));
        }
        "copypath" => {
            poly(
                &[
                    (3.5, 1.8),
                    (9.8, 1.8),
                    (12.8, 4.8),
                    (12.8, 14.2),
                    (3.5, 14.2),
                ],
                true,
            );
            poly(&[(9.8, 1.8), (9.8, 4.8), (12.8, 4.8)], false);
            line((5.6, 8.2), (10.6, 8.2));
            line((5.6, 10.6), (10.6, 10.6));
        }
        "copyname" => {
            poly(
                &[
                    (2.5, 8.2),
                    (8.2, 2.5),
                    (13.5, 2.5),
                    (13.5, 7.8),
                    (7.8, 13.5),
                ],
                true,
            );
            dot(11.0, 5.0, 1.1);
        }
        "rename" => {
            poly(
                &[
                    (2.5, 13.5),
                    (3.5, 9.8),
                    (10.8, 2.5),
                    (13.5, 5.2),
                    (6.2, 12.5),
                ],
                true,
            );
            line((9.3, 4.0), (12.0, 6.7));
        }
        "delete" => {
            line((3.5, 4.5), (12.5, 4.5));
            poly(&[(6.2, 4.5), (6.2, 2.8), (9.8, 2.8), (9.8, 4.5)], false);
            poly(&[(5.0, 4.5), (5.8, 13.5), (10.2, 13.5), (11.0, 4.5)], false);
            line((6.9, 7.2), (7.1, 11.0));
            line((9.1, 7.2), (8.9, 11.0));
        }
        "props" => {
            line((2.5, 4.5), (13.5, 4.5));
            line((2.5, 8.0), (13.5, 8.0));
            line((2.5, 11.5), (13.5, 11.5));
            circle(5.5, 4.5, 1.6);
            circle(10.5, 8.0, 1.6);
            circle(6.5, 11.5, 1.6);
        }
        "more" => {
            dot(4.3, 8.0, 1.3);
            dot(8.0, 8.0, 1.3);
            dot(11.7, 8.0, 1.3);
        }
        // Icônes emoji historiques des autres menus : rendu texte tel quel.
        other => {
            p.text(
                center,
                Align2::CENTER_CENTER,
                other,
                FontId::proportional(13.0),
                color,
            );
        }
    }
}

fn hint_parts(hint: &str) -> Vec<&str> {
    hint.split('+')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect()
}

fn hint_width(ctx: &egui::Context, hint: &str) -> f32 {
    let parts = hint_parts(hint);
    let mut w = 0.0;
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            w += 4.0;
        }
        w += text_width(ctx, part, HINT_SIZE) + 10.0;
    }
    w
}

fn measure(ctx: &egui::Context, entries: &[Entry]) -> (f32, f32) {
    let mut w: f32 = 0.0;
    let mut h: f32 = 0.0;
    for e in entries {
        match e {
            Entry::Separator => h += 11.0,
            Entry::Item(it) => {
                let mut iw = 10.0 + 12.0 + 2.0; // padding 10/12 + marge 1
                if it.checked.is_some() {
                    iw += 18.0; // zone point de coche
                } else if it.icon.is_some() {
                    iw += 18.0 + 8.0;
                }
                iw += text_width(ctx, &crate::i18n::tr(&it.label), FONT_SIZE);
                if let Some(hint) = &it.hint {
                    iw += 28.0 + hint_width(ctx, hint);
                }
                if !it.children.is_empty() {
                    iw += 14.0 + text_width(ctx, "›", 14.0) + 2.0;
                }
                w = w.max(iw);
                h += item_height(ctx);
            }
        }
    }
    (w, h)
}

fn item_height(ctx: &egui::Context) -> f32 {
    let th = ctx.fonts_mut(|f| {
        f.layout_no_wrap("Ag".to_owned(), FontId::proportional(FONT_SIZE), Color32::WHITE)
            .size()
            .y
    });
    (th + 14.0).max(30.0)
}

/// Affiche un menu Kali à `pos`. Retourne (rect total incl. sous-menus ouverts, id cliqué).
pub fn show(ctx: &egui::Context, id: Id, pos: Pos2, entries: &[Entry], min_content_w: f32) -> (Rect, Option<String>) {
    // Opacité globale du menu (fade-out géré par l'overlay via une valeur temporaire).
    let alpha: f32 = ctx
        .data(|d| d.get_temp::<f32>(Id::new("menu_fade_alpha")))
        .unwrap_or(1.0)
        .clamp(0.0, 1.0);
    // Fade-in rapide à l'ouverture (horloge egui, sans état persistant hors ctx).
    let now_t = ctx.input(|i| i.time);
    let frame_now_nr = ctx.cumulative_frame_nr();
    let prev_anim = ctx.data(|d| d.get_temp::<(u64, f64)>(id.with("show_anim")));
    let start_t = match prev_anim {
        Some((pf, st)) if pf.saturating_add(1) == frame_now_nr => st,
        _ => now_t,
    };
    ctx.data_mut(|d| d.insert_temp(id.with("show_anim"), (frame_now_nr, start_t)));
    let open_t = if crate::core::anim::disabled() {
        1.0
    } else {
        (((now_t - start_t) / 0.14).clamp(0.0, 1.0)) as f32
    };
    if open_t < 1.0 {
        ctx.request_repaint();
    }
    let open_e = crate::core::anim::ease_out_cubic(open_t);
    let alpha = alpha * open_e;
    let (aw, _) = measure(ctx, entries);
    let content_w = aw.max(min_content_w);
    let item_h = item_height(ctx);
    let font = FontId::proportional(FONT_SIZE);

    // État persistant par niveau : (index du sous-menu ouvert, rect du sous-menu au frame précédent)
    let frame_nr = ctx.cumulative_frame_nr();
    let (mut open, prev_sub_rect, prev_frame): (Option<usize>, Rect, u64) =
        ctx.data(|d| d.get_temp::<(Option<usize>, Rect, u64)>(id))
            .unwrap_or((None, Rect::NOTHING, u64::MAX));
    if prev_frame.saturating_add(1) < frame_nr {
        open = None;
    }

    let mut clicked: Option<String> = None;
    let mut clicked_rect: Option<Rect> = None;
    let mut hovered_any: Option<usize> = None;
    let mut item_rects: Vec<Rect> = vec![Rect::NOTHING; entries.len()];

    let area = egui::Area::new(id.with("panel"))
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.set_opacity(alpha);
            egui::Frame::new()
                .fill(MENU_BG)
                .stroke(Stroke::new(1.0, MENU_BORDER))                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(6))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 0],
                    blur: 22,
                    spread: 0,
                    color: Color32::from_black_alpha(140),
                })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    ui.vertical(|ui| {
                        ui.set_width(content_w);
                        for (i, e) in entries.iter().enumerate() {
                            match e {
                                Entry::Separator => {
                                    let (r, _) = ui.allocate_exact_size(Vec2::new(content_w, 11.0), Sense::hover());
                                    let p = ui.painter();
                                    p.rect_filled(
                                        Rect::from_min_size(
                                            Pos2::new(r.left() + 10.0, r.center().y - 0.5),
                                            Vec2::new((content_w - 20.0).max(0.0), 1.0),
                                        ),
                                        CornerRadius::ZERO,
                                        SEPARATOR,
                                    );
                                }
                                Entry::Item(it) => {
                                    let (outer, resp) = ui.allocate_exact_size(Vec2::new(content_w, item_h), Sense::click());
                                    let r = outer.shrink(1.0);
                                    item_rects[i] = r;
                                    let hovered = resp.hovered() && it.enabled;
                                    if hovered {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if resp.hovered() {
                                        hovered_any = Some(i);
                                    }
                                    let p = ui.painter().clone();
                                    let hover_t = crate::core::anim::bool_time(
                                        ui.ctx(),
                                        id.with(("hov", i)),
                                        hovered,
                                        0.09,
                                    );
                                    if hover_t > 0.01 {
                                        p.rect_filled(
                                            r,
                                            CornerRadius::same(8),
                                            Color32::from_rgba_unmultiplied(
                                                0x23,
                                                0x2D,
                                                0x3B,
                                                (hover_t * 255.0) as u8,
                                            ),
                                        );
                                        p.rect_stroke(
                                            r.shrink(0.5),
                                            CornerRadius::same(8),
                                            Stroke::new(
                                                1.0,
                                                Color32::from_rgba_unmultiplied(
                                                    0x00,
                                                    0x2E,
                                                    0x33,
                                                    (hover_t * 0x33 as f32) as u8,
                                                ),
                                            ),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    let pressed = it.enabled && resp.is_pointer_button_down_on();
                                    let press_t = crate::core::anim::bool_time(
                                        ui.ctx(),
                                        id.with(("press", i)),
                                        pressed,
                                        0.05,
                                    );
                                    if press_t > 0.01 {
                                        // Flash d'appui sur l'entrée cliquée.
                                        p.rect_filled(
                                            r,
                                            CornerRadius::same(8),
                                            Color32::from_rgba_unmultiplied(
                                                0x7D,
                                                0xD3,
                                                0xFC,
                                                (press_t * 72.0) as u8,
                                            ),
                                        );
                                        p.rect_stroke(
                                            r.shrink(0.5),
                                            CornerRadius::same(8),
                                            Stroke::new(
                                                1.2,
                                                Color32::from_rgba_unmultiplied(
                                                    0x7D,
                                                    0xD3,
                                                    0xFC,
                                                    (press_t * 220.0) as u8,
                                                ),
                                            ),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    let color = if !it.enabled {
                                        TEXT_DISABLED
                                    } else if hovered || pressed {
                                        TEXT_HOVER
                                    } else {
                                        TEXT
                                    };
                                    let mut x = r.left() + 10.0;
                                    let cy = r.center().y;
                                    // Zone coche / icône (colonne fixe)
                                    if it.checked.is_some() {
                                        if it.checked == Some(true) {
                                            p.circle_filled(Pos2::new(x + 8.0, cy), 3.0, CYAN);
                                        }
                                        x += 18.0;
                                    } else if let Some(icon) = it.icon {
                                        draw_icon(&p, icon, Pos2::new(x + 9.0, cy), 16.0, color);
                                        x += 18.0 + 8.0;
                                    }
                                    p.text(
                                        Pos2::new(x, cy),
                                        egui::Align2::LEFT_CENTER,
                                        crate::i18n::tr(&it.label),
                                        font.clone(),
                                        color,
                                    );
                                    let mut right = r.right() - 12.0;
                                    if !it.children.is_empty() {
                                        p.text(
                                            Pos2::new(right, cy),
                                            egui::Align2::RIGHT_CENTER,
                                            "›",
                                            FontId::proportional(14.0),
                                            ARROW,
                                        );
                                        right -= 14.0;
                                    }
                                    if let Some(hint) = &it.hint {
                                        let hc = if it.enabled { HINT_COLOR } else { TEXT_DISABLED };
                                        let cap_bg = if it.enabled {
                                            KEYCAP_BG
                                        } else {
                                            Color32::from_rgb(0x1B, 0x22, 0x2C)
                                        };
                                        let cap_border = if it.enabled {
                                            KEYCAP_BORDER
                                        } else {
                                            Color32::from_rgb(0x24, 0x2C, 0x38)
                                        };
                                        let mut hx = right - hint_width(ctx, hint);
                                        for part in hint_parts(hint) {
                                            let cw = text_width(ctx, part, HINT_SIZE) + 10.0;
                                            let cap = Rect::from_min_size(
                                                Pos2::new(hx, cy - 9.0),
                                                Vec2::new(cw, 18.0),
                                            );
                                            p.rect(
                                                cap,
                                                CornerRadius::same(4),
                                                cap_bg,
                                                Stroke::new(1.0, cap_border),
                                                egui::StrokeKind::Inside,
                                            );
                                            p.text(
                                                Pos2::new(hx + cw / 2.0, cy),
                                                Align2::CENTER_CENTER,
                                                part,
                                                FontId::proportional(HINT_SIZE),
                                                hc,
                                            );
                                            hx += cw + 4.0;
                                        }
                                    }
                                    if it.enabled && resp.clicked() && it.children.is_empty() && !it.id.is_empty() {
                                        clicked = Some(it.id.clone());
                                        clicked_rect = Some(r);
                                    }
                                }
                            }
                        }
                    });
                });
        });

    let panel_rect = area.response.rect;
    let pointer = ctx.input(|i| i.pointer.hover_pos());

    if let Some(hi) = hovered_any {
        let has_children = matches!(entries.get(hi), Some(Entry::Item(it)) if !it.children.is_empty());
        open = if has_children { Some(hi) } else { None };
    } else if open.is_some() {
        let keep = pointer.is_some_and(|p| panel_rect.contains(p) || prev_sub_rect.contains(p));
        if !keep {
            open = None;
        }
    }
    // Un sous-menu ouvert reste ouvert tant qu'un autre item n'est pas survolé :
    // traverser la marge vers les sous-menus imbriqués ne doit jamais le refermer.

    let mut sub_rect = Rect::NOTHING;
    let mut sub_clicked: Option<String> = None;
    if let Some(o) = open {
        if let Some(Entry::Item(it)) = entries.get(o) {
            if !it.children.is_empty() {
                // Chevauche le bord droit du panneau parent : aucun trou entre
                // la ligne survolée et le sous-menu.
                let child_pos = Pos2::new(panel_rect.right() - 4.0, item_rects[o].top() - 6.0);
                let (sr, sc) = show(ctx, id.with(("sub", o)), child_pos, &it.children, 188.0);
                sub_rect = sr;
                sub_clicked = sc;
            } else {
                open = None;
            }
        } else {
            open = None;
        }
    }

    let total = panel_rect.union(sub_rect);
    ctx.data_mut(|d| d.insert_temp(id, (open, sub_rect, frame_nr)));
    if sub_clicked.is_some() {
        clicked_rect = None;
    }
    let clicked = if alpha >= 0.999 {
        clicked.or(sub_clicked)
    } else {
        None
    };
    if clicked.is_some() && !crate::core::anim::disabled() {
        // Mémorise la fermeture pour jouer un repli/fondu court après le clic.
        let target = clicked_rect.unwrap_or(total);
        ctx.data_mut(|d| {
            d.insert_temp(Id::new("menu_close_state"), (total, target, now_t));
        });
        ctx.request_repaint();
    }
    (total, clicked)
}

/// Anime la fermeture du dernier menu cliqué : le panneau se replie vers
/// l'entrée cliquée en s'effaçant (~0,16 s). À appeler chaque frame.
pub fn draw_closing(ctx: &egui::Context) {
    const DUR: f64 = 0.16;
    let key = Id::new("menu_close_state");
    if crate::core::anim::disabled() {
        ctx.data_mut(|d| d.remove::<(Rect, Rect, f64)>(key));
        return;
    }
    let Some((panel, target, start)) = ctx.data(|d| d.get_temp::<(Rect, Rect, f64)>(key)) else {
        return;
    };
    let now = ctx.input(|i| i.time);
    let elapsed = now - start;
    if elapsed < 0.0 {
        return;
    }
    if elapsed >= DUR {
        ctx.data_mut(|d| d.remove::<(Rect, Rect, f64)>(key));
        return;
    }
    let t = (elapsed / DUR) as f32;
    let e = crate::core::anim::ease_out_cubic(t);
    ctx.request_repaint();
    let c = panel.center().lerp(target.center(), e);
    let r = Rect::from_center_size(c, panel.size() * (1.0 - 0.14 * e));
    let fade = (1.0 - t) * (1.0 - t);
    let p = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        Id::new("menu_close_layer"),
    ));
    p.rect_filled(
        r,
        CornerRadius::same(12),
        Color32::from_rgba_unmultiplied(0x17, 0x1D, 0x24, (0xF2 as f32 * fade) as u8),
    );
    p.rect_stroke(
        r,
        CornerRadius::same(12),
        Stroke::new(
            1.2,
            Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, (140.0 * fade) as u8),
        ),
        egui::StrokeKind::Inside,
    );
    let tr_c = target.center().lerp(c, e);
    let tr = Rect::from_center_size(tr_c, target.size() * (1.0 - 0.10 * e));
    p.rect_filled(
        tr,
        CornerRadius::same(8),
        Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, (95.0 * fade) as u8),
    );
    p.rect_stroke(
        tr,
        CornerRadius::same(8),
        Stroke::new(
            1.5,
            Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, (230.0 * fade) as u8),
        ),
        egui::StrokeKind::Inside,
    );
}
