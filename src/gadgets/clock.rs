use egui::Color32;
use windows::Win32::System::SystemInformation::GetLocalTime;

const WEEKDAYS: [&str; 7] = ["dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi"];
const MONTHS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

pub fn now_parts() -> (u16, u16, u16, u16, u16, u16, u16) {
    let t = unsafe { GetLocalTime() };
    (t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wDayOfWeek)
}

pub fn draw(ui: &mut egui::Ui, show_seconds: bool, font_size: f32, color: Color32) {
    let (y, mo, d, h, mi, s, dow) = now_parts();
    let time = if show_seconds {
        format!("{:02}:{:02}:{:02}", h, mi, s)
    } else {
        format!("{:02}:{:02}", h, mi)
    };
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new(time).size(font_size).color(color).strong());
        let weekday = WEEKDAYS.get(dow as usize).copied().unwrap_or("");
        let month = MONTHS.get((mo.saturating_sub(1)) as usize).copied().unwrap_or("");
        ui.label(
            egui::RichText::new(format!("{}, {} {} {}", weekday, d, month, y))
                .size((font_size * 0.36).clamp(9.0, 16.0))
                .color(Color32::from_rgba_unmultiplied(200, 215, 230, 190)),
        );
    });
}