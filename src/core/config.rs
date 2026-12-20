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
    #[serde(default = "dtrue2")]
    pub snap_enabled: bool,
    /// Afficher la poignée visuelle de redimensionnement (widgets, notes, coins
    /// des containers). La zone de resize reste active même masquée.
    #[serde(default = "dtrue2")]
    pub show_desktop_resize_handle: bool,
    /// Mode Performance : suspend l'overlay quand une app plein écran a le focus.
    #[serde(default)]
    pub pause_when_fullscreen: bool,
    /// Overlay : ouvrir les icônes du bureau en un seul clic (défaut double-clic).
    #[serde(default)]
    pub desktop_single_click: bool,
    /// Containers : lancer les raccourcis en un seul clic (conteneurs classiques,
    /// curtains et panneau Android Folder ; défaut double-clic, surcharge le
    /// réglage par container).
    #[serde(default)]
    pub containers_single_click: bool,
    #[serde(default = "d300u32")]
    pub private_box_auto_lock_seconds: u32,
    #[serde(default = "dtrue2")]
    pub auto_snapshot_enabled: bool,
    #[serde(default = "d10")]
    pub max_snapshots: usize,
    #[serde(default = "d08")]
    pub radio_volume: f32,
    // ---- Dynamic Island (partie 17) ----
    #[serde(default = "d_topcenter")]
    pub island_placement: String,
    #[serde(default)]
    pub island_offset_x: f32,
    #[serde(default)]
    pub island_offset_y: f32,
    #[serde(default = "d96")]
    pub island_opacity: f32,
    #[serde(default = "d28f")]
    pub island_corner_radius: f32,
    #[serde(default = "d_island_widgets")]
    pub island_widgets: Vec<String>,
    #[serde(default)]
    pub island_widget_heights: HashMap<String, f32>,
    #[serde(default)]
    pub island_pin_taskbar: bool,
    #[serde(default)]
    pub island_expand_up: bool,
    #[serde(default = "dtrue2")]
    pub island_expand_on_hover: bool,
    #[serde(default = "d_island_width")]
    pub island_width: f32,
    #[serde(default = "d_island_max_width")]
    pub island_max_width: f32,
    #[serde(default = "d_island_fade_ms")]
    pub island_fade_ms: u64,
    #[serde(default = "dtrue2")]
    pub island_bar_hide_fullscreen: bool,
    #[serde(default = "d_island_custom_left")]
    pub island_custom_left: f32,
    #[serde(default = "d_island_custom_top")]
    pub island_custom_top: f32,
    #[serde(default)]
    pub island_bar_left: Option<f32>,
    #[serde(default)]
    pub island_bar_top: Option<f32>,
    #[serde(default)]
    pub island_selected_index: usize,
    #[serde(default)]
    pub island_portals: HashMap<String, ContainerPortalSettings>,
    // ---- Dynamic Island : matériaux verre / animations ressort (inspiré Wacisland) ----
    #[serde(default = "d_island_material")]
    pub island_material: String,
    #[serde(default = "d_island_glass_bg")]
    pub island_glass_bg_opacity: f32,
    #[serde(default = "d_island_glass_spec")]
    pub island_glass_specular: f32,
    #[serde(default = "d_island_glass_refr")]
    pub island_glass_refraction: f32,
    #[serde(default = "d_island_glass_mag")]
    pub island_glass_magnify: f32,
    #[serde(default = "d_island_blur")]
    pub island_blur_strength: f32,
    #[serde(default = "d_island_spring_k")]
    pub island_spring_stiffness: f32,
    #[serde(default = "d_island_spring_b")]
    pub island_spring_bounce: u32,
    /// Migration unique : la build précédente avait enregistré Liquid Glass par
    /// défaut pour l'îlot ; on remet Solid une fois pour retrouver le thème
    /// AMOLED opaque d'origine. Ensuite le choix de l'utilisateur est respecté.
    #[serde(default)]
    pub island_glass_migrated: bool,
    // ---- Matériau / verre global (conteneurs, gadgets, dashboard, menus, barres) ----
    #[serde(default = "d_ui_material")]
    pub ui_material: String,
    #[serde(default = "d_island_glass_bg")]
    pub ui_glass_bg_opacity: f32,
    #[serde(default = "d_island_glass_spec")]
    pub ui_glass_specular: f32,
    #[serde(default = "d_island_glass_refr")]
    pub ui_glass_refraction: f32,
    #[serde(default = "d_island_glass_mag")]
    pub ui_glass_magnify: f32,
    #[serde(default = "d_island_blur")]
    pub ui_blur_strength: f32,
    /// Migration unique : la première build verre avait enregistré ui_material
    /// = Liquid Glass par défaut. On remet Solid une seule fois pour retrouver
    /// l'apparence d'origine ; ensuite le choix de l'utilisateur est respecté.
    #[serde(default)]
    pub ui_glass_migrated: bool,
    // ---- Now Playing (partie 18) ----
    #[serde(default = "d_np_layout")]
    pub nowplaying_layout: String,
    #[serde(default = "d_np_bg")]
    pub nowplaying_bg_color: String,
    #[serde(default = "d_np_fg")]
    pub nowplaying_text_color: String,
    #[serde(default = "d_np_accent")]
    pub nowplaying_accent_color: String,
    #[serde(default)]
    pub nowplaying_pinned_source: String,
    #[serde(default = "dtrue2")]
    pub nowplaying_show_seek_bar: bool,
    #[serde(default = "dtrue2")]
    pub nowplaying_show_controls: bool,
    #[serde(default = "dtrue2")]
    pub nowplaying_show_app_label: bool,
    #[serde(default = "dtrue2")]
    pub nowplaying_show_cover: bool,
    #[serde(default)]
    pub nowplaying_dark_mode: bool,
    #[serde(default = "d_np_buttons")]
    pub nowplaying_buttons_color: String,
    #[serde(default = "dtrue2")]
    pub nowplaying_bar_show_resize_handle: bool,
    #[serde(default)]
    pub nowplaying_bar_full_width: bool,
    #[serde(default = "dtrue2")]
    pub nowplaying_bar_hide_fullscreen: bool,
    // ---- Radio (menu contextuel .NET) ----
    #[serde(default = "dtrue2")]
    pub radio_show_in_nowplaying: bool,
    #[serde(default = "dtrue2")]
    pub radio_show_on_discord: bool,
    #[serde(default = "d_radio_art")]
    pub radio_artwork_source: String,
    #[serde(default = "d_np_accent")]
    pub radio_accent_color: String,
    // ---- Football (partie 22) ----
    #[serde(default)]
    pub football_favorite_leagues: Vec<String>,
    #[serde(default = "d_fb_refresh")]
    pub football_refresh_minutes: u32,
    #[serde(default = "dtrue2")]
    pub football_show_crests: bool,
    #[serde(default = "d_fb_card")]
    pub football_card_style: String,
    // ---- Dashboard / apparence (partie 23-24) ----
    #[serde(default)]
    pub language: String,
    #[serde(default = "d_gui_accent")]
    pub gui_accent: String,
    #[serde(default = "d_gui_bg")]
    pub gui_bg: String,
    #[serde(default = "d_gui_text")]
    pub gui_text: String,
}

