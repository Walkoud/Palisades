use crate::core::container::{Container, GadgetInstance};
use crate::gadgets::radio::Station;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Plugin keys for the built-in non-gadget plugins (disabled by default).
pub const PLUGIN_ISLAND: &str = "Island";
pub const PLUGIN_MACRO: &str = "Macro";
pub const PLUGIN_AMBIENT: &str = "Ambient";

/// Action declenchee par un raccourci du plugin Macro.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MacroEntry {
    #[serde(default)]
    pub name: String,
    /// Combinaison enregistree, ex. "Ctrl+Alt+K" (ou une touche seule F9).
    #[serde(default)]
    pub hotkey: String,
    /// `app`, `shortcut`, `folder`, `url` ou `command`.
    #[serde(default = "d_macro_action")]
    pub action: String,
    /// Chemin, URL ou commande a lancer.
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub run_as_admin: bool,
    /// `cmd` ou `powershell` pour l'action `command`.
    #[serde(default = "d_macro_shell")]
    pub shell: String,
    #[serde(default = "dtrue2")]
    pub enabled: bool,
}

fn d_macro_action() -> String {
    "app".to_string()
}
fn d_macro_shell() -> String {
    "cmd".to_string()
}
impl Default for MacroEntry {
    fn default() -> Self {
        MacroEntry {
            name: String::new(),
            hotkey: String::new(),
            action: d_macro_action(),
            target: String::new(),
            run_as_admin: false,
            shell: d_macro_shell(),
            enabled: true,
        }
    }
}

/// Texte libre affiche par-dessus la scene ambiante (plugin Ambient).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AmbientText {
    #[serde(default)]
    pub text: String,
    /// Position en pourcentage de l'ecran (0..100).
    #[serde(default = "d_amb_x")]
    pub x: f32,
    #[serde(default = "d_amb_y")]
    pub y: f32,
    #[serde(default = "d_amb_size")]
    pub size: f32,
    #[serde(default = "d_amb_color")]
    pub color: String,
    /// `proportional`, `semibold`, `light` ou `monospace`.
    #[serde(default = "d_amb_font")]
    pub font: String,
    #[serde(default = "d_amb_opacity")]
    pub opacity: f32,
    #[serde(default = "dtrue2")]
    pub shadow: bool,
    #[serde(default)]
    pub uppercase: bool,
}

fn d_amb_x() -> f32 { 8.0 }
fn d_amb_y() -> f32 { 10.0 }
fn d_amb_size() -> f32 { 42.0 }
fn d_amb_color() -> String { "#F8FAFC".to_string() }
fn d_amb_font() -> String { "semibold".to_string() }
fn d_amb_opacity() -> f32 { 92.0 }
impl Default for AmbientText {
    fn default() -> Self {
        AmbientText {
            text: "Ambient".to_string(),
            x: d_amb_x(),
            y: d_amb_y(),
            size: d_amb_size(),
            color: d_amb_color(),
            font: d_amb_font(),
            opacity: d_amb_opacity(),
            shadow: true,
            uppercase: false,
        }
    }
}

/// Scene ambiante personnalisee : base sur une scene existante avec ses
/// propres couleurs et reglages, pour avoir par ex. deux fois la meme scene
/// avec des couleurs differentes.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CustomAmbientScene {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Cle de scene de base (`rain`, `aurora`, `thunderstorm2`...).
    #[serde(default = "d_amb_scene")]
    pub base: String,
    #[serde(default = "d_amb_bg")]
    pub backdrop_color: String,
    #[serde(default = "d_amb_opacity")]
    pub backdrop_opacity: f32,
    #[serde(default = "d_amb_intensity")]
    pub intensity: f32,
    #[serde(default = "d_amb_speed")]
    pub speed: f32,
    #[serde(default)]
    pub wind: f32,
    #[serde(default = "d_amb_tint")]
    pub tint_color: String,
    #[serde(default = "d_amb_secondary")]
    pub secondary_color: String,
    #[serde(default = "dtrue2")]
    pub show_clouds: bool,
    #[serde(default = "dtrue2")]
    pub show_stars: bool,
    #[serde(default)]
    pub transparent_bg: bool,
    #[serde(default = "d_amb_ribbons")]
    pub aurora_ribbons: f32,
    #[serde(default = "d_amb_vignette")]
    pub vignette: f32,
    #[serde(default)]
    pub fx_x: f32,
    #[serde(default)]
    pub fx_y: f32,
    #[serde(default = "d_amb_fx_w")]
    pub fx_w: f32,
    #[serde(default = "d_amb_fx_h")]
    pub fx_h: f32,
}

impl Default for CustomAmbientScene {
    fn default() -> Self {
        CustomAmbientScene {
            id: String::new(),
            name: "Custom".to_string(),
            base: d_amb_scene(),
            backdrop_color: d_amb_bg(),
            backdrop_opacity: d_amb_opacity(),
            intensity: d_amb_intensity(),
            speed: d_amb_speed(),
            wind: 0.0,
            tint_color: d_amb_tint(),
            secondary_color: d_amb_secondary(),
            show_clouds: true,
            show_stars: true,
            transparent_bg: false,
            aurora_ribbons: d_amb_ribbons(),
            vignette: d_amb_vignette(),
            fx_x: 0.0,
            fx_y: 0.0,
            fx_w: d_amb_fx_w(),
            fx_h: d_amb_fx_h(),
        }
    }
}

impl CustomAmbientScene {
    /// Capture les reglages globaux actuels dans une nouvelle scene custom.
    pub fn from_settings(s: &Settings, id: impl Into<String>, name: impl Into<String>) -> Self {
        CustomAmbientScene {
            id: id.into(),
            name: name.into(),
            base: crate::window::ambient::scene_key(&s.ambient_scene).to_string(),
            backdrop_color: s.ambient_backdrop_color.clone(),
            backdrop_opacity: s.ambient_backdrop_opacity,
            intensity: s.ambient_intensity,
            speed: s.ambient_speed,
            wind: s.ambient_wind,
            tint_color: s.ambient_tint_color.clone(),
            secondary_color: s.ambient_secondary_color.clone(),
            show_clouds: s.ambient_show_clouds,
            show_stars: s.ambient_show_stars,
            transparent_bg: s.ambient_transparent_bg,
            aurora_ribbons: s.ambient_aurora_ribbons,
            vignette: s.ambient_vignette,
            fx_x: s.ambient_fx_x,
            fx_y: s.ambient_fx_y,
            fx_w: s.ambient_fx_w,
            fx_h: s.ambient_fx_h,
        }
    }
}

