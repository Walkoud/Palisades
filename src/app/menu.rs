//! Menu contextuel style "Kali" du .NET d'origine (Ressources/KaliMenu.xaml) :
//! panneau sombre vitré #F2181E26, bord cyan #3D00E5FF, coins 12, padding 6,
//! items 30px min, survol #232D3B + bord #3300E5FF texte blanc, point de coche
//! cyan #00E5FF, séparateur #2A3340, sous-menus au survol avec flèche ›.

use egui::{Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, Vec2};

const FONT_SIZE: f32 = 12.5;
const TEXT: Color32 = Color32::from_rgb(0xE8, 0xEE, 0xF4);
const TEXT_HOVER: Color32 = Color32::WHITE;
const TEXT_DISABLED: Color32 = Color32::from_rgb(0x5D, 0x6B, 0x82);
const HOVER_BG: Color32 = Color32::from_rgb(0x23, 0x2D, 0x3B);
const MENU_BG: Color32 = Color32::from_rgba_premultiplied(0x17, 0x1D, 0x24, 0xF2);
const MENU_BORDER: Color32 = Color32::from_rgba_premultiplied(0x00, 0x37, 0x3D, 0x3D);
const HOVER_BORDER: Color32 = Color32::from_rgba_premultiplied(0x00, 0x2E, 0x33, 0x33);
const SEPARATOR: Color32 = Color32::from_rgb(0x2A, 0x33, 0x40);
const CYAN: Color32 = Color32::from_rgb(0x00, 0xE5, 0xFF);
const ARROW: Color32 = Color32::from_rgb(0x7D, 0x8C, 0xA3);
const HINT_SIZE: f32 = 11.5;
const HINT_COLOR: Color32 = Color32::from_rgb(0x73, 0x82, 0x99);

pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub icon: Option<&'static str>,
    pub hint: Option<String>,
    pub checked: Option<bool>,
    pub enabled: bool,
    pub children: Vec<Entry>,
}

pub enum Entry {
    Separator,
    Item(MenuItem),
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
                iw += text_width(ctx, &it.label, FONT_SIZE);
                if let Some(hint) = &it.hint {
                    iw += 28.0 + text_width(ctx, hint, HINT_SIZE);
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
    let (aw, _) = measure(ctx, entries);
    let content_w = aw.max(min_content_w);
    let item_h = item_height(ctx);
    let font = FontId::proportional(FONT_SIZE);

    // État persistant par niveau : (index du sous-menu ouvert, rect du sous-menu au frame précédent)
    let (mut open, prev_sub_rect): (Option<usize>, Rect) =
        ctx.data(|d| d.get_temp::<(Option<usize>, Rect)>(id)).unwrap_or((None, Rect::NOTHING));

    let mut clicked: Option<String> = None;
    let mut hovered_any: Option<usize> = None;
    let mut item_rects: Vec<Rect> = vec![Rect::NOTHING; entries.len()];

    let area = egui::Area::new(id.with("panel"))
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(MENU_BG)
                .stroke(Stroke::new(1.0, MENU_BORDER))
                .corner_radius(CornerRadius::same(12))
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
                                    if resp.hovered() {
                                        hovered_any = Some(i);
                                    }
                                    let p = ui.painter().clone();
                                    if hovered {
                                        p.rect_filled(r, CornerRadius::same(8), HOVER_BG);
                                        p.rect_stroke(
                                            r.shrink(0.5),
                                            CornerRadius::same(8),
                                            Stroke::new(1.0, HOVER_BORDER),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    let color = if !it.enabled {
                                        TEXT_DISABLED
                                    } else if hovered {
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
                                        p.text(
                                            Pos2::new(x + 8.0, cy),
                                            egui::Align2::CENTER_CENTER,
                                            icon,
                                            FontId::proportional(13.0),
                                            color,
                                        );
                                        x += 18.0 + 8.0;
                                    }
                                    p.text(
                                        Pos2::new(x, cy),
                                        egui::Align2::LEFT_CENTER,
                                        &it.label,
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
                                        p.text(
                                            Pos2::new(right, cy),
                                            egui::Align2::RIGHT_CENTER,
                                            hint,
                                            FontId::proportional(HINT_SIZE),
                                            hc,
                                        );
                                    }
                                    if it.enabled && resp.clicked() && it.children.is_empty() && !it.id.is_empty() {
                                        clicked = Some(it.id.clone());
                                    }
                                }
                            }
                        }
                    });
                });
        });

    let panel_rect = area.response.rect;
    let ptr = ctx.pointer_hover_pos();

    if let Some(hi) = hovered_any {
        let has_children = matches!(entries.get(hi), Some(Entry::Item(it)) if !it.children.is_empty());
        open = if has_children { Some(hi) } else { None };
    } else if let Some(o) = open {
        let in_prev_sub = ptr.map(|p| prev_sub_rect.contains(p)).unwrap_or(false);
        let in_parent = ptr
            .map(|p| item_rects.get(o).map(|r| r.contains(p)).unwrap_or(false))
            .unwrap_or(false);
        if ptr.is_some() && !in_prev_sub && !in_parent {
            open = None;
        }
    }

    let mut sub_rect = Rect::NOTHING;
    let mut sub_clicked: Option<String> = None;
    if let Some(o) = open {
        if let Some(Entry::Item(it)) = entries.get(o) {
            if !it.children.is_empty() {
                let child_pos = Pos2::new(panel_rect.right() - 2.0, item_rects[o].top() - 6.0);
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
    ctx.data_mut(|d| d.insert_temp(id, (open, sub_rect)));
    (total, clicked.or(sub_clicked))
}
