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
}

#[derive(Clone, Copy, Debug)]
pub enum MediaCmd {
    Toggle,
    Next,
    Previous,
}

impl MediaState {
    pub fn is_empty(&self) -> bool {
        self.title.is_empty()
    }
}

pub fn draw(ui: &mut egui::Ui, state: &MediaState, cmd: &Sender<MediaCmd>) {
    if state.is_empty() {
        ui.label("Aucun média en cours");
        return;
    }
    ui.label(egui::RichText::new(&state.title).strong());
    if !state.artist.is_empty() {
        ui.label(&state.artist);
    }
    if state.duration_s > 0.0 {
        let frac = (state.position_s / state.duration_s).clamp(0.0, 1.0) as f32;
        ui.add(egui::ProgressBar::new(frac));
    }
    ui.horizontal(|ui| {
        if ui.button("<<").clicked() {
            let _ = cmd.send(MediaCmd::Previous);
        }
        let label = if state.playing { "Pause" } else { "Lecture" };
        if ui.button(label).clicked() {
            let _ = cmd.send(MediaCmd::Toggle);
        }
        if ui.button(">>").clicked() {
            let _ = cmd.send(MediaCmd::Next);
        }
    });
    if !state.app.is_empty() {
        ui.small(&state.app);
    }
}