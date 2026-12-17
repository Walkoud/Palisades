use crate::core::container::{Container, GadgetInstance};
use crate::gadgets::radio::Station;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "dtrue2")]
    pub island_enabled: bool,
    #[serde(default)]
    pub theme_name: String,
    #[serde(default)]
    pub autostart: bool,
    #[serde(default = "deng1")]
    pub football_league: String,
    #[serde(default = "d100f")]
    pub global_opacity: f32,
    #[serde(default)]
    pub radio_favorites: Vec<Station>,
    #[serde(default)]
    pub now_playing_bar: bool,
    #[serde(default = "disland")]
    pub island_theme: String,
    #[serde(default = "d250")]
    pub island_open_delay_ms: u64,
    #[serde(default = "d700")]
    pub island_close_delay_ms: u64,
    #[serde(default = "d380")]
    pub island_expand_duration_ms: u64,
    #[serde(default)]
    pub plugins_enabled: HashMap<String, bool>,
    #[serde(default)]
    pub football_favorites: Vec<String>,
}

fn dtrue2() -> bool { true }
fn deng1() -> String { "eng.1".to_string() }
fn d100f() -> f32 { 100.0 }
fn disland() -> String { "AMOLED".to_string() }
fn d250() -> u64 { 250 }
fn d700() -> u64 { 700 }
fn d380() -> u64 { 380 }

impl Default for Settings {
    fn default() -> Self {
        Settings {
            island_enabled: true,
            theme_name: String::new(),
            autostart: false,
            football_league: deng1(),
            global_opacity: 100.0,
            radio_favorites: Vec::new(),
            now_playing_bar: false,
            island_theme: disland(),
            island_open_delay_ms: 250,
            island_close_delay_ms: 700,
            island_expand_duration_ms: 380,
            plugins_enabled: HashMap::new(),
            football_favorites: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DiscordSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub private_mode: bool,
    #[serde(default)]
    pub show_when_idle: bool,
    #[serde(default = "dtrue2")]
    pub show_when_paused: bool,
}

impl Default for DiscordSettings {
    fn default() -> Self {
        DiscordSettings {
            enabled: true,
            client_id: "1545537283749318669".to_string(),
            private_mode: false,
            show_when_idle: false,
            show_when_paused: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub name: String,
    pub created_at: String,
    pub containers: Vec<Container>,
    pub gadgets: Vec<GadgetInstance>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "dver")]
    pub version: u32,
    #[serde(default)]
    pub containers: Vec<Container>,
    #[serde(default)]
    pub gadgets: Vec<GadgetInstance>,
    #[serde(default)]
    pub snapshots: Vec<Snapshot>,
    #[serde(default)]
    pub discord: DiscordSettings,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub defaults: Container,
}

fn dver() -> u32 { 1 }

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            version: 1,
            containers: Vec::new(),
            gadgets: Vec::new(),
            snapshots: Vec::new(),
            discord: DiscordSettings::default(),
            settings: Settings::default(),
            defaults: Container::default(),
        }
    }
}

impl AppConfig {
    pub fn default_config() -> Self {
        let mut c = Container::default();
        c.name = "Bienvenue".to_string();
        c.x = 80.0;
        c.y = 80.0;
        AppConfig {
            containers: vec![c],
            gadgets: vec![
                GadgetInstance::new(crate::core::container::GadgetKind::Clock, "Horloge", 520.0, 80.0),
                GadgetInstance::new(crate::core::container::GadgetKind::Sysmon, "Système", 520.0, 180.0),
            ],
            ..Default::default()
        }
    }

    pub fn config_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let mut p = PathBuf::from(appdata);
            p.push("Palisades");
            p.push("config.json");
            p
        } else {
            PathBuf::from("palisades_config_rust.json")
        }
    }

    pub fn load(path: &std::path::Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&text).map_err(|e| e.to_string())
    }

    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }
}