/// Entree de la planification Ambient : a `time` (HH:MM), afficher la scene
/// `scene` (`none` pour masquer, `custom:<id>` pour une scene custom).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AmbientScheduleEntry {
    #[serde(default = "d_amb_sched_start")]
    pub time: String,
    #[serde(default = "d_sched_scene")]
    pub scene: String,
}

fn d_sched_scene() -> String {
    "none".to_string()
}

impl Default for AmbientScheduleEntry {
    fn default() -> Self {
        AmbientScheduleEntry {
            time: d_amb_sched_start(),
            scene: d_sched_scene(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub island_enabled: bool,
    #[serde(default)]
    pub theme_name: String,
    /// Theme de couleur global des raccourcis (vide = defaut, "violet", ...,
    /// "custom").
    #[serde(default)]
    pub shortcut_theme: String,
    /// Couleur personnalisee du theme de raccourcis (hex "#RRGGBB").
    #[serde(default)]
    pub shortcut_color: String,
    /// Decalage de teinte en degres (-180..180).
    #[serde(default)]
    pub shortcut_hue: f32,
    /// Ajustement de saturation en points de pourcentage (-100..100).
    #[serde(default)]
    pub shortcut_saturation: f32,
    /// Ajustement de luminosite en points de pourcentage (-100..100).
    #[serde(default)]
    pub shortcut_brightness: f32,
    /// Desactiver toutes les animations/transitions (PC lents).
    #[serde(default)]
    pub disable_animations: bool,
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
    /// Délai (secondes) de plein écran continu avant la pause auto (défaut 5 s ;
    /// annulé si le focus revient avant la fin du délai).
    #[serde(default = "d_pause_fs_delay")]
    pub pause_fullscreen_delay_secs: f32,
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
    /// Deverrouiller le Private Box des que le bon mot de passe est tape.
    #[serde(default = "dtrue2")]
    pub private_box_auto_unlock: bool,
    #[serde(default = "dtrue2")]
    pub auto_snapshot_enabled: bool,
    /// Migration unique : ajoute le bouton GitHub par défaut au Rich Presence
    /// Discord des configs existantes qui n'avaient aucun bouton.
    #[serde(default)]
    pub discord_default_button_seeded: bool,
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
    /// Réglages des widgets de l'îlot qui n'ont pas de gadget équivalent sur le
    /// bureau (équivalent GadgetTypeDefaults du .NET : CustomData par type).
    #[serde(default)]
    pub island_widget_custom: HashMap<String, serde_json::Value>,
    /// Migration unique des réglages Dynamic Island + defaults de widgets depuis
    /// les fichiers JSON de l'ancien .NET (%LOCALAPPDATA%\Palisades).
    #[serde(default)]
    pub legacy_island_imported: bool,
    // ---- Dynamic Island : animation ressort ----
    #[serde(default = "d_island_spring_k")]
    pub island_spring_stiffness: f32,
    #[serde(default = "d_island_spring_b")]
    pub island_spring_bounce: u32,
    // ---- Now Playing (partie 18) ----
    #[serde(default = "d_np_layout")]
    pub nowplaying_layout: String,
    #[serde(default = "d_np_style")]
    pub nowplaying_style: String,
    #[serde(default = "dtrue2")]
    pub nowplaying_neutral_colors: bool,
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
    #[serde(default = "d_np_bar_full_width")]
    pub nowplaying_bar_full_width: bool,
    #[serde(default = "d_np_bar_width")]
    pub nowplaying_bar_width: f32,
    /// 0 = hauteur de la barre des tâches ; sinon hauteur personnalisée (32..140).
    #[serde(default)]
    pub nowplaying_bar_height: f32,
    /// Largeur libre / position horizontale dans la barre des tâches (None = centrée).
    #[serde(default)]
    pub nowplaying_bar_pos_x: Option<f32>,
    #[serde(default = "d_np_bar_radius")]
    pub nowplaying_bar_corner_radius: f32,
    /// Échelle du contenu de la barre Now Playing (0.7..=1.5), indépendante de sa hauteur.
    #[serde(default = "d_np_bar_scale")]
    pub nowplaying_bar_scale: f32,
    #[serde(default = "dtrue2")]
    pub nowplaying_bar_hide_fullscreen: bool,
    /// Personnalisation complète de la barre Now Playing (mêmes clés que le
    /// `custom` du widget bureau) ; vide = réglages globaux nowplaying_*.
    #[serde(default)]
    pub nowplaying_bar_custom: serde_json::Value,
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
    /// Migration unique : purge des ligues suivies importées à tort depuis
    /// l'ancien `gadget_type_defaults.json` (champ `Leagues` = abonnements).
    #[serde(default)]
    pub football_type_leagues_cleaned: bool,
    // ---- Dashboard / apparence (partie 23-24) ----
    #[serde(default)]
    pub language: String,
    #[serde(default = "d_gui_accent")]
    pub gui_accent: String,
    #[serde(default = "d_gui_bg")]
    pub gui_bg: String,
    #[serde(default = "d_gui_text")]
    pub gui_text: String,
    // ---- Plugin Ambient Scene ----
    #[serde(default)]
    pub desk_origin_x: f32,
    #[serde(default)]
    pub desk_origin_y: f32,
    #[serde(default = "d_amb_scene")]
    pub ambient_scene: String,
    /// Scene visible (coupe uniquement le rendu, le plugin reste actif et sa
    /// page accessible). Le plugin lui-meme se coupe dans Plugins Manager.
    #[serde(default = "dtrue2")]
    pub ambient_scene_enabled: bool,
    /// `overlay` (couche bureau, derriere les icones/containers) ou `screen` (fenetre plein ecran).
    #[serde(default = "d_amb_target")]
    pub ambient_target: String,
    /// Index du moniteur cible en mode `screen`.
    #[serde(default)]
    pub ambient_monitor: usize,
    #[serde(default = "d_amb_bg")]
    pub ambient_backdrop_color: String,
    #[serde(default = "d_amb_opacity")]
    pub ambient_backdrop_opacity: f32,
    #[serde(default = "d_amb_intensity")]
    pub ambient_intensity: f32,
    #[serde(default = "d_amb_speed")]
    pub ambient_speed: f32,
    #[serde(default)]
    pub ambient_wind: f32,
    #[serde(default = "d_amb_tint")]
    pub ambient_tint_color: String,
    /// Couleur secondaire des scenes (deuxieme voile d'aurore, nebuleuse...).
    #[serde(default = "d_amb_secondary")]
    pub ambient_secondary_color: String,
    /// Afficher les bancs de nuages (pluie, orage, brouillard).
    #[serde(default = "dtrue2")]
    pub ambient_show_clouds: bool,
    /// Afficher les etoiles (aurore, champ d'etoiles).
    #[serde(default = "dtrue2")]
    pub ambient_show_stars: bool,
    /// Fond transparent : laisse le fond d'ecran Windows visible sous la
    /// pluie/les effets (cible Overlay).
    #[serde(default)]
    pub ambient_transparent_bg: bool,
    /// Nombre de rideaux d'aurore (1..5).
    #[serde(default = "d_amb_ribbons")]
    pub ambient_aurora_ribbons: f32,
    /// Cadence de rafraichissement de la scene (10..60 images/s).
    #[serde(default = "d_amb_fps")]
    pub ambient_fps: f32,
    #[serde(default = "d_amb_vignette")]
    pub ambient_vignette: f32,
    #[serde(default)]
    pub ambient_fx_x: f32,
    #[serde(default)]
    pub ambient_fx_y: f32,
    #[serde(default = "d_amb_fx_w")]
    pub ambient_fx_w: f32,
    #[serde(default = "d_amb_fx_h")]
    pub ambient_fx_h: f32,
    #[serde(default = "dtrue2")]
    pub ambient_media_enabled: bool,
    #[serde(default = "d_amb_media_x")]
    pub ambient_media_x: f32,
    #[serde(default = "d_amb_media_y")]
    pub ambient_media_y: f32,
    #[serde(default = "d_amb_media_w")]
    pub ambient_media_width: f32,
    #[serde(default = "d_amb_media_opacity")]
    pub ambient_media_opacity: f32,
    #[serde(default = "dtrue2")]
    pub ambient_media_controls: bool,
    #[serde(default = "dtrue2")]
    pub ambient_media_seek: bool,
    #[serde(default = "d_amb_texts")]
    pub ambient_texts: Vec<AmbientText>,
    // ---- Planification de la scene Ambient ----
    /// Active le planning horaire par creneaux (liste ci-dessous).
    #[serde(default)]
    pub ambient_schedule_enabled: bool,
    /// Ancien format 0.3.20 (plage debut/fin), migre vers `ambient_schedule`.
    #[serde(default = "d_amb_sched_start")]
    pub ambient_schedule_start: String,
    #[serde(default = "d_amb_sched_end")]
    pub ambient_schedule_end: String,
    /// Creneaux horaires : a chaque heure, la scene a afficher (ou `none`).
    #[serde(default)]
    pub ambient_schedule: Vec<AmbientScheduleEntry>,
    /// Duree du fondu entre deux scenes (ou vers/depuis None), en secondes.
    #[serde(default = "d_amb_fade")]
    pub ambient_fade_seconds: f32,
    /// Scenes ambiantes personnalisees (base + reglages propres).
    #[serde(default)]
    pub ambient_custom_scenes: Vec<CustomAmbientScene>,
    // ---- Bureau : masquer conteneurs/raccourcis + bouton de bascule ----
    #[serde(default)]
    pub desktop_overlay_hidden: bool,
    /// Quand les elements du bureau sont masques, masquer aussi les widgets
    /// (gadgets, Dynamic Island, barre Now Playing, favoris Football).
    #[serde(default)]
    pub desktop_hide_widgets: bool,
    #[serde(default = "d_desk_toggle_button")]
    pub desktop_toggle_button: String,
    // ---- Macros : notifications et son au declenchement ----
    #[serde(default = "dtrue2")]
    pub macro_notifications: bool,
    #[serde(default = "dtrue2")]
    pub macro_sound: bool,
}

fn d_amb_sched_start() -> String {
    "20:00".to_string()
}
fn d_amb_sched_end() -> String {
    "07:00".to_string()
}
fn d_amb_fade() -> f32 {
    1.5
}

impl Settings {
    /// Convertit l'ancien format debut/fin (0.3.20) en creneaux horaires et
    /// borne les FPS Ambient (les anciennes sauvegardes a 240 surchargent le GPU).
    pub fn migrate_ambient_schedule(&mut self) {
        self.ambient_fps = self
            .ambient_fps
            .clamp(10.0, crate::window::ambient::MAX_AMBIENT_FPS);
        if self.ambient_schedule.is_empty()
            && self.ambient_schedule_enabled
            && crate::window::ambient::parse_hhmm(&self.ambient_schedule_start).is_some()
            && crate::window::ambient::parse_hhmm(&self.ambient_schedule_end).is_some()
        {
            self.ambient_schedule.push(AmbientScheduleEntry {
                time: self.ambient_schedule_start.clone(),
                scene: self.ambient_scene.clone(),
            });
            self.ambient_schedule.push(AmbientScheduleEntry {
                time: self.ambient_schedule_end.clone(),
                scene: "none".to_string(),
            });
        }
    }
    /// Prochain identifiant libre de scene custom (`custom-1`, `custom-2`...).
    pub fn next_custom_scene_id(&self) -> String {
        let mut n = self.ambient_custom_scenes.len() + 1;
        loop {
            let id = format!("custom-{}", n);
            if !self.ambient_custom_scenes.iter().any(|c| c.id == id) {
                return id;
            }
            n += 1;
        }
    }
}
fn d_desk_toggle_button() -> String {
    "Left".to_string()
}

/// Normalise la cle du bouton souris qui bascule l'affichage bureau
/// (double-clic sur l'overlay vide).
pub fn desktop_toggle_button_key(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "middle" | "wheel" | "wheelclick" | "mouse3" | "mmb" => "Middle",
        "mouse4" | "xbutton1" | "x1" | "back" => "Mouse4",
        "mouse5" | "xbutton2" | "x2" | "forward" => "Mouse5",
        "wheelup" | "scrollup" => "WheelUp",
        "wheeldown" | "scrolldown" => "WheelDown",
        _ => "Left",
    }
}

fn d_amb_scene() -> String { "aurora".to_string() }
fn d_amb_target() -> String { "overlay".to_string() }
fn d_amb_bg() -> String { "#050914".to_string() }
fn d_amb_intensity() -> f32 { 65.0 }
fn d_amb_speed() -> f32 { 100.0 }
fn d_amb_tint() -> String { "#93C5FD".to_string() }
fn d_amb_secondary() -> String { "#8B5CF6".to_string() }
fn d_amb_ribbons() -> f32 { 3.0 }
fn d_amb_fps() -> f32 { 30.0 }
fn d_amb_vignette() -> f32 { 35.0 }
fn d_amb_fx_w() -> f32 { 100.0 }
fn d_amb_fx_h() -> f32 { 100.0 }
fn d_amb_media_x() -> f32 { 6.0 }
fn d_amb_media_y() -> f32 { 82.0 }
fn d_amb_media_w() -> f32 { 420.0 }
fn d_amb_media_opacity() -> f32 { 88.0 }
fn d_amb_texts() -> Vec<AmbientText> {
    vec![AmbientText {
        text: "Palisades".to_string(),
        x: 6.0,
        y: 8.0,
        size: 52.0,
        color: "#F8FAFC".to_string(),
        font: "semibold".to_string(),
        opacity: 90.0,
        shadow: true,
        uppercase: true,
    }]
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
fn d_np_bar_full_width() -> bool { false }
fn d_np_bar_width() -> f32 { 580.0 }
fn d_np_bar_radius() -> f32 { 20.0 }
fn d_np_bar_scale() -> f32 { 1.0 }
fn d_pause_fs_delay() -> f32 { 5.0 }
fn d_np_style() -> String { "Glass".to_string() }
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

impl Settings {
    /// Etat d'un plugin : les gadgets integres sont actifs par defaut,
    /// Dynamic Island et Macro sont des plugins desactives par defaut.
    pub fn plugin_enabled(&self, key: &str) -> bool {
        match key {
            PLUGIN_ISLAND | PLUGIN_MACRO | PLUGIN_AMBIENT => {
                self.plugins_enabled.get(key).copied().unwrap_or(false)
            }
            _ => self.plugins_enabled.get(key).copied().unwrap_or(true),
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            island_enabled: false,
            theme_name: String::new(),
            shortcut_theme: String::new(),
            shortcut_color: String::new(),
            shortcut_hue: 0.0,
            shortcut_saturation: 0.0,
            shortcut_brightness: 0.0,
            disable_animations: false,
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
            pause_fullscreen_delay_secs: d_pause_fs_delay(),
            desktop_single_click: false,
            containers_single_click: false,
            private_box_auto_lock_seconds: 300,
            private_box_auto_unlock: true,
            auto_snapshot_enabled: true,
            discord_default_button_seeded: false,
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
            island_widget_custom: HashMap::new(),
            legacy_island_imported: false,
            island_spring_stiffness: d_island_spring_k(),
            island_spring_bounce: d_island_spring_b(),
            nowplaying_layout: d_np_layout(),
            nowplaying_style: d_np_style(),
            nowplaying_neutral_colors: true,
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
            nowplaying_bar_width: d_np_bar_width(),
            nowplaying_bar_height: 0.0,
            nowplaying_bar_pos_x: None,
            nowplaying_bar_corner_radius: d_np_bar_radius(),
            nowplaying_bar_scale: d_np_bar_scale(),
            nowplaying_bar_hide_fullscreen: true,
            nowplaying_bar_custom: serde_json::Value::Null,
            radio_show_in_nowplaying: true,
            radio_show_on_discord: true,
            radio_artwork_source: d_radio_art(),
            radio_accent_color: d_np_accent(),
            football_favorite_leagues: Vec::new(),
            football_refresh_minutes: 10,
            football_show_crests: true,
            football_card_style: d_fb_card(),
            football_type_leagues_cleaned: false,
            language: String::new(),
            gui_accent: d_gui_accent(),
            gui_bg: d_gui_bg(),
            gui_text: d_gui_text(),
            desk_origin_x: 0.0,
            desk_origin_y: 0.0,
            ambient_scene: d_amb_scene(),
            ambient_scene_enabled: true,
            ambient_target: d_amb_target(),
            ambient_monitor: 0,
            ambient_backdrop_color: d_amb_bg(),
            ambient_backdrop_opacity: d_amb_opacity(),
            ambient_intensity: d_amb_intensity(),
            ambient_speed: d_amb_speed(),
            ambient_wind: 0.0,
            ambient_tint_color: d_amb_tint(),
            ambient_secondary_color: d_amb_secondary(),
            ambient_show_clouds: true,
            ambient_show_stars: true,
            ambient_transparent_bg: false,
            ambient_aurora_ribbons: d_amb_ribbons(),
            ambient_fps: d_amb_fps(),
            ambient_vignette: d_amb_vignette(),
            ambient_fx_x: 0.0,
            ambient_fx_y: 0.0,
            ambient_fx_w: d_amb_fx_w(),
            ambient_fx_h: d_amb_fx_h(),
            ambient_media_enabled: true,
            ambient_media_x: d_amb_media_x(),
            ambient_media_y: d_amb_media_y(),
            ambient_media_width: d_amb_media_w(),
            ambient_media_opacity: d_amb_media_opacity(),
            ambient_media_controls: true,
            ambient_media_seek: true,
            ambient_texts: d_amb_texts(),
            ambient_schedule_enabled: false,
            ambient_schedule_start: d_amb_sched_start(),
            ambient_schedule_end: d_amb_sched_end(),
            ambient_schedule: Vec::new(),
            ambient_fade_seconds: d_amb_fade(),
            ambient_custom_scenes: Vec::new(),
            desktop_overlay_hidden: false,
            desktop_hide_widgets: false,
            desktop_toggle_button: d_desk_toggle_button(),
            macro_notifications: true,
            macro_sound: true,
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
    #[serde(default = "dtrue2")]
    pub show_cover: bool,
    /// Filtrage des sources : "all", "blacklist" ou "whitelist".
    #[serde(default = "d_all_sources")]
    pub source_filter_mode: String,
    #[serde(default)]
    pub source_blacklist: Vec<String>,
    #[serde(default)]
    pub source_whitelist: Vec<String>,
}

fn d_all_sources() -> String {
    "all".to_string()
}

impl DiscordSettings {
    /// Vrai si la source (AUMID brut ou nom court) doit etre masquee de la
    /// presence Discord selon le mode blacklist/whitelist configure.
    pub fn source_blocked(&self, app_raw: &str, app_short: &str) -> bool {
        let mode = self.source_filter_mode.trim().to_ascii_lowercase();
        let (list, blacklist) = match mode.as_str() {
            "blacklist" => (&self.source_blacklist, true),
            "whitelist" => (&self.source_whitelist, false),
            _ => return false,
        };
        let rules: Vec<String> = list
            .iter()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        if rules.is_empty() {
            return false;
        }
        let raw = app_raw.to_lowercase();
        let short = app_short.to_lowercase();
        let hit = rules
            .iter()
            .any(|r| raw.contains(r.as_str()) || short.contains(r.as_str()));
        if blacklist { hit } else { !hit }
    }
}

impl Default for DiscordSettings {
    fn default() -> Self {
        DiscordSettings {
            enabled: true,
            client_id: "1545537283749318669".to_string(),
            private_mode: false,
            show_when_idle: false,
            show_when_paused: true,
            buttons_enabled: true,
            button1_label: "GitHub".to_string(),
            button1_url: "https://github.com/Walkoud/Palisades".to_string(),
            button2_label: String::new(),
            button2_url: String::new(),
            show_elapsed: true,
            show_app: true,
            show_cover: true,
            source_filter_mode: d_all_sources(),
            source_blacklist: Vec::new(),
            source_whitelist: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    /// Identifiant stable (nom du PNG de capture dans snapshots/).
    #[serde(default = "crate::core::container::new_id")]
    pub id: String,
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
    /// Dimensions de l'écran au moment du snapshot (pour l'aperçu).
    #[serde(default = "d_snap_w")]
    pub screen_w: f32,
    #[serde(default = "d_snap_h")]
    pub screen_h: f32,
    /// Capture du bureau au moment du snapshot (PNG), si disponible.
    #[serde(default)]
    pub screenshot_path: Option<String>,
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
    /// Defauts par type de conteneur (`android`, `svg`, `portal`). Le type
    /// standard reste dans `defaults` pour rester compatible avec l'ancien format.
    #[serde(default)]
    pub type_defaults: HashMap<String, Container>,
    /// Positions des icônes du bureau non assignées (chemin -> [x, y]).
    #[serde(default)]
    pub desktop_icon_positions: HashMap<String, [f32; 2]>,
    /// Macros du plugin Macro (raccourci -> action).
    #[serde(default)]
    pub macros: Vec<MacroEntry>,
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
            type_defaults: HashMap::new(),
            desktop_icon_positions: HashMap::new(),
            macros: Vec::new(),
        }
    }
}

fn config_version_warning(version: u32) -> Option<String> {
    if version > 1 {
        Some(format!(
            "Warning: this config was created by a newer version (v{}, app supports v1). Unsupported settings may be ignored.",
            version
        ))
    } else {
        None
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

    fn apply_default_type_flags(c: &mut Container, kind: &str) {
        match kind {
            "android" => {
                c.is_android_folder = true;
                c.is_svg_button_container = false;
            }
            "svg" => {
                c.is_android_folder = false;
                c.is_svg_button_container = true;
            }
            _ => {
                c.is_android_folder = false;
                c.is_svg_button_container = false;
            }
        }
    }

    /// Conteneur de defaut pour le type donne (`container`, `android`, `svg`,
    /// `portal`). Sans defaut enregistre pour ce type, derive du defaut standard.
    pub fn default_for_type(&self, kind: &str) -> Container {
        if kind != "container" {
            if let Some(c) = self.type_defaults.get(kind) {
                let mut c = c.clone();
                Self::apply_default_type_flags(&mut c, kind);
                return c;
            }
        }
        let mut c = self.defaults.clone();
        Self::apply_default_type_flags(&mut c, kind);
        if kind != "container" {
            let default_name = match kind {
                "android" => Some("Android Folder"),
                "svg" => Some("SVG Buttons"),
                "portal" => Some("Folder Portal"),
                _ => None,
            };
            if let Some(n) = default_name {
                c.name = n.to_string();
            }
        }
        if kind == "android" {
            c.width = 96.0;
            c.height = 96.0;
            c.corner_radius = 24.0;
        }
        c
    }

    /// Acces mutable au defaut du type, cree a la demande depuis le defaut standard.
    pub fn default_for_type_mut(&mut self, kind: &str) -> &mut Container {
        if kind == "container" {
            return &mut self.defaults;
        }
        if !self.type_defaults.contains_key(kind) {
            let seed = self.default_for_type(kind);
            self.type_defaults.insert(kind.to_string(), seed);
        }
        let c = self.type_defaults.get_mut(kind).expect("type default entry");
        Self::apply_default_type_flags(c, kind);
        c
    }

    /// Enregistre `src` comme defaut de son propre type (equivalent Set as default).
    pub fn set_default_for_container(&mut self, src: &Container) {
        let kind = src.default_type_key();
        let mut c = src.clone();
        Self::apply_default_type_flags(&mut c, kind);
        *self.default_for_type_mut(kind) = c;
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

    /// Repare les noms/chemins mojibakes herites (anciennes configs .NET,
    /// raccourcis ecrits par des outils tiers) : UTF-8 relu en Windows-1252
    /// une ou plusieurs fois. Un chemin n'est remplace que si une couche
    /// decodee correspond a un fichier/dossier reellement present.
    pub fn repair_legacy_text(&mut self) {
        use crate::core::encoding::{repair_existing_path, repair_mojibake};
        fn container(c: &mut crate::core::container::Container) {
            c.name = repair_mojibake(&c.name);
            if !c.folder_portal_path.is_empty() {
                c.folder_portal_path = repair_existing_path(&c.folder_portal_path);
            }
            for it in &mut c.shortcuts {
                it.name = repair_mojibake(&it.name);
                it.target_path = repair_existing_path(&it.target_path);
                it.shortcut_path = repair_existing_path(&it.shortcut_path);
                it.icon_path = repair_existing_path(&it.icon_path);
            }
        }
        for c in &mut self.containers {
            container(c);
        }
        container(&mut self.defaults);
        for c in self.type_defaults.values_mut() {
            container(c);
        }
        for snap in &mut self.snapshots {
            for c in &mut snap.containers {
                container(c);
            }
        }
        let mut fixed_positions = std::collections::HashMap::new();
        for (p, pos) in self.desktop_icon_positions.drain() {
            let fixed = if p.is_empty() { p } else { repair_existing_path(&p) };
            fixed_positions.insert(fixed, pos);
        }
        self.desktop_icon_positions = fixed_positions;
    }

    pub fn load(path: &std::path::Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut cfg: Self = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        cfg.repair_legacy_text();
        cfg.settings.migrate_ambient_schedule();
        Ok(cfg)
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

    /// Exporte la config au format JSON de l'ancien Palisades .NET
    /// (AppVersion/Containers/Defaults/Notes/Plugins/Gadgets/Snapshots), avec
    /// la config Rust native complète dans `RustConfig` pour l'aller-retour.
    pub fn export_to(&self, path: &std::path::Path) -> Result<(), String> {
        let text = crate::core::import_legacy::export_legacy_json(self)?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        std::fs::write(path, text).map_err(|e| e.to_string())
    }

    /// Importe un export (format .NET récent ou ancienne config Rust native).
    pub fn import_from(path: &std::path::Path) -> Result<(Self, Option<String>), String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        if let Some(native) = value.get("RustConfig") {
            let mut cfg: Self = serde_json::from_value(native.clone()).map_err(|e| e.to_string())?;
            cfg.repair_legacy_text();
            let warn = config_version_warning(cfg.version);
            return Ok((cfg, warn));
        }
        if value.get("version").is_some() && value.get("containers").is_some() {
            let mut cfg: Self = serde_json::from_value(value).map_err(|e| e.to_string())?;
            cfg.repair_legacy_text();
            let warn = config_version_warning(cfg.version);
            return Ok((cfg, warn));
        }
        let mut cfg = crate::core::import_legacy::import_text(&text).expect("import du format .NET");
        cfg.repair_legacy_text();
        Ok((cfg, None))
    }

    /// Export selectif : seules les sections cochees sont ecrites dans
    /// `RustConfig` (et les miroirs legacy correspondants sont vides). Les
    /// chemins viennent de `config_leaf_paths` (auto-decouverts depuis le JSON
    /// de la config : aucune liste a maintenir quand un champ est ajoute).
    pub fn export_selected_to(
        &self,
        path: &std::path::Path,
        selected: &std::collections::HashSet<String>,
    ) -> Result<(), String> {
        let filtered = self.filtered_value(selected)?;
        let legacy = crate::core::import_legacy::export_legacy_json(self)?;
        let mut root: serde_json::Value =
            serde_json::from_str(&legacy).map_err(|e| e.to_string())?;
        if let Some(obj) = root.as_object_mut() {
            obj.insert("RustConfig".to_string(), filtered);
            let settings_on = selected.iter().any(|p| p.starts_with("settings."));
            if !selected.contains("containers") {
                obj.insert("Containers".to_string(), serde_json::json!([]));
            }
            if !selected.contains("gadgets") {
                obj.insert("Gadgets".to_string(), serde_json::json!([]));
            }
            if !selected.contains("snapshots") {
                obj.insert("Snapshots".to_string(), serde_json::json!([]));
            }
            if !settings_on {
                obj.insert("Plugins".to_string(), serde_json::json!({}));
            }
        }
        let text = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }
        std::fs::write(path, text).map_err(|e| e.to_string())
    }

    /// Config filtree selon les chemins coches (pour l'export RustConfig).
    pub fn filtered_value(
        &self,
        selected: &std::collections::HashSet<String>,
    ) -> Result<serde_json::Value, String> {
        let full = serde_json::to_value(self).map_err(|e| e.to_string())?;
        let mut root = serde_json::Map::new();
        if let Some(v) = full.get("version") {
            root.insert("version".to_string(), v.clone());
        }
        let mut settings = serde_json::Map::new();
        let mut has_settings = false;
        for path in config_leaf_paths(&full) {
            if !selected.contains(&path) {
                continue;
            }
            let Some(val) = config_value_get(&full, &path) else {
                continue;
            };
            if let Some(sk) = path.strip_prefix("settings.") {
                settings.insert(sk.to_string(), val.clone());
                has_settings = true;
            } else {
                root.insert(path, val.clone());
            }
        }
        if has_settings {
            root.insert("settings".to_string(), serde_json::Value::Object(settings));
        }
        Ok(serde_json::Value::Object(root))
    }

    /// Chemins disponibles dans un fichier d'export/import (Rust natif, export
    /// .NET recent avec RustConfig, ou ancien format .NET).
    pub fn import_file_leaf_paths(path: &std::path::Path) -> Result<Vec<String>, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let source = config_source_value(&value, &text)?;
        Ok(config_leaf_paths(&source))
    }

    /// Import selectif : fusionne dans `current` uniquement les chemins coches
    /// presents dans le fichier (les autres champs de la config restent tels
    /// quels). Retourne la config fusionnee, l'avertissement de version et la
    /// liste des chemins appliques.
    pub fn import_selected_into(
        current: &Self,
        path: &std::path::Path,
        selected: &std::collections::HashSet<String>,
    ) -> Result<(Self, Option<String>, Vec<String>), String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let source = config_source_value(&value, &text)?;
        let src_ver = source
            .get("version")
            .and_then(|v| v.as_u64())
            .unwrap_or(1) as u32;
        let mut cur_val = serde_json::to_value(current).map_err(|e| e.to_string())?;
        let mut applied = Vec::new();
        for p in config_leaf_paths(&source) {
            if !selected.contains(&p) {
                continue;
            }
            if let Some(v) = config_value_get(&source, &p) {
                config_value_set(&mut cur_val, &p, v.clone());
                applied.push(p);
            }
        }
        let mut cfg: Self = serde_json::from_value(cur_val).map_err(|e| e.to_string())?;
        cfg.repair_legacy_text();
        cfg.settings.migrate_ambient_schedule();
        Ok((cfg, config_version_warning(src_ver), applied))
    }
}

/// Chemins de selection (feuilles) d'une config serialisee : chaque cle racine
/// de `AppConfig`, et les champs de `settings` un par un (auto-decouverts :
/// un nouveau champ racine ou un nouveau reglage apparait sans code dedie).
pub fn config_leaf_paths(value: &serde_json::Value) -> Vec<String> {
    let mut out = Vec::new();
    let Some(obj) = value.as_object() else {
        return out;
    };
    for (k, v) in obj {
        if k == "version" {
            continue;
        }
        if k == "settings" {
            if let Some(sobj) = v.as_object() {
                for sk in sobj.keys() {
                    out.push(format!("settings.{}", sk));
                }
                continue;
            }
        }
        out.push(k.clone());
    }
    out
}

pub fn config_value_get<'a>(
    value: &'a serde_json::Value,
    path: &str,
) -> Option<&'a serde_json::Value> {
    let mut cur = value;
    for part in path.split('.') {
        cur = cur.get(part)?;
    }
    Some(cur)
}

pub fn config_value_set(value: &mut serde_json::Value, path: &str, val: serde_json::Value) {
    let parts: Vec<&str> = path.split('.').collect();
    if parts.is_empty() {
        return;
    }
    if !value.is_object() {
        *value = serde_json::json!({});
    }
    let mut cur = value;
    for part in &parts[..parts.len() - 1] {
        let Some(obj) = cur.as_object_mut() else {
            return;
        };
        let entry = obj
            .entry((*part).to_string())
            .or_insert_with(|| serde_json::json!({}));
        if !entry.is_object() {
            *entry = serde_json::json!({});
        }
        cur = entry;
    }
    if let Some(obj) = cur.as_object_mut() {
        obj.insert(parts[parts.len() - 1].to_string(), val);
    }
}

/// Extrait la config native (objet JSON des champs AppConfig) d'un fichier
/// d'export/import, quel que soit le format.
fn config_source_value(
    value: &serde_json::Value,
    text: &str,
) -> Result<serde_json::Value, String> {
    if let Some(native) = value.get("RustConfig") {
        return Ok(native.clone());
    }
    if value.get("version").is_some() && value.get("containers").is_some() {
        return Ok(value.clone());
    }
    let cfg = crate::core::import_legacy::import_text(text)
        .map_err(|e| e.to_string())?;
    serde_json::to_value(&cfg).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::container::{GadgetInstance, GadgetKind};

    #[test]
    fn selective_export_import_generic_and_roundtrips_new_fields() {
        let mut src = AppConfig::default_config();
        src.containers[0].name = "Selected".into();
        src.macros.push(MacroEntry {
            name: "Texte".into(),
            hotkey: "Ctrl+K".into(),
            action: "text".into(),
            target: "Hello\nWorld".into(),
            ..Default::default()
        });
        src.settings.ambient_scene = "rain2".into();
        src.settings.ambient_fade_seconds = 2.5;
        src.settings.ambient_custom_scenes.push(CustomAmbientScene {
            id: "c1".into(),
            name: "Blue".into(),
            base: "rain".into(),
            tint_color: "#112233".into(),
            ..Default::default()
        });
        src.settings.ambient_schedule.push(AmbientScheduleEntry {
            time: "20:00".into(),
            scene: "custom:c1".into(),
        });
        // Les nouveaux champs sont auto-decouverts depuis le JSON.
        let full = serde_json::to_value(&src).unwrap();
        let paths = config_leaf_paths(&full);
        assert!(paths.contains(&"macros".to_string()));
        assert!(paths.contains(&"settings.ambient_custom_scenes".to_string()));
        assert!(paths.contains(&"settings.ambient_schedule".to_string()));
        assert!(paths.contains(&"settings.ambient_fade_seconds".to_string()));
        let mut fake = full.clone();
        fake.as_object_mut().unwrap().insert(
            "future_section".into(),
            serde_json::json!({"enabled": true}),
        );
        assert!(config_leaf_paths(&fake).contains(&"future_section".to_string()));

        // Export selectif : macros + scenes custom + fondu seulement.
        let mut sel = std::collections::HashSet::new();
        sel.insert("macros".to_string());
        sel.insert("settings.ambient_custom_scenes".to_string());
        sel.insert("settings.ambient_fade_seconds".to_string());
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("palisades_sel_export_{}.json", pid));
        src.export_selected_to(&path, &sel).expect("export selectif");

        // Import dans une config differente : seuls les champs coches changent.
        let mut dst = AppConfig::default_config();
        dst.containers[0].name = "Keep".into();
        dst.settings.ambient_scene = "fog".into();
        dst.settings.ambient_fade_seconds = 0.5;
        dst.settings.ambient_schedule.push(AmbientScheduleEntry {
            time: "08:00".into(),
            scene: "snow".into(),
        });
        let (merged, _, applied) =
            AppConfig::import_selected_into(&dst, &path, &sel).expect("import selectif");
        assert_eq!(merged.containers[0].name, "Keep");
        assert_eq!(merged.settings.ambient_scene, "fog");
        assert_eq!(merged.settings.ambient_schedule[0].scene, "snow");
        assert!((merged.settings.ambient_fade_seconds - 2.5).abs() < 0.01);
        assert_eq!(merged.macros.len(), 1);
        assert_eq!(merged.macros[0].action, "text");
        assert_eq!(merged.macros[0].target, "Hello\nWorld");
        assert_eq!(merged.settings.ambient_custom_scenes.len(), 1);
        assert_eq!(merged.settings.ambient_custom_scenes[0].name, "Blue");
        assert!(applied.contains(&"macros".to_string()));
        assert!(applied.contains(&"settings.ambient_custom_scenes".to_string()));

        // Tous coches = export complet reimportable tel quel.
        let all: std::collections::HashSet<String> = paths.iter().cloned().collect();
        let path_all = std::env::temp_dir().join(format!("palisades_all_export_{}.json", pid));
        src.export_selected_to(&path_all, &all).expect("export complet");
        let (back, _) = AppConfig::import_from(&path_all).expect("import complet");
        assert_eq!(back.macros[0].target, "Hello\nWorld");
        assert_eq!(back.settings.ambient_custom_scenes[0].name, "Blue");

        // Chemins disponibles dans le fichier (pour les cases a cocher).
        let file_paths = AppConfig::import_file_leaf_paths(&path).expect("chemins fichier");
        assert!(file_paths.contains(&"settings.ambient_custom_scenes".to_string()));
        assert!(!file_paths.contains(&"settings.ambient_scene".to_string()));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&path_all);
    }

