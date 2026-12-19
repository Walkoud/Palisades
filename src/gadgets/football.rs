use crate::icons::cache::texture_from_bytes;
use crate::net::football_api::FootballCmd;
use std::collections::HashMap;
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
    pub home_logo_bytes: Vec<u8>,
    pub away_logo_bytes: Vec<u8>,
}

#[derive(Debug)]
pub struct FootballState {
    pub league: String,
    pub matches: Vec<MatchInfo>,
    pub status: String,
    /// Équipes favorites (noms d'affichage ESPN), persistées dans Settings.
    pub favorites: Vec<String>,
    /// Fenêtre « Favorites… » ouverte (menu clic droit du widget).
    pub show_favorites: bool,
    /// Ligues favorites (slugs ESPN) ; vide = toutes les ligues.
    pub favorite_leagues: Vec<String>,
}

impl Default for FootballState {
    fn default() -> Self {
        FootballState {
            league: "eng.1".to_string(),
            matches: Vec::new(),
            status: "Click Refresh to load matches (ESPN)".to_string(),
            favorites: Vec::new(),
            show_favorites: false,
            favorite_leagues: Vec::new(),
        }
    }
}

fn is_fav(favorites: &[String], team: &str) -> bool {
    favorites.iter().any(|f| f.eq_ignore_ascii_case(team))
}

fn toggle_fav(favorites: &mut Vec<String>, team: &str) {
    if team.is_empty() {
        return;
    }
    if let Some(pos) = favorites.iter().position(|f| f.eq_ignore_ascii_case(team)) {
        favorites.remove(pos);
    } else {
        favorites.push(team.to_string());
    }
}

fn crest(
    ui: &mut egui::Ui,
    cache: &mut HashMap<String, egui::TextureHandle>,
    key: &str,
    bytes: &[u8],
    fallback_name: &str,
) {
    let tex = if bytes.is_empty() {
        None
    } else {
        texture_from_bytes(ui.ctx(), key, bytes, cache)
    };
    match tex {
        Some(t) => {
            let img = egui::Image::from_texture(egui::load::SizedTexture::from_handle(&t))
                .fit_to_exact_size(egui::vec2(22.0, 22.0));
            ui.add(img);
        }
        None => {
            let initials: String = fallback_name.chars().take(2).collect::<String>().to_uppercase();
            ui.label(egui::RichText::new(if initials.is_empty() { "?" } else { &initials }).size(10.0).strong());
        }
    }
}

