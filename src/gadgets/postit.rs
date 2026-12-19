use crate::core::theme;
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

const BG_COLORS: [(&str, &str); 9] = [
    ("#FFE39C", "Yellow Notes"),
    ("#FFCCD5", "Pink Notes"),
    ("#D4ECD5", "Green Notes"),
    ("#CFE8FC", "Blue Notes"),
    ("#ECD4FC", "Purple Notes"),
    ("#FF2B2B2B", "Dark Notes"),
    ("#FF1E3A5F", "Dark Blue Notes"),
    ("#FF3A1E5F", "Dark Purple Notes"),
    ("#FF1E4A3A", "Dark Green Notes"),
];
const FG_COLORS: [(&str, &str); 5] = [
    ("#000000", "Black Text"),
    ("#EF4444", "Red Text"),
    ("#3B82F6", "Blue Text"),
    ("#10B981", "Green Text"),
    ("#FFFFFF", "White Text"),
];

pub struct PostItView<'a> {
    pub title: &'a str,
    pub text: &'a mut String,
    pub font_size: &'a mut f32,
    pub bg_color: &'a mut String,
    pub text_color: &'a mut String,
    /// Popup ouvert : 0 = couleurs de fond, 1 = couleurs de texte.
    pub menu: &'a mut Option<u8>,
}

fn parse_hex(s: &str, fallback: &str) -> Color32 {
    let h = s.trim().trim_start_matches('#');
    let val = if h.len() == 6 || h.len() == 8 { s } else { fallback };
    theme::parse_color(val, 1.0)
}

fn tb_button(ui: &mut Ui, r: Rect, glyph: &str, tip: &str) -> Response {
    let resp = ui.interact(r, ui.id().with(("postit_tb", tip)), Sense::click());
    let hovered = resp.hovered();
    let p = ui.painter();
    if hovered {
        p.rect_filled(r, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 0x33));
    }
    p.text(r.center(), Align2::CENTER_CENTER, glyph, FontId::proportional(12.0), Color32::WHITE);
    resp.on_hover_text(tip)
}