fn d08() -> f32 { 0.8 }
fn d_topcenter() -> String { "TopCenter".to_string() }
fn d96() -> f32 { 96.0 }
fn d28f() -> f32 { 28.0 }
fn d_island_widgets() -> Vec<String> {
    ["NowPlaying", "Clock", "SystemMonitor", "Radio", "Football"].into_iter().map(|s| s.to_string()).collect()
}
fn d_island_width() -> f32 { 340.0 }
fn d_island_max_width() -> f32 { 460.0 }
fn d_island_fade_ms() -> u64 { 240 }
fn d_island_custom_left() -> f32 { 300.0 }
fn d_island_custom_top() -> f32 { 8.0 }
fn d_ui_material() -> String { "Solid".to_string() }
fn d_island_material() -> String { "Solid".to_string() }
fn d_island_glass_bg() -> f32 { 0.15 }
fn d_island_glass_spec() -> f32 { 0.70 }
fn d_island_glass_refr() -> f32 { 0.80 }
fn d_island_glass_mag() -> f32 { 1.12 }
fn d_island_blur() -> f32 { 4.0 }
fn d_island_spring_k() -> f32 { 290.0 }
fn d_island_spring_b() -> u32 { 34 }

/// Réglages du widget portail de conteneur dans la Dynamic Island (mêmes
/// options que ContainerPortalSettings du .NET : Grid/Compact/List/Details).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContainerPortalSettings {
    #[serde(default = "d_portal_style")]
    pub style: String,
    #[serde(default = "d_portal_icon")]
    pub icon_size: f32,
    #[serde(default)]
    pub columns: u32,
    #[serde(default = "d_portal_gap")]
    pub gap: f32,
    #[serde(default = "dtrue2")]
    pub show_labels: bool,
    #[serde(default)]
    pub bg_opacity: f32,
}
fn d_portal_style() -> String { "Grid".to_string() }
fn d_portal_icon() -> f32 { 36.0 }
fn d_portal_gap() -> f32 { 8.0 }
impl Default for ContainerPortalSettings {
    fn default() -> Self {
        ContainerPortalSettings {
            style: d_portal_style(),
            icon_size: d_portal_icon(),
            columns: 0,
            gap: d_portal_gap(),
            show_labels: true,
            bg_opacity: 0.0,
        }
    }
}
fn d_np_layout() -> String { "Classic".to_string() }
fn d_np_bg() -> String { "#101418".to_string() }
fn d_np_fg() -> String { "#FFFFFF".to_string() }
fn d_np_accent() -> String { "#7DD3FC".to_string() }
fn d_np_buttons() -> String { "#A0FFFFFF".to_string() }
fn d_radio_art() -> String { "favicon".to_string() }
fn d_fb_refresh() -> u32 { 10 }
fn d_fb_card() -> String { "Default".to_string() }
fn d_gui_accent() -> String { "#7DD3FC".to_string() }
fn d_gui_bg() -> String { "#11161B".to_string() }
fn d_gui_text() -> String { "#E2F1FF".to_string() }

