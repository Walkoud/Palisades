use std::time::Instant;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{GetCurrentProcess, GetSystemTimes};

fn ft_to_u64(ft: &FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

#[derive(Debug)]
pub struct SysmonState {
    last_idle: u64,
    last_total: u64,
    last_instant: Option<Instant>,
    pub cpu_percent: f32,
    pub mem_percent: f32,
    pub mem_used_gb: f32,
    pub mem_total_gb: f32,
    pub app_mem_mb: f32,
}

impl Default for SysmonState {
    fn default() -> Self {
        SysmonState {
            last_idle: 0,
            last_total: 0,
            last_instant: None,
            cpu_percent: 0.0,
            mem_percent: 0.0,
            mem_used_gb: 0.0,
            mem_total_gb: 0.0,
            app_mem_mb: 0.0,
        }
    }
}

impl SysmonState {
    pub fn update(&mut self) {
        unsafe {
            let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
            if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() {
                let idle_v = ft_to_u64(&idle);
                let total_v = ft_to_u64(&kernel) + ft_to_u64(&user);
                if self.last_instant.is_some() && total_v > self.last_total {
                    let busy = (total_v - self.last_total) - (idle_v.saturating_sub(self.last_idle));
                    let total_delta = total_v - self.last_total;
                    self.cpu_percent = if total_delta > 0 {
                        (busy as f32 / total_delta as f32 * 100.0).clamp(0.0, 100.0)
                    } else {
                        0.0
                    };
                }
                self.last_idle = idle_v;
                self.last_total = total_v;
                self.last_instant = Some(Instant::now());
            }
            let mut mem = MEMORYSTATUSEX::default();
            mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            if GlobalMemoryStatusEx(&mut mem).is_ok() {
                self.mem_percent = mem.dwMemoryLoad as f32;
                self.mem_total_gb = mem.ullTotalPhys as f32 / 1_073_741_824.0;
                self.mem_used_gb = (mem.ullTotalPhys - mem.ullAvailPhys) as f32 / 1_073_741_824.0;
            }
            let mut counters = PROCESS_MEMORY_COUNTERS::default();
            counters.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            if GetProcessMemoryInfo(
                GetCurrentProcess(),
                &mut counters,
                counters.cb,
            )
            .is_ok()
            {
                self.app_mem_mb = counters.WorkingSetSize as f32 / 1_048_576.0;
            }
        }
    }

    /// SystemMonitorView du .NET : padding 12, CPU (blanc 12 SemiBold + valeur
    /// #7DD3FC 12 Bold "42%", barre 8 px #0284C7, marge 0,4,0,16), RAM
    /// (blanc 12 SemiBold + valeur #C084FC, barre 8 px #9333EA).
    pub fn draw(&self, ui: &mut egui::Ui, show_cpu: bool, show_mem: bool) {
        let semibold = egui::FontFamily::Name("semibold".into());
        fn header(ui: &mut egui::Ui, label: &str, value: &str, value_color: egui::Color32) {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 18.0), egui::Sense::hover());
            let p = ui.painter();
            p.text(
                egui::Pos2::new(rect.left(), rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::FontId::new(12.0, egui::FontFamily::Name("semibold".into())),
                egui::Color32::WHITE,
            );
            p.text(
                egui::Pos2::new(rect.right(), rect.center().y),
                egui::Align2::RIGHT_CENTER,
                value,
                egui::FontId::new(12.0, egui::FontFamily::Proportional),
                value_color,
            );
        }
        fn bar(ui: &mut egui::Ui, frac: f32, fill: egui::Color32) {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 8.0), egui::Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, egui::CornerRadius::ZERO, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 0x30));
            let mut filled = rect;
            filled.set_width(rect.width() * frac.clamp(0.0, 1.0));
            p.rect_filled(filled, egui::CornerRadius::ZERO, fill);
        }
        egui::Frame::new()
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                ui.set_min_width((ui.available_width()).max(10.0));
                if show_cpu {
                    header(ui, &crate::i18n::tr("CPU Utilization"), &format!("{:.0}%", self.cpu_percent), egui::Color32::from_rgb(0x7D, 0xD3, 0xFC));
                    ui.add_space(4.0);
                    bar(ui, self.cpu_percent / 100.0, egui::Color32::from_rgb(0x02, 0x84, 0xC7));
                    ui.add_space(16.0);
                }
                if show_mem {
                    header(
                        ui,
                        "Memory Utilization",
                        &format!(
                            "{:.1} GB / {:.1} GB ({:.0}%)",
                            self.mem_used_gb, self.mem_total_gb, self.mem_percent
                        ),
                        egui::Color32::from_rgb(0xC0, 0x84, 0xFC),
                    );
                    ui.add_space(4.0);
                    bar(ui, self.mem_percent / 100.0, egui::Color32::from_rgb(0x93, 0x33, 0xEA));
                }
            });
        let _ = semibold;
    }
}