/// PostItView du .NET : note #FFE39C radius 10 bordure 1, texte padding
/// 10,24,10,42 (haut = menus ☰ / A, bas = barre flottante), toolbar visible
/// au survol : B I U | • 1. ☑ | A+ A- | pastilles de couleur.
pub fn draw(ui: &mut Ui, view: PostItView) -> bool {
    let mut changed = false;
    let rect = ui.available_rect_before_wrap();
    let _ = ui.allocate_rect(rect, Sense::hover());
    let bg = parse_hex(view.bg_color, "#FFE39C");
    let fg = parse_hex(view.text_color, "#000000");
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(10), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, Color32::from_black_alpha(45)),
        egui::StrokeKind::Inside,
    );
    let hovered = ui.rect_contains_pointer(rect);
    let header_visible = hovered || view.menu.is_some();
    let toolbar_visible = hovered || view.menu.is_some();

    // Contenu : RichTextBox Padding 10,24,10,42.
    let content = Rect::from_min_max(
        Pos2::new(rect.left() + 10.0, rect.top() + 24.0),
        Pos2::new(rect.right() - 10.0, (rect.bottom() - 42.0).max(rect.top() + 30.0)),
    );
    let text_id = ui.id().with("postit_text");
    let a_rect = Rect::from_min_size(Pos2::new(rect.right() - 62.0, rect.top() + 2.0), Vec2::new(24.0, 24.0));
    let bg_rect = Rect::from_min_size(Pos2::new(rect.right() - 30.0, rect.top() + 2.0), Vec2::new(24.0, 24.0));
    let menu_kind = *view.menu;
    ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
        if content.width() > 20.0 && content.height() > 14.0 {
            let rows = ((content.height() / (view.font_size.max(8.0) * 1.3)).floor() as usize).max(2);
            let mut out = egui::TextEdit::multiline(view.text)
                .id(text_id)
                .frame(egui::Frame::NONE)
                .font(FontId::proportional(*view.font_size))
                .text_color(fg)
                .desired_rows(rows)
                .desired_width(content.width())
                .show(ui);
            // ----- Liste de tâches : cases ☐/☑ cliquables + Entrée intelligente -----
            // (RichTextBox + CheckBox inline du .NET).
            let chars: Vec<char> = view.text.chars().collect();
            let line_starts: Vec<usize> = {
                let mut v = vec![0usize];
                for (i, c) in chars.iter().enumerate() {
                    if *c == '\n' {
                        v.push(i + 1);
                    }
                }
                v
            };
            let font_px = view.font_size.max(8.0);
            let box_size = (font_px * 0.9).clamp(10.0, 20.0);
            let click_pos = out
                .response
                .clicked()
                .then(|| out.response.interact_pointer_pos())
                .flatten();
            let mut toggle_line: Option<usize> = None;
            let mut hover_box = false;
            let mut prev_ended_nl = true;
            let mut line_idx = 0usize;
            let painter = ui.painter().clone();
            for (ri, pr) in out.galley.rows.iter().enumerate() {
                let starts_para = ri == 0 || prev_ended_nl;
                prev_ended_nl = pr.ends_with_newline;
                if !starts_para {
                    continue;
                }
                let li = line_idx;
                line_idx += 1;
                let start = *line_starts.get(li).unwrap_or(&usize::MAX);
                if start >= chars.len() {
                    continue;
                }
                let c0 = chars[start];
                if (c0 != '☐' && c0 != '☑') || chars.get(start + 1) != Some(&' ') {
                    continue;
                }
                let gpos = out
                    .galley
                    .rows
                    .get(ri)
                    .and_then(|r| r.row.glyphs.first())
                    .map(|g| g.pos)
                    .unwrap_or(Pos2::ZERO);
                let rx = out.galley_pos.x + pr.pos.x + gpos.x;
                let ry = out.galley_pos.y + pr.pos.y + pr.row.size.y * 0.5;
                let box_rect = Rect::from_center_size(
                    Pos2::new(rx + box_size * 0.5, ry),
                    Vec2::splat(box_size),
                );
                // Dessine la case par-dessus le glyphe ☐/☑ du texte.
                painter.rect_filled(box_rect, CornerRadius::same(2), Color32::WHITE);
                painter.rect_stroke(
                    box_rect,
                    CornerRadius::same(2),
                    Stroke::new(1.0, Color32::from_rgb(0x30, 0x30, 0x30)),
                    egui::StrokeKind::Inside,
                );
                if c0 == '☑' {
                    let chk = Stroke::new((box_size * 0.14).max(1.4), Color32::from_rgb(0x10, 0x10, 0x10));
                    painter.line_segment(
                        [
                            Pos2::new(box_rect.left() + box_size * 0.20, box_rect.center().y + box_size * 0.02),
                            Pos2::new(box_rect.left() + box_size * 0.42, box_rect.center().y + box_size * 0.26),
                        ],
                        chk,
                    );
                    painter.line_segment(
                        [
                            Pos2::new(box_rect.left() + box_size * 0.42, box_rect.center().y + box_size * 0.26),
                            Pos2::new(box_rect.left() + box_size * 0.80, box_rect.center().y - box_size * 0.24),
                        ],
                        chk,
                    );
                }
                if let Some(cp) = click_pos {
                    if box_rect.expand(3.0).contains(cp) {
                        toggle_line = Some(start);
                    }
                }
                if ui.rect_contains_pointer(box_rect.expand(2.0)) {
                    hover_box = true;
                }
            }
            if hover_box {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let mut caret_after: Option<usize> = None;
            if let Some(start) = toggle_line {
                let repl = if chars[start] == '☐' { '☑' } else { '☐' };
                let mut nc = chars.clone();
                nc[start] = repl;
                *view.text = nc.into_iter().collect();
                changed = true;
            } else {
                let enter = ui
                    .ctx()
                    .input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
                if enter && out.response.changed() {
                    if let Some(range) = out.cursor_range {
                        let cur = range.primary.index.0;
                        if cur > 0 && cur <= chars.len() && chars[cur - 1] == '\n' {
                            let nl = cur - 1;
                            let prev_start = chars[..nl]
                                .iter()
                                .rposition(|c| *c == '\n')
                                .map(|p| p + 1)
                                .unwrap_or(0);
                            let prev = &chars[prev_start..nl];
                            if prev.len() >= 2
                                && (prev[0] == '☐' || prev[0] == '☑')
                                && prev[1] == ' '
                            {
                                if prev[2..].iter().all(|c| c.is_whitespace()) {
                                    // Entrée sur une case vide : retire la case (pas de nouvelle ligne).
                                    let mut nc: Vec<char> = chars[..prev_start].to_vec();
                                    nc.extend_from_slice(&chars[cur..]);
                                    *view.text = nc.into_iter().collect();
                                    caret_after = Some(prev_start);
                                } else {
                                    // Entrée sur une tâche : nouvelle case sur la ligne suivante.
                                    let mut nc: Vec<char> = chars[..cur].to_vec();
                                    nc.extend(['☐', ' ']);
                                    nc.extend_from_slice(&chars[cur..]);
                                    *view.text = nc.into_iter().collect();
                                    caret_after = Some(cur + 2);
                                }
                                changed = true;
                            }
                        }
                    }
                }
            }
            if let Some(ci) = caret_after {
                out.state
                    .cursor
                    .set_char_range(Some(egui::text::CCursorRange::one(
                        egui::text::CCursor::new(ci),
                    )));
                out.state.store(ui.ctx(), text_id);
                ui.ctx().request_repaint();
            }
            if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
                *view.menu = None;
            }
        }
    });

    // Menus ☰ (couleur de fond) et A (couleur de texte) en haut à droite.
    if header_visible {
        let p = ui.painter().clone();
        let dark = Color32::from_rgba_unmultiplied(0, 0, 0, 0x90);
        p.text(bg_rect.center(), Align2::CENTER_CENTER, "☰", FontId::proportional(12.0), dark);
        p.text(
            a_rect.center(),
            Align2::CENTER_CENTER,
            "A",
            FontId::new(12.0, egui::FontFamily::Name("semibold".into())),
            dark,
        );
        let r_a = ui.interact(a_rect, ui.id().with("postit_btn_a"), Sense::click());
        let r_bg = ui.interact(bg_rect, ui.id().with("postit_btn_bg"), Sense::click());
        if r_a.hovered() || r_bg.hovered() {
            let hr = if r_a.hovered() { a_rect } else { bg_rect };
            p.rect_filled(hr, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 0x33));
        }
        if r_a.clicked() {
            *view.menu = if menu_kind == Some(1) { None } else { Some(1) };
        }
        if r_bg.clicked() {
            *view.menu = if menu_kind == Some(0) { None } else { Some(0) };
        }
    }

    // Popup de couleurs (sous le bouton correspondant).
    if let Some(kind) = *view.menu {
        let items: &[(&str, &str)] = if kind == 0 { &BG_COLORS } else { &FG_COLORS };
        let w = 168.0f32.min(rect.width() - 8.0).max(90.0);
        let h = 8.0 + items.len() as f32 * 24.0;
        let left = if kind == 0 {
            (rect.right() - w - 6.0).max(rect.left() + 4.0)
        } else {
            (rect.right() - w - 34.0).clamp(rect.left() + 4.0, (rect.right() - w - 4.0).max(rect.left() + 4.0))
        };
        let popup = Rect::from_min_size(Pos2::new(left, rect.top() + 28.0), Vec2::new(w, h));
        let p = ui.painter().clone();
        p.rect_filled(popup, CornerRadius::same(6), Color32::from_rgba_unmultiplied(0x1E, 0x1E, 0x1E, 0xF2));
        p.rect_stroke(
            popup,
            CornerRadius::same(6),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x30)),
            egui::StrokeKind::Inside,
        );
        let mut pick: Option<String> = None;
        let mut inside_click = false;
        for (i, (hex, label)) in items.iter().enumerate() {
            let row = Rect::from_min_size(
                Pos2::new(popup.left() + 4.0, popup.top() + 4.0 + i as f32 * 24.0),
                Vec2::new(w - 8.0, 22.0),
            );
            let resp = ui.interact(row, ui.id().with(("postit_pick", kind, i)), Sense::click());
            if resp.hovered() {
                p.rect_filled(row, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
            }
            let sw = Rect::from_center_size(Pos2::new(row.left() + 14.0, row.center().y), Vec2::new(14.0, 14.0));
            p.circle_filled(sw.center(), 7.0, parse_hex(hex, "#000000"));
            p.circle_stroke(sw.center(), 7.0, Stroke::new(1.0, Color32::WHITE));
            p.text(
                Pos2::new(row.left() + 28.0, row.center().y),
                Align2::LEFT_CENTER,
                *label,
                FontId::proportional(12.0),
                Color32::WHITE,
            );
            if resp.clicked() {
                pick = Some((*hex).to_string());
                inside_click = true;
            }
        }
        if inside_click {
            if let Some(hex) = pick {
                if kind == 0 {
                    *view.bg_color = hex;
                } else {
                    *view.text_color = hex;
                }
                changed = true;
            }
            *view.menu = None;
        } else if ui.ctx().input(|i| i.pointer.any_click()) {
            let on_button = ui
                .ctx()
                .input(|i| i.pointer.interact_pos())
                .map(|p| a_rect.contains(p) || bg_rect.contains(p))
                .unwrap_or(false);
            if !on_button {
                *view.menu = None;
            }
        }
        let _ = view.title;
        return changed;
    }

    // Barre flottante en bas (hauteur 32, marge 8 bas, centrée).
    if toolbar_visible && rect.height() > 90.0 {
        let p = ui.painter().clone();
        let tb_h = 32.0;
        let avail_w = (rect.width() - 16.0).max(60.0);
        let show_sizes = avail_w >= 250.0;
        let btn_w = if avail_w >= 280.0 { 26.0 } else { 22.0 };
        let sep_w = 9.0;
        let dot_w = 22.0;
        let total: f32 = btn_w * 6.0 + sep_w * 3.0 + dot_w * 5.0 + if show_sizes { btn_w * 2.0 } else { 0.0 } + 8.0;
        let tb_w = total.min(avail_w);
        let tb = Rect::from_min_size(
            Pos2::new(rect.center().x - tb_w * 0.5, rect.bottom() - 8.0 - tb_h),
            Vec2::new(tb_w, tb_h),
        );
        p.rect_filled(tb, CornerRadius::same(6), Color32::from_rgba_unmultiplied(0x1E, 0x1E, 0x1E, 0xE6));
        p.rect_stroke(
            tb,
            CornerRadius::same(6),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x20)),
            egui::StrokeKind::Inside,
        );
        let mut x = tb.left() + 4.0 + (tb_w - total).max(0.0) * 0.5;
        let y = tb.center().y;
        let top = tb.top() + 3.0;
        let bh = tb_h - 6.0;

        let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
        x += btn_w;
        let _ = tb_button(ui, r, "B", "Bold");
        let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
        x += btn_w;
        let _ = tb_button(ui, r, "I", "Italic");
        let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
        x += btn_w;
        let _ = tb_button(ui, r, "U", "Underline");

        p.rect_filled(Rect::from_min_size(Pos2::new(x + 4.0, y - 8.0), Vec2::new(1.0, 16.0)), CornerRadius::ZERO, Color32::from_rgba_unmultiplied(255, 255, 255, 0x30));
        x += sep_w;
        let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
        x += btn_w;
        if tb_button(ui, r, "•", "Bullet List").clicked() {
            view.text.push_str("\n• ");
            changed = true;
        }
        let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
        x += btn_w;
        if tb_button(ui, r, "1.", "Numbered List").clicked() {
            view.text.push_str("\n1. ");
            changed = true;
        }
        let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
        x += btn_w;
        if tb_button(ui, r, "☑", "Task List").clicked() {
            view.text.push_str("\n☐ ");
            changed = true;
        }

        p.rect_filled(Rect::from_min_size(Pos2::new(x + 4.0, y - 8.0), Vec2::new(1.0, 16.0)), CornerRadius::ZERO, Color32::from_rgba_unmultiplied(255, 255, 255, 0x30));
        x += sep_w;
        if show_sizes {
            let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
            x += btn_w;
            if tb_button(ui, r, "A+", "Increase Size").clicked() {
                *view.font_size = (*view.font_size + 2.0).min(40.0);
                changed = true;
            }
            let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
            x += btn_w;
            if tb_button(ui, r, "A-", "Decrease Size").clicked() {
                *view.font_size = (*view.font_size - 2.0).max(8.0);
                changed = true;
            }
            p.rect_filled(Rect::from_min_size(Pos2::new(x + 4.0, y - 8.0), Vec2::new(1.0, 16.0)), CornerRadius::ZERO, Color32::from_rgba_unmultiplied(255, 255, 255, 0x30));
            x += sep_w;
        }
        for (hex, label) in FG_COLORS {
            let r = Rect::from_center_size(Pos2::new(x + dot_w * 0.5, y), Vec2::new(dot_w, 22.0));
            x += dot_w;
            let resp = ui.interact(r, ui.id().with(("postit_dot", label)), Sense::click());
            let c = parse_hex(hex, "#000000");
            ui.painter().circle_filled(r.center(), 8.0, c);
            ui.painter().circle_stroke(r.center(), 8.0, Stroke::new(1.0, Color32::WHITE));
            if resp.on_hover_text(label.trim_end_matches(" Text")).clicked() {
                *view.text_color = hex.to_string();
                changed = true;
            }
        }
    }
    changed
}
