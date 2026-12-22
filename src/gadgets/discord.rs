use crate::core::config::DiscordSettings;

pub fn draw(ui: &mut egui::Ui, settings: &mut DiscordSettings) -> bool {
    let mut changed = false;
    changed |= ui
        .checkbox(&mut settings.enabled, crate::i18n::tr("Enable Discord presence"))
        .changed();
    changed |= ui
        .checkbox(&mut settings.private_mode, crate::i18n::tr("Private mode (hide title/artist)"))
        .changed();
    changed |= ui
        .checkbox(&mut settings.show_when_idle, crate::i18n::tr("Show when idle"))
        .changed();
    changed |= ui
        .checkbox(&mut settings.show_when_paused, crate::i18n::tr("Show when paused"))
        .changed();
    ui.horizontal(|ui| {
        ui.label(crate::i18n::tr("Client ID:"));
        let resp = ui.add(egui::TextEdit::singleline(&mut settings.client_id).desired_width(170.0));
        changed |= resp.changed();
        changed |= crate::app::textedit::context_menu(ui, &resp, &mut settings.client_id, false);
    });
    changed
}