    #[test]
    fn export_matches_dotnet_format_and_roundtrips() {
        let mut cfg = AppConfig::default_config();
        cfg.settings.pause_when_fullscreen = true;
        cfg.settings.max_snapshots = 7;
        cfg.containers[0].name = "Bureau".to_string();
        cfg.containers[0].x = 42.0;
        cfg.containers[0].border_color = "#112233".to_string();
        let mut gadget = GadgetInstance::new(GadgetKind::Football, "Football", 500.0, 120.0);
        gadget.opacity = 50.0;
        gadget.custom = serde_json::json!({"RefreshMinutes": 15, "Teams": []});
        cfg.gadgets.push(gadget);
        cfg.snapshots.push(Snapshot {
            id: "snap-test-1".to_string(),
            name: "Manual 1".to_string(),
            created_at: "2026-12-21 10:30".to_string(),
            containers: cfg.containers.clone(),
            gadgets: cfg.gadgets.clone(),
            kind: "Manual".to_string(),
            theme_name: "AMOLED".to_string(),
            global_opacity: 90.0,
            screen_w: 2560.0,
            screen_h: 1440.0,
            screenshot_path: Some("C:\\tmp\\snap-test-1.png".to_string()),
        });
        let dir = std::env::temp_dir().join(format!(
            "palisades_export_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Palisades_config_test.json");
        cfg.export_to(&path).expect("export");
        let text = std::fs::read_to_string(&path).unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert!(v.get("AppVersion").is_some());
        for key in [
            "Containers",
            "Defaults",
            "Notes",
            "Plugins",
            "Gadgets",
            "Snapshots",
            "RustConfig",
        ] {
            assert!(v.get(key).is_some(), "clé racine {key} manquante");
        }
        assert_eq!(v["Containers"][0]["Name"], "Bureau");
        assert_eq!(v["Containers"][0]["X"].as_f64().unwrap(), 42.0);
        assert_eq!(v["Containers"][0]["BorderColor"], "#112233");
        assert_eq!(v["Plugins"]["com.palisades.plugin.football"], true);
        let g = v["Gadgets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["PluginId"] == "com.palisades.plugin.football")
            .expect("gadget football exporté");
        assert!(g["CustomData"]
            .as_str()
            .unwrap()
            .contains("RefreshMinutes"));
        assert!((g["Opacity"].as_f64().unwrap() - 0.5).abs() < 0.001);
        assert_eq!(
            g["Id"].as_str().unwrap().len(),
            36,
            "Id gadget en GUID pour .NET"
        );
        let s = &v["Snapshots"][0];
        assert_eq!(s["Identifier"], "snap-test-1");
        assert_eq!(s["Type"], "Manual");
        assert_eq!(s["ScreenshotPath"], "C:\\tmp\\snap-test-1.png");
        assert_eq!(s["CreatedAt"], "2026-12-21T10:30:00");
        assert_eq!(s["Containers"][0]["Name"], "Bureau");

        // Aller-retour Rust : config native complète via RustConfig.
        let (back, warn) = AppConfig::import_from(&path).expect("import");
        assert!(warn.is_none());
        assert!(back.settings.pause_when_fullscreen);
        assert_eq!(back.settings.max_snapshots, 7);
        assert_eq!(back.containers[0].border_color, "#112233");
        let back_fb = back
            .gadgets
            .iter()
            .find(|g| g.kind == GadgetKind::Football)
            .unwrap();
        assert_eq!(back_fb.opacity, 50.0);
        assert_eq!(back_fb.custom["RefreshMinutes"], 15);
        assert_eq!(back.snapshots[0].id, "snap-test-1");
        assert_eq!(
            back.snapshots[0].screenshot_path.as_deref(),
            Some("C:\\tmp\\snap-test-1.png")
        );

        // Format .NET seul (sans RustConfig) : lisible par l'import legacy.
        let mut legacy_v = v.clone();
        legacy_v.as_object_mut().unwrap().remove("RustConfig");
        let lp = dir.join("legacy_only.json");
        std::fs::write(&lp, serde_json::to_string(&legacy_v).unwrap()).unwrap();
        let (old, _) = AppConfig::import_from(&lp).expect("import legacy .NET");
        assert_eq!(old.containers[0].name, "Bureau");
        assert_eq!(old.containers[0].x, 42.0);
        assert_eq!(old.containers[0].border_color, "#112233");
        let old_fb = old
            .gadgets
            .iter()
            .find(|g| g.kind == GadgetKind::Football)
            .unwrap();
        assert_eq!(old_fb.opacity, 50.0);
        assert_eq!(old_fb.custom["RefreshMinutes"], 15);
        assert_eq!(old.snapshots[0].id, "snap-test-1");
        assert_eq!(old.snapshots[0].kind, "Manual");
        assert_eq!(old.snapshots[0].theme_name, "AMOLED");
        assert_eq!(
            old.snapshots[0].screenshot_path.as_deref(),
            Some("C:\\tmp\\snap-test-1.png")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn discord_default_has_github_button() {
        let d = DiscordSettings::default();
        assert!(d.buttons_enabled);
        assert_eq!(d.button1_label, "GitHub");
        assert_eq!(d.button1_url, "https://github.com/Walkoud/Palisades");
    }

    #[test]
    fn discord_source_blacklist_and_whitelist_filter() {
        let mut d = DiscordSettings::default();
        assert!(!d.source_blocked("Spotify.exe", "Spotify"));
        d.source_filter_mode = "blacklist".into();
        d.source_blacklist = vec!["brave".into(), "chrome".into()];
        assert!(d.source_blocked("Brave.UserData.Profile1", "Brave.UserData.Profile1"));
        assert!(d.source_blocked("Chrome", "Chrome"));
        assert!(!d.source_blocked("Spotify.exe", "Spotify"));
        // Liste vide = aucun filtrage.
        d.source_blacklist.clear();
        assert!(!d.source_blocked("Chrome", "Chrome"));
        d.source_filter_mode = "whitelist".into();
        d.source_whitelist = vec!["Spotify".into()];
        assert!(!d.source_blocked("Spotify.exe", "Spotify"));
        assert!(d.source_blocked("msedge.exe", "msedge"));
        d.source_whitelist.clear();
        assert!(!d.source_blocked("msedge.exe", "msedge"));
    }

    #[test]
    fn legacy_config_without_discord_filter_deserializes() {
        let d: DiscordSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(d.source_filter_mode, "all");
        assert!(d.source_blacklist.is_empty());
        assert!(d.source_whitelist.is_empty());
    }
}