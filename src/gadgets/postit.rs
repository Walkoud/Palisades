pub fn draw(
    ui: &mut egui::Ui,
    title: &str,
    text: &mut String,
    font_size: &mut f32,
    text_color: egui::Color32,
) {
    let display_title = if title.trim().is_empty() { "Post-it Note" } else { title.trim() };
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(display_title).size(11.0).color(egui::Color32::from_rgb(43, 108, 176)).strong());
    });
    ui.add(
        egui::TextEdit::multiline(text)
            .frame(egui::Frame::NONE)
            .font(egui::FontId::proportional(*font_size))
            .text_color(text_color)
            .desired_rows(5)
            .desired_width(f32::INFINITY),
    );
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 2.0);
        for label in ["B", "I", "U"] {
            ui.add(egui::Button::new(egui::RichText::new(label).size(11.0)).fill(egui::Color32::from_rgba_unmultiplied(30, 30, 30, 40)));
        }
        if ui.add(egui::Button::new(egui::RichText::new("•").size(11.0)).fill(egui::Color32::from_rgba_unmultiplied(30, 30, 30, 40))).clicked() {
            text.push_str("\n• ");
        }
        if ui.add(egui::Button::new(egui::RichText::new("1.").size(11.0)).fill(egui::Color32::from_rgba_unmultiplied(30, 30, 30, 40))).clicked() {
            text.push_str("\n1. ");
        }
        if ui.add(egui::Button::new(egui::RichText::new("A+").size(11.0)).fill(egui::Color32::from_rgba_unmultiplied(30, 30, 30, 40))).clicked() {
            *font_size = (*font_size + 1.0).min(28.0);
        }
        if ui.add(egui::Button::new(egui::RichText::new("A-").size(11.0)).fill(egui::Color32::from_rgba_unmultiplied(30, 30, 30, 40))).clicked() {
            *font_size = (*font_size - 1.0).max(10.0);
        }
    });
}