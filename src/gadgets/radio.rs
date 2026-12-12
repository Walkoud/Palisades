use crate::net::radio_browser::{RadioCmd, RadioEvent};
use std::sync::mpsc::Sender;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Station {
    pub name: String,
    pub url: String,
    pub country: String,
    pub tags: String,
    pub bitrate: i64,
    pub homepage: String,
    pub favicon: String,
}

#[derive(Debug)]
pub struct RadioState {
    pub query: String,
    pub stations: Vec<Station>,
    pub favorites: Vec<Station>,
    pub now_playing: String,
    pub volume: f32,
    pub status: String,
    pub playing: bool,
}

impl Default for RadioState {
    fn default() -> Self {
        RadioState {
            query: String::new(),
            stations: Vec::new(),
            favorites: Vec::new(),
            now_playing: String::new(),
            volume: 0.8,
            status: "Recherchez une station".to_string(),
            playing: false,
        }
    }
}

impl RadioState {
    pub fn apply_event(&mut self, ev: RadioEvent) {
        match ev {
            RadioEvent::Stations(list) => {
                self.status = format!("{} stations", list.len());
                self.stations = list;
            }
            RadioEvent::Playing(name) => {
                self.playing = true;
                self.now_playing = name;
                self.status = "En lecture".to_string();
            }
            RadioEvent::Stopped => {
                self.playing = false;
                self.now_playing.clear();
                self.status = "Arrêté".to_string();
            }
            RadioEvent::Error(e) => {
                self.status = e;
            }
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui, cmd: &Sender<RadioCmd>) {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("Rechercher (lofi, rock...)"));
            if ui.button("Chercher").clicked() {
                self.status = "Recherche...".to_string();
                let _ = cmd.send(RadioCmd::Search(self.query.clone()));
            }
        });
        if self.playing {
            ui.horizontal(|ui| {
                ui.label(format!("En lecture : {}", self.now_playing));
                if ui.button("Stop").clicked() {
                    let _ = cmd.send(RadioCmd::Stop);
                }
            });
        }
        let vol = ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text("Volume"));
        if vol.changed() {
            let _ = cmd.send(RadioCmd::Volume(self.volume));
        }
        ui.label(&self.status);
        let mut to_play: Option<Station> = None;
        let mut fav_toggle: Option<Station> = None;
        egui::ScrollArea::vertical()
            .id_salt("radio_stations")
            .max_height(200.0)
            .show(ui, |ui| {
                for st in self.stations.iter().take(20) {
                    ui.horizontal(|ui| {
                        if ui.button(">").clicked() {
                            to_play = Some(st.clone());
                        }
                        if ui.button("+").clicked() {
                            fav_toggle = Some(st.clone());
                        }
                        ui.label(format!("{} ({})", st.name, st.country));
                        if st.bitrate > 0 {
                            ui.small(format!("{} kbps", st.bitrate));
                        }
                    });
                }
            });
        if !self.favorites.is_empty() {
            ui.separator();
            ui.label("Favoris");
            let mut remove_idx: Option<usize> = None;
            for (i, st) in self.favorites.iter().enumerate() {
                ui.horizontal(|ui| {
                    if ui.button(">").clicked() {
                        to_play = Some(st.clone());
                    }
                    if ui.button("x").clicked() {
                        remove_idx = Some(i);
                    }
                    ui.label(&st.name);
                });
            }
            if let Some(i) = remove_idx {
                self.favorites.remove(i);
            }
        }
        if let Some(st) = fav_toggle {
            if !self.favorites.iter().any(|f| f.url == st.url) {
                self.favorites.push(st);
            }
        }
        if let Some(st) = to_play {
            let _ = cmd.send(RadioCmd::Play { url: st.url.clone(), name: st.name.clone() });
        }
    }
}