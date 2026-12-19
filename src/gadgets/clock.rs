use egui::{Align2, Color32, FontFamily, FontId, Pos2, Rect};
use windows::Win32::System::SystemInformation::GetLocalTime;

const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub fn now_parts() -> (u16, u16, u16, u16, u16, u16, u16) {
    let t = unsafe { GetLocalTime() };
    (t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wDayOfWeek)
}

/// Formate l'heure comme .NET : 24h "HH:mm:ss"/"HH:mm", 12h "h:mm:ss tt"/"h:mm tt".
pub fn format_time(h: u16, mi: u16, s: u16, show_seconds: bool, is_24h: bool) -> String {
    if is_24h {
        if show_seconds {
            format!("{:02}:{:02}:{:02}", h, mi, s)
        } else {
            format!("{:02}:{:02}", h, mi)
        }
    } else {
        let h12 = match h % 12 {
            0 => 12,
            v => v,
        };
        let suffix = if h < 12 { "AM" } else { "PM" };
        if show_seconds {
            format!("{}:{:02}:{:02} {}", h12, mi, s, suffix)
        } else {
            format!("{}:{:02} {}", h12, mi, suffix)
        }
    }
}

/// Date en anglais, indépendante de la locale Windows ("dddd, d MMMM yyyy").
pub fn format_date(y: u16, mo: u16, d: u16, dow: u16) -> String {
    let weekday = WEEKDAYS.get(dow as usize).copied().unwrap_or("");
    let month = MONTHS
        .get(mo.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("");
    format!("{}, {} {} {}", weekday, d, month, y)
}

/// Vue ClockGadgetView du .NET : grille 2 lignes 1.8*/1.0*, heure Light alignée
/// en bas (couleur réglable), date 12 px #8A9CAE alignée en haut avec marge 4.
pub fn draw(ui: &mut egui::Ui, show_seconds: bool, is_24h: bool, font_size: f32, color: Color32) {
    let (y, mo, d, h, mi, s, dow) = now_parts();
    let time = format_time(h, mi, s, show_seconds, is_24h);
    let date = format_date(y, mo, d, dow);
    let rect: Rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, egui::Sense::hover());
    let row1_h = rect.height() * (1.8 / 2.8);
    let time_font = FontId::new(font_size.clamp(10.0, 120.0), FontFamily::Name("light".into()));
    let p = ui.painter();
    p.text(
        Pos2::new(rect.center().x, rect.top() + row1_h),
        Align2::CENTER_BOTTOM,
        time,
        time_font,
        color,
    );
    p.text(
        Pos2::new(rect.center().x, rect.top() + row1_h + 4.0),
        Align2::CENTER_TOP,
        date,
        FontId::proportional(12.0),
        Color32::from_rgb(0x8A, 0x9C, 0xAE),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_and_date_formats_are_english() {
        assert_eq!(format_time(9, 5, 7, true, true), "09:05:07");
        assert_eq!(format_time(9, 5, 7, false, true), "09:05");
        assert_eq!(format_time(9, 5, 7, true, false), "9:05:07 AM");
        assert_eq!(format_time(15, 5, 7, false, false), "3:05 PM");
        assert_eq!(format_time(0, 0, 0, false, false), "12:00 AM");
        assert_eq!(format_date(2026, 12, 19, 6), "Saturday, 19 December 2026");
    }
}
