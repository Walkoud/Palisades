use crate::net::football_api::FootballCmd;
use std::sync::mpsc::Sender;

#[derive(Clone, Debug, Default)]
pub struct MatchInfo {
    pub league: String,
    pub home: String,
    pub away: String,
    pub home_score: String,
    pub away_score: String,
    pub status: String,
    pub detail: String,
    pub home_logo: String,
    pub away_logo: String,
}

#[derive(Debug)]
pub struct FootballState {
    pub league: String,
    pub matches: Vec<MatchInfo>,
    pub status: String,
}

impl Default for FootballState {
    fn default() -> Self {
        FootballState {
            league: "eng.1".to_string(),
            matches: Vec::new(),
            status: "Cliquez Actualiser pour charger les matchs (ESPN)".to_string(),
        }
    }
}

impl FootballState {
    pub fn draw(&mut self, ui: &mut egui::Ui, cmd: &Sender<FootballCmd>) {
        ui.horizontal(|ui| {
            ui.label("Ligue:");
            ui.add(egui::TextEdit::singleline(&mut self.league).desired_width(80.0));
            if ui.button("Actualiser").clicked() {
                self.status = "Chargement...".to_string();
                let _ = cmd.send(FootballCmd::Refresh { league: self.league.clone() });
            }
        });
        ui.small(format!("slug ESPN ex: eng.1, fra.1, esp.1, uefa.champions - {}", self.status));
        egui::ScrollArea::vertical()
            .id_salt("football_matches")
            .max_height(220.0)
            .show(ui, |ui| {
                for m in self.matches.iter().take(30) {
                    ui.horizontal(|ui| {
                        let st = if m.status.is_empty() { m.detail.clone() } else { m.status.clone() };
                        if !st.is_empty() {
                            ui.small(egui::RichText::new(st).strong());
                        }
                        ui.label(format!(
                            "{} {} - {} {}",
                            m.home, m.home_score, m.away_score, m.away
                        ));
                    });
                }
            });
    }
}