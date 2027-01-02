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
    /// Taille par caractère (équivalent TextElement.FontSizeProperty par
    /// sélection du RichTextBox .NET). Vide = tout à `font_size`.
    pub char_sizes: &'a mut Vec<f32>,
    pub bg_color: &'a mut String,
    pub text_color: &'a mut String,
    /// Popup ouvert : 0 = couleurs de fond, 1 = couleurs de texte.
    pub menu: &'a mut Option<u8>,
}

/// Entrée intelligente sur un préfixe de liste : `Some((true, _))` retire un
/// item vide, `Some((false, prefix))` poursuit la liste (case, puce ou numéro
/// suivant). `None` = ligne ordinaire.
fn list_enter_action(prev: &[char]) -> Option<(bool, Vec<char>)> {
    let empty_from = |k: usize| {
        prev.get(k..)
            .map(|s| s.iter().all(|c| c.is_whitespace()))
            .unwrap_or(true)
    };
    if prev.len() >= 2 && (prev[0] == '☐' || prev[0] == '☑') && prev[1] == ' ' {
        return Some((empty_from(2), if empty_from(2) { vec![] } else { vec!['☐', ' '] }));
    }
    if prev.len() >= 2 && prev[0] == '•' && prev[1] == ' ' {
        return Some((empty_from(2), if empty_from(2) { vec![] } else { vec!['•', ' '] }));
    }
    if let Some(dot) = prev.iter().position(|c| *c == '.') {
        if dot > 0
            && prev.get(dot + 1) == Some(&' ')
            && prev[..dot].iter().all(|c| c.is_ascii_digit())
        {
            if empty_from(dot + 2) {
                return Some((true, vec![]));
            }
            let n: u32 = prev[..dot].iter().collect::<String>().parse().unwrap_or(1);
            return Some((false, format!("{}. ", n + 1).chars().collect()));
        }
    }
    None
}

/// Applique un delta de taille à la sélection (ou à la ligne courante si le
/// curseur est seul, ou à tout le texte sans curseur). Retourne la nouvelle
/// taille pour les prochaines saisies.
fn apply_size_delta(
    text: &str,
    sizes: &mut Vec<f32>,
    sel: Option<(usize, usize)>,
    delta: f32,
    base: f32,
) -> f32 {
    let chars: Vec<char> = text.chars().collect();
    if sizes.len() != chars.len() {
        sizes.resize(chars.len(), base);
    }
    let (a, b) = match sel {
        Some((p, s)) => {
            let lo = p.min(s).min(chars.len());
            let hi = p.max(s).min(chars.len());
            if lo == hi {
                let start = if lo == 0 {
                    0
                } else {
                    chars[..lo]
                        .iter()
                        .rposition(|c| *c == '\n')
                        .map(|q| q + 1)
                        .unwrap_or(0)
                };
                let end = chars[lo..]
                    .iter()
                    .position(|c| *c == '\n')
                    .map(|q| lo + q)
                    .unwrap_or(chars.len());
                (start, end)
            } else {
                (lo, hi)
            }
        }
        None => (0, chars.len()),
    };
    if a >= b {
        return (base + delta).clamp(8.0, 72.0);
    }
    let cur = sizes.get(a).copied().unwrap_or(base);
    let ns = (cur + delta).clamp(8.0, 72.0);
    for sz in sizes.iter_mut().take(b).skip(a) {
        *sz = ns;
    }
    ns
}