fn dtrue2() -> bool { true }
fn d300u32() -> u32 { 300 }
fn d10() -> usize { 10 }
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
            island_open_delay_ms: 0,
            island_close_delay_ms: 700,
            island_expand_duration_ms: 180,
            plugins_enabled: HashMap::new(),
            football_favorites: Vec::new(),
            snap_enabled: true,
            show_desktop_resize_handle: true,
            pause_when_fullscreen: false,
            desktop_single_click: false,
            containers_single_click: false,
            private_box_auto_lock_seconds: 300,
            auto_snapshot_enabled: true,
            max_snapshots: 10,
            radio_volume: 0.8,
            island_placement: d_topcenter(),
            island_offset_x: 0.0,
            island_offset_y: 8.0,
            island_opacity: 100.0,
            island_corner_radius: 22.0,
            island_widgets: d_island_widgets(),
            island_widget_heights: HashMap::new(),
            island_pin_taskbar: false,
            island_expand_up: false,
            island_expand_on_hover: true,
            island_width: d_island_width(),
            island_max_width: d_island_max_width(),
            island_fade_ms: d_island_fade_ms(),
            island_bar_hide_fullscreen: true,
            island_custom_left: d_island_custom_left(),
            island_custom_top: d_island_custom_top(),
            island_bar_left: None,
            island_bar_top: None,
            island_selected_index: 0,
            island_portals: HashMap::new(),
            island_material: d_island_material(),
            island_glass_bg_opacity: d_island_glass_bg(),
            island_glass_specular: d_island_glass_spec(),
            island_glass_refraction: d_island_glass_refr(),
            island_glass_magnify: d_island_glass_mag(),
            island_blur_strength: d_island_blur(),
            island_spring_stiffness: d_island_spring_k(),
            island_spring_bounce: d_island_spring_b(),
            island_glass_migrated: false,
            ui_material: d_ui_material(),
            ui_glass_bg_opacity: d_island_glass_bg(),
            ui_glass_specular: d_island_glass_spec(),
            ui_glass_refraction: d_island_glass_refr(),
            ui_glass_magnify: d_island_glass_mag(),
            ui_blur_strength: d_island_blur(),
            ui_glass_migrated: false,
            nowplaying_layout: d_np_layout(),
            nowplaying_bg_color: d_np_bg(),
            nowplaying_text_color: d_np_fg(),
            nowplaying_accent_color: d_np_accent(),
            nowplaying_pinned_source: String::new(),
            nowplaying_show_seek_bar: true,
            nowplaying_show_controls: true,
            nowplaying_show_app_label: true,
            nowplaying_show_cover: true,
            nowplaying_dark_mode: false,
            nowplaying_buttons_color: d_np_buttons(),
            nowplaying_bar_show_resize_handle: true,
            nowplaying_bar_full_width: false,
            nowplaying_bar_hide_fullscreen: true,
            radio_show_in_nowplaying: true,
            radio_show_on_discord: true,
            radio_artwork_source: d_radio_art(),
            radio_accent_color: d_np_accent(),
            football_favorite_leagues: Vec::new(),
            football_refresh_minutes: 10,
            football_show_crests: true,
            football_card_style: d_fb_card(),
            language: String::new(),
            gui_accent: d_gui_accent(),
            gui_bg: d_gui_bg(),
            gui_text: d_gui_text(),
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
    #[serde(default)]
    pub buttons_enabled: bool,
    #[serde(default)]
    pub button1_label: String,
    #[serde(default)]
    pub button1_url: String,
    #[serde(default)]
    pub button2_label: String,
    #[serde(default)]
    pub button2_url: String,
    #[serde(default = "dtrue2")]
    pub show_elapsed: bool,
    #[serde(default = "dtrue2")]
    pub show_app: bool,
}

