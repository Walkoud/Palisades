// Menu contextuel (clic droit) et opérations presse-papiers pour les champs
// de texte egui : Cut / Copy / Paste / Select All. Le presse-papiers passe par
// l'API Windows (CF_UNICODETEXT), egui-winit étant compilé sans la feature
// "clipboard" (arboard non disponible offline).

use crate::platform::shell;

fn byte_index(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map(|(b, _)| b)
        .unwrap_or(s.len())
}

fn apply_cursor(ui: &egui::Ui, id: egui::Id, state: &mut egui::text_edit::TextEditState, char_idx: usize) {
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(char_idx))));
    state.clone().store(ui.ctx(), id);
    ui.ctx().memory_mut(|m| m.request_focus(id));
}

/// Attache le menu contextuel au champ de texte `resp`. Retourne true si le
/// contenu de `buf` a été modifié (cut / paste).
pub fn context_menu(
    ui: &mut egui::Ui,
    resp: &egui::Response,
    buf: &mut String,
    multiline: bool,
) -> bool {
    let mut changed = false;
    let id = resp.id;
    resp.context_menu(|ui| {
        ui.set_min_width(150.0);
        let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        let chars = buf.chars().count();
        let (min_c, max_c) = match state.cursor.char_range() {
            Some(r) => {
                let [a, b] = r.sorted_cursors();
                (usize::from(a.index).min(chars), usize::from(b.index).min(chars))
            }
            None => (chars, chars),
        };
        let has_sel = max_c > min_c;
        let bmin = byte_index(buf, min_c);
        let bmax = byte_index(buf, max_c);

        if ui.add_enabled(has_sel, egui::Button::new(crate::i18n::tr("Cut"))).clicked() {
            let sel = buf[bmin..bmax].to_string();
            ui.ctx().copy_text(sel);
            buf.replace_range(bmin..bmax, "");
            apply_cursor(ui, id, &mut state, min_c);
            changed = true;
            ui.close();
        }
        if ui.add_enabled(has_sel, egui::Button::new(crate::i18n::tr("Copy"))).clicked() {
            let sel = buf[bmin..bmax].to_string();
            ui.ctx().copy_text(sel);
            apply_cursor(ui, id, &mut state, min_c);
            ui.close();
        }
        if shell::clipboard_has_text()
            && ui.button(crate::i18n::tr("Paste")).clicked()
        {
            if let Some(text) = shell::clipboard_get_text() {
                let mut text = text.replace("\r\n", "\n").replace('\r', "\n");
                if !multiline {
                    text = text.replace(['\r', '\n'], " ");
                }
                buf.replace_range(bmin..bmax, &text);
                let new_cursor = min_c + text.chars().count();
                apply_cursor(ui, id, &mut state, new_cursor);
                changed = true;
            }
            ui.close();
        }
        ui.separator();
        if ui.button(crate::i18n::tr("Select All")).clicked() {
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(0),
                    egui::text::CCursor::new(chars),
                )));
            state.store(ui.ctx(), id);
            ui.ctx().memory_mut(|m| m.request_focus(id));
            ui.close();
        }
    });
    changed
}
