use std::sync::mpsc::Sender;

#[derive(Clone, Debug, Default)]
pub struct MediaState {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub app: String,
    pub playing: bool,
    pub position_s: f64,
    pub duration_s: f64,
    pub thumbnail: Option<Vec<u8>>,
    /// Applications SMTC actives (AUMID) et source épinglée éventuelle.
    pub sources: Vec<String>,
    pub pinned: String,
}

#[derive(Clone, Debug)]
pub enum MediaCmd {
    Toggle,
    Next,
    Previous,
    PinSource(Option<String>),
}

impl MediaState {
    pub fn is_empty(&self) -> bool {
        self.title.is_empty()
    }
}

/// 5 layouts Now Playing (partie 18).
pub const LAYOUTS: [&str; 5] = ["Default", "Compact", "Minimal", "Card", "Bar"];

/// Wrapper historique (layout Default, couleurs d'origine).
pub fn draw(
    ui: &mut egui::Ui,
    state: &MediaState,
    cmd: &Sender<MediaCmd>,
    thumb: Option<&egui::TextureHandle>,
    bar_enabled: &mut bool,
) {
    draw_styled(
        ui,
        state,
        cmd,
        thumb,
        bar_enabled,
        "Default",
        egui::Color32::from_rgb(16, 20, 24),
        egui::Color32::WHITE,
        egui::Color32::from_rgb(125, 211, 252),
    );
}

pub fn draw_styled(
    ui: &mut egui::Ui,
    state: &MediaState,
    cmd: &Sender<MediaCmd>,
    thumb: Option<&egui::TextureHandle>,
    bar_enabled: &mut bool,
    layout: &str,
    bg: egui::Color32,
    fg: egui::Color32,
    accent: egui::Color32,
) {
    let muted = egui::Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 160);
    if state.is_empty() {
        ui.label(egui::RichText::new("Aucun média en cours").color(muted));
        ui.checkbox(bar_enabled, "Barre taskbar");
        return;
    }
    let placeholder_bg = egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 46);
    match layout {
        "Compact" => {
            ui.horizontal(|ui| {
                art(ui, state, thumb, 32.0, placeholder_bg);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(truncate(&state.title, 24)).strong().color(fg));
                    ui.label(egui::RichText::new(truncate(&state.artist, 24)).small().color(muted));
                });
                let label = if state.playing { "II" } else { ">" };
                if ctrl_button(ui, label, accent, bg) {
                    let _ = cmd.send(MediaCmd::Toggle);
                }
            });
        }
        "Minimal" => {
            ui.horizontal(|ui| {
                let text = if state.artist.is_empty() {
                    state.title.clone()
                } else {
                    format!("{} — {}", state.title, state.artist)
                };
                ui.label(egui::RichText::new(truncate(&text, 42)).color(fg).strong());
                let label = if state.playing { "II" } else { ">" };
                if ui.small_button(label).clicked() {
                    let _ = cmd.send(MediaCmd::Toggle);
                }
            });
        }
        "Card" => {
            ui.vertical_centered(|ui| {
                art(ui, state, thumb, 96.0, placeholder_bg);
                ui.add_space(4.0);
                ui.label(egui::RichText::new(truncate(&state.title, 30)).strong().color(fg));
                if !state.artist.is_empty() {
                    ui.label(egui::RichText::new(truncate(&state.artist, 30)).color(muted));
                }
                if !state.album.is_empty() {
                    ui.label(egui::RichText::new(truncate(&state.album, 30)).small().color(muted));
                }
                progress(ui, state, accent, muted);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                        if ctrl_button(ui, "<<", accent, bg) {
                            let _ = cmd.send(MediaCmd::Previous);
                        }
                        let label = if state.playing { "Pause" } else { "Lecture" };
                        if ctrl_button(ui, label, accent, bg) {
                            let _ = cmd.send(MediaCmd::Toggle);
                        }
                        if ctrl_button(ui, ">>", accent, bg) {
                            let _ = cmd.send(MediaCmd::Next);
                        }
                    });
                });
            });
        }
        "Bar" => {
            ui.horizontal(|ui| {
                art(ui, state, thumb, 34.0, placeholder_bg);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(truncate(&state.title, 30)).strong().color(fg));
                    ui.label(egui::RichText::new(truncate(&state.artist, 30)).small().color(muted));
                    progress(ui, state, accent, muted);
                });
                if ctrl_button(ui, "<<", accent, bg) {
                    let _ = cmd.send(MediaCmd::Previous);
                }
                let label = if state.playing { "II" } else { ">" };
                if ctrl_button(ui, label, accent, bg) {
                    let _ = cmd.send(MediaCmd::Toggle);
                }
                if ctrl_button(ui, ">>", accent, bg) {
                    let _ = cmd.send(MediaCmd::Next);
                }
            });
        }
        _ => {
            ui.horizontal(|ui| {
                art(ui, state, thumb, 54.0, placeholder_bg);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(truncate(&state.title, 28)).strong().color(fg));
                    if !state.artist.is_empty() {
                        ui.label(egui::RichText::new(truncate(&state.artist, 28)).color(muted));
                    }
                    if !state.album.is_empty() {
                        ui.label(egui::RichText::new(truncate(&state.album, 28)).small().color(muted));
                    }
                });
            });
            progress(ui, state, accent, muted);
            ui.horizontal(|ui| {
                if ctrl_button(ui, "Prev", accent, bg) {
                    let _ = cmd.send(MediaCmd::Previous);
                }
                let label = if state.playing { "Pause" } else { "Lecture" };
                if ctrl_button(ui, label, accent, bg) {
                    let _ = cmd.send(MediaCmd::Toggle);
                }
                if ctrl_button(ui, "Next", accent, bg) {
                    let _ = cmd.send(MediaCmd::Next);
                }
                ui.checkbox(bar_enabled, "Barre taskbar");
            });
            if !state.app.is_empty() {
                ui.label(egui::RichText::new(&state.app).small().color(muted));
            }
        }
    }
}

