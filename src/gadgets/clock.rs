use windows::Win32::System::SystemInformation::GetLocalTime;

pub fn now_parts() -> (u16, u16, u16, u16, u16, u16) {
    let t = unsafe { GetLocalTime() };
    (t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

pub fn draw(ui: &mut egui::Ui) {
    let (y, mo, d, h, mi, s) = now_parts();
    ui.label(
        egui::RichText::new(format!("{:02}:{:02}:{:02}", h, mi, s))
            .size(28.0)
            .strong(),
    );
    ui.label(format!("{:04}-{:02}-{:02}", y, mo, d));
}