/// Réconcilie les tailles par caractère après une édition (insertion,
/// suppression, collage) : préfixe et suffixe communs conservés, caractères
/// insérés prennent `insert_size`.
fn reconcile_sizes(old_text: &str, new_text: &str, old_sizes: &[f32], insert_size: f32) -> Vec<f32> {
    let a: Vec<char> = old_text.chars().collect();
    let b: Vec<char> = new_text.chars().collect();
    let mut prefix = 0usize;
    while prefix < a.len() && prefix < b.len() && a[prefix] == b[prefix] {
        prefix += 1;
    }
    let mut suffix = 0usize;
    while suffix < a.len() - prefix
        && suffix < b.len() - prefix
        && a[a.len() - 1 - suffix] == b[b.len() - 1 - suffix]
    {
        suffix += 1;
    }
    let mut out = Vec::with_capacity(b.len());
    for i in 0..prefix {
        out.push(old_sizes.get(i).copied().unwrap_or(insert_size));
    }
    for _ in prefix..(b.len() - suffix) {
        out.push(insert_size);
    }
    for i in (a.len() - suffix)..a.len() {
        out.push(old_sizes.get(i).copied().unwrap_or(insert_size));
    }
    out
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
    resp.on_hover_text(crate::i18n::tr(tip))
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
    let default_size = view.font_size.max(8.0);
    let text_len = view.text.chars().count();
    if view.char_sizes.len() != text_len {
        if view.char_sizes.is_empty() {
            view.char_sizes.resize(text_len, default_size);
        } else {
            view.char_sizes.resize(text_len, default_size);
        }
    }
    let old_text = view.text.clone();
    let old_sizes = view.char_sizes.clone();
    // Dernière sélection connue : cliquer sur A+/A- fait perdre le focus au
    // TextEdit avant le rendu de la barre, donc `out.cursor_range` devient None.
    // On mémorise la sélection par champ pour redimensionner le texte choisi.
    let saved_sel: Option<(usize, usize)> = ui.ctx().data(|d| d.get_temp(text_id));
    let mut text_sel: Option<(usize, usize)> = saved_sel;
    ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
        if content.width() > 20.0 && content.height() > 14.0 {
            let rows = ((content.height() / (default_size * 1.3)).floor() as usize).max(2);
            let mut out = {
                let sizes_ref: &Vec<f32> = view.char_sizes;
                let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
                    let s = buf.as_str();
                    let mut job = egui::text::LayoutJob::default();
                    job.wrap.max_width = wrap_width;
                    if s.is_empty() {
                        job.append(
                            "",
                            0.0,
                            egui::TextFormat {
                                font_id: FontId::proportional(default_size),
                                color: fg,
                                ..Default::default()
                            },
                        );
                    } else {
                        let mut run_start = 0usize;
                        let mut run_sz = sizes_ref.first().copied().unwrap_or(default_size);
                        let mut ci = 0usize;
                        for (byte_idx, _ch) in s.char_indices() {
                            let sz = sizes_ref.get(ci).copied().unwrap_or(default_size);
                            if ci == 0 {
                                run_sz = sz;
                            } else if (sz - run_sz).abs() > 0.01 && byte_idx > run_start {
                                job.append(
                                    &s[run_start..byte_idx],
                                    0.0,
                                    egui::TextFormat {
                                        font_id: FontId::proportional(run_sz),
                                        color: fg,
                                        ..Default::default()
                                    },
                                );
                                run_start = byte_idx;
                                run_sz = sz;
                            }
                            ci += 1;
                        }
                        if run_start < s.len() {
                            job.append(
                                &s[run_start..],
                                0.0,
                                egui::TextFormat {
                                    font_id: FontId::proportional(run_sz),
                                    color: fg,
                                    ..Default::default()
                                },
                            );
                        }
                    }
                    ui.ctx().fonts_mut(|f| f.layout_job(job))
                };
                egui::ScrollArea::vertical()
                    .id_salt(text_id.with("scroll"))
                    .auto_shrink([false, false])
                    .max_height(content.height())
                    .max_width(content.width())
                    .show(ui, |ui| {
                        egui::TextEdit::multiline(view.text)
                            .id(text_id)
                            .frame(egui::Frame::NONE)
                            .font(FontId::proportional(default_size))
                            .text_color(fg)
                            .desired_rows(rows)
                            .desired_width((content.width() - 12.0).max(40.0))
                            .layouter(&mut layouter)
                            .show(ui)
                    })
                    .inner
            };
            let live_sel = out.cursor_range.map(|r| {
                (
                    usize::from(r.primary.index),
                    usize::from(r.secondary.index),
                )
            });
            if out.response.has_focus() {
                if let Some(ls) = live_sel {
                    ui.ctx().data_mut(|d| d.insert_temp(text_id, ls));
                }
                text_sel = live_sel;
            } else {
                text_sel = live_sel.or(saved_sel);
            }
            crate::app::textedit::context_menu(ui, &out.response, view.text, true);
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
            let painter = ui.painter_at(content);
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
                            if let Some((remove, ins)) = list_enter_action(prev) {
                                if remove {
                                    // Entrée sur un item vide : retire le préfixe (pas de nouvelle ligne).
                                    let mut nc: Vec<char> = chars[..prev_start].to_vec();
                                    nc.extend_from_slice(&chars[cur..]);
                                    *view.text = nc.into_iter().collect();
                                    caret_after = Some(prev_start);
                                    changed = true;
                                } else {
                                    // Entrée sur un item : poursuit la liste (case, puce ou numéro suivant).
                                    let mut nc: Vec<char> = chars[..cur].to_vec();
                                    let n_ins = ins.len();
                                    nc.extend(ins);
                                    nc.extend_from_slice(&chars[cur..]);
                                    *view.text = nc.into_iter().collect();
                                    caret_after = Some(cur + n_ins);
                                    changed = true;
                                }
                            }
                        }
                    }
                }
            }
            if *view.text != old_text {
                let ins_sz = view.font_size.max(8.0);
                *view.char_sizes = reconcile_sizes(&old_text, view.text, &old_sizes, ins_sz);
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
    // Les interactions existent toujours (même hors survol) pour que le clic
    // soit pris en compte dès la première frame ; seuls le dessin et le hover
    // dépendent de `header_visible`.
    let mut opened_this_frame = false;
    {
        let r_a = ui.interact(a_rect, ui.id().with("postit_btn_a"), Sense::click());
        let r_bg = ui.interact(bg_rect, ui.id().with("postit_btn_bg"), Sense::click());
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
            if r_a.hovered() || r_bg.hovered() {
                let hr = if r_a.hovered() { a_rect } else { bg_rect };
                p.rect_filled(hr, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 0x33));
            }
        }
        // Un même clic peut être rejoué sur une 2e passe egui (multi-pass) :
        // le toggle ne doit s'appliquer qu'une fois par frame, sinon le menu
        // s'ouvre puis se referme aussitôt dans la même frame.
        let frame_nr = ui.ctx().cumulative_frame_nr();
        let toggle_key = ui.id().with("postit_toggle_frame");
        let already_toggled = ui.ctx().data(|d| d.get_temp::<(u64, u8)>(toggle_key))
            .map_or(false, |(f, _)| f == frame_nr);
        if r_a.clicked() {
            if !already_toggled {
                *view.menu = if menu_kind == Some(1) { None } else { Some(1) };
                ui.ctx().data_mut(|d| d.insert_temp(toggle_key, (frame_nr, 1u8)));
                opened_this_frame = menu_kind != Some(1);
            } else {
                opened_this_frame = true;
            }
        }
        if r_bg.clicked() {
            if !already_toggled {
                *view.menu = if menu_kind == Some(0) { None } else { Some(0) };
                ui.ctx().data_mut(|d| d.insert_temp(toggle_key, (frame_nr, 0u8)));
                opened_this_frame = menu_kind != Some(0);
            } else {
                opened_this_frame = true;
            }
        }
    }

    // Popup de couleurs (sous le bouton correspondant), dans sa propre Area
    // au-dessus du widget pour ne pas être rogné par le clip du gadget et pour
    // recevoir les clics sans passer par le corps du widget.
    if let Some(kind) = *view.menu {
        let items: &[(&str, &str)] = if kind == 0 { &BG_COLORS } else { &FG_COLORS };
        let w = 168.0f32.min(rect.width() - 8.0).max(90.0);
        let h = 8.0 + items.len() as f32 * 24.0;
        let left = if kind == 0 {
            (rect.right() - w - 6.0).max(rect.left() + 4.0)
        } else {
            (rect.right() - w - 34.0).clamp(rect.left() + 4.0, (rect.right() - w - 4.0).max(rect.left() + 4.0))
        };
        let screen = ui.ctx().content_rect();
        let mut top = rect.top() + 28.0;
        if top + h > screen.bottom() - 4.0 {
            top = (rect.top() - h - 4.0).max(screen.top() + 4.0);
        }
        let left = left.clamp(screen.left() + 4.0, (screen.right() - w - 4.0).max(screen.left() + 4.0));
        let popup = Rect::from_min_size(Pos2::new(left, top), Vec2::new(w, h));
        let mut pick: Option<String> = None;
        egui::Area::new(ui.id().with("postit_popup"))
            .order(egui::Order::Tooltip)
            .fixed_pos(popup.min)
            .constrain(false)
            .show(ui.ctx(), |ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                let p = ui.painter().clone();
                p.rect_filled(r, CornerRadius::same(6), Color32::from_rgba_unmultiplied(0x1E, 0x1E, 0x1E, 0xF2));
                p.rect_stroke(
                    r,
                    CornerRadius::same(6),
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x30)),
                    egui::StrokeKind::Inside,
                );
                for (i, (hex, label)) in items.iter().enumerate() {
                    let row = Rect::from_min_size(
                        Pos2::new(r.left() + 4.0, r.top() + 4.0 + i as f32 * 24.0),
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
                    }
                }
            });
        if let Some(hex) = pick {
            if kind == 0 {
                *view.bg_color = hex;
            } else {
                *view.text_color = hex;
            }
            changed = true;
            *view.menu = None;
        } else if !opened_this_frame && ui.ctx().input(|i| i.pointer.any_pressed()) {
            let on_button = ui
                .ctx()
                .input(|i| i.pointer.latest_pos())
                .map(|p| a_rect.contains(p) || bg_rect.contains(p) || popup.contains(p))
                .unwrap_or(false);
            if !on_button {
                *view.menu = None;
            }
        }
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            *view.menu = None;
        }
    }

    // Barre flottante en bas (hauteur 32, marge 8 bas, centrée).
    if toolbar_visible && rect.height() > 90.0 {
        let p = ui.painter().clone();
        let tb_h = 32.0;
        let avail_w = (rect.width() - 16.0).max(60.0);
        // A+/A- toujours visibles (même sur une note de largeur par défaut 260) :
        // les boutons/pastilles se resserrent quand la note est étroite.
        let btn_w = if avail_w >= 300.0 {
            26.0
        } else if avail_w >= 250.0 {
            23.0
        } else {
            18.0
        };
        let sep_w = if avail_w >= 250.0 { 9.0 } else { 4.0 };
        let dot_w = if avail_w >= 250.0 {
            22.0
        } else if avail_w >= 200.0 {
            15.0
        } else {
            12.0
        };
        let total: f32 = btn_w * 8.0 + sep_w * 3.0 + dot_w * 5.0 + 8.0;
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
        let mut insert_prefix: Option<&str> = None;
        let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
        x += btn_w;
        if tb_button(ui, r, "•", "Bullet List").clicked() {
            insert_prefix = Some("\n• ");
        }
        let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
        x += btn_w;
        if tb_button(ui, r, "1.", "Numbered List").clicked() {
            insert_prefix = Some("\n1. ");
        }
        let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
        x += btn_w;
        if tb_button(ui, r, "☑", "Task List").clicked() {
            insert_prefix = Some("\n☐ ");
        }
        if let Some(prefix) = insert_prefix {
            if view.text.is_empty() {
                view.text.push_str(&prefix[1..]);
            } else {
                view.text.push_str(prefix);
            }
            let ins_len = prefix.trim_start_matches('\n').chars().count();
            let total = view.text.chars().count();
            let base = view.font_size.max(8.0);
            view.char_sizes.resize(total, base);
            let _ = ins_len;
            let caret = total;
            if let Some(mut st) = egui::text_edit::TextEditState::load(ui.ctx(), text_id) {
                st.cursor
                    .set_char_range(Some(egui::text::CCursorRange::one(
                        egui::text::CCursor::new(caret),
                    )));
                st.store(ui.ctx(), text_id);
            }
            ui.memory_mut(|m| m.request_focus(text_id));
            changed = true;
        }

        p.rect_filled(Rect::from_min_size(Pos2::new(x + 4.0, y - 8.0), Vec2::new(1.0, 16.0)), CornerRadius::ZERO, Color32::from_rgba_unmultiplied(255, 255, 255, 0x30));
        x += sep_w;
        {
            let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
            x += btn_w;
            if tb_button(ui, r, "A+", "Increase Size").clicked() {
                let base = view.font_size.max(8.0);
                let sel = text_sel;
                let ns = apply_size_delta(view.text, view.char_sizes, sel, 2.0, base);
                if sel.map_or(true, |(a, b)| a == b) {
                    *view.font_size = ns;
                }
                changed = true;
                ui.memory_mut(|m| m.request_focus(text_id));
            }
            let r = Rect::from_min_size(Pos2::new(x, top), Vec2::new(btn_w, bh));
            x += btn_w;
            if tb_button(ui, r, "A-", "Decrease Size").clicked() {
                let base = view.font_size.max(8.0);
                let sel = text_sel;
                let ns = apply_size_delta(view.text, view.char_sizes, sel, -2.0, base);
                if sel.map_or(true, |(a, b)| a == b) {
                    *view.font_size = ns;
                }
                changed = true;
                ui.memory_mut(|m| m.request_focus(text_id));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_enter_continues_numbering_and_bullets() {
        let p1: Vec<char> = "1. first".chars().collect();
        let (remove, ins) = list_enter_action(&p1).expect("item numéroté");
        assert!(!remove);
        assert_eq!(ins.into_iter().collect::<String>(), "2. ");
        let p2: Vec<char> = "2. second".chars().collect();
        let (_, ins) = list_enter_action(&p2).unwrap();
        assert_eq!(ins.into_iter().collect::<String>(), "3. ");
        // Item vide : retiré au lieu de créer une ligne vide.
        let empty: Vec<char> = "3. ".chars().collect();
        assert_eq!(list_enter_action(&empty).map(|(r, _)| r), Some(true));
        let bullet: Vec<char> = "• item".chars().collect();
        let (remove, ins) = list_enter_action(&bullet).unwrap();
        assert!(!remove);
        assert_eq!(ins.into_iter().collect::<String>(), "• ");
        // Ligne ordinaire : pas d'action.
        let plain: Vec<char> = "hello 1. world".chars().collect();
        assert!(list_enter_action(&plain).is_none());
    }

    #[test]
    fn font_size_applies_to_selection_then_other_line() {
        let text = "titre\ncorps";
        let mut sizes = vec![16.0f32; 11];
        let ns = apply_size_delta(text, &mut sizes, Some((1, 4)), 4.0, 16.0);
        assert_eq!(ns, 20.0);
        // Seule la sélection "itr" de la première ligne grossit.
        assert_eq!(sizes[0], 16.0);
        assert!(sizes[1..4].iter().all(|s| *s == 20.0));
        assert_eq!(sizes[4], 16.0);
        // Curseur seul sur la 2e ligne : toute la ligne change, pas la 1re.
        let ns = apply_size_delta(text, &mut sizes, Some((7, 7)), -4.0, 16.0);
        assert_eq!(ns, 12.0);
        assert!(sizes[6..11].iter().all(|s| *s == 12.0));
        assert_eq!(sizes[0], 16.0);
    }

    #[test]
    fn saved_selection_survives_toolbar_focus_loss() {
        let ctx = egui::Context::default();
        let id = egui::Id::new("postit_sel_test");
        ctx.data_mut(|d| d.insert_temp(id, (2usize, 5usize)));
        let saved: Option<(usize, usize)> = ctx.data(|d| d.get_temp(id));
        assert_eq!(saved, Some((2, 5)));
        let mut sizes = vec![16.0f32; 11];
        let ns = apply_size_delta("hello world", &mut sizes, saved, 2.0, 16.0);
        assert_eq!(ns, 18.0);
        assert!(sizes[2..5].iter().all(|s| *s == 18.0));
        assert_eq!(sizes[0], 16.0);
        assert_eq!(sizes[5], 16.0);
    }

    #[test]
    fn reconcile_sizes_preserves_around_edit() {
        let out = reconcile_sizes("abc", "abXc", &[14.0, 16.0, 18.0], 20.0);
        assert_eq!(out, vec![14.0, 16.0, 20.0, 18.0]);
        let out = reconcile_sizes("abXc", "abc", &[14.0, 16.0, 20.0, 18.0], 20.0);
        assert_eq!(out, vec![14.0, 16.0, 18.0]);
    }
}