impl Default for DiscordSettings {
    fn default() -> Self {
        DiscordSettings {
            enabled: true,
            client_id: "1545537283749318669".to_string(),
            private_mode: false,
            show_when_idle: false,
            show_when_paused: true,
            buttons_enabled: false,
            button1_label: String::new(),
            button1_url: String::new(),
            button2_label: String::new(),
            button2_url: String::new(),
            show_elapsed: true,
            show_app: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub name: String,
    #[serde(default)]
    pub created_at: String,
    pub containers: Vec<Container>,
    pub gadgets: Vec<GadgetInstance>,
    /// "Manual" ou "Auto" (snapshot pris sur changement de résolution).
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub theme_name: String,
    /// 0.0 = ancien snapshot sans opacité globale enregistrée.
    #[serde(default)]
    pub global_opacity: f32,
    /// Dimensions de l'écran au moment du snapshot (pour l'aperçu miniature).
    #[serde(default = "d_snap_w")]
    pub screen_w: f32,
    #[serde(default = "d_snap_h")]
    pub screen_h: f32,
}
fn d_snap_w() -> f32 { 1920.0 }
fn d_snap_h() -> f32 { 1080.0 }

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
    /// Positions des icônes du bureau non assignées (chemin -> [x, y]).
    #[serde(default)]
    pub desktop_icon_positions: HashMap<String, [f32; 2]>,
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
            desktop_icon_positions: HashMap::new(),
        }
    }
}

impl AppConfig {
    pub fn default_config() -> Self {
        let mut c = Container::default();
        c.name = "Welcome".to_string();
        c.x = 80.0;
        c.y = 80.0;
        AppConfig {
            containers: vec![c],
            gadgets: vec![
                GadgetInstance::new(crate::core::container::GadgetKind::Clock, "Clock", 520.0, 80.0),
                GadgetInstance::new(crate::core::container::GadgetKind::Sysmon, "System Monitor", 520.0, 180.0),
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

    /// Dossier des sauvegardes automatiques, à côté de la config courante.
    pub fn backups_dir(config_path: &std::path::Path) -> PathBuf {
        config_path
            .parent()
            .map(|p| p.join("backups"))
            .unwrap_or_else(|| PathBuf::from("backups"))
    }

    /// Copie tous les `*.json` du dossier de config dans `backups/` et ne garde
    /// que les `keep` fichiers les plus récents (auto-backup toutes les 5 min).
    pub fn backup_configs(config_path: &std::path::Path, keep: usize) -> Result<usize, String> {
        let Some(dir) = config_path.parent() else {
            return Ok(0);
        };
        let backups = Self::backups_dir(config_path);
        std::fs::create_dir_all(&backups).map_err(|e| e.to_string())?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut copied = 0usize;
        if let Ok(rd) = std::fs::read_dir(dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                let is_json = p
                    .extension()
                    .map(|e| e.eq_ignore_ascii_case("json"))
                    .unwrap_or(false);
                if !is_json || !p.is_file() {
                    continue;
                }
                let stem = p
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "config".to_string());
                let dest = backups.join(format!("{}_{}.json", stem, stamp));
                if std::fs::copy(&p, &dest).is_ok() {
                    copied += 1;
                }
            }
        }
        // Purge : plus anciens fichiers supprimés au-delà de `keep`.
        let mut files: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&backups) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_file() {
                    let t = entry
                        .metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                    files.push((t, p));
                }
            }
        }
        files.sort_by_key(|(t, _)| *t);
        let keep = keep.max(1);
        if files.len() > keep {
            let remove = files.len() - keep;
            for (_, p) in files.into_iter().take(remove) {
                let _ = std::fs::remove_file(p);
            }
        }
        Ok(copied)
    }

    /// Exporte la config au format Rust (JSON indenté) vers un fichier choisi.
    pub fn export_to(&self, path: &std::path::Path) -> Result<(), String> {
        self.save(path)
    }

    /// Importe une config Rust exportée. Retourne un avertissement si la version
    /// du fichier est plus récente que celle du binaire.
    pub fn import_from(path: &std::path::Path) -> Result<(Self, Option<String>), String> {
        let cfg = Self::load(path)?;
        let warn = if cfg.version > 1 {
            Some(format!(
                "Warning: this config was created by a newer version (v{}, app supports v1). Unsupported settings may be ignored.",
                cfg.version
            ))
        } else {
            None
        };
        Ok((cfg, warn))
    }
}