fn art(
    ui: &mut egui::Ui,
    state: &MediaState,
    thumb: Option<&egui::TextureHandle>,
    size: f32,
    placeholder_bg: egui::Color32,
) {
    match thumb {
        Some(t) => {
            let img = egui::Image::from_texture(egui::load::SizedTexture::from_handle(t))
                .fit_to_exact_size(egui::vec2(size, size));
            ui.add(img);
        }
        None => {
            egui::Frame::new()
                .fill(placeholder_bg)
                .corner_radius(egui::CornerRadius::same(8))
                .show(ui, |ui| {
                    ui.set_min_size(egui::vec2(size, size));
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(
                                state.title.chars().next().unwrap_or('?').to_string(),
                            )
                            .size((size * 0.42).max(12.0))
                            .strong()
                            .color(egui::Color32::WHITE),
                        );
                    });
                });
        }
    }
}

fn ctrl_button(ui: &mut egui::Ui, label: &str, accent: egui::Color32, bg: egui::Color32) -> bool {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(bg).strong()).fill(accent),
    )
    .clicked()
}

fn progress(ui: &mut egui::Ui, state: &MediaState, accent: egui::Color32, muted: egui::Color32) {
    if state.duration_s <= 0.0 {
        return;
    }
    let frac = (state.position_s / state.duration_s).clamp(0.0, 1.0) as f32;
    let bar_w = (ui.available_width() - 82.0).max(60.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(fmt_time(state.position_s)).small().color(muted));
        ui.add(egui::ProgressBar::new(frac).fill(accent).desired_width(bar_w));
        ui.label(egui::RichText::new(fmt_time(state.duration_s)).small().color(muted));
    });
}

fn fmt_time(sec: f64) -> String {
    let s = sec.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn truncate(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() > max {
        let mut out: String = chars.iter().take(max).collect();
        out.push('…');
        out
    } else {
        s.to_string()
    }
}
