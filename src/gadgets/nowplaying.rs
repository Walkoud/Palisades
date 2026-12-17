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

pub fn draw(
    ui: &mut egui::Ui,
    state: &MediaState,
    cmd: &Sender<MediaCmd>,
    thumb: Option<&egui::TextureHandle>,
    bar_enabled: &mut bool,
) {
    if state.is_empty() {
        ui.label("Aucun média en cours");
        ui.checkbox(bar_enabled, "Barre taskbar");
        return;
    }
    ui.horizontal(|ui| {
        match thumb {
            Some(t) => {
                let img = egui::Image::from_texture(egui::load::SizedTexture::from_handle(t))
                    .fit_to_exact_size(egui::vec2(54.0, 54.0));
                ui.add(img);
            }
            None => {
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(38, 48, 64))
                    .corner_radius(egui::CornerRadius::same(8))
                    .show(ui, |ui| {
                        ui.set_min_size(egui::vec2(54.0, 54.0));
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new(state.title.chars().next().unwrap_or('?').to_string()).size(22.0).strong().color(egui::Color32::WHITE));
                        });
                    });
            }
        }
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(truncate(&state.title, 28)).strong().color(egui::Color32::WHITE));
            if !state.artist.is_empty() {
                ui.label(egui::RichText::new(truncate(&state.artist, 28)).color(egui::Color32::from_rgb(180, 195, 210)));
            }
            if !state.album.is_empty() {
                ui.small(truncate(&state.album, 28));
            }
        });
    });
    if state.duration_s > 0.0 {
        let frac = (state.position_s / state.duration_s).clamp(0.0, 1.0) as f32;
        ui.add(egui::ProgressBar::new(frac));
    }
    ui.horizontal(|ui| {
        if ui.button("Prev").clicked() {
            let _ = cmd.send(MediaCmd::Previous);
        }
        let label = if state.playing { "Pause" } else { "Lecture" };
        if ui.button(label).clicked() {
            let _ = cmd.send(MediaCmd::Toggle);
        }
        if ui.button("Next").clicked() {
            let _ = cmd.send(MediaCmd::Next);
        }
        ui.checkbox(bar_enabled, "Barre taskbar");
    });
    if !state.app.is_empty() {
        ui.small(&state.app);
    }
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