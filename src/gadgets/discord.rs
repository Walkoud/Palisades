use crate::core::config::DiscordSettings;

pub fn draw(ui: &mut egui::Ui, settings: &mut DiscordSettings) -> bool {
    let mut changed = false;
    changed |= ui
        .checkbox(&mut settings.enabled, "Presence Discord active")
        .changed();
    changed |= ui
        .checkbox(&mut settings.private_mode, "Mode privé (masquer titre/artiste)")
        .changed();
    changed |= ui
        .checkbox(&mut settings.show_when_idle, "Afficher même au repos")
        .changed();
    changed |= ui
        .checkbox(&mut settings.show_when_paused, "Afficher en pause")
        .changed();
    ui.horizontal(|ui| {
        ui.label("Client ID:");
        changed |= ui
            .add(egui::TextEdit::singleline(&mut settings.client_id).desired_width(170.0))
            .changed();
    });
    changed
}