impl FootballState {
    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        cmd: &Sender<FootballCmd>,
        crest_cache: &mut HashMap<String, egui::TextureHandle>,
    ) {
        self.draw_styled(ui, cmd, crest_cache, "Default", true);
    }

    /// Styles de cartes : Default, Cards (cadres arrondis), Compact (une ligne
    /// sans crests) + sections Favoris / Autres + filtre ligues favorites.
    pub fn draw_styled(
        &mut self,
        ui: &mut egui::Ui,
        cmd: &Sender<FootballCmd>,
        crest_cache: &mut HashMap<String, egui::TextureHandle>,
        card_style: &str,
        show_crests: bool,
    ) {
        ui.horizontal(|ui| {
            ui.label("League:");
            ui.add(egui::TextEdit::singleline(&mut self.league).desired_width(80.0));
            if ui.button("Refresh").clicked() {
                self.status = "Loading...".to_string();
                let _ = cmd.send(FootballCmd::Refresh { league: self.league.clone() });
            }
        });
        ui.small(format!("ESPN slug e.g. eng.1, fra.1, esp.1, uefa.champions - {}", self.status));
        ui.small(if self.favorites.is_empty() {
            "Favorites: none (click ☆ on a team)".to_string()
        } else {
            format!("Favorites: {}", self.favorites.join(", "))
        });
        // Les matchs des équipes favorites passent en tête (ordre stable).
        let mut order: Vec<usize> = (0..self.matches.len())
            .filter(|&i| {
                self.favorite_leagues.is_empty()
                    || self.matches[i].league.is_empty()
                    || self.favorite_leagues.iter().any(|l| l.eq_ignore_ascii_case(&self.matches[i].league))
            })
            .collect();
        {
            let favorites = &self.favorites;
            let matches = &self.matches;
            order.sort_by_key(|&i| {
                let m = &matches[i];
                !(is_fav(favorites, &m.home) || is_fav(favorites, &m.away))
            });
        }
        let mut toggles: Vec<String> = Vec::new();
        {
            let favorites = &self.favorites;
            let matches = &self.matches;
            egui::ScrollArea::vertical()
                .id_salt("football_matches")
                .max_height(220.0)
                .show(ui, |ui| {
                    let mut last_section: Option<bool> = None;
                    for &i in order.iter().take(30) {
                        let m = &matches[i];
                        let home_fav = is_fav(favorites, &m.home);
                        let away_fav = is_fav(favorites, &m.away);
                        let is_favorite_match = home_fav || away_fav;
                        if !favorites.is_empty() && last_section != Some(is_favorite_match) {
                            last_section = Some(is_favorite_match);
                            ui.label(egui::RichText::new(if is_favorite_match { "★ Favorites" } else { "Other matches" }).small().strong());
                        }
                        let st = if m.status.is_empty() { m.detail.clone() } else { m.status.clone() };
                        if card_style == "Compact" {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(format!("{} {} - {} {}", truncate(&m.home, 14), m.home_score, m.away_score, truncate(&m.away, 14))).small());
                                if !st.is_empty() {
                                    ui.small(st);
                                }
                            });
                            continue;
                        }
                        let mut draw_row = |ui: &mut egui::Ui, toggles: &mut Vec<String>| {
                            ui.horizontal(|ui| {
                                if show_crests {
                                    crest(ui, crest_cache, &format!("crest-h-{}", m.home), &m.home_logo_bytes, &m.home);
                                }
                                let hcol = if home_fav { egui::Color32::from_rgb(250, 204, 21) } else { egui::Color32::from_rgb(226, 241, 255) };
                                ui.label(egui::RichText::new(truncate(&m.home, 16)).color(hcol));
                                if ui.add(egui::Button::new(egui::RichText::new(if home_fav { "★" } else { "☆" }).small()).frame(false)).on_hover_text("Suivre cette équipe").clicked() {
                                    toggles.push(m.home.clone());
                                }
                                ui.label(egui::RichText::new(format!("{} - {}", m.home_score, m.away_score)).strong());
                                if ui.add(egui::Button::new(egui::RichText::new(if away_fav { "★" } else { "☆" }).small()).frame(false)).on_hover_text("Suivre cette équipe").clicked() {
                                    toggles.push(m.away.clone());
                                }
                                let acol = if away_fav { egui::Color32::from_rgb(250, 204, 21) } else { egui::Color32::from_rgb(226, 241, 255) };
                                ui.label(egui::RichText::new(truncate(&m.away, 16)).color(acol));
                                if show_crests {
                                    crest(ui, crest_cache, &format!("crest-a-{}", m.away), &m.away_logo_bytes, &m.away);
                                }
                                if !st.is_empty() {
                                    let live = st.contains('\'') || st.to_lowercase().contains("live");
                                    let color = if live { egui::Color32::from_rgb(74, 222, 128) } else { egui::Color32::from_rgb(170, 185, 200) };
                                    ui.label(egui::RichText::new(&st).small().color(color));
                                }
                            });
                        };
                        if card_style == "Cards" {
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 14))
                                .corner_radius(egui::CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(6, 4))
                                .show(ui, |ui| draw_row(ui, &mut toggles));
                        } else {
                            draw_row(ui, &mut toggles);
                        }
                    }
                });
        }
        for t in toggles {
            toggle_fav(&mut self.favorites, &t);
        }
        // Dialogue « Favorite teams » (Widget_Ctx_FootballFavorites).
        if self.show_favorites {
            let ctx = ui.ctx().clone();
            let mut open = true;
            let mut favs = self.favorites.clone();
            let mut teams: Vec<String> = Vec::new();
            for m in &self.matches {
                for t in [&m.home, &m.away] {
                    if !t.is_empty() && !teams.iter().any(|x| x.eq_ignore_ascii_case(t)) {
                        teams.push(t.clone());
                    }
                }
            }
            egui::Window::new("Favorite teams")
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .show(&ctx, |ui| {
                    ui.label("Click a team to follow / unfollow:");
                    if teams.is_empty() {
                        ui.label("Refresh matches first to list teams.");
                    }
                    ui.horizontal_wrapped(|ui| {
                        for t in &teams {
                            let fav = favs.iter().any(|f| f.eq_ignore_ascii_case(t));
                            let label = format!("{} {}", if fav { "★" } else { "☆" }, t);
                            if ui.selectable_label(fav, label).clicked() {
                                if let Some(pos) = favs.iter().position(|f| f.eq_ignore_ascii_case(t)) {
                                    favs.remove(pos);
                                } else {
                                    favs.push(t.clone());
                                }
                            }
                        }
                    });
                    if !favs.is_empty() {
                        ui.separator();
                        ui.label("Following:");
                        for f in favs.clone() {
                            ui.horizontal(|ui| {
                                ui.label(&f);
                                if ui.small_button("✕").clicked() {
                                    if let Some(pos) = favs.iter().position(|x| x.eq_ignore_ascii_case(&f)) {
                                        favs.remove(pos);
                                    }
                                }
                            });
                        }
                    }
                });
            self.favorites = favs;
            if !open {
                self.show_favorites = false;
            }
        }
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