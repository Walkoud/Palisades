mod dashboard;
mod menu;
pub(crate) mod textedit;
use crate::core::config::{AppConfig, MacroEntry, PLUGIN_AMBIENT, PLUGIN_ISLAND, PLUGIN_MACRO};
use crate::core::container::{Container, GadgetInstance, GadgetKind, Item};
use crate::core::{anim, autosort, framestats, import_legacy, theme};
use crate::gadgets::{clock, football as football_g, nowplaying, postit, radio as radio_g, sysmon};
use crate::icons::cache::{texture_from_bytes, IconCache};
use crate::net::{football_api, radio_browser, update};
use crate::platform::{crypto, desktop, dialogs, discord as discord_pf, dwm, hotkeys, shell, shellmenu, smtc};
use crate::window::{island::{self, IslandState}, overlay, tray};
use egui::{Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, Vec2};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
enum DashPage {
    #[default]
    Dashboard,
    Containers,
    Defaults,
    DeskSettings,
    Snapshots,
    Themes,
    Plugins,
    Island,
    Macros,
    Ambient,
    AppSettings,}
#[derive(Default)]
struct EguiRecord {
    down: Vec<String>,
    seen: Vec<String>,
    mods: Vec<String>,
}

impl EguiRecord {
    fn reset(&mut self) {
        self.down.clear();
        self.seen.clear();
        self.mods.clear();
    }

    /// Capture de secours via les evenements clavier egui du dashboard : le
    /// hook clavier global peut etre ignore par Windows ou ne pas recevoir les
    /// touches, egui les voit tant que la fenetre du dashboard a le focus.
    fn poll(&mut self, ctx: &egui::Context) -> Option<Result<String, ()>> {
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            let egui::Event::Key {
                key,
                pressed,
                repeat,
                modifiers,
                ..
            } = ev
            else {
                continue;
            };
            if repeat {
                continue;
            }
            let Some(token) = egui_key_token(key) else {
                continue;
            };
            if token == "Esc" && pressed {
                self.reset();
                return Some(Err(()));
            }
            if pressed {
                self.mods.clear();
                if modifiers.ctrl && modifiers.alt && !modifiers.shift {
                    self.mods.push("AltGr".to_string());
                } else {
                    if modifiers.ctrl {
                        self.mods.push("Ctrl".to_string());
                    }
                    if modifiers.alt {
                        self.mods.push("Alt".to_string());
                    }
                    if modifiers.shift {
                        self.mods.push("Shift".to_string());
                    }
                }
                if modifiers.mac_cmd || (modifiers.command && !modifiers.ctrl && !modifiers.alt) {
                    self.mods.push("Win".to_string());
                }
                if !self.down.contains(&token) {
                    self.down.push(token.clone());
                }
                if !self.seen.contains(&token) {
                    self.seen.push(token);
                }
            } else {
                self.down.retain(|k| k != &token);
                if !self.seen.is_empty() && self.down.is_empty() {
                    // Touche Windows seule (modificateur) : on continue la
                    // capture au lieu d'annuler.
                    let has_final = self
                        .seen
                        .iter()
                        .any(|t| !matches!(t.as_str(), "LWin" | "RWin"));
                    if !has_final {
                        self.seen.clear();
                        self.mods.clear();
                        continue;
                    }
                    let mut parts = self.mods.clone();
                    parts.extend(self.seen.iter().cloned());
                    let raw = parts.join("+");
                    let chord = crate::platform::hotkeys::normalize_chord(&raw);
                    self.reset();
                    return Some(match chord {
                        Some(c) => Ok(c),
                        None => Err(()),
                    });
                }
            }
        }
        None
    }
}

fn egui_key_token(key: egui::Key) -> Option<String> {
    let n = key.name();
    let tok = match n {
        "Escape" => "Esc".to_string(),
        "Space" => "Space".to_string(),
        "Enter" | "Tab" | "Backspace" | "Insert" | "Delete" | "Home" | "End" | "PageUp"
        | "PageDown" | "Left" | "Right" | "Up" | "Down" => n.to_string(),
        "Comma" => ",".to_string(),
        "Period" => ".".to_string(),
        "Minus" => "-".to_string(),
        "Plus" | "Equals" => "=".to_string(),
        "Semicolon" => ";".to_string(),
        "Colon" => ":".to_string(),
        "Exclamationmark" => "!".to_string(),
        "Questionmark" => "?".to_string(),
        "Asterisk" => "*".to_string(),
        "Backslash" => "\\".to_string(),
        "Slash" => "/".to_string(),
        "OpenBracket" => "[".to_string(),
        "CloseBracket" => "]".to_string(),
        "Backtick" => "`".to_string(),
        "Quote" => "'".to_string(),
        "Menu" | "ContextMenu" | "Apps" => "Menu".to_string(),
        "Fn" | "FnLock" | "Globe" => "Fn".to_string(),
        "SuperLeft" | "MetaLeft" | "OSLeft" => "LWin".to_string(),
        "SuperRight" | "MetaRight" | "OSRight" => "RWin".to_string(),
        _ => {
            if n.len() == 1 && n.chars().all(|c| c.is_ascii_alphanumeric()) {
                n.to_ascii_uppercase()
            } else if let Some(rest) = n.strip_prefix('F') {
                let num: u32 = rest.parse().ok()?;
                if (1..=24).contains(&num) {
                    format!("F{}", num)
                } else {
                    return None;
                }
            } else {
                return None;
            }
        }
    };
    Some(tok)
}

#[derive(Clone)]
enum HotkeyAction {
    Launch(String),
    Macro {
        name: String,
        action: String,
        target: String,
        run_as_admin: bool,
        shell: String,
    },
}
fn run_hotkey_action(action: &HotkeyAction) {
    match action {
        HotkeyAction::Launch(path) => shell::launch(path),
        HotkeyAction::Macro {
            action,
            target,
            run_as_admin,
            shell,
            ..
        } => {
            if action == "text" {
                // Coller du texte dans la fenetre active (sans couper le
                // presse-papiers) via un worker SendInput Unicode.
                crate::platform::input::type_text_async(target);
                return;
            }
            let target = target.trim();
            if target.is_empty() {
                return;
            }
            if action == "command" {
                shell::run_command_shell(
                    target,
                    *run_as_admin,
                    if shell.is_empty() { "cmd" } else { shell },
                );
            } else if *run_as_admin {
                shell::launch_admin(target);
            } else {
                shell::launch(target);
            }
        }
    }
}
fn macro_action_label_plain(action: &str) -> &'static str {
    match action {
        "app" => "App",
        "shortcut" => "Shortcut",
        "folder" => "Folder",
        "url" => "URL",
        "command" => "Command",
        "text" => "Text",
        _ => "Action",
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ItemAction {
    Launch,
    Admin,
    Folder,
    Remove,
    Select,
    Context,}
#[derive(Clone)]
struct ItemMenuState {
    container: usize,
    orig: Option<usize>,
    item: Item,
    pos: Pos2,}
#[derive(Clone, Copy, PartialEq)]
enum ResizeEdge {
    Left,
    Right,
    Top,
    Bottom,
    Corner,
}
#[derive(Clone, Copy, PartialEq)]
enum ContainerMenuAction {
    ToggleLock,
    ToggleAutoHide,
    ToggleCurtain,
    Rename,
    EditProperties,
    Duplicate,
    DuplicateWithoutShortcuts,
    Delete,
    NewFolder,
    NewTxt,
    NewZip,}
#[derive(Clone, PartialEq)]
enum HamburgerAction {
    CreateShortcut,
    SetFilter(String),
    ToggleCounter,
    SetView(String),
    SetIconSize(f32),
    ToggleAutoHide,
    ToggleLock,
    ToggleSvg,
    ToggleRounded,
    ToggleTitleHover,
    ToggleBorder,
    SetAnimSpeed(f32),
    SortNow,
    RefreshIcons,
    RenameTitle,
    EditProperties,
    SetAsDefault,
    Delete,}
fn overlay_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_overlay_vp"))}
fn dashboard_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_dashboard"))}
fn island_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_island"))}
fn island_menu_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_island_menu"))}
fn bar_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_np_bar"))}
fn np_bar_menu_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_np_bar_menu"))}
fn ambient_vp_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_ambient_screen"))}
fn ambient_overlay_vp_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_ambient_overlay_deferred"))}
/// L'Ambient cible overlay plein ecran opaque sans carte media est delegue a
/// un viewport differe dedie : la fenetre overlay transparente (layered) n'est
/// plus recomposee a chaque frame, seul le fond Ambient se rafraichit.
fn ambient_overlay_uses_deferred(s: &crate::core::config::Settings, embed_viewports: bool) -> bool {
    !embed_viewports
        && s.plugin_enabled(PLUGIN_AMBIENT)
        && s.ambient_scene_enabled
        && s.ambient_target.eq_ignore_ascii_case("overlay")
        && !s.ambient_transparent_bg
        && !s.ambient_media_enabled
}
fn radio_search_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_radio_search"))}
fn football_fav_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_football_fav"))}
/// Empreintes des chemins appartenant aux Private Box verrouillés : leurs
/// raccourcis chiffrés ne doivent pas réapparaître comme icônes du bureau.
fn private_locked_path_hashes(containers: &[Container]) -> HashSet<String> {
    containers
        .iter()
        .filter(|c| c.is_password_locked && !c.locked_path_hashes.is_empty())
        .flat_map(|c| c.locked_path_hashes.iter().cloned())
        .collect()
}

/// Durée du fondu des transitions hover (opacité, bordure, boutons du header).
const HOVER_FADE_S: f32 = 0.18;
/// Tick de secours (z-order, restauration Win+D, changement de résolution).
/// Les événements réels (hook souris/clavier, tray, workers) réveillent l'UI
/// immédiatement ; ce tick n'est qu'un filet de sécurité, gardé large pour le CPU.
const HOUSEKEEPING_MS: u64 = 2000;
/// Fondu hover (180 ms) ; marque la frame active tant que le fondu court.
fn hover_fade(ctx: &egui::Context, id: Id, on: bool, any_anim: &mut bool) -> f32 {
    let t = anim::bool_time(ctx, id, on, HOVER_FADE_S);
    if t > 0.001 && t < 0.999 {
        *any_anim = true;
    }
    t}
/// Taille d'une cellule d'icône du bureau sur l'overlay.
const DESKTOP_ICON_W: f32 = 84.0;
/// GUID shell de la Corbeille Windows (même valeur que le .NET).
const RECYCLE_BIN_PATH: &str = "shell:::{645FF040-5081-101B-9F08-00AA002F954E}";
fn is_recycle_bin_path(p: &str) -> bool {
    p.eq_ignore_ascii_case(RECYCLE_BIN_PATH)
}
const DESKTOP_ICON_H: f32 = 96.0;
const DESKTOP_GRID_ORIGIN: f32 = 12.0;
/// 12 couleurs des menus contextuels Media/Radio (Widget_Ctx_Col_* du .NET).
const NP_COLORS: [(&str, &str); 12] = [
    ("Ice Blue", "#FF7DD3FC"),
    ("White", "#FFFFFFFF"),
    ("Matrix Green", "#FF4AF626"),
    ("Amber Orange", "#FFFFB000"),
    ("Cyber Red", "#FFFF3E3E"),
    ("Kawaii Pink", "#FFFF71CE"),
    ("Purple", "#FFA855F7"),
    ("Teal", "#FF2DD4BF"),
    ("Gold", "#FFFACC15"),
    ("Sunset Orange", "#FFFB923C"),
    ("Rose", "#FFFB7185"),
    ("Lime", "#FFA3E635"),];
const RADIO_COLORS: [(&str, &str); 12] = [
    ("Ice Blue", "#7DD3FC"),
    ("White", "#FFFFFF"),
    ("Matrix Green", "#4AF626"),
    ("Amber Orange", "#FFB000"),
    ("Cyber Red", "#FF3E3E"),
    ("Kawaii Pink", "#FF71CE"),
    ("Purple", "#A855F7"),
    ("Teal", "#2DD4BF"),
    ("Gold", "#FACC15"),
    ("Sunset Orange", "#FB923C"),
    ("Rose", "#FB7185"),
    ("Lime", "#A3E635"),];
#[derive(Clone, Copy, PartialEq, Eq)]
enum ConfigIoKind {
    Export,
    Import,
}

/// Dialogue Export / Import selectif : s'ouvre par-dessus le dashboard avec
/// les cases a cocher generees depuis le JSON de config.
struct ConfigIoDialog {
    kind: ConfigIoKind,
    path: String,
    paths: Vec<String>,
    excluded: HashSet<String>,
    loaded_path: String,
    msg: String,
}

/// Instantane de la scene Ambient dessinee par le viewport differe dedie
/// (fenetre opaque independante, sans re-rendre l'overlay transparent a
/// chaque frame). Mis a jour a chaque passe root (~2 s ou interaction).
struct AmbientDeferredFrame {
    screen: Rect,
    settings: crate::core::config::Settings,
    prev: Option<(crate::core::config::Settings, f32)>,
    opacity: f32,
    media: crate::gadgets::nowplaying::MediaState,
    tex: Option<egui::TextureHandle>,
    frame_us: u64,
}
type AmbientDeferredSlot = Arc<Mutex<Option<Arc<AmbientDeferredFrame>>>>;

#[derive(Clone)]
struct DesktopIcon {
    path: String,
    item: Item,
    pos: Pos2,}
#[derive(Clone)]
struct DesktopDrag {
    start: Pos2,
    originals: Vec<(usize, Pos2)>,
    moved: bool,}
/// Drag de raccourcis (sélection multiple) depuis un conteneur ou le panneau
/// Android vers un autre conteneur ou le bureau.
#[derive(Clone)]
struct ShortcutDrag {
    source: usize,
    /// Index d'origine dans `source.shortcuts` (ou index affiché en portail).
    indices: Vec<usize>,
    start: Pos2,
    pos: Pos2,
    moved: bool,}
/// Cible de dépôt d'un drag (conteneur, dossier du bureau ou Corbeille).
#[derive(Clone, Debug, PartialEq)]
enum DropTarget {
    RecycleBin,
    Folder(String),
    Portal(usize),
    Container(usize),
}
fn path_within(path: &str, dir: &str) -> bool {
    let norm = |s: &str| s.trim_end_matches(['\\', '/']).to_lowercase();
    let p = norm(path);
    let d = norm(dir);
    if d.is_empty() || p.is_empty() {
        return false;
    }
    p == d || p.starts_with(&format!("{}\\", d)) || p.starts_with(&format!("{}/", d))
}
fn path_is_desktop_child(path: &str) -> bool {
    let p = std::path::Path::new(path);
    let Some(parent) = p.parent() else {
        return false;
    };
    let ps = parent
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase();
    PalisadesApp::desktop_dirs().iter().any(|d| {
        d.to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_lowercase()
            == ps
    })
}
/// Migration unique : purge les ligues suivies recopiées à tort depuis
/// `custom.Leagues` (abonnements par défaut du widget) lors de l'import .NET.
fn migrate_football_leagues(config: &mut AppConfig) -> bool {
    if config.settings.football_type_leagues_cleaned {
        return false;
    }
    if let Some(custom) = config.settings.island_widget_custom.get("football").cloned() {
        let (_, from_teams) = football_g::teams_from_custom(&custom);
        let old_defaults = football_g::leagues_from_custom(&custom);
        // Purge uniquement si la liste suivie a été recopiée telle quelle
        // depuis l'ancien champ Leagues et qu'aucune ligue n'est suivie via Teams.
        if !config.settings.football_favorite_leagues.is_empty()
            && !old_defaults.is_empty()
            && config.settings.football_favorite_leagues == old_defaults
            && from_teams.is_empty()
        {
            config.settings.football_favorite_leagues.clear();
        }
    }
    config.settings.football_type_leagues_cleaned = true;
    true
}
/// Renommage en place d'une icône du bureau (F2 ou menu contextuel).
struct DesktopRename {
    path: String,
    name: String,
    just_opened: bool,}
/// Petit message éphémère affiché à l'endroit où un collage vient d'être fait,
/// avec fondu d'apparition puis de disparition.
#[derive(Clone)]
struct PasteToast {
    text: String,
    pos: Pos2,
    start: Instant,
}
/// Fantôme de suppression : l'élément retiré rétrécit, s'efface et une croix
/// rouge apparaît à sa place pendant ~0,34 s.
struct DeleteGhost {
    rect: Rect,
    start: Instant,
}

/// Dessine une liste de fantômes de suppression dans une couche donnée.
fn paint_ghost_layer(ctx: &egui::Context, layer: egui::LayerId, ghosts: &mut Vec<DeleteGhost>) {
    if anim::disabled() {
        ghosts.clear();
        return;
    }
    const DUR: f32 = 0.34;
    let now = Instant::now();
    ghosts.retain(|g| now.saturating_duration_since(g.start).as_secs_f32() < DUR);
    if ghosts.is_empty() {
        return;
    }
    ctx.request_repaint();
    let p = ctx.layer_painter(layer);
    for g in ghosts.iter() {
        let t = (now.saturating_duration_since(g.start).as_secs_f32() / DUR).clamp(0.0, 1.0);
        let k = anim::ease_out_cubic(t);
        let fade = (1.0 - t).powf(1.3);
        let r = Rect::from_center_size(g.rect.center(), g.rect.size() * (1.0 - 0.32 * k));
        let ring = g.rect.expand(2.0 + 14.0 * k);
        p.rect_stroke(
            ring,
            CornerRadius::same(9),
            Stroke::new(
                2.0,
                Color32::from_rgba_unmultiplied(248, 113, 113, (150.0 * fade) as u8),
            ),
            egui::StrokeKind::Inside,
        );
        p.rect_filled(
            r,
            CornerRadius::same(7),
            Color32::from_rgba_unmultiplied(248, 113, 113, (46.0 * fade) as u8),
        );
        p.rect_stroke(
            r,
            CornerRadius::same(7),
            Stroke::new(
                1.6,
                Color32::from_rgba_unmultiplied(254, 202, 202, (235.0 * fade) as u8),
            ),
            egui::StrokeKind::Inside,
        );
        let xr = r.shrink2(Vec2::new(r.width() * 0.26, r.height() * 0.26));
        if xr.width() > 1.0 && xr.height() > 1.0 {
            let st = Stroke::new(
                2.0,
                Color32::from_rgba_unmultiplied(254, 202, 202, (240.0 * fade) as u8),
            );
            let half = xr.size() * (0.25 + 0.25 * k);
            let c = xr.center();
            p.line_segment(
                [
                    Pos2::new(c.x - half.x, c.y - half.y),
                    Pos2::new(c.x + half.x, c.y + half.y),
                ],
                st,
            );
            p.line_segment(
                [
                    Pos2::new(c.x + half.x, c.y - half.y),
                    Pos2::new(c.x - half.x, c.y + half.y),
                ],
                st,
            );
        }
    }
}

struct PalisadesApp {
    config: AppConfig,
    path: PathBuf,
    dirty: bool,
    icons: IconCache,
    dashboard_open: bool,
    /// Position memorisee de la fenetre dashboard (points egui).
    dash_pos: Option<(f32, f32)>,
    /// Drag manuel du dashboard : (curseur x/y physique, fenetre x/y logique).
    dash_drag: Option<(f32, f32, f32, f32)>,
    /// Compteur de frames pour ramener la fenêtre dashboard au premier plan
    /// (Edit Properties depuis l'overlay / menus) : ViewportCommand::Focus +
    /// fallback Win32 tant que la fenêtre vient d'être créée.
    dashboard_focus: u8,
    started: bool,
    overlay_styled: bool,
    /// Signature écran courante ("WxH+L+T"), clé des profils resolution_positions.
    screen_sig: String,
    /// Espace de coordonnees de l'overlay = bureau virtuel multi-ecrans local :
    /// (left/ppp, top/ppp) du bureau virtuel en points (pour le curseur) et
    /// rectangle du moniteur principal dans cet espace (island/barre Now Playing).
    desk_origin: (f32, f32),
    desk_size: (f32, f32),
    primary_rect: Rect,
    desk_geom_ppp: f32,
    fonts_ready: bool,
    embedded: bool,
    last_bottom: Instant,
    tray: Option<tray::Tray>,
    media: nowplaying::MediaState,
    media_rx: Receiver<nowplaying::MediaState>,
    media_cmd: Sender<nowplaying::MediaCmd>,
    media_wake: Arc<Mutex<Option<egui::Context>>>,
    media_tex: Option<egui::TextureHandle>,
    media_thumb_key: u64,
    discord_tx: Sender<discord_pf::DiscordUpdate>,
    last_discord_key: String,
    radio: radio_g::RadioState,
    radio_rx: Receiver<radio_browser::RadioEvent>,
    radio_cmd: Sender<radio_browser::RadioCmd>,
    update_rx: Receiver<update::UpdateEvent>,
    update_cmd: Sender<update::UpdateCmd>,
    update_state: update::UpdateState,
    /// Mise a jour telechargee prete : (version, installeur, echeance
    /// d'installation/relance automatique).
    pending_update_install: Option<(String, PathBuf, Instant)>,
    football: football_g::FootballState,
    foot_rx: Receiver<football_api::FootballEvent>,
    foot_cmd: Sender<football_api::FootballCmd>,
    crest_cache: HashMap<String, egui::TextureHandle>,
    sysmon: sysmon::SysmonState,
    last_sysmon_update: Instant,
    island: IslandState,
    island_last_switch: Instant,
    island_last_widget_idx: Option<usize>,
    island_switch_start: Option<Instant>,
    island_switch_dir: f32,
    island_hover_since: Option<Instant>,
    island_leave_since: Option<Instant>,
    /// Drag de l'Island : (mode barre épinglée, curseur x, y, position x, y).
    island_drag: Option<(bool, f32, f32, f32, f32)>,
    /// Coin haut-gauche de la racine repliée (pour le drag libre).
    island_origin: (f32, f32),

    open_curtains: HashSet<String>,
    /// Curtains venant d'être fermés au clic sur le chevron : restent fermés
    /// tant que la souris n'a pas quitté leur zone (évite que le survol les
    /// rouvre immédiatement).
    curtain_suppressed: HashSet<String>,
    /// Containers auto-hide venant d'être repliés au clic sur le chevron :
    /// restent repliés tant que la souris n'a pas quitté leur bande (sinon
    /// `update_auto_hide` les rouvrirait au survol dans la même frame).
    container_suppressed: HashSet<String>,
    open_android: Option<String>,
    new_name: String,
    new_path: String,
    snap_name: String,
    passthrough: bool,
    dragging: bool,
    dash_page: DashPage,
    selected_container: Option<usize>,
    selected_gadget: Option<usize>,
    /// Widget de l'îlot sélectionné dans le dashboard (portail ou gadget sans
    /// instance bureau) pour afficher ses réglages dans le panneau de droite.
    island_selected_widget: Option<String>,
    search_open: HashSet<String>,
    editing_title: Option<(usize, String)>,
    /// Demande de focus + selection du texte au prochain rendu du renommage.
    edit_focus_pending: bool,
    /// Mots de passe des Private Box deverrouilles (RAM uniquement) pour
    /// re-chiffrer les raccourcis au re-verrouillage.
    unlocked_pw: HashMap<String, String>,
    lock_inputs: HashMap<String, String>,
    lock_failed: Option<String>,
    unlocked: HashSet<String>,
    selected_item: Option<(usize, usize)>,
    clipboard: Vec<Item>,
    clipboard_seq: u32,
    undo_delete: Option<(usize, Item, usize)>,
    menu_for: Option<usize>,
    /// Position fixe du menu hamburger au moment de son ouverture.
    hamburger_menu_pos: Option<Pos2>,
    /// Cache des dates affichées par le mode « Details + Date ».
    item_date_cache: HashMap<String, String>,
    ctx_menu_for: Option<(usize, Pos2)>,
    item_menu: Option<ItemMenuState>,
    widget_menu: Option<(usize, Pos2)>,
    new_menu: Option<Pos2>,
    snap_rename: Option<(usize, String)>,
    snap_preview: Option<usize>,
    /// Ignore le clic de la frame qui vient d'ouvrir l'apercu (sinon il se ferme aussitot).
    snap_preview_guard: bool,
    svg_edit_index: Option<usize>,
    shell_menu_tx: Sender<shellmenu::ShellMenuOutcome>,
    shell_menu_rx: Receiver<shellmenu::ShellMenuOutcome>,
    shell_delete_prompt: Option<(usize, usize, String)>,
    autosort_rx: Receiver<String>,
    /// Chemins du bureau ecrits par Palisades (creation/renommage/collage) a
    /// ignorer par le tri auto du bureau.
    autosort_ignore: autosort::IgnoreSet,
    suspended: bool,
    /// Suspendu automatiquement par le mode Performance (plein écran).
    auto_suspended: bool,
    /// Dernier contrôle de fenêtre plein écran (toutes les 2 s).
    last_fullscreen_check: Instant,
    /// Délai de grâce avant la pause auto en plein écran (début du plein écran continu).
    fullscreen_pending_since: Option<Instant>,
    /// Ratio de mise à l'échelle egui courant (pour les snapshots).
    ui_ppp: f32,
    dash_container_list: bool,
    /// Recherche du dashboard : texte + portée (true = toutes les pages,
    /// false = page courante uniquement).
    dash_search: String,
    /// Recherche locale de la page courante du dashboard (barre en haut).
    dash_page_search: String,
    /// Menu des catégories de la page courante (replié par défaut).
    dash_toc_open: bool,
    /// Catégories dépliées dans ce menu : (page, titre de carte).
    dash_toc_expanded: HashSet<(DashPage, String)>,
    /// Mode strict de la recherche de page : toutes les mots doivent correspondre.
    dash_page_strict: bool,
    /// Type de conteneur cible de la page Defaults (`container`, `android`, `svg`, `portal`).
    dash_default_type: String,
    /// Requête/page associée à `dash_match_index` (reset quand elle change).
    dash_match_key: String,
    /// Index du résultat courant (affiché « 1/5 », « 2/5 »...).
    dash_match_index: usize,
    /// Réglage ciblé (section, libellé) à mettre en surbrillance après navigation.
    dash_highlight_label: Option<(String, String, Instant)>,
    /// Réglage (section, libellé) vers lequel défiler au prochain rendu.
    dash_scroll_label: Option<(String, String)>,
    menu_rect: Option<Rect>,
    portal_cache: HashMap<String, (Instant, Vec<Item>)>,
    quit_requested: bool,
    restore_phase: u8,
    /// Reaffirmation differee du placement de l'overlay apres Win+D (le shell
    /// remonte le bureau quelques centaines de ms apres l'evenement).
    overlay_restack_deadline: Option<Instant>,
    overlay_restack_left: u8,
    lock_new_pw: String,
    lock_confirm_pw: String,
    /// Animations de hauteur (collapse/expand) des containers.
    container_anims: anim::HeightAnimator,
    /// Progression 0..1 d'ouverture/fermeture du panneau Android.
    android_anim: anim::ExpandAnimator,
    /// Vrai pendant le repli animé du panneau Android (`open_android` reste Some).
    android_closing: bool,
    /// Buffer de renommage inline du titre du panneau Android ouvert.
    android_rename: Option<String>,
    frame_stats: framestats::FrameStats,
    /// Profilage temporaire (PALISADES_PROFILE=1) : décomposition frame overlay.
    prof_enabled: bool,
    prof_prev_start: Option<Instant>,
    prof_prev_end: Option<Instant>,
    prof_prev_update_end: Option<Instant>,
    prof_prev_upd_ms: f64,
    prof_prev_anim: bool,
    /// Minuteries de repli auto-hide par container (id -> départ du délai).
    auto_hide_leave: HashMap<String, Instant>,
    /// Dernière activité de chaque container Private Box déverrouillé.
    unlocked_at: HashMap<String, Instant>,
    /// Container en cours de drag et guides d'aimantation (snap).
    drag_idx: Option<usize>,
    /// Container dragué à la frame précédente (pour résoudre l'anti-collision au relâchement).
    drag_last: Option<usize>,
    snap_guides: Option<(Option<f32>, Option<f32>)>,
    /// Origine du drag : (x, y du container, curseur egui au départ). La position
    /// proposée se recalcule depuis cette origine pour que l'aimant ne décale
    /// jamais le container par rapport au curseur.
    drag_origin: Option<(f32, f32, Pos2)>,
    /// Origine du resize d'un conteneur classique : (index, largeur, hauteur,
    /// curseur egui au départ). La taille se recalcule depuis cette origine pour
    /// que l'aimant sur la grille d'icônes ne ramène pas chaque frame à la même
    /// valeur quand la souris bouge par petits pas.
    resize_origin: Option<(usize, ResizeEdge, f32, f32, f32, f32, Pos2)>,
    /// Index du container curtain en cours de drag (affiché en bande fermée
    /// pendant le déplacement, puis ré-ancré au bord le plus proche au relâchement).
    curtain_drag: Option<usize>,
    /// Auto-backup config (5 min) + export/import config JSON.
    last_backup: Instant,
    config_io_path: String,
    config_io_msg: String,
    /// Dialogue modal Export/Import selectif (ouvert depuis Backup & Admin).
    config_io_dialog: Option<ConfigIoDialog>,
    /// Hotkeys globaux (hook clavier) : chord normalisé -> action.
    hotkey_sig: String,
    hotkey_targets: HashMap<String, HotkeyAction>,
    /// Macro en cours d'enregistrement de raccourci (index dans config.macros).
    macro_recording: Option<usize>,
    /// Capture egui de secours du raccourci (si le hook clavier global ne
    /// recoit rien, ex. focus dashboard) : touches vues et encore enfoncees.
    macro_record_egui: EguiRecord,
    /// Fenetre plein ecran Ambient ouverte (false apres fermeture Esc/X, le
    /// plugin reste actif et sa page accessible ; bouton pour la rouvrir).
    ambient_screen_open: bool,
    /// Transition plein ecran Ambient : etat visible precedent + fondu de fermeture.
    ambient_screen_visible: bool,
    ambient_closing: bool,
    /// Dernier rafraîchissement automatique des scores ESPN.
    last_football_refresh: Instant,
    /// Création/suppression de thèmes XAML depuis le dashboard.
    new_theme_name: String,
    theme_status: String,
    /// Sélections des combos Themes Manager (apply / create source).
    theme_source_idx: Option<usize>,
    /// Conteneurs coches pour l'application d'un theme (IDs de conteneurs).
    theme_checked: HashSet<String>,
    /// Plugin sélectionné dans Plugins Manager.
    plugin_selected: Option<usize>,
    /// Activité de la recherche inline (inactivité 3 s = fermeture .NET).
    search_activity: HashMap<String, Instant>,
    /// Renommage inline d'un widget (double-clic sur le titre du wrapper).
    editing_widget_title: Option<(usize, String)>,
    /// Popup de couleurs du Post-it : (index gadget, 0 fond / 1 texte).
    postit_menu: Option<(usize, u8)>,
    /// Couche bureau : icônes non assignées affichées sur l'overlay.
    desktop_icons: Vec<DesktopIcon>,
    /// Sélection multiple de raccourcis par conteneur (index dans shortcuts).
    container_selected: HashMap<usize, HashSet<usize>>,
    /// Rectangle de sélection en cours dans un conteneur : (idx, début, fin).
    container_rect_sel: Option<(usize, Pos2, Pos2)>,
    /// Drag en cours de raccourcis sélectionnés.
    shortcut_drag: Option<ShortcutDrag>,
    /// Conteneur survolé comme cible de dépôt pendant un drag de raccourcis.
    shortcut_drop_target: Option<usize>,
    /// Point d'insertion entre deux raccourcis pendant un drag :
    /// (conteneur, index d'insertion avant retrait, marqueur écran).
    shortcut_insert: Option<(usize, usize, Rect)>,
    /// Rectangles écran des raccourcis dessinés cette frame (idx -> [(orig, rect)]).
    container_item_rects: HashMap<usize, Vec<(usize, Rect)>>,
    /// Zone de contenu (marquee) de chaque conteneur / panneau Android.
    container_content_rects: HashMap<usize, Rect>,
    /// Panneau Android ouvert : (idx, rect du panneau en coordonnées écran).
    android_panel_rect: Option<(usize, Rect)>,
    /// Conteneur / dossier Android sélectionné au clic sur l'overlay (touche Suppr).
    overlay_sel_container: Option<usize>,
    desktop_selected: HashSet<String>,
    desktop_drag: Option<DesktopDrag>,
    desktop_last_click: Option<(String, Instant)>,
    /// Derniere molette utilisee pour le double-clic molette (bascule bureau).
    desk_wheel_last: Option<(i8, Instant)>,
    /// Fondu enchaine entre scenes Ambient (horaires / manuelles / None).
    ambient_fade: crate::window::ambient::AmbientFade,
    /// Ambient overlay rendu dans une fenetre opaque differee (hors overlay
    /// transparent) : etat partage avec le callback du viewport.
    ambient_deferred: AmbientDeferredSlot,
    /// Vrai quand la scene overlay est deleguee au viewport differe.
    ambient_overlay_external: bool,
    /// Fenetre differee stylée/placee derriere l'overlay.
    ambient_deferred_styled: bool,
    /// Dernier intervalle de frame pousse au viewport differe (reveil immediat
    /// quand la cadence change, ex. sortie du throttle d'inactivite).
    ambient_deferred_wake_us: u64,
    /// Icône bureau à lancer au relâchement (mode « un seul clic »).
    desktop_press_launch: Option<String>,
    desktop_scan_at: Instant,
    /// Tracé au clic gauche sur le bureau vide → rectangle → menu de création.
    draw_rect: Option<(Pos2, Pos2)>,
    /// Menu de création : position d'ouverture + rectangle tracé (None = clic droit).
    draw_rect_menu: Option<(Pos2, Option<Rect>)>,
    /// Toast « Copied / Copied shortcut » affiché au point de collage puis fondu.
    paste_toast: Option<PasteToast>,
    /// Horloge des effets transitoires (pop/wiggle/pulse) par clé.
    fx: anim::Fx,
    /// Fantômes animés des éléments qui viennent d'être supprimés.
    delete_ghosts: Vec<DeleteGhost>,
    /// Fantômes de suppression dans la fenêtre dashboard (coord. dashboard).
    dash_delete_ghosts: Vec<DeleteGhost>,
    /// Petit toast de confirmation animé dans le dashboard (texte, début).
    dash_toast: Option<(String, Instant)>,
    /// Dernier rectangle cadre connu de chaque conteneur (coord. overlay).
    container_frame_rects: HashMap<usize, Rect>,
    /// Menu contextuel d'une icône du bureau : (position, chemin du fichier).
    desktop_menu: Option<(Pos2, String)>,
    /// Renommage inline d'une icône du bureau.
    desktop_rename: Option<DesktopRename>,
    /// Menu contextuel de la barre Now Playing (dessiné dans l'overlay plein écran).
    np_bar_menu: Option<Pos2>,
    /// Drag horizontal de la barre Now Playing : (curseur overlay x, gauche initiale).
    np_bar_drag: Option<(f32, f32)>,
    /// Resize de la barre Now Playing : (curseur overlay x, largeur initiale).
    np_bar_resize: Option<(f32, f32)>,
    /// Menu contextuel de l'Island : (position, déployé, widget actif).
    island_menu: Option<(Pos2, bool, String)>,
    /// Contexte egui de l'overlay (pour réveiller le menu depuis les autres viewports).
    overlay_ctx: Option<egui::Context>,
    /// Container source sélectionné pour « copier les réglages ».
    copy_source_container: Option<usize>,
    /// Container existant choisi comme base des defaults dans la page Defaults.
    default_source_container: Option<usize>,
    /// Textures du dashboard (logo Palisades + icônes de navigation + aperçus).
    dash_logo: HashMap<String, egui::TextureHandle>,
    /// Capture une image du bureau à chaque snapshot (désactivé en tests).
    screenshots_enabled: bool,
    /// Début de sortie du pointeur hors d'un menu ouvert (fermeture auto 300 ms).
    menu_outside_since: Option<Instant>,
    /// Début du fade-out du menu contextuel overlay (le menu reste dessiné
    /// avec une opacité décroissante jusqu'à la fin, puis les états sont vidés).
    menu_fade_start: Option<Instant>,
    // Note: desktop icon grid helpers are free functions below (DESKTOP_ICON_W/H grid).
}
fn hash_bytes(b: &[u8]) -> u64 {
    let mut h: u64 = b.len() as u64 ^ 0x9E3779B97F4A7C15;
    for &x in b.iter().take(64).chain(b.iter().rev().take(64)) {
        h = (h ^ x as u64).wrapping_mul(0x100000001B3);
    }
    h}
fn semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("semibold".into()))
}

/// Bas de la zone de travail (hors barre des tâches) exprimé dans l'unité de
/// `screen_h` (points egui en production, taille synthétique en test).
fn overlay_work_bottom(screen_h: f32) -> f32 {
    let phys_h = dwm::screen_size().1 as f32;
    if phys_h > 0.0 {
        (dwm::work_area_bottom() as f32 * (screen_h / phys_h)).clamp(1.0, screen_h)
    } else {
        screen_h
    }
}

/// DǸcision de pause auto en plein Ǹcran avec dǸlai de grǢce : il faut
/// `delay` de plein Ǹcran continu pour suspendre ; si le plein Ǹcran disparaǩt
/// avant, l'attente est annulǸe (retour `(false, None)`).
fn fullscreen_grace_decision(
    enabled: bool,
    fullscreen: bool,
    delay: Duration,
    pending_since: Option<Instant>,
    now: Instant,
) -> (bool, Option<Instant>) {
    if !enabled || !fullscreen {
        return (false, None);
    }
    let since = pending_since.unwrap_or(now);
    if delay.is_zero() || now.saturating_duration_since(since) >= delay {
        (true, None)
    } else {
        (false, Some(since))
    }
}

fn truncate_name(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() > max {
        let mut out: String = chars.iter().take(max).collect();
        out.push('…');
        out
    } else {
        s.to_string()
    }}
fn category_color(cat: &str) -> Color32 {
    match cat {
        "Applications" => Color32::from_rgb(59, 130, 246),
        "Images" => Color32::from_rgb(168, 85, 247),
        "Music" => Color32::from_rgb(34, 197, 94),
        "Archives" => Color32::from_rgb(245, 158, 11),
        "Documents" => Color32::from_rgb(239, 68, 68),
        "Links" => Color32::from_rgb(20, 184, 166),
        "Folders" => Color32::from_rgb(234, 179, 8),
        _ => Color32::from_rgb(107, 114, 128),
    }}
/// Nom court lisible d'un AUMID d'application media (ex. "Spotify.exe").
fn short_app_name(aumid: &str) -> String {
    aumid.rsplit(['\\', '/', '!', '_'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(aumid)
        .trim_end_matches(".exe")
        .to_string()}
fn is_lnk(item: &Item) -> bool {
    !item.shortcut_path.is_empty() || item.launch_path().to_lowercase().ends_with(".lnk")}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn local_offset_secs() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now_utc = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let lt = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    let local_as_utc = days_from_civil(lt.wYear as i64, lt.wMonth as i64, lt.wDay as i64) * 86400
        + lt.wHour as i64 * 3600
        + lt.wMinute as i64 * 60
        + lt.wSecond as i64;
    local_as_utc - now_utc
}

fn format_local_datetime(utc_secs: i64) -> String {
    let secs = utc_secs + local_offset_secs();
    let days = secs.div_euclid(86400);
    let sod = secs.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        y,
        m,
        d,
        sod / 3600,
        (sod % 3600) / 60
    )
}

fn item_is_link(item: &Item) -> bool {
    item.is_url || (!item.url_target.is_empty() && item.shortcut_path.is_empty())
}

fn item_date_label(item: &Item) -> String {
    if item_is_link(item) {
        return "Link".to_string();
    }
    let path = if !item.shortcut_path.is_empty() {
        &item.shortcut_path
    } else {
        &item.target_path
    };
    if path.is_empty() {
        return String::new();
    }
    let Ok(meta) = std::fs::metadata(path).or_else(|_| std::fs::symlink_metadata(path)) else {
        return String::new();
    };
    let Ok(modified) = meta.modified() else {
        return String::new();
    };
    let secs = match modified.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    };
    format_local_datetime(secs)
}

/// Charge Segoe UI depuis Windows. Sans ça egui utilise sa police par défaut
/// et le rendu ne ressemble pas au WPF d'origine (qui est en Segoe UI).
fn install_system_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe_ui".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            family.insert(0, "segoe_ui".to_owned());
        }
    }
    // Segoe UI Symbol en secours : couvre ★ ☆ ● ⚽ ⟳ ⏸ ▶ ⏮ ⏭ 🔍 🔊, etc.
    // (sans lui, ces glyphes rendent en carrés « tofu » dans les widgets).
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\seguisym.ttf") {
        fonts.font_data.insert(
            "segoe_ui_symbol".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            let pos = if family.first().map(|f| f == "segoe_ui").unwrap_or(false) {
                1
            } else {
                0
            };
            family.insert(pos, "segoe_ui_symbol".to_owned());
        }
    }
    // Microsoft YaHei en secours : sans police CJK, les noms chinois (icones
    // du bureau, raccourcis, noms de fichiers) rendent en cases vides/points.
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\msyh.ttc") {
        fonts.font_data.insert(
            "microsoft_yahei".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            if let Some(list) = fonts.families.get_mut(&family) {
                list.push("microsoft_yahei".to_owned());
            }
        }
    }
    // Famille "semibold" (Segoe UI Semibold) pour les titres du dashboard,
    // avec les polices de secours de la famille proportionnelle par défaut.
    let mut semibold: Vec<String> = Vec::new();
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\seguisb.ttf") {
        fonts
            .font_data
            .insert("segoe_ui_semibold".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        semibold.push("segoe_ui_semibold".to_owned());
    }
    let fallback = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    semibold.extend(fallback.clone());
    fonts
        .families
        .insert(egui::FontFamily::Name("semibold".into()), semibold);
    // Famille "light" (Segoe UI Light) pour l'heure du gadget Clock (.NET).
    let mut light: Vec<String> = Vec::new();
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeuil.ttf") {
        fonts
            .font_data
            .insert("segoe_ui_light".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        light.push("segoe_ui_light".to_owned());
    }
    light.extend(fallback);
    fonts
        .families
        .insert(egui::FontFamily::Name("light".into()), light);
    ctx.set_fonts(fonts);}
/// Logo Palisades officiel (assets/logo.png) décodé en icône de fenêtre
/// (barre des tâches Windows) pour tous les viewports.
fn app_icon_data() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../assets/logo.png")).ok()?;
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    })}
fn with_logo_icon(builder: egui::ViewportBuilder) -> egui::ViewportBuilder {
    match app_icon_data() {
        Some(icon) => builder.with_icon(icon),
        None => builder,
    }}
fn draw_item_icon(
    ui: &mut egui::Ui,
    item: &Item,
    icons: &mut IconCache,
    icon_size: f32,) -> egui::Response {
    let size = icon_size.clamp(14.0, 96.0);
    if let Some(t) = icons.get(ui.ctx(), &item.icon_source()) {
        let img = egui::Image::from_texture(t)
            .fit_to_exact_size(egui::vec2(size, size))
            .sense(Sense::click());
        ui.add(img)
    } else {
        let initials: String = item.display_name().chars().take(2).collect::<String>().to_uppercase();
        let label = if initials.is_empty() { "?".to_string() } else { initials };
        ui.add(
            egui::Button::new(egui::RichText::new(label).color(Color32::WHITE).size((size * 0.38).max(10.0)))
                .fill(category_color(item.category()))
                .corner_radius(egui::CornerRadius::same(6))
                .min_size(egui::vec2(size, size)),
        )
    }}
/// Dégradé linéaire façon LinearGradientBrush WPF (angle en degrés) sur un
/// rectangle arrondi. Maillage en éventail depuis le centre : coins exacts,
/// aucune bande visible (contraste avec les bandes de rects de l'ancienne version).
fn gradient_rounded_rect(
    painter: &egui::Painter,
    rect: Rect,
    cr: CornerRadius,
    start: Color32,
    end: Color32,
    angle_deg: f32,) {
    use std::f32::consts::PI;
    if rect.width() <= 0.5 || rect.height() <= 0.5 {
        return;
    }
    let rad = angle_deg.to_radians();
    let (cos, sin) = (rad.cos(), rad.sin());
    let center = rect.center();
    let hw = (rect.width() * 0.5).max(0.001);
    let hh = (rect.height() * 0.5).max(0.001);
    let color_at = |p: Pos2| {
        let t = (0.5 + 0.5 * (((p.x - center.x) / hw) * cos + ((p.y - center.y) / hh) * sin))
            .clamp(0.0, 1.0);
        theme::lerp_color(start, end, t)
    };
    let max_r = rect.width().min(rect.height()) * 0.5;
    let corners: [(Pos2, f32, f32, f32); 4] = [
        (Pos2::new(rect.left(), rect.top()), cr.nw as f32, PI, 1.5 * PI),
        (Pos2::new(rect.right(), rect.top()), cr.ne as f32, 1.5 * PI, 2.0 * PI),
        (Pos2::new(rect.right(), rect.bottom()), cr.se as f32, 0.0, 0.5 * PI),
        (Pos2::new(rect.left(), rect.bottom()), cr.sw as f32, 0.5 * PI, PI),
    ];
    let mut pts: Vec<Pos2> = Vec::with_capacity(40);
    for (corner, r, a0, a1) in corners {
        let r = r.clamp(0.0, max_r);
        if r <= 0.5 {
            pts.push(corner);
            continue;
        }
        let cx = corner.x + if corner.x <= center.x { r } else { -r };
        let cy = corner.y + if corner.y <= center.y { r } else { -r };
        for i in 0..=5 {
            let a = a0 + (a1 - a0) * (i as f32 / 5.0);
            pts.push(Pos2::new(cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    pts.dedup_by(|a, b| (*a - *b).length() < 0.25);
    if pts.len() < 3 {
        painter.rect_filled(rect, cr, start);
        return;
    }
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color_at(center));
    for p in &pts {
        mesh.colored_vertex(*p, color_at(*p));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + ((i + 1) % n));
    }
    painter.add(egui::Shape::mesh(mesh));}
/// Couleurs (début, fin, dégradé actif) du fond d'un panneau Android ouvert.
/// Sans override, l'alpha suit `android_panel_background_opacity` (comme le .NET).
fn android_panel_fill_colors(
    c: &crate::core::container::Container,
    alpha_override: Option<f32>,
) -> (Color32, Color32, bool) {
    let base = theme::parse_color(&c.android_panel_background_color, 1.0);
    let alpha = match alpha_override {
        Some(a) => a.clamp(0.0, 1.0),
        None => {
            (c.android_panel_background_opacity.clamp(0.0, 100.0) / 100.0)
                * (base.a() as f32 / 255.0)
        }
    }
    .clamp(0.0, 1.0);
    let a8 = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
    let start = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), a8);
    let end = match c
        .android_panel_gradient_end_color
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| theme::parse_color(s, 1.0))
    {
        Some(ec) => Color32::from_rgba_unmultiplied(ec.r(), ec.g(), ec.b(), a8),
        // Comme le .NET : assombrit la couleur de départ (facteur 0.6).
        None => Color32::from_rgba_unmultiplied(
            (base.r() as f32 * 0.6) as u8,
            (base.g() as f32 * 0.6) as u8,
            (base.b() as f32 * 0.6) as u8,
            a8,
        ),
    };
    (start, end, c.android_panel_gradient_enabled)
}
/// Couleurs de la tuile Android fermée : même teinte/dégradé que le panneau,
/// alpha 230 × opacité de la tuile fermée (comme AndroidTileBackgroundBrush .NET).
fn android_tile_fill_colors(
    c: &crate::core::container::Container,
    closed_alpha: f32,
) -> (Color32, Color32, bool) {
    let base = theme::parse_color(&c.android_panel_background_color, 1.0);
    let a8 = (230.0 * closed_alpha.clamp(0.0, 1.0)).round().clamp(0.0, 255.0) as u8;
    let start = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), a8);
    let end = match c
        .android_panel_gradient_end_color
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| theme::parse_color(s, 1.0))
    {
        Some(ec) => Color32::from_rgba_unmultiplied(ec.r(), ec.g(), ec.b(), a8),
        None => Color32::from_rgba_unmultiplied(
            (base.r() as f32 * 0.6) as u8,
            (base.g() as f32 * 0.6) as u8,
            (base.b() as f32 * 0.6) as u8,
            a8,
        ),
    };
    (start, end, c.android_panel_gradient_enabled)
}
/// Cellule de raccourci : géométrie reprise de ContainerControl.xaml
/// (Border Margin=4 Padding=4,2 / CornerRadius=6 / hover #25FFFFFF,
/// icône Grid Margin=4,2,4,4, libellé Segoe UI 10 px limité à la largeur de l'icône).
fn draw_item_cell(
    ui: &mut egui::Ui,
    item: &Item,
    icons: &mut IconCache,
    icon_size: f32,
    max_lines: usize,
    open_on_double_click: bool,
    label_color: Color32,
    theme_color: Option<Color32>,
    selected: bool,
    show_arrow: bool,
    fx: Option<f32>,
    launch_fx: Option<f32>,
) -> (Option<ItemAction>, Rect) {
    let mut action = None;
    let icon_sz = icon_size.clamp(14.0, 96.0);
    let max_lines = max_lines.clamp(1, 3);
    let label_h = match max_lines {
        1 => 16.0,
        2 => 30.0,
        _ => 44.0,
    };
    // Border Margin=4 (x2) + Padding 4,2 (x2) + Grid Margin 4,2,4,4 + label + 2
    let cell_w = icon_sz + 16.0;
    let cell_h = 8.0 + 2.0 + 4.0 + icon_sz + 4.0 + label_h + 2.0;
    let (outer, resp) = ui.allocate_exact_size(egui::vec2(cell_w, cell_h), Sense::click());
    let inner = outer.shrink(4.0);
    let painter = ui.painter().clone();
    if selected {
        let (r, g, b) = theme_color
            .map(|c| (c.r(), c.g(), c.b()))
            .unwrap_or((125, 211, 252));
        painter.rect_filled(inner, CornerRadius::same(6), Color32::from_rgba_unmultiplied(r, g, b, 70));
    } else if resp.hovered() {
        painter.rect_filled(inner, CornerRadius::same(6), Color32::from_rgba_unmultiplied(255, 255, 255, 0x25));
    }
    let base_icon_rect = Rect::from_min_size(
        Pos2::new(inner.left() + 4.0, inner.top() + 2.0 + 4.0 - 2.0),
        egui::vec2(icon_sz, icon_sz),
    );
    let (fx_dx, icon_rect) = match fx {
        Some(p) => {
            let scale = 0.45 + 0.55 * anim::ease_out_back((p / 0.5).clamp(0.0, 1.0));
            let dx = anim::wiggle(p, 2.5, 5.0);
            let r = Rect::from_center_size(
                base_icon_rect.center() + Vec2::new(dx, 0.0),
                base_icon_rect.size() * scale,
            );
            let a = ((1.0 - p).clamp(0.0, 1.0) * 180.0) as u8;
            painter.rect_stroke(
                inner.expand(2.0),
                CornerRadius::same(8),
                Stroke::new(2.0, Color32::from_rgba_unmultiplied(125, 211, 252, a)),
                egui::StrokeKind::Inside,
            );
            (dx, r)
        }
        None => (0.0, base_icon_rect),
    };
    let icon_rect = match launch_fx {
        // Petit rebond d'icône au lancement (enfoncement puis retour).
        Some(p) => {
            let s = 1.0 - 0.18 * (p * std::f32::consts::PI).sin();
            Rect::from_center_size(icon_rect.center(), icon_rect.size() * s)
        }
        None => icon_rect,
    };
    if let Some(t) = icons.get(ui.ctx(), &item.icon_source()) {
        painter.image(
            t.id,
            icon_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            theme_color.unwrap_or(Color32::WHITE),
        );
    } else {
        let initials: String = item.display_name().chars().take(2).collect::<String>().to_uppercase();
        painter.rect_filled(
            icon_rect,
            CornerRadius::same(6),
            theme_color
                .map(|c| Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 230))
                .unwrap_or_else(|| category_color(item.category())),
        );
        painter.text(
            icon_rect.center(),
            Align2::CENTER_CENTER,
            if initials.is_empty() { "?".to_string() } else { initials },
            FontId::proportional((icon_sz * 0.38).max(10.0)),
            Color32::WHITE,
        );
    }
    if show_arrow && is_lnk(item) {
        let p = icon_rect.left_bottom();
        let r = Rect::from_min_size(Pos2::new(p.x + 1.0, p.y - 11.0), egui::vec2(10.0, 10.0));
        painter.rect_filled(r, CornerRadius::same(2), Color32::from_rgba_unmultiplied(255, 255, 255, 230));
        let arrow_stroke = Stroke::new(1.2, Color32::BLACK);
        painter.line_segment(
            [Pos2::new(r.left() + 2.5, r.bottom() - 2.5), Pos2::new(r.right() - 2.5, r.top() + 2.5)],
            arrow_stroke,
        );
        painter.line_segment(
            [Pos2::new(r.right() - 5.0, r.top() + 2.5), Pos2::new(r.right() - 2.5, r.top() + 2.5)],
            arrow_stroke,
        );
        painter.line_segment(
            [Pos2::new(r.right() - 2.5, r.top() + 2.5), Pos2::new(r.right() - 2.5, r.bottom() - 5.0)],
            arrow_stroke,
        );
    }
    // Libellé centré, largeur = icône, 1..3 lignes avec ellipsis au-delà.
    let label_rect = Rect::from_min_size(
        Pos2::new(inner.left() + 4.0, base_icon_rect.bottom() + 4.0),
        egui::vec2(icon_sz, label_h),
    );
    let mut job = egui::text::LayoutJob::simple(
        item.display_name(),
        FontId::proportional(10.0),
        label_color,
        icon_sz.max(20.0),
    );
    job.wrap.max_rows = max_lines;
    job.wrap.break_anywhere = max_lines == 1;
    job.wrap.overflow_character = Some('…');
    job.halign = egui::Align::Center;
    let galley = ui.painter().layout_job(job);
    let ly = label_rect.top() + ((label_h - galley.size().y) * 0.5).max(0.0);
    ui.painter().galley(
        Pos2::new(label_rect.center().x + fx_dx, ly),
        galley,
        label_color,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.double_clicked() || (resp.clicked() && !open_on_double_click) {
        action = Some(ItemAction::Launch);
    } else if resp.clicked() {
        action = Some(ItemAction::Select);
    }
    if resp.secondary_clicked() {
        action = Some(ItemAction::Context);
    }
    (action, outer)
}
fn read_folder_items(path: &str) -> Vec<Item> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(path) {
        for entry in rd.flatten().take(300) {
            let p = entry.path();
            out.push(Item {
                name: entry.file_name().to_string_lossy().to_string(),
                target_path: p.to_string_lossy().to_string(),
                ..Default::default()
            });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out}
// ----- Easing du panneau Android (équivalents WPF CubicEase/BackEase/ElasticEase) -----
fn android_cubic_inout(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}
fn android_cubic_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}
fn android_smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn android_back_out(t: f32) -> f32 {
    // WPF BackEase EaseOut, Amplitude 0.25.
    let t = t.clamp(0.0, 1.0);
    let a = 0.25f32;
    1.0 + (a + 1.0) * (t - 1.0).powi(3) + a * (t - 1.0).powi(2)
}
fn android_elastic_out(t: f32) -> f32 {
    // Approximation EaseOut élastique (oscillations 2, springiness 4).
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        1.0 - 2.0f32.powf(-4.0 * t) * (t * 2.0 * std::f32::consts::TAU).cos()
    }
}
impl PalisadesApp {
    /// Applique une action du menu contextuel d'un container. Retourne true si
    /// la boucle des containers doit s'arrêter (container supprimé / dupliqué).
    fn start_title_edit(&mut self, idx: usize) {
        if let Some(c) = self.config.containers.get(idx) {
            self.editing_title = Some((idx, c.name.clone()));
            self.edit_focus_pending = true;
        }
    }
    fn apply_container_menu_action(&mut self, idx: usize, ma: ContainerMenuAction) -> bool {
        if idx >= self.config.containers.len() {
            return false;
        }
        match ma {
            ContainerMenuAction::ToggleLock => {
                self.config.containers[idx].is_locked = !self.config.containers[idx].is_locked;
            }
            ContainerMenuAction::ToggleAutoHide => {
                self.config.containers[idx].auto_hide = !self.config.containers[idx].auto_hide;
            }
            ContainerMenuAction::ToggleCurtain => {
                self.config.containers[idx].is_curtain_mode = !self.config.containers[idx].is_curtain_mode;
            }
            ContainerMenuAction::Rename => {
                self.start_title_edit(idx);
            }
            ContainerMenuAction::EditProperties => {
                self.selected_container = Some(idx);
                self.selected_gadget = None;
                self.dash_page = DashPage::Containers;
                self.dashboard_open = true;
                self.dashboard_focus = 3;
            }
            ContainerMenuAction::Duplicate => {
                let mut dup = self.config.containers[idx].clone();
                dup.id = crate::core::container::new_id();
                dup.x += 30.0;
                dup.y += 30.0;
                self.config.containers.push(dup);
                self.mark_dirty();
                return true;
            }
            ContainerMenuAction::DuplicateWithoutShortcuts => {
                let mut dup = self.config.containers[idx].clone();
                dup.id = crate::core::container::new_id();
                dup.x += 30.0;
                dup.y += 30.0;
                dup.shortcuts.clear();
                dup.encrypted_shortcuts = None;
                self.config.containers.push(dup);
                self.mark_dirty();
                return true;
            }
            ContainerMenuAction::Delete => {
                if let Some(r) = self.container_ghost_rect(idx) {
                    self.spawn_delete_ghost(r);
                }
                let removed_id = self.config.containers[idx].id.clone();
                self.config.containers.remove(idx);
                self.container_selected.clear();
                self.container_rect_sel = None;
                self.shortcut_drag = None;
                if self.open_android.as_deref() == Some(removed_id.as_str()) {
                    self.open_android = None;
                    self.android_closing = false;
                    self.android_rename = None;
                }
                self.overlay_sel_container = None;
                self.mark_dirty();
                return true;
            }
            ContainerMenuAction::NewFolder => self.create_portal_new(idx, "folder"),
            ContainerMenuAction::NewTxt => self.create_portal_new(idx, "txt"),
            ContainerMenuAction::NewZip => self.create_portal_new(idx, "zip"),
        }
        self.mark_dirty();
        false
    }
    /// Index du conteneur dont la zone de contenu contient `pos` (panneau
    /// Android prioritaire car dessiné au premier plan).
    fn shortcut_content_zone_at(&self, pos: Pos2) -> Option<usize> {
        if let Some((ci, pr)) = self.android_panel_rect {
            if pr.contains(pos) {
                return if self
                    .container_content_rects
                    .get(&ci)
                    .map_or(false, |z| z.contains(pos))
                {
                    Some(ci)
                } else {
                    None
                };
            }
        }
        for ci in (0..self.config.containers.len()).rev() {
            if let Some(z) = self.container_content_rects.get(&ci) {
                if z.contains(pos) {
                    return Some(ci);
                }
            }
        }
        None
    }
    /// Raccourci sous `pos` : (index conteneur, index d'origine du raccourci).
    fn shortcut_item_at(&self, pos: Pos2) -> Option<(usize, usize)> {
        if let Some((ci, pr)) = self.android_panel_rect {
            if pr.contains(pos) {
                if let Some(rects) = self.container_item_rects.get(&ci) {
                    for (orig, r) in rects {
                        if r.contains(pos) {
                            return Some((ci, *orig));
                        }
                    }
                }
                return None;
            }
        }
        for ci in (0..self.config.containers.len()).rev() {
            if let Some(rects) = self.container_item_rects.get(&ci) {
                for (orig, r) in rects {
                    if r.contains(pos) {
                        return Some((ci, *orig));
                    }
                }
            }
        }
        None
    }
    fn container_locked_private(&self, ci: usize) -> bool {
        self.config
            .containers
            .get(ci)
            .map_or(false, |c| c.is_password_locked && !self.unlocked.contains(&c.id))
    }
    /// Vrai si `pos` est sur un Private Box verrouille (ecran de mot de passe).
    fn locked_private_box_at(&self, pos: Pos2, sw: f32, sh: f32) -> bool {
        let wb = overlay_work_bottom(sh);
        for (i, c) in self.config.containers.iter().enumerate() {
            if !self.container_locked_private(i) || !c.is_visible || c.is_android_folder {
                continue;
            }
            let open = self.open_curtains.contains(&c.id);
            let (rx, ry, rw, rh) = overlay::container_rect(c, open, sw, sh, wb);
            let ch = if c.is_expanded {
                c.height
            } else {
                c.collapsed_height.max(36.0)
            };
            let r = Rect::from_min_size(Pos2::new(rx, ry), Vec2::new(rw, ch.max(rh)));
            if r.contains(pos) {
                return true;
            }
        }
        false
    }
    fn shortcut_drop_target_at(&self, pos: Pos2, sw: f32, sh: f32) -> Option<usize> {
        if let Some((ci, r)) = self.android_panel_rect {
            if r.contains(pos) {
                return Some(ci);
            }
        }
        let wb = overlay_work_bottom(sh);
        for (i, c) in self.config.containers.iter().enumerate() {
            if !c.is_visible || self.container_locked_private(i) {
                continue;
            }
            if c.is_android_folder {
                let tr = Rect::from_min_size(
                    Pos2::new(c.x, c.y),
                    Vec2::new(c.width.max(48.0), c.height.max(48.0)),
                );
                if tr.contains(pos) {
                    return Some(i);
                }
                continue;
            }
            let open = self.open_curtains.contains(&c.id);
            let (rx, ry, rw, rh) = overlay::container_rect(c, open, sw, sh, wb);
            let ch = if c.is_expanded {
                c.height
            } else {
                c.collapsed_height.max(36.0)
            };
            let r = Rect::from_min_size(Pos2::new(rx, ry), Vec2::new(rw, ch.max(rh)));
            if r.contains(pos) {
                return Some(i);
            }
        }
        None
    }
    /// Position d'insertion d'un drag de raccourcis dans un conteneur (ou le
    /// panneau Android ouvert) : (conteneur, index avant retrait des éléments
    /// déplacés, marqueur écran). `None` hors zone de contenu ou portail.
    fn shortcut_insertion_target(
        &self,
        pos: Pos2,
        drag: &ShortcutDrag,
    ) -> Option<(usize, usize, Rect)> {
        let mut target: Option<usize> = None;
        if let Some((ci, pr)) = self.android_panel_rect {
            if pr.contains(pos)
                && self.container_content_rects.get(&ci).is_some_and(|z| z.contains(pos))
            {
                target = Some(ci);
            }
        }
        if target.is_none() {
            for ci in (0..self.config.containers.len()).rev() {
                if let Some(z) = self.container_content_rects.get(&ci) {
                    if z.contains(pos) {
                        target = Some(ci);
                        break;
                    }
                }
            }
        }
        let ti = target?;
        let c = self.config.containers.get(ti)?;
        if !c.folder_portal_path.trim().is_empty() {
            return None;
        }
        let zone = *self.container_content_rects.get(&ti)?;
        let drag_set: HashSet<usize> = drag.indices.iter().copied().collect();
        let rects: Vec<(usize, Rect)> = self
            .container_item_rects
            .get(&ti)
            .map(|v| {
                v.iter()
                    .filter(|(orig, _)| !(ti == drag.source && drag_set.contains(orig)))
                    .copied()
                    .collect()
            })
            .unwrap_or_default();
        if rects.is_empty() {
            if ti == drag.source && c.shortcuts.len() <= drag.indices.len() {
                return None;
            }
            // Conteneur vide : insertion au début, marqueur en haut à gauche.
            let marker = Rect::from_min_max(
                Pos2::new(zone.left() + 4.0, zone.top() + 3.0),
                Pos2::new(
                    (zone.left() + 120.0).min(zone.right() - 4.0),
                    zone.top() + 7.0,
                ),
            );
            return Some((ti, 0, marker));
        }
        // Élément le plus proche : insertion avant ou après selon la position.
        let mut best_i = 0usize;
        let mut best_d = f32::MAX;
        let mut before = true;
        for (i, (_orig, r)) in rects.iter().enumerate() {
            if r.contains(pos) {
                best_i = i;
                before = pos.x < r.center().x;
                break;
            }
            let d = (pos - r.center()).length_sq();
            if d < best_d {
                best_d = d;
                best_i = i;
                before = pos.y < r.top() || (pos.y <= r.bottom() && pos.x < r.center().x);
            }
        }
        let disp_pos = if before { best_i } else { best_i + 1 };
        let insert_idx = if disp_pos < rects.len() {
            rects[disp_pos].0
        } else {
            rects.last().map(|(o, _)| *o + 1).unwrap_or(0)
        }
        .min(c.shortcuts.len());
        let anchor_i = if disp_pos < rects.len() {
            disp_pos
        } else {
            rects.len() - 1
        };
        let anchor = rects[anchor_i].1;
        let marker = if anchor.width() > anchor.height() * 1.6 {
            let y = if before {
                anchor.top() - 2.0
            } else {
                anchor.bottom() + 2.0
            };
            Rect::from_min_max(
                Pos2::new(anchor.left(), y - 2.0),
                Pos2::new(anchor.right(), y + 2.0),
            )
        } else {
            let x = if before {
                anchor.left() - 4.0
            } else {
                anchor.right() + 4.0
            };
            Rect::from_min_max(
                Pos2::new(x - 2.0, anchor.top()),
                Pos2::new(x + 2.0, anchor.bottom()),
            )
        };
        Some((ti, insert_idx, marker))
    }
    fn container_frame_rect(&self, ci: usize, sw: f32, sh: f32) -> Option<Rect> {
        let c = self.config.containers.get(ci)?;
        if c.is_android_folder {
            if let Some((pi, r)) = self.android_panel_rect {
                if pi == ci {
                    return Some(r);
                }
            }
            return Some(Rect::from_min_size(
                Pos2::new(c.x, c.y),
                Vec2::new(c.width.max(48.0), c.height.max(48.0)),
            ));
        }
        let open = self.open_curtains.contains(&c.id);
        let wb = overlay_work_bottom(sh);
        let (rx, ry, rw, rh) = overlay::container_rect(c, open, sw, sh, wb);
        let ch = if c.is_expanded {
            c.height
        } else {
            c.collapsed_height.max(36.0)
        };
        Some(
            Rect::from_min_size(Pos2::new(rx, ry), Vec2::new(rw, ch.max(rh))).shrink(7.0),
        )
    }
    /// Garantit que l'item existe comme icône du bureau (fichier sur le
    /// bureau) et enregistre sa position de dépôt. Retourne son chemin.
    fn ensure_item_on_desktop(
        &mut self,
        item: &Item,
        drop_pos: Pos2,
        n: usize,
        sw: f32,
        sh: f32,
    ) -> Option<String> {
        let desktop_dirs: Vec<PathBuf> = Self::desktop_dirs();
        let is_on_desktop = |p: &str| -> bool {
            if p.is_empty() {
                return false;
            }
            let path = std::path::Path::new(p);
            if !path.exists() {
                return false;
            }
            path.parent()
                .map(|par| {
                    let ps = par.to_string_lossy().to_lowercase();
                    desktop_dirs
                        .iter()
                        .any(|d| d.to_string_lossy().to_lowercase() == ps)
                })
                .unwrap_or(false)
        };
        let path = if is_on_desktop(&item.shortcut_path) {
            item.shortcut_path.clone()
        } else if is_on_desktop(&item.target_path) {
            item.target_path.clone()
        } else {
            let dir = desktop_dirs.first()?;
            let target = if item.is_url {
                item.url_target.clone()
            } else if !item.target_path.is_empty() {
                item.target_path.clone()
            } else {
                item.launch_path()
            };
            let source = if !item.shortcut_path.is_empty() {
                item.shortcut_path.clone()
            } else {
                item.target_path.clone()
            };
            shell::create_shortcut_on_desktop(
                dir,
                &item.display_name(),
                &target,
                &item.arguments,
                &item.working_directory,
                &item.icon_path,
                item.is_url,
                &source,
            )?
        };
        let px = (drop_pos.x - 40.0 + (n % 3) as f32 * 24.0)
            .clamp(0.0, (sw - DESKTOP_ICON_W).max(0.0));
        let py = (drop_pos.y - 45.0 + (n / 3) as f32 * 24.0)
            .clamp(0.0, (sh - DESKTOP_ICON_H).max(0.0));
        autosort::mark_ignored(&self.autosort_ignore, &path);
        self.config.desktop_icon_positions.insert(path.clone(), [px, py]);
        Some(path)
    }
    /// Cible de dépôt sous le curseur pour un drag d'icônes du bureau.
    fn desktop_drop_target_at(
        &self,
        pos: Pos2,
        sw: f32,
        sh: f32,
        dragging: &HashSet<String>,
    ) -> Option<DropTarget> {
        if let Some(ci) = self.container_at_drop_pos_for_desktop(pos, sw, sh) {
            let c = &self.config.containers[ci];
            if !c.folder_portal_path.trim().is_empty() {
                return Some(DropTarget::Portal(ci));
            }
            return Some(DropTarget::Container(ci));
        }
        self.desktop_icon_drop_target_at(pos, dragging)
    }
    fn container_at_drop_pos_for_desktop(&self, pos: Pos2, sw: f32, sh: f32) -> Option<usize> {
        let wb = overlay_work_bottom(sh);
        for (i, c) in self.config.containers.iter().enumerate().rev() {
            if !c.is_visible || self.container_locked_private(i) {
                continue;
            }
            let r = if c.is_android_folder {
                Rect::from_min_size(
                    Pos2::new(c.x, c.y),
                    Vec2::new(c.width.max(48.0), c.height.max(48.0)),
                )
            } else {
                let open = self.open_curtains.contains(&c.id) || c.is_curtain_pinned;
                let (rx, ry, rw, rh) = overlay::container_rect(c, open, sw, sh, wb);
                Rect::from_min_size(Pos2::new(rx, ry), Vec2::new(rw, rh))
            };
            if r.contains(pos) {
                return Some(i);
            }
        }
        None
    }
    fn desktop_icon_drop_target_at(
        &self,
        pos: Pos2,
        dragging: &HashSet<String>,
    ) -> Option<DropTarget> {
        for ic in &self.desktop_icons {
            if dragging.contains(&ic.path) {
                continue;
            }
            if Self::desktop_icon_rect(ic.pos).contains(pos) {
                if is_recycle_bin_path(&ic.path) {
                    return Some(DropTarget::RecycleBin);
                }
                if std::path::Path::new(&ic.path).is_dir() {
                    return Some(DropTarget::Folder(ic.path.clone()));
                }
            }
        }
        None
    }
    fn remove_desktop_icons_for_paths(&mut self, paths: &[String]) {
        let removed: HashSet<String> = paths.iter().map(|p| p.to_lowercase()).collect();
        if removed.is_empty() {
            return;
        }
        self.desktop_icons
            .retain(|i| !removed.contains(&i.path.to_lowercase()));
        self.desktop_selected
            .retain(|p| !removed.contains(&p.to_lowercase()));
        for p in paths {
            self.config.desktop_icon_positions.remove(p);
        }
    }
    fn move_desktop_paths_into(&mut self, dir: &str, paths: &[String], sw: f32, sh: f32) -> bool {
        let valid: Vec<String> = paths
            .iter()
            .filter(|p| {
                !is_recycle_bin_path(p)
                    && !path_within(p, dir)
                    && std::path::Path::new(p).exists()
                    && !std::path::Path::new(dir).is_file()
            })
            .cloned()
            .collect();
        if valid.is_empty() {
            return false;
        }
        let ok = shell::move_paths_into(dir, &valid);
        if ok || valid.iter().any(|p| !std::path::Path::new(p).exists()) {
            self.remove_desktop_icons_for_paths(&valid);
            self.portal_cache.remove(dir);
            self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
            self.mark_dirty();
            true
        } else {
            false
        }
    }
    fn drop_desktop_paths_on_target(
        &mut self,
        target: &DropTarget,
        paths: &[String],
        sw: f32,
        sh: f32,
    ) -> bool {
        if paths.is_empty() {
            return false;
        }
        match target {
            DropTarget::RecycleBin => {
                let mut gone = Vec::new();
                for p in paths {
                    if is_recycle_bin_path(p) {
                        continue;
                    }
                    if shell::recycle_path(p) {
                        gone.push(p.clone());
                    }
                }
                if gone.is_empty() {
                    return false;
                }
                self.remove_desktop_icons_for_paths(&gone);
                self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
                self.mark_dirty();
                true
            }
            DropTarget::Folder(dir) => self.move_desktop_paths_into(dir, paths, sw, sh),
            DropTarget::Portal(ci) => {
                let dir = self
                    .config
                    .containers
                    .get(*ci)
                    .map(|c| c.folder_portal_path.trim().to_string())
                    .unwrap_or_default();
                if dir.is_empty() {
                    return false;
                }
                self.move_desktop_paths_into(&dir, paths, sw, sh)
            }
            DropTarget::Container(ci) => {
                if *ci >= self.config.containers.len() || self.container_locked_private(*ci) {
                    return false;
                }
                let mut removed_any = false;
                for p in paths {
                    if is_recycle_bin_path(p) {
                        continue;
                    }
                    if let Some(idx) = self.desktop_icons.iter().position(|i| &i.path == p) {
                        let item = self.desktop_icons.remove(idx).item;
                        self.config.containers[*ci].shortcuts.push(item);
                        self.desktop_selected.remove(p);
                        self.config.desktop_icon_positions.remove(p);
                        removed_any = true;
                    }
                }
                if removed_any {
                    self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
                    self.mark_dirty();
                }
                removed_any
            }
        }
    }
    fn drop_items_into_folder(
        &mut self,
        src: usize,
        src_portal: bool,
        idxs: &[usize],
        items: &[Item],
        dest: &str,
    ) -> bool {
        if dest.is_empty() || !std::path::Path::new(dest).is_dir() {
            return false;
        }
        let desktop_before = if Self::is_desktop_dir(dest) {
            Some(Self::desktop_entry_paths())
        } else {
            None
        };
        if src_portal {
            let paths: Vec<String> = items
                .iter()
                .filter_map(|it| {
                    let p = if !it.shortcut_path.is_empty() {
                        it.shortcut_path.clone()
                    } else {
                        it.target_path.clone()
                    };
                    if !p.is_empty()
                        && !path_within(&p, dest)
                        && std::path::Path::new(&p).exists()
                    {
                        Some(p)
                    } else {
                        None
                    }
                })
                .collect();
            if paths.is_empty() {
                return false;
            }
            let ok = shell::move_paths_into(dest, &paths);
            let src_dir = self
                .config
                .containers
                .get(src)
                .map(|c| c.folder_portal_path.trim().to_string())
                .unwrap_or_default();
            if !src_dir.is_empty() {
                self.portal_cache.remove(&src_dir);
            }
            self.portal_cache.remove(dest);
            self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
            if ok || paths.iter().any(|p| !std::path::Path::new(p).exists()) {
                self.ignore_new_desktop_paths(desktop_before.as_ref());
                self.container_selected.remove(&src);
                self.selected_item = None;
                self.mark_dirty();
                true
            } else {
                false
            }
        } else {
            let mut done_orig: Vec<usize> = Vec::new();
            let mut real_todo: Vec<(usize, String)> = Vec::new();
            for (&orig, it) in idxs.iter().zip(items.iter()) {
                let sc = it.shortcut_path.clone();
                if !sc.is_empty() && std::path::Path::new(&sc).is_file() && !path_within(&sc, dest)
                {
                    real_todo.push((orig, sc));
                    continue;
                }
                let target = if it.is_url {
                    it.url_target.clone()
                } else if !it.target_path.is_empty() {
                    it.target_path.clone()
                } else {
                    it.launch_path()
                };
                let source = if !it.shortcut_path.is_empty() {
                    it.shortcut_path.clone()
                } else {
                    it.target_path.clone()
                };
                if shell::create_shortcut_on_desktop(
                    std::path::Path::new(dest),
                    &it.display_name(),
                    &target,
                    &it.arguments,
                    &it.working_directory,
                    &it.icon_path,
                    it.is_url,
                    &source,
                )
                .is_some()
                {
                    done_orig.push(orig);
                }
            }
            if !real_todo.is_empty() {
                let paths: Vec<String> = real_todo.iter().map(|(_, p)| p.clone()).collect();
                if shell::move_paths_into(dest, &paths) {
                    for (orig, _) in real_todo {
                        done_orig.push(orig);
                    }
                } else {
                    for (orig, p) in real_todo {
                        if !std::path::Path::new(&p).exists() {
                            done_orig.push(orig);
                        }
                    }
                }
            }
            if done_orig.is_empty() {
                return false;
            }
            self.ignore_new_desktop_paths(desktop_before.as_ref());
            done_orig.sort_unstable();
            done_orig.dedup();
            for &orig in done_orig.iter().rev() {
                if orig < self.config.containers[src].shortcuts.len() {
                    self.config.containers[src].shortcuts.remove(orig);
                }
            }
            self.portal_cache.remove(dest);
            self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
            self.container_selected.remove(&src);
            self.selected_item = None;
            self.mark_dirty();
            true
        }
    }
    fn finish_shortcut_drag(&mut self, drag: &ShortcutDrag, pos: Pos2, sw: f32, sh: f32) {
        let src = drag.source;
        if src >= self.config.containers.len() {
            return;
        }
        // Deposer sur un Private Box verrouille ne doit ni y ecrire en clair ni
        // basculer le raccourci sur le bureau : on annule le depot.
        if self.locked_private_box_at(pos, sw, sh) {
            return;
        }
        let src_portal = !self.config.containers[src].folder_portal_path.trim().is_empty();
        let portal_items = if src_portal {
            let c = self.config.containers[src].clone();
            self.portal_items_if_any(&c).unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut idxs = drag.indices.clone();
        idxs.sort_unstable();
        idxs.dedup();
        if src_portal {
            idxs.retain(|&i| i < portal_items.len());
        } else {
            idxs.retain(|&i| i < self.config.containers[src].shortcuts.len());
        }
        if idxs.is_empty() {
            return;
        }
        let items: Vec<Item> = if src_portal {
            idxs.iter().map(|&i| portal_items[i].clone()).collect()
        } else {
            idxs.iter()
                .map(|&i| self.config.containers[src].shortcuts[i].clone())
                .collect()
        };
        let insert_hint = self.shortcut_insertion_target(pos, drag);
        let container_target = self.shortcut_drop_target_at(pos, sw, sh);
        let target = if let Some(ti) = container_target {
            if ti >= self.config.containers.len() {
                return;
            }
            if ti == src {
                // Dépôt dans son propre conteneur : réordonnancement si le
                // pointeur est dans la zone de contenu (entre deux raccourcis).
                if !src_portal && insert_hint.as_ref().is_some_and(|(h, _, _)| *h == ti) {
                    DropTarget::Container(ti)
                } else {
                    return;
                }
            } else if !self.config.containers[ti].folder_portal_path.trim().is_empty() {
                DropTarget::Portal(ti)
            } else {
                DropTarget::Container(ti)
            }
        } else {
            if !src_portal && insert_hint.as_ref().is_some_and(|(h, _, _)| *h == src) {
                // Panneau Android ouvert : le pointeur est dans le panneau,
                // hors de la tuile, donc pas dans shortcut_drop_target_at.
                let ti = src;
                let hint_idx = insert_hint.map(|(_, i, _)| i);
                let mut moved = Vec::new();
                for &orig in idxs.iter().rev() {
                    if orig < self.config.containers[src].shortcuts.len() {
                        moved.push(self.config.containers[src].shortcuts.remove(orig));
                    }
                }
                moved.reverse();
                let at0 = hint_idx
                    .map(|idx| {
                        let removed_before = idxs.iter().filter(|&&o| o < idx).count();
                        idx.saturating_sub(removed_before)
                    })
                    .unwrap_or(self.config.containers[ti].shortcuts.len());
                for (k, it) in moved.into_iter().enumerate() {
                    let at = (at0 + k).min(self.config.containers[ti].shortcuts.len());
                    self.config.containers[ti].shortcuts.insert(at, it);
                }
                self.container_selected.remove(&src);
                self.selected_item = None;
                self.mark_dirty();
                return;
            }
            match self.desktop_icon_drop_target_at(pos, &HashSet::new()) {
                Some(t) => t,
                None => {
                    if src_portal {
                        let Some(dir) = Self::desktop_dirs().into_iter().next() else {
                            return;
                        };
                        let dest = dir.to_string_lossy().to_string();
                        let _ = self.drop_items_into_folder(src, true, &idxs, &items, &dest);
                    } else {
                        let mut moved_any = false;
                        let mut n = 0usize;
                        for &orig in idxs.iter().rev() {
                            let item = self.config.containers[src].shortcuts[orig].clone();
                            if self.ensure_item_on_desktop(&item, pos, n, sw, sh).is_some() {
                                self.config.containers[src].shortcuts.remove(orig);
                                moved_any = true;
                                n += 1;
                            }
                        }
                        if moved_any {
                            self.container_selected.remove(&src);
                            self.selected_item = None;
                            self.refresh_desktop_icons(sw, sh);
                            self.mark_dirty();
                        }
                    }
                    return;
                }
            }
        };
        match target {
            DropTarget::Container(ti) => {
                let hint_idx = insert_hint
                    .as_ref()
                    .filter(|(h, _, _)| *h == ti)
                    .map(|(_, i, _)| *i);
                if src_portal {
                    if let Some(idx) = hint_idx {
                        let at0 = idx.min(self.config.containers[ti].shortcuts.len());
                        for (k, it) in items.into_iter().enumerate() {
                            let at = (at0 + k).min(self.config.containers[ti].shortcuts.len());
                            self.config.containers[ti].shortcuts.insert(at, it);
                        }
                    } else {
                        self.config.containers[ti].shortcuts.extend(items);
                    }
                } else {
                    let mut moved = Vec::new();
                    for &orig in idxs.iter().rev() {
                        if orig < self.config.containers[src].shortcuts.len() {
                            moved.push(self.config.containers[src].shortcuts.remove(orig));
                        }
                    }
                    moved.reverse();
                    if let Some(idx) = hint_idx {
                        let at0 = if ti == src {
                            let removed_before = idxs.iter().filter(|&&o| o < idx).count();
                            idx.saturating_sub(removed_before)
                        } else {
                            idx
                        };
                        for (k, it) in moved.into_iter().enumerate() {
                            let at = (at0 + k).min(self.config.containers[ti].shortcuts.len());
                            self.config.containers[ti].shortcuts.insert(at, it);
                        }
                    } else {
                        self.config.containers[ti].shortcuts.extend(moved);
                    }
                }
                self.container_selected.remove(&src);
                if ti != src {
                    self.container_selected.remove(&ti);
                }
                self.selected_item = None;
                self.mark_dirty();
            }
            DropTarget::Portal(ti) => {
                let dest = self.config.containers[ti].folder_portal_path.trim().to_string();
                let _ = self.drop_items_into_folder(src, src_portal, &idxs, &items, &dest);
            }
            DropTarget::Folder(dir) => {
                let _ = self.drop_items_into_folder(src, src_portal, &idxs, &items, &dir);
            }
            DropTarget::RecycleBin => {
                if src_portal {
                    let mut any = false;
                    for it in &items {
                        let p = if !it.shortcut_path.is_empty() {
                            it.shortcut_path.clone()
                        } else {
                            it.target_path.clone()
                        };
                        if !p.is_empty() && shell::recycle_path(&p) {
                            any = true;
                        }
                    }
                    if any {
                        let src_dir = self.config.containers[src].folder_portal_path.clone();
                        self.portal_cache.remove(src_dir.trim());
                        self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
                    }
                    self.container_selected.remove(&src);
                    self.selected_item = None;
                    if any {
                        self.mark_dirty();
                    }
                } else {
                    let mut recycled_any = false;
                    for it in &items {
                        let candidate = if !it.shortcut_path.is_empty()
                            && std::path::Path::new(&it.shortcut_path).exists()
                        {
                            it.shortcut_path.clone()
                        } else if !it.target_path.is_empty() {
                            it.target_path.clone()
                        } else {
                            String::new()
                        };
                        if !candidate.is_empty()
                            && path_is_desktop_child(&candidate)
                            && shell::recycle_path(&candidate)
                        {
                            recycled_any = true;
                        }
                    }
                    let mut removed_any = false;
                    for &orig in idxs.iter().rev() {
                        if orig < self.config.containers[src].shortcuts.len() {
                            self.config.containers[src].shortcuts.remove(orig);
                            removed_any = true;
                        }
                    }
                    self.container_selected.remove(&src);
                    self.selected_item = None;
                    if recycled_any {
                        self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
                    }
                    if removed_any || recycled_any {
                        self.mark_dirty();
                    }
                }
            }
        }
    }
    /// Couleur effective des raccourcis d'un conteneur : son propre theme s'il
    /// est defini, sinon le theme global (couleur personnalisee + teinte,
    /// saturation et luminosite).
    fn resolve_shortcut_theme(
        &self,
        c: &crate::core::container::Container,
    ) -> Option<egui::Color32> {
        if c.shortcut_theme.trim().is_empty() {
            theme::resolve_shortcut_color(
                &self.config.settings.shortcut_theme,
                &self.config.settings.shortcut_color,
                self.config.settings.shortcut_hue,
                self.config.settings.shortcut_saturation,
                self.config.settings.shortcut_brightness,
            )
        } else {
            theme::resolve_shortcut_color(
                &c.shortcut_theme,
                &c.shortcut_color,
                c.shortcut_hue,
                c.shortcut_saturation,
                c.shortcut_brightness,
            )
        }
    }
    fn shortcut_pointer(&mut self, ctx: &egui::Context, pointer: Pos2, sw: f32, sh: f32) {
        let (pressed, released, down, ctrl) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.pointer.primary_down(),
                i.modifiers.ctrl || i.modifiers.command,
            )
        });
        let pos = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(pointer);
        if pressed {
            if let Some((ci, orig)) = self.shortcut_item_at(pos) {
                self.desktop_selected.clear();
                self.overlay_sel_container = None;
                let portal = self
                    .config
                    .containers
                    .get(ci)
                    .map(|c| !c.folder_portal_path.trim().is_empty())
                    .unwrap_or(true);
                if portal {
                    let mut s = HashSet::new();
                    s.insert(orig);
                    self.container_selected.insert(ci, s);
                    self.selected_item = Some((ci, orig));
                    self.shortcut_drag = Some(ShortcutDrag {
                        source: ci,
                        indices: vec![orig],
                        start: pos,
                        pos,
                        moved: false,
                    });
                } else if ctrl {
                    let set = self.container_selected.entry(ci).or_default();
                    if set.contains(&orig) {
                        set.remove(&orig);
                    } else {
                        set.insert(orig);
                    }
                    self.selected_item = Some((ci, orig));
                } else {
                    let already = self
                        .container_selected
                        .get(&ci)
                        .map_or(false, |s| s.contains(&orig));
                    if !already {
                        let mut s = HashSet::new();
                        s.insert(orig);
                        self.container_selected.insert(ci, s);
                    }
                    self.selected_item = Some((ci, orig));
                    let indices: Vec<usize> = self
                        .container_selected
                        .get(&ci)
                        .map(|s| s.iter().copied().collect())
                        .unwrap_or_else(|| vec![orig]);
                    self.shortcut_drag = Some(ShortcutDrag {
                        source: ci,
                        indices,
                        start: pos,
                        pos,
                        moved: false,
                    });
                }
            } else if let Some(ci) = self.shortcut_content_zone_at(pos) {
                // Ne pas démarrer le rectangle de sélection de raccourcis sur
                // les bandes de redimensionnement d'un conteneur (sinon étirer
                // le bord bas dessine un rectangle sur l'overlay).
                let on_resize_edge = self
                    .config
                    .containers
                    .get(ci)
                    .map(|c| {
                        if c.is_android_folder || c.is_locked {
                            return false;
                        }
                        let r = if c.is_curtain_mode {
                            let (x, y, w, h) =
                                overlay::container_rect(c, true, sw, sh, overlay_work_bottom(sh));
                            Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h))
                        } else {
                            let h = if c.is_expanded {
                                c.height
                            } else {
                                c.collapsed_height.max(36.0)
                            };
                            Rect::from_min_size(Pos2::new(c.x, c.y), Vec2::new(c.width, h))
                        };
                        let near_left = pos.x <= r.left() + 14.0;
                        let near_top = pos.y <= r.top() + 14.0;
                        let near_bottom = pos.y >= r.bottom() - 14.0;
                        let near_right = pos.x >= r.right() - 14.0;
                        let near_corner = pos.x >= r.right() - 28.0 && pos.y >= r.bottom() - 28.0;
                        near_left || near_top || near_bottom || near_right || near_corner
                    })
                    .unwrap_or(false);
                if !on_resize_edge && self.resize_origin.is_none() {
                    self.container_rect_sel = Some((ci, pos, pos));
                    self.container_selected.remove(&ci);
                    self.selected_item = None;
                    self.desktop_selected.clear();
                    self.overlay_sel_container = None;
                }
            }
        }
        if down {
            if self.resize_origin.is_some() {
                self.container_rect_sel = None;
            }
            if let Some((ci, start, _end)) = self.container_rect_sel {
                self.container_rect_sel = Some((ci, start, pos));
                let r = Rect::from_two_pos(start, pos);
                if r.width() >= 5.0 || r.height() >= 5.0 {
                    let hits: HashSet<usize> = self
                        .container_item_rects
                        .get(&ci)
                        .map(|rects| {
                            rects
                                .iter()
                                .filter(|(_, rr)| rr.intersects(r))
                                .map(|(o, _)| *o)
                                .collect()
                        })
                        .unwrap_or_default();
                    self.container_selected.insert(ci, hits);
                }
            }
            if let Some(drag) = self.shortcut_drag.as_mut() {
                drag.pos = pos;
                if (pos - drag.start).length() > 6.0 {
                    drag.moved = true;
                }
            }
        }
        self.shortcut_drop_target = if self.shortcut_drag.as_ref().map_or(false, |d| d.moved) {
            self.shortcut_drop_target_at(pos, sw, sh)
        } else {
            None
        };
        let insert_now = if let Some(d) = self.shortcut_drag.as_ref().filter(|d| d.moved) {
            self.shortcut_insertion_target(pos, d)
        } else {
            None
        };
        self.shortcut_insert = insert_now;
        if released {
            if let Some((ci, start, end)) = self.container_rect_sel.take() {
                let r = Rect::from_two_pos(start, end);
                if r.width() >= 5.0 || r.height() >= 5.0 {
                    let mut hits: HashSet<usize> = HashSet::new();
                    if let Some(rects) = self.container_item_rects.get(&ci) {
                        for (orig, rr) in rects {
                            if rr.intersects(r) {
                                hits.insert(*orig);
                            }
                        }
                    }
                    self.container_selected.insert(ci, hits);
                    if let Some(first) = self
                        .container_selected
                        .get(&ci)
                        .and_then(|s| s.iter().next().copied())
                    {
                        self.selected_item = Some((ci, first));
                    } else {
                        self.selected_item = None;
                    }
                }
            }
            if let Some(drag) = self.shortcut_drag.take() {
                if drag.moved {
                    self.finish_shortcut_drag(&drag, pos, sw, sh);
                }
            }
            self.shortcut_drop_target = None;
            self.shortcut_insert = None;
        }
    }
    fn paint_shortcut_interactions(&self, ctx: &egui::Context, sw: f32, sh: f32) {
        // Pas de contour visuel autour du conteneur sélectionné : la sélection
        // sert uniquement à la touche Suppr (style des raccourcis conservé).
        let no_anim = anim::disabled();
        if let Some((_ci, a, b)) = self.container_rect_sel {
            let r = Rect::from_two_pos(a, b);
            if r.width() > 0.5 || r.height() > 0.5 {
                let pulse = if no_anim {
                    0.5
                } else {
                    let t = ctx.input(|i| i.time) as f32;
                    0.5 + 0.5 * (t * 7.0).sin()
                };
                let p = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    Id::new("container_sel_rect"),
                ));
                p.rect_filled(
                    r,
                    CornerRadius::ZERO,
                    Color32::from_rgba_unmultiplied(255, 255, 255, (24.0 + 14.0 * pulse) as u8),
                );
                p.rect_stroke(
                    r,
                    CornerRadius::ZERO,
                    Stroke::new(
                        1.0,
                        Color32::from_rgba_unmultiplied(255, 255, 255, (135.0 + 65.0 * pulse) as u8),
                    ),
                    egui::StrokeKind::Inside,
                );
            }
            if !no_anim {
                ctx.request_repaint();
            }
        }
        if let Some(drag) = &self.shortcut_drag {
            if drag.moved {
                if let Some(ti) = self.shortcut_drop_target {
                    if let Some(r) = self.container_frame_rect(ti, sw, sh) {
                        let pulse = if no_anim {
                            0.5
                        } else {
                            0.5 + 0.5 * (ctx.input(|i| i.time) as f32 * 8.0).sin()
                        };
                        let p = ctx.layer_painter(egui::LayerId::new(
                            egui::Order::Tooltip,
                            Id::new("shortcut_drop_hl"),
                        ));
                        p.rect_stroke(
                            r,
                            CornerRadius::same(6),
                            Stroke::new(
                                2.0,
                                Color32::from_rgba_unmultiplied(
                                    0x7D,
                                    0xD3,
                                    0xFC,
                                    (175.0 + 70.0 * pulse) as u8,
                                ),
                            ),
                            egui::StrokeKind::Inside,
                        );
                        if !no_anim {
                            ctx.request_repaint();
                        }
                    }
                }
                if let Some((_ti, _idx, marker)) = self.shortcut_insert {
                    let pulse = if no_anim {
                        0.5
                    } else {
                        0.5 + 0.5 * (ctx.input(|i| i.time) as f32 * 9.0).sin()
                    };
                    let p = ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Tooltip,
                        Id::new("shortcut_insert_marker"),
                    ));
                    p.rect_filled(
                        marker.expand(1.5 + 1.5 * pulse),
                        CornerRadius::same(4),
                        Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, (60.0 + 70.0 * pulse) as u8),
                    );
                    p.rect_filled(marker, CornerRadius::same(2), Color32::WHITE);
                    if !no_anim {
                        ctx.request_repaint();
                    }
                }
                let p = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    Id::new("shortcut_drag_ghost"),
                ));
                let n = drag.indices.len();
                let label = if n == 1 {
                    self.config
                        .containers
                        .get(drag.source)
                        .and_then(|c| c.shortcuts.get(drag.indices[0]))
                        .map(|it| it.display_name())
                        .unwrap_or_else(|| crate::i18n::tr("1 item"))
                } else {
                    crate::i18n::tr_fmt("{} items", &[n.to_string()])
                };
                let galley = p.layout_no_wrap(label, FontId::proportional(12.0), Color32::WHITE);
                // Lévitation : petit flottement vertical + ombre portée.
                let t = if no_anim {
                    0.0
                } else {
                    ctx.input(|i| i.time) as f32
                };
                let bob = if no_anim {
                    -4.0
                } else {
                    -4.0 + (t * 11.0).sin() * 2.2
                };
                let size = Vec2::new(galley.size().x + 22.0, galley.size().y + 12.0);
                let r = Rect::from_min_size(
                    Pos2::new(drag.pos.x + 14.0, drag.pos.y + 8.0 + bob),
                    size,
                );
                p.rect_filled(
                    r.translate(Vec2::new(0.0, 5.0)),
                    CornerRadius::same(8),
                    Color32::from_black_alpha(85),
                );
                p.rect_filled(r, CornerRadius::same(8), Color32::from_rgba_unmultiplied(0x15, 0x1B, 0x22, 0xF0));
                let glow = if no_anim {
                    0.5
                } else {
                    0.5 + 0.5 * (t * 8.0).sin()
                };
                p.rect_stroke(
                    r,
                    CornerRadius::same(8),
                    Stroke::new(
                        1.4,
                        Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, (185.0 + 60.0 * glow) as u8),
                    ),
                    egui::StrokeKind::Inside,
                );
                p.galley(
                    Pos2::new(r.left() + 11.0, r.center().y - galley.size().y * 0.5),
                    galley,
                    Color32::WHITE,
                );
                if !no_anim {
                    ctx.request_repaint();
                }
            }
        }
    }
    /// Panneau Android ouvert : backdrop (Panel/FullScreen, Color/Darkening),
    /// animation (Scale/Fade/Zoom/SlideUp/Elastic), titre centré (double-clic
    /// renommage), grille d'apps défilante (clic = lancer + fermer, clic droit =
    /// menu shell Windows), clic fond/hors panneau = fermer.
    /// Folder Portal : si `folder_portal_path` est renseigné, les items
    /// viennent du dossier (cache 10 s), y compris pour un Android Folder.
    fn portal_items_if_any(&mut self, c: &Container) -> Option<Vec<Item>> {
        if !c.folder_portal_path.trim().is_empty() {
            let key = c.folder_portal_path.clone();
            let needs = match self.portal_cache.get(&key) {
                Some((t, _)) => t.elapsed() >= Duration::from_secs(10),
                None => true,
            };
            if needs {
                let items = read_folder_items(&key);
                self.portal_cache.insert(key.clone(), (Instant::now(), items));
            }
            Some(
                self.portal_cache
                    .get(&key)
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default(),
            )
        } else {
            None
        }
    }
    fn draw_android_panel(&mut self, ctx: &egui::Context, idx: usize, sw: f32, sh: f32) {
        let Some(c) = self.config.containers.get(idx).cloned() else {
            self.open_android = None;
            self.android_closing = false;
            self.android_rename = None;
            return;
        };
        let portal_items = self.portal_items_if_any(&c);
        // Filtre recherche + type (mêmes règles que les conteneurs classiques).
        let item_allowed = |it: &Item| -> bool {
            if c.filter_enabled && !c.filter_pattern.trim().is_empty() {
                let p = c.filter_pattern.trim().to_lowercase();
                if !it.display_name().to_lowercase().contains(&p)
                    && !it.launch_path().to_lowercase().contains(&p)
                {
                    return false;
                }
            }
            if !c.filter_type.is_empty() && c.filter_type != "All" && it.category() != c.filter_type {
                return false;
            }
            true
        };
        let panel_entries: Vec<(usize, Item)> = if let Some(items) = portal_items {
            items
                .into_iter()
                .enumerate()
                .filter(|(_, it)| item_allowed(it))
                .collect()
        } else {
            c.shortcuts
                .iter()
                .enumerate()
                .filter(|(_, it)| item_allowed(it))
                .map(|(i, it)| (i, it.clone()))
                .collect()
        };
        let panel_dates: Vec<String> = if c.view_mode == "DetailsDate" {
            panel_entries
                .iter()
                .map(|(_, it)| self.cached_item_date(it))
                .collect()
        } else {
            Vec::new()
        };
        let search_active = c.show_search && self.search_open.contains(&c.id);
        let filt_p = self.fx.progress(&format!("flt:{}", idx), 0.16);
        let filt_e = filt_p.map(anim::ease_out_cubic).unwrap_or(1.0);
        if filt_p.is_some() {
            ctx.request_repaint();
        }
        let sel_set: HashSet<usize> = self.container_selected.get(&idx).cloned().unwrap_or_default();
        let mut content_zone_frame: Option<Rect> = None;
        let mut item_rects_frame: Vec<(usize, Rect)> = Vec::new();
        let closing = self.android_closing;
        let open_t = self.android_anim.value().clamp(0.0, 1.0);
        let panel_w = c.android_panel_width.clamp(240.0, (sw - 16.0).max(240.0));
        let panel_h = c.android_panel_height.clamp(200.0, (sh - 16.0).max(200.0));
        let tile_c = Pos2::new(c.x + c.width * 0.5, c.y + c.height * 0.5);
        let (mut cx, mut cy) = if c.android_open_at_click {
            (tile_c.x, tile_c.y)
        } else {
            (sw * 0.5, sh * 0.5)
        };
        let clamp_center = |v: f32, area: f32, size: f32| -> f32 {
            let inset = (8.0 + size * 0.5).min(area * 0.5);
            let min = inset;
            let max = area - inset;
            if min >= max { area * 0.5 } else { v.clamp(min, max) }
        };
        cx = clamp_center(cx, sw, panel_w);
        cy = clamp_center(cy, sh, panel_h);
        let final_rect = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(panel_w, panel_h));
        let sc_theme = self.resolve_shortcut_theme(&c);
        let sc_label = sc_theme.unwrap_or(Color32::WHITE);
        let sc_icon = sc_theme.unwrap_or(Color32::WHITE);

        // Backdrop plein écran (mode FullScreen uniquement).
        if c.android_backdrop_mode != "Panel" && !c.android_backdrop_mode.is_empty() {
            let bc = theme::parse_color(&c.android_backdrop_color, 1.0);
            let a = if c.android_backdrop_style == "Color" {
                if closing { 0.0 } else { bc.a() as f32 }
            } else {
                bc.a() as f32 * c.android_backdrop_dim.clamp(0.0, 1.0) * open_t
            };
            if a > 0.5 {
                let bp = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Middle,
                    Id::new("android_backdrop"),
                ));
                bp.rect_filled(
                    ctx.content_rect(),
                    CornerRadius::ZERO,
                    Color32::from_rgba_unmultiplied(bc.r(), bc.g(), bc.b(), a.clamp(0.0, 255.0) as u8),
                );
            }
        }

        // Style d'animation (cale sur le mode du .NET : centré = Fade).
        let style = if c.android_open_at_click {
            c.android_open_animation.as_str()
        } else {
            "Fade"
        };
        let base_op = c.android_open_opacity.clamp(0.0, 100.0) / 100.0;
        let mut scale = 1.0f32;
        let mut trans = Vec2::ZERO;
        let mut op = base_op;
        match style {
            "Zoom" => {
                let z = android_back_out(open_t);
                scale = 0.4 + 0.6 * z;
                op = base_op * android_smooth(open_t / 0.7);
            }
            "SlideUp" => {
                let u = android_cubic_out(open_t);
                trans = Vec2::new(0.0, 80.0 * (1.0 - u));
                op = base_op * android_smooth(open_t);
            }
            "Elastic" => {
                let el = android_elastic_out(open_t);
                scale = 0.3 + 0.7 * el;
                op = base_op * android_smooth(open_t / 0.6);
            }
            "Fade" => {
                op = base_op * android_smooth(open_t);
            }
            _ => {
                // "Scale" : bloom depuis un point (0.02 -> 1), opacité pleine.
                let e = android_cubic_inout(open_t);
                scale = 0.02 + 0.98 * e;
            }
        }
        let mut center = Pos2::new(cx, cy);
        if closing && c.android_open_at_click {
            // Fermeture : le centre glisse vers la tuile et l'opacité fond sur
            // les 45 % finaux (miroir du OnAndroidCloseRenderFrame .NET).
            let e = android_cubic_inout(open_t);
            let k = 1.0 - e;
            center = Pos2::new(cx + (tile_c.x - cx) * k, cy + (tile_c.y - cy) * k);
            op *= (open_t / 0.45).clamp(0.0, 1.0);
        }
        let layer_id = egui::LayerId::new(egui::Order::Foreground, Id::new("android_panel"));
        let mut translation = center.to_vec2() * (1.0 - scale) + trans;
        // Sur l'ouverture, la translation SlideUp s'ajoute au centre fixe.
        ctx.set_transform_layer(
            layer_id,
            egui::emath::TSTransform::new(translation, scale.max(0.001)),
        );

        let mut close_req = false;
        let mut launch_item: Option<Item> = None;
        let mut shell_req: Option<String> = None;
        let mut panel_menu_click = false;
        let mut panel_search_toggle = false;
        let mut panel_search_close = false;
        let mut panel_search_touch = false;
        let mut panel_search_change: Option<String> = None;
        let was_renaming = self.android_rename.is_some();
        let aedit_glow = anim::bool_time(ctx, Id::new(("aedit_glow", idx)), was_renaming, 0.20);
        let mut rename_buf = self.android_rename.clone();
        let mut rename_commit = false;
        let mut rename_cancel = false;
        let title_fs = c.android_header_font_size.clamp(14.0, 40.0);
        let line_h = title_fs * 1.35;
        let title_lines = c.android_title_max_lines() as f32;
        // Bandeau de contrôle présent (hamburger + loupe) selon les réglages du conteneur.
        let show_android_controls = c.show_hamburger || c.show_search;
        let header_h = if c.android_show_header {
            (16.0 + line_h * title_lines + 10.0).max(40.0)
        } else if show_android_controls {
            40.0
        } else {
            0.0
        };
        let android_single_click =
            self.config.settings.containers_single_click || !c.open_on_double_click;
        let icons = &mut self.icons;
        egui::Area::new(Id::new("android_panel"))
            .fixed_pos(final_rect.min)
            .constrain(false)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.multiply_opacity(op.clamp(0.0, 1.0));
                let (panel_rect, _) = ui
                    .allocate_exact_size(Vec2::new(panel_w, panel_h), Sense::hover());
                let p = ui.painter().clone();
                let rad = CornerRadius::same(c.android_panel_corner_radius.clamp(0.0, 60.0) as u8);
                // Ombre portée (approximation du DropShadowEffect 40/6/0.5).
                for (i, a) in [(10.0f32, 18u8), (5.0, 26u8), (0.0, 34u8)] {
                    let sr = panel_rect.translate(Vec2::new(0.0, 6.0)).expand(i);
                    p.rect_filled(
                        sr,
                        CornerRadius::same((rad.nw as f32 + i * 0.5) as u8),
                        Color32::from_rgba_unmultiplied(0, 0, 0, a),
                    );
                }
                let (bgc, endc, gradient_on) = android_panel_fill_colors(&c, None);
                if gradient_on {
                    gradient_rounded_rect(&p, panel_rect, rad, bgc, endc, c.android_panel_gradient_angle);
                } else {
                    p.rect_filled(panel_rect, rad, bgc);
                }
                if c.android_panel_show_border {
                    p.rect_stroke(
                        panel_rect,
                        rad,
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 70)),
                        egui::StrokeKind::Inside,
                    );
                }
                // Clic sur le fond du panneau = fermer (les items/titre ajoutés
                // après interceptent leur propre clic).
                let bg_resp = ui.interact(panel_rect, Id::new(("android_bg", idx)), Sense::click());
                // Boutons du panneau : hamburger (menu) + loupe (recherche).
                let menu_btn = Rect::from_min_size(
                    Pos2::new(panel_rect.left() + 8.0, panel_rect.top() + 5.0),
                    Vec2::new(30.0, 28.0),
                );
                let search_btn = Rect::from_min_size(
                    Pos2::new(panel_rect.right() - 38.0, panel_rect.top() + 5.0),
                    Vec2::new(30.0, 28.0),
                );
                let menu_resp = if c.show_hamburger {
                    ui.interact(menu_btn, Id::new(("android_menu_btn", idx)), Sense::click())
                } else {
                    ui.interact(Rect::NOTHING, Id::new(("android_menu_btn", idx)), Sense::hover())
                };
                let search_resp = if c.show_search {
                    ui.interact(search_btn, Id::new(("android_search_btn", idx)), Sense::click())
                } else {
                    ui.interact(Rect::NOTHING, Id::new(("android_search_btn", idx)), Sense::hover())
                };
                if c.show_hamburger || c.show_search {
                    for (r, resp, shown) in [(menu_btn, &menu_resp, c.show_hamburger), (search_btn, &search_resp, c.show_search)] {
                        if shown && resp.hovered() {
                            p.rect_filled(r, CornerRadius::same(6), Color32::from_rgba_unmultiplied(255, 255, 255, 0x28));
                        }
                    }
                }
                if (c.show_hamburger && menu_resp.hovered()) || (c.show_search && search_resp.hovered()) {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let ctrl_col = Color32::from_rgba_unmultiplied(255, 255, 255, 235);
                if c.show_hamburger {
                    let cx = menu_btn.center().x;
                    for dy in [-4.5f32, 0.0, 4.5] {
                        let y = menu_btn.center().y + dy;
                        p.line_segment(
                            [Pos2::new(cx - 7.0, y), Pos2::new(cx + 7.0, y)],
                            Stroke::new(1.5, ctrl_col),
                        );
                    }
                }
                if c.show_search {
                    let sc = Pos2::new(search_btn.center().x - 1.5, search_btn.center().y - 1.5);
                    let r = 5.0;
                    p.circle_stroke(sc, r, Stroke::new(1.5, ctrl_col));
                    p.line_segment(
                        [Pos2::new(sc.x + r * 0.72, sc.y + r * 0.72), Pos2::new(sc.x + r + 2.5, sc.y + r + 2.5)],
                        Stroke::new(1.5, ctrl_col),
                    );
                }
                if c.show_hamburger && menu_resp.clicked() {
                    panel_menu_click = true;
                }
                if c.show_search && search_resp.clicked() {
                    panel_search_toggle = true;
                }
                let title_left = if c.show_hamburger { 42.0 } else { 8.0 };
                let title_right = if c.show_search { 42.0 } else { 8.0 };
                let title_rect = Rect::from_min_max(
                    Pos2::new(panel_rect.left() + title_left, panel_rect.top() + 10.0),
                    Pos2::new(
                        (panel_rect.right() - title_right).max(panel_rect.left() + title_left + 4.0),
                        (panel_rect.top() + 10.0 + line_h * title_lines).min(panel_rect.bottom() - 8.0),
                    ),
                );
                if search_active {
                    let pill = Rect::from_min_size(
                        Pos2::new(title_rect.left(), panel_rect.top() + 7.0),
                        Vec2::new(title_rect.width().max(40.0), 28.0),
                    );
                    let pill_r = pill.shrink2(Vec2::new(0.0, 1.0));
                    p.rect_filled(pill_r, CornerRadius::same(10), Color32::from_rgba_unmultiplied(255, 255, 255, 0x33));
                    p.rect_stroke(
                        pill_r,
                        CornerRadius::same(10),
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x66)),
                        egui::StrokeKind::Inside,
                    );
                    if let Some(pv) = self.fx.progress(&format!("sfx:{}", c.id), 0.26) {
                        let e = anim::ease_out_cubic(pv);
                        p.rect_stroke(
                            pill_r.expand(1.0 + 6.0 * e),
                            CornerRadius::same(12),
                            Stroke::new(
                                2.0,
                                Color32::from_rgba_unmultiplied(
                                    125,
                                    211,
                                    252,
                                    ((1.0 - pv) * 220.0) as u8,
                                ),
                            ),
                            egui::StrokeKind::Inside,
                        );
                        ctx.request_repaint();
                    }
                    let text_rect = Rect::from_min_max(
                        Pos2::new(pill_r.left() + 8.0, pill_r.top() + 1.0),
                        Pos2::new(pill_r.right() - 6.0, pill_r.bottom() - 1.0),
                    );
                    let mut q = c.filter_pattern.clone();
                    let just_opened = self
                        .search_activity
                        .get(&c.id)
                        .map(|t| t.elapsed() < Duration::from_millis(250))
                        .unwrap_or(false);
                    let out = ui
                        .scope(|ui| {
                            ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
                            ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
                            ui.visuals_mut().widgets.hovered.bg_fill = Color32::TRANSPARENT;
                            ui.visuals_mut().widgets.active.bg_fill = Color32::TRANSPARENT;
                            ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
                            ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
                            ui.visuals_mut().widgets.active.bg_stroke = Stroke::NONE;
                            ui.visuals_mut().selection.bg_fill = Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 90);
                            let te = egui::TextEdit::singleline(&mut q)
                                .frame(egui::Frame::NONE)
                                .desired_width((text_rect.width() - 4.0).max(20.0))
                                .font(FontId::proportional(13.0))
                                .text_color(Color32::WHITE)
                                .hint_text(egui::RichText::new(crate::i18n::tr("Search...")).color(Color32::from_rgba_unmultiplied(255, 255, 255, 120)));
                            let mut r = ui.put(text_rect, te);
                            if just_opened {
                                r.request_focus();
                            }
                            if textedit::context_menu(ui, &r, &mut q, false) {
                                r.mark_changed();
                            }
                            r
                        })
                        .inner;
                    if out.changed() {
                        panel_search_change = Some(q);
                        panel_search_touch = true;
                    }
                    if out.lost_focus() && !just_opened {
                        panel_search_close = true;
                    }
                    let active_this = out.has_focus();
                    let enter_esc = ctx.input(|i| {
                        i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape)
                    });
                    if enter_esc && (active_this || just_opened) {
                        panel_search_close = true;
                    }
                } else if c.android_show_header {
                    if let Some(buf) = rename_buf.as_mut() {
                        let edit_rect = Rect::from_min_size(
                            Pos2::new(panel_rect.left() + 42.0, panel_rect.top() + 8.0),
                            Vec2::new((panel_w - 84.0).max(40.0), line_h + 12.0),
                        );
                        let out = ui
                            .scope(|ui| {
                                ui.visuals_mut().extreme_bg_color = Color32::from_rgb(0x2D, 0x2D, 0x2D);
                                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x7D, 0xD3, 0xFC));
                                ui.put(
                                    edit_rect,
                                    egui::TextEdit::singleline(buf)
                                        .font(semibold(18.0))
                                        .text_color(Color32::WHITE)
                                        .horizontal_align(egui::Align::Center)
                                        .margin(egui::Margin::symmetric(4, 2)),
                                )
                            })
                            .inner;
                        if aedit_glow > 0.01 {
                            ui.painter().rect_stroke(
                                edit_rect.expand(2.0),
                                CornerRadius::same(5),
                                Stroke::new(
                                    1.0 + aedit_glow,
                                    Color32::from_rgba_unmultiplied(
                                        125,
                                        211,
                                        252,
                                        (aedit_glow * 210.0) as u8,
                                    ),
                                ),
                                egui::StrokeKind::Inside,
                            );
                        }
                        if !out.has_focus() && !out.lost_focus() {
                            out.request_focus();
                        }
                        let ctx_changed = textedit::context_menu(ui, &out, buf, false);
                        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
                        let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
                        if esc {
                            rename_cancel = true;
                        } else if enter || (out.lost_focus() && !ctx_changed) {
                            rename_commit = true;
                        }
                    } else {
                        let title_resp = ui.interact(title_rect, Id::new(("android_title", idx)), Sense::click());
                        if title_resp.hovered() {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if title_resp.double_clicked() {
                            rename_buf = Some(c.name.clone());
                        }
                        // Titre strictement limité à N lignes (1..3) avec ellipsis.
                        let max_lines = c.android_title_max_lines();
                        let mut job = egui::text::LayoutJob::simple(
                            c.name.clone(),
                            semibold(title_fs),
                            Color32::WHITE,
                            title_rect.width().max(40.0),
                        );
                        job.wrap.max_rows = max_lines;
                        job.wrap.break_anywhere = max_lines == 1;
                        job.wrap.overflow_character = Some('…');
                        job.halign = egui::Align::Center;
                        let galley = p.layout_job(job);
                        // halign = Center : les glyphes sont déjà centrés autour de x = 0.
                        p.galley(
                            Pos2::new(title_rect.center().x, title_rect.top()),
                            galley,
                            Color32::WHITE,
                        );
                    }
                }
                // Grille des apps (ScrollViewer + WrapPanel).
                let grid = Rect::from_min_max(
                    Pos2::new(panel_rect.left() + 8.0, panel_rect.top() + header_h),
                    Pos2::new(panel_rect.right() - 8.0, panel_rect.bottom() - 8.0),
                );
                if grid.height() > 10.0 && grid.width() > 20.0 {
                    content_zone_frame = Some(Rect::from_min_max(
                        grid.min,
                        Pos2::new((grid.right() - 12.0).max(grid.left()), grid.bottom()),
                    ));
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(grid)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                        |ui| {
                            ui.set_clip_rect(grid.intersect(ui.clip_rect()));
                            egui::ScrollArea::vertical()
                                .id_salt(("android_panel_scroll", idx))
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.multiply_opacity(0.55 + 0.45 * filt_e);
                                    let single_click = android_single_click;
                                    if c.view_mode == "Details" || c.view_mode == "DetailsDate" {
                                        let with_date = c.view_mode == "DetailsDate";
                                        // Affichage ligne par ligne (comme les
                                        // conteneurs classiques en mode Details).
                                        for (pi, (orig, item)) in panel_entries.iter().enumerate() {
                                            let row_w = ui.available_width().max(80.0);
                                            let (row_rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(row_w, 28.0),
                                                Sense::click(),
                                            );
                                            let clipped = row_rect.intersect(ui.clip_rect());
                                            if clipped.is_positive() {
                                                item_rects_frame.push((*orig, clipped));
                                            }
                                            let sel = sel_set.contains(orig)
                                                || self.selected_item == Some((idx, *orig));
                                            let p = ui.painter().clone();
                                            if sel {
                                                let (sr, sg, sb) = sc_theme
                                                    .map(|s| (s.r(), s.g(), s.b()))
                                                    .unwrap_or((125, 211, 252));
                                                p.rect_filled(
                                                    row_rect,
                                                    CornerRadius::same(6),
                                                    Color32::from_rgba_unmultiplied(sr, sg, sb, 70),
                                                );
                                            } else if resp.hovered() {
                                                p.rect_filled(
                                                    row_rect,
                                                    CornerRadius::same(6),
                                                    Color32::from_rgba_unmultiplied(255, 255, 255, 0x25),
                                                );
                                            }
                                            let ic_rect = Rect::from_min_size(
                                                Pos2::new(row_rect.left() + 6.0, row_rect.center().y - 11.0),
                                                Vec2::new(22.0, 22.0),
                                            );
                                            if let Some(t) = icons.get(ui.ctx(), &item.icon_source()) {
                                                p.image(
                                                    t.id,
                                                    ic_rect,
                                                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                                    sc_icon,
                                                );
                                            } else {
                                                p.rect_filled(
                                                    ic_rect,
                                                    CornerRadius::same(5),
                                                    sc_theme.unwrap_or(Color32::from_rgba_unmultiplied(255, 255, 255, 26)),
                                                );
                                            }
                                            p.text(
                                                Pos2::new(ic_rect.right() + 8.0, row_rect.center().y),
                                                Align2::LEFT_CENTER,
                                                truncate_name(
                                                    &item.display_name(),
                                                    if with_date { 32 } else { 48 },
                                                ),
                                                FontId::proportional(13.0),
                                                sc_label,
                                            );
                                            if with_date {
                                                if let Some(date) = panel_dates.get(pi) {
                                                    if !date.is_empty() {
                                                        p.text(
                                                            Pos2::new(
                                                                row_rect.right() - 8.0,
                                                                row_rect.center().y,
                                                            ),
                                                            Align2::RIGHT_CENTER,
                                                            date,
                                                            FontId::proportional(11.0),
                                                            Color32::from_rgba_unmultiplied(
                                                                255, 255, 255, 180,
                                                            ),
                                                        );
                                                    }
                                                }
                                            }
                                            if resp.hovered() {
                                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                            }
                                            let launch_it = resp.double_clicked()
                                                || (resp.clicked() && single_click);
                                            if launch_it && !closing {
                                                launch_item = Some(item.clone());
                                            }
                                            if resp.clicked_by(egui::PointerButton::Secondary) {
                                                let path = item.launch_path();
                                                if !path.is_empty() {
                                                    shell_req = Some(path);
                                                }
                                            }
                                        }
                                    } else {
                                        let icon_sz = c.android_icon_size.clamp(32.0, 120.0);
                                        let gap = c.android_icon_gap.clamp(0.0, 40.0);
                                        let max_lines = c.android_shortcut_max_lines();
                                        let label_h = if max_lines <= 1 {
                                            18.0
                                        } else {
                                            13.0 * 1.2 * max_lines as f32 + 4.0
                                        };
                                        let item_w = icon_sz + 20.0 + 2.0 * gap;
                                        let item_h = icon_sz + 16.0 + 6.0 + label_h + 2.0 * gap;
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                                            for (orig, item) in panel_entries.iter() {
                                                let (cell_r, resp) = ui.allocate_exact_size(
                                                    Vec2::new(item_w, item_h),
                                                    Sense::click(),
                                                );
                                                let clipped = cell_r.intersect(ui.clip_rect());
                                                if clipped.is_positive() {
                                                    item_rects_frame.push((*orig, clipped));
                                                }
                                                if sel_set.contains(orig) || self.selected_item == Some((idx, *orig)) {
                                                    let (sr, sg, sb) = sc_theme
                                                        .map(|s| (s.r(), s.g(), s.b()))
                                                        .unwrap_or((125, 211, 252));
                                                    ui.painter().rect_filled(
                                                        cell_r.shrink2(Vec2::new(gap * 0.5, gap * 0.5)),
                                                        CornerRadius::same(14),
                                                        Color32::from_rgba_unmultiplied(sr, sg, sb, 80),
                                                    );
                                                }
                                                if resp.hovered() {
                                                    ui.painter().rect_filled(
                                                        cell_r.shrink2(Vec2::new(gap * 0.5, gap * 0.5)),
                                                        CornerRadius::same(14),
                                                        Color32::from_rgba_unmultiplied(255, 255, 255, 0x18),
                                                    );
                                                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                                }
                                                let border = cell_r.shrink(gap);
                                                let tile = Rect::from_min_size(
                                                    Pos2::new(
                                                        border.center().x - icon_sz * 0.5,
                                                        border.top() + 8.0,
                                                    ),
                                                    Vec2::splat(icon_sz),
                                                );
                                                if let Some(t) = icons.get(ui.ctx(), &item.icon_source()) {
                                                    ui.painter().image(
                                                        t.id,
                                                        tile,
                                                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                                        sc_icon,
                                                    );
                                                } else {
                                                    let initials: String = item
                                                        .display_name()
                                                        .chars()
                                                        .take(2)
                                                        .collect::<String>()
                                                        .to_uppercase();
                                                    let p = ui.painter();
                                                    p.rect_filled(
                                                        tile,
                                                        CornerRadius::same(12),
                                                        sc_theme.unwrap_or(Color32::from_rgba_unmultiplied(255, 255, 255, 26)),
                                                    );
                                                    p.text(
                                                        tile.center(),
                                                        Align2::CENTER_CENTER,
                                                        if initials.is_empty() { "?".to_string() } else { initials },
                                                        FontId::proportional((icon_sz * 0.36).clamp(12.0, 40.0)),
                                                        Color32::WHITE,
                                                    );
                                                }
                                                let label_y = tile.bottom() + 6.0;
                                                let mut job = egui::text::LayoutJob::simple(
                                                    item.display_name(),
                                                    FontId::proportional(13.0),
                                                    sc_label,
                                                    icon_sz.max(40.0),
                                                );
                                                job.wrap.max_rows = max_lines;
                                                job.wrap.break_anywhere = max_lines == 1;
                                                job.wrap.overflow_character = Some('…');
                                                job.halign = egui::Align::Center;
                                                let galley = ui.painter().layout_job(job);
                                                // halign = Center : glyphes centrés autour de x = 0.
                                                ui.painter().galley(
                                                    Pos2::new(border.center().x, label_y),
                                                    galley,
                                                    sc_label,
                                                );
                                                let launch_it = resp.double_clicked()
                                                    || (resp.clicked() && single_click);
                                                if launch_it && !closing {
                                                    launch_item = Some(item.clone());
                                                }
                                                if resp.clicked_by(egui::PointerButton::Secondary) {
                                                    let path = item.launch_path();
                                                    if !path.is_empty() {
                                                        shell_req = Some(path);
                                                    }
                                                }
                                            }
                                        });
                                    }
                                });
                        },
                    );
                }
                if bg_resp.clicked() && !closing {
                    close_req = true;
                }
            });

        if !closing {
            self.android_panel_rect = Some((idx, final_rect));
            self.container_frame_rects.insert(idx, final_rect);
            if let Some(z) = content_zone_frame {
                self.container_content_rects.insert(idx, z);
            }
            if !item_rects_frame.is_empty() {
                self.container_item_rects.insert(idx, item_rects_frame);
            }
        }

        // Recherche inline du panneau Android (mêmes règles que les conteneurs).
        if panel_search_toggle {
            if self.search_open.contains(&c.id) {
                self.search_open.remove(&c.id);
                self.search_activity.remove(&c.id);
                self.config.containers[idx].filter_pattern.clear();
                self.config.containers[idx].filter_enabled = false;
                self.fx.trigger(format!("flt:{}", idx));
                ctx.request_repaint();
                self.mark_dirty();
            } else {
                self.search_open.insert(c.id.clone());
                self.search_activity.insert(c.id.clone(), Instant::now());
                self.fx.trigger(format!("sfx:{}", c.id));
                ctx.request_repaint();
            }
        }
        if panel_search_touch {
            self.search_activity.insert(c.id.clone(), Instant::now());
        }
        if let Some(q) = panel_search_change {
            self.config.containers[idx].filter_pattern = q.clone();
            self.config.containers[idx].filter_enabled = !q.trim().is_empty();
            self.fx.trigger(format!("flt:{}", idx));
            ctx.request_repaint();
            self.mark_dirty();
        }
        if panel_search_close {
            self.search_open.remove(&c.id);
            self.search_activity.remove(&c.id);
            self.config.containers[idx].filter_pattern.clear();
            self.config.containers[idx].filter_enabled = false;
            self.fx.trigger(format!("flt:{}", idx));
            ctx.request_repaint();
            self.mark_dirty();
        }
        // Menu hamburger du panneau Android.
        if panel_menu_click && !closing {
            self.menu_for = Some(idx);
            self.hamburger_menu_pos = Some(Pos2::new(
                final_rect.left() + 8.0,
                final_rect.top() + 38.0,
            ));
            self.ctx_menu_for = None;
            self.item_menu = None;
            self.widget_menu = None;
        }
        if self.menu_for == Some(idx) {
            let filter = |val: &str, label: &str| {
                menu::Entry::check(&format!("filter:{}", val), label, c.filter_type == val)
            };
            let entries = vec![
                menu::Entry::item("create", "Create shortcut"),
                menu::Entry::sep(),
                menu::Entry::sub("Display", vec![
                    menu::Entry::sub("Filter", vec![
                        filter("All", "All"),
                        filter("Applications", "Programs"),
                        filter("Documents", "Documents"),
                        filter("Folders", "Folders"),
                    ]),
                    menu::Entry::sep(),
                    menu::Entry::check("counter", "Show counters", c.show_counter),
                    menu::Entry::sep(),
                    menu::Entry::sub("View mode", vec![
                        menu::Entry::check(
                            "view:Icons",
                            "Icons",
                            c.view_mode != "Details" && c.view_mode != "DetailsDate",
                        ),
                        menu::Entry::check("view:Details", "Details", c.view_mode == "Details"),
                        menu::Entry::check(
                            "view:DetailsDate",
                            "Details + Date",
                            c.view_mode == "DetailsDate",
                        ),
                    ]),
                    menu::Entry::sep(),
                    menu::Entry::sub("Icon size", vec![
                        menu::Entry::item("asize:32", "Small (32)"),
                        menu::Entry::item("asize:42", "Medium (42)"),
                        menu::Entry::item("asize:56", "Large (56)"),
                        menu::Entry::item("asize:72", "X-Large (72)"),
                    ]),
                ]).with_icon("🎨"),
                menu::Entry::sub("Options", vec![
                    menu::Entry::check("autohide", "Auto-close when idle", c.auto_hide),
                    menu::Entry::check("lock", "Lock", c.is_locked),
                    menu::Entry::check("header", "Show panel title", c.android_show_header),
                ]).with_icon("⚙"),
                menu::Entry::sep(),
                menu::Entry::sub("Actions", vec![
                    menu::Entry::item("sort", "Sort all"),
                    menu::Entry::item("refresh", "Refresh"),
                    menu::Entry::item("rename", "Rename"),
                ]).with_icon("⚡"),
                menu::Entry::sub("Configuration", vec![
                    menu::Entry::item("settings", "Settings"),
                    menu::Entry::item("setdefault", "Set as default"),
                ]).with_icon("🔧"),
                menu::Entry::sep(),
                menu::Entry::item("delete", "Delete"),
            ];
            let menu_pos = self.hamburger_menu_pos.unwrap_or_else(|| {
                Pos2::new(final_rect.left() + 8.0, final_rect.top() + 38.0)
            });
            let (rect, clicked) = menu::show(
                ctx,
                Id::new(("android_hamburger", idx)),
                menu_pos,
                &entries,
                218.0,
            );
            self.menu_rect = Some(rect);
            if let Some(id) = clicked {
                self.menu_for = None;
                self.hamburger_menu_pos = None;
                match id.as_str() {
                    "create" | "settings" => {
                        self.selected_container = Some(idx);
                        self.selected_gadget = None;
                        self.dash_page = DashPage::Containers;
                        self.dashboard_open = true;
                        self.dashboard_focus = 3;
                    }
                    "counter" => {
                        self.config.containers[idx].show_counter = !c.show_counter;
                        self.mark_dirty();
                    }
                    "autohide" => {
                        self.config.containers[idx].auto_hide = !c.auto_hide;
                        if c.auto_hide {
                            self.auto_hide_leave.remove(&c.id);
                        } else {
                            self.auto_hide_leave.insert(c.id.clone(), Instant::now());
                        }
                        self.mark_dirty();
                    }
                    "lock" => {
                        self.config.containers[idx].is_locked = !c.is_locked;
                        self.mark_dirty();
                    }
                    "header" => {
                        self.config.containers[idx].android_show_header = !c.android_show_header;
                        self.mark_dirty();
                    }
                    "sort" => {
                        self.config.containers[idx].shortcuts.sort_by(|a, b| {
                            a.category().cmp(&b.category()).then_with(|| {
                                a.display_name()
                                    .to_lowercase()
                                    .cmp(&b.display_name().to_lowercase())
                            })
                        });
                        self.mark_dirty();
                    }
                    "refresh" => {
                        self.icons = IconCache::default();
                        if !c.folder_portal_path.is_empty() {
                            self.portal_cache.remove(&c.folder_portal_path);
                        }
                    }
                    "rename" => {
                        self.android_rename = Some(c.name.clone());
                    }
                    "setdefault" => {
                        let c = self.config.containers[idx].clone();
                        self.config.set_default_for_container(&c);
                        self.mark_dirty();
                    }
                    "delete" => {
                        if let Some(r) = self.container_ghost_rect(idx) {
                            self.spawn_delete_ghost(r);
                        }
                        let removed_id = self.config.containers[idx].id.clone();
                        self.config.containers.remove(idx);
                        if self.open_android.as_deref() == Some(removed_id.as_str()) {
                            self.open_android = None;
                            self.android_closing = false;
                            self.android_rename = None;
                        }
                        self.container_selected.clear();
                        self.container_rect_sel = None;
                        self.shortcut_drag = None;
                        self.selected_item = None;
                        self.overlay_sel_container = None;
                        if self.selected_container == Some(idx) {
                            self.selected_container = None;
                        }
                        self.mark_dirty();
                        return;
                    }
                    other => {
                        if let Some(v) = other.strip_prefix("filter:") {
                            self.config.containers[idx].filter_type = v.to_string();
                            self.mark_dirty();
                        } else if let Some(v) = other.strip_prefix("view:") {
                            self.config.containers[idx].view_mode = v.to_string();
                            self.mark_dirty();
                        } else if let Some(v) = other.strip_prefix("asize:") {
                            self.config.containers[idx].android_icon_size = v.parse().unwrap_or(42.0);
                            self.mark_dirty();
                        }
                    }
                }
            }
        }

        // Renommage du titre (Entrée/perte de focus = valider, Échap = annuler).
        if was_renaming {
            if rename_cancel {
                self.android_rename = None;
            } else if rename_commit {
                if let Some(b) = rename_buf {
                    let new_name = b.trim().to_string();
                    if !new_name.is_empty() && new_name != self.config.containers[idx].name {
                        self.config.containers[idx].name = new_name;
                        self.mark_dirty();
                    }
                }
                self.android_rename = None;
            } else {
                self.android_rename = rename_buf;
            }
        } else if rename_buf.is_some() {
            self.android_rename = rename_buf;
        }

        if let Some(path) = shell_req {
            self.open_shell_menu(path, false, true);
        }
        if let Some(item) = launch_item {
            shell::launch(&item.launch_path());
            close_req = true;
        }
        // Clic hors panneau (backdrop / bureau) = fermer.
        if !closing && open_t > 0.05 && ctx.input(|i| i.pointer.any_click()) {
            let ppos = ctx.input(|i| i.pointer.interact_pos());
            if let Some(pp) = ppos {
                let inside = final_rect.contains(pp);
                let in_menu = self.menu_rect.is_some_and(|r| r.contains(pp));
                if !inside && !in_menu {
                    close_req = true;
                }
            }
        }
        if close_req && !self.android_closing {
            self.android_closing = true;
            self.android_rename = None;
            if self.menu_for == Some(idx) {
                self.menu_for = None;
            }
            self.search_open.remove(&c.id);
            self.search_activity.remove(&c.id);
            self.config.containers[idx].filter_pattern.clear();
            self.config.containers[idx].filter_enabled = false;
            self.android_anim
                .update(false, Instant::now(), c.android_animation_duration_ms);
            ctx.request_repaint();
        }
    }
    fn open_shell_menu(&mut self, path: String, background: bool, intercept_delete: bool) {
        let (x, y) = shellmenu::cursor_pos();
        shellmenu::show_async(
            shellmenu::ShellMenuRequest {
                path,
                x,
                y,
                background,
                intercept_delete,
                sys_display: None,
                sys_personalize: None,
            },
            self.shell_menu_tx.clone(),
        );
    }
    fn new() -> Self {
        let path = AppConfig::config_path();
        let mut config = if path.exists() {
            match AppConfig::load(&path) {
                Ok(c) => c,
                Err(e) => {
                    crate::platform::dwm::log_line(&format!(
                        "config load failed ({}): {}",
                        path.display(),
                        e
                    ));
                    AppConfig::default_config()
                }
            }
        } else if let Some(legacy_local) = import_legacy::import_legacy_local_config() {
            // Ancien .NET installe : donnees vivantes dans %LOCALAPPDATA%\Palisades
            // (containers.json, plugingadgets.json, snapshots.json, defaults, notes).
            legacy_local
        } else if let Some(legacy) = import_legacy::find_legacy_config() {
            import_legacy::import_file(&legacy).unwrap_or_else(|_| AppConfig::default_config())
        } else {
            AppConfig::default_config()
        };
        // Migration unique des réglages Dynamic Island / defaults de widgets de
        // l'ancien .NET (%LOCALAPPDATA%\Palisades\dynamic_island.json et
        // gadget_type_defaults.json) : restaure les widgets épinglés (dont les
        // portails de dossiers/conteneurs), les hauteurs et les réglages
        // Radio / Football / NowPlaying.
        if !config.settings.legacy_island_imported {
            import_legacy::import_legacy_island_config(&mut config);
            config.settings.legacy_island_imported = true;
            let _ = config.save(&path);
        }
        Self::build(config, path, true)
    }
    /// Construit l'état de l'app. Avec `runtime = false` (tests headless), aucun
    /// thread worker ni icône de tray n'est créé ; rien ne touche au bureau.
    fn build(mut config: AppConfig, path: PathBuf, runtime: bool) -> Self {
        config.settings.migrate_ambient_schedule();
        crate::i18n::set_language(&config.settings.language);
        let (shell_menu_tx, shell_menu_rx) = channel::<shellmenu::ShellMenuOutcome>();
        let (autosort_tx, autosort_rx) = channel::<String>();
        let (media_cmd, media_cmd_rx) = channel::<nowplaying::MediaCmd>();
        let (media_ev_tx, media_rx) = channel::<nowplaying::MediaState>();
        let media_wake: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));
        let (discord_tx, discord_rx) = channel::<discord_pf::DiscordUpdate>();
        let (radio_cmd, radio_cmd_rx) = channel::<radio_browser::RadioCmd>();
        let (radio_ev_tx, radio_rx) = channel::<radio_browser::RadioEvent>();
        let radio_icon_tx = radio_ev_tx.clone();
        let (update_cmd, update_cmd_rx) = channel::<update::UpdateCmd>();
        let (update_ev_tx, update_rx) = channel::<update::UpdateEvent>();
        let (foot_cmd, foot_cmd_rx) = channel::<football_api::FootballCmd>();
        let (foot_ev_tx, foot_rx) = channel::<football_api::FootballEvent>();
        let autosort_ignore = autosort::new_ignore_set();
        if runtime {
            autosort::spawn_watcher(autosort_tx, autosort_ignore.clone());
            smtc::spawn_worker(media_cmd_rx, media_ev_tx, media_wake.clone());
            discord_pf::spawn_worker(discord_rx);
            radio_browser::spawn_worker(radio_cmd_rx, radio_ev_tx);
            update::spawn_worker(update_cmd_rx, update_ev_tx, env!("CARGO_PKG_VERSION").to_string());
            football_api::spawn_worker(foot_cmd_rx, foot_ev_tx);
        }
        let autostart = std::env::args().any(|a| a == "--autostart");
        // Corrige les dossiers Android créés avant le correctif de taille
        // (la tuile .NET fait toujours 96x96) en conservant leur centre.
        let mut android_fixed = false;
        for w in &mut config.settings.island_widgets {
            if w.eq_ignore_ascii_case("System") {
                *w = "SystemMonitor".to_string();
                android_fixed = true;
            }
        }
        for c in &mut config.containers {
            if c.is_android_folder && (c.width > 160.0 || c.height > 160.0) {
                let cx = c.x + c.width * 0.5;
                let cy = c.y + c.height * 0.5;
                c.width = 96.0;
                c.height = 96.0;
                c.x = (cx - 48.0).max(0.0);
                c.y = (cy - 48.0).max(0.0);
                android_fixed = true;
            }
        }
        // Normalisation Dynamic Island : mêmes bornes que DynamicIslandService.Load
        // du .NET (les sliders d'offset ont été retirés, on remet 0/8).
        {
            let s = &mut config.settings;
            if s.island_offset_x != 0.0 || s.island_offset_y != 8.0 {
                s.island_offset_x = 0.0;
                s.island_offset_y = 8.0;
                android_fixed = true;
            }
            let clamp_f32 = |v: &mut f32, lo: f32, hi: f32, dirty: &mut bool| {
                let c = v.clamp(lo, hi);
                if (c - *v).abs() > 0.001 {
                    *v = c;
                    *dirty = true;
                }
            };
            clamp_f32(&mut s.island_width, 180.0, 1600.0, &mut android_fixed);
            clamp_f32(&mut s.island_max_width, 220.0, 1600.0, &mut android_fixed);
            clamp_f32(&mut s.island_corner_radius, 8.0, 32.0, &mut android_fixed);
            clamp_f32(&mut s.island_opacity, 20.0, 100.0, &mut android_fixed);
            let clamp_u64 = |v: &mut u64, lo: u64, hi: u64, dirty: &mut bool| {
                let c = (*v).clamp(lo, hi);
                if c != *v {
                    *v = c;
                    *dirty = true;
                }
            };
            clamp_u64(&mut s.island_open_delay_ms, 0, 1000, &mut android_fixed);
            clamp_u64(&mut s.island_close_delay_ms, 100, 2000, &mut android_fixed);
            clamp_u64(&mut s.island_expand_duration_ms, 100, 800, &mut android_fixed);
            clamp_u64(&mut s.island_fade_ms, 50, 500, &mut android_fixed);
            let b = s.island_spring_bounce.min(40);
            if b != s.island_spring_bounce {
                s.island_spring_bounce = b;
                android_fixed = true;
            }
        }
        let mut autostart_synced = false;
        if runtime {
            // La cle Run est la source de verite (posee par l'installeur ou le
            // selecteur Start with Windows) ; apres migration .NET -> Rust,
            // l'installeur l'a reecrite vers le nouvel exe.
            let registered = shell::autostart_registered();
            if config.settings.autostart != registered {
                config.settings.autostart = registered;
                autostart_synced = true;
            }
        }
        let mut discord_button_seeded = false;
        if !config.settings.discord_default_button_seeded {
            let d = &mut config.discord;
            if d.button1_label.trim().is_empty()
                && d.button1_url.trim().is_empty()
                && d.button2_label.trim().is_empty()
                && d.button2_url.trim().is_empty()
            {
                d.button1_label = "GitHub".to_string();
                d.button1_url = "https://github.com/Walkoud/Palisades".to_string();
                d.buttons_enabled = true;
            }
            config.settings.discord_default_button_seeded = true;
            discord_button_seeded = true;
        }
        let mut football_leagues_cleaned = false;
        if !config.settings.football_type_leagues_cleaned
            && migrate_football_leagues(&mut config)
            && runtime
        {
            football_leagues_cleaned = true;
        }
        if android_fixed || autostart_synced || football_leagues_cleaned || discord_button_seeded {
            let _ = config.save(&path);
        }
        let mut football = football_g::FootballState::default();
        if !config.settings.football_league.is_empty() {
            football.league = config.settings.football_league.clone();
        }
        if let Some(gi) = config
            .gadgets
            .iter()
            .position(|g| g.kind == GadgetKind::Football)
        {
            // Normalise le custom hérité (.NET : chaîne JSON) en objet.
            let obj = football_g::custom_object(&config.gadgets[gi].custom);
            config.gadgets[gi].custom = obj.clone();
            football.cfg = football_g::config_from_custom(
                &obj,
                &config.settings.football_card_style,
                config.settings.football_show_crests,
                config.settings.football_refresh_minutes,
            );
            let (teams, leagues) = football_g::teams_from_custom(&obj);
            // Migration unique des favoris .NET (custom.Teams) vers Settings.
            if config.settings.football_favorites.is_empty()
                && config.settings.football_favorite_leagues.is_empty()
                && (!teams.is_empty() || !leagues.is_empty())
            {
                config.settings.football_favorites = teams;
                config.settings.football_favorite_leagues = leagues;
                if let Some(o) = config.gadgets[gi].custom.as_object_mut() {
                    o.insert("Teams".to_string(), serde_json::json!([]));
                }
            }
        }
        football.favorites = config.settings.football_favorites.clone();
        football.favorite_leagues = config.settings.football_favorite_leagues.clone();
        let want_football = config.gadgets.iter().any(|g| g.kind == GadgetKind::Football)
            || config
                .settings
                .island_widgets
                .iter()
                .any(|w| w.eq_ignore_ascii_case("Football"));
        if runtime && want_football {
            football.loading = true;
            football.spin_until = Some(Instant::now() + Duration::from_millis(700));
            football.status = "Loading...".to_string();
            let _ = foot_cmd.send(football_api::FootballCmd::Refresh {
                leagues: football.cfg.leagues.clone(),
            });
        }
        let mut radio = radio_g::RadioState::default();
        radio.favorites = config.settings.radio_favorites.clone();
        radio.volume = config.settings.radio_volume.clamp(0.0, 1.0);
        radio.set_icon_tx(radio_icon_tx);
        let _ = radio_cmd.send(radio_browser::RadioCmd::Volume(radio.volume));
        if !config.settings.nowplaying_pinned_source.is_empty()
            && config.settings.nowplaying_pinned_source != "none"
        {
            let _ = media_cmd.send(nowplaying::MediaCmd::PinSource(Some(
                config.settings.nowplaying_pinned_source.clone(),
            )));
        }
        let mut unlocked = HashSet::new();
        for c in &config.containers {
            if !c.is_password_locked {
                unlocked.insert(c.id.clone());
            }
        }
        if runtime {
            let _ = AppConfig::backup_configs(&path, 20);
            // Le vrai bureau garde son wallpaper mais pas ses icônes Windows :
            // les containers Palisades les remplacent (restaurées à la sortie).
            let _ = desktop::hide_icons();
        }
        let island_selected_index = config.settings.island_selected_index;
        let config_io_path = path
            .parent()
            .map(|p| p.join("config_export.json"))
            .unwrap_or_else(|| PathBuf::from("config_export.json"))
            .to_string_lossy()
            .to_string();
        PalisadesApp {
            config,
            path,
            dirty: false,
            icons: IconCache::default(),
            dashboard_open: !autostart,
            dash_pos: None,
            dash_drag: None,
            dashboard_focus: 0,
            started: false,
            overlay_styled: false,
            screen_sig: dwm::screen_signature(),
            desk_origin: (0.0, 0.0),
            desk_size: (1280.0, 720.0),
            primary_rect: Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0)),
            desk_geom_ppp: 0.0,
            fonts_ready: false,
            embedded: runtime,
            last_bottom: Instant::now() - Duration::from_secs(2),
            tray: if runtime { tray::init() } else { None },
            media: nowplaying::MediaState::default(),
            media_rx,
            media_cmd,
            media_wake,
            media_tex: None,
            media_thumb_key: 0,
            discord_tx,
            last_discord_key: String::new(),
            radio,
            radio_rx,
            radio_cmd,
            update_rx,
            update_cmd,
            update_state: update::UpdateState::default(),
            pending_update_install: None,
            football,
            foot_rx,
            foot_cmd,
            crest_cache: HashMap::new(),
            sysmon: sysmon::SysmonState::default(),
            last_sysmon_update: Instant::now() - Duration::from_secs(2),
            island: {
                let mut st = IslandState::default();
                st.index = island_selected_index;
                st
            },
            island_last_switch: Instant::now(),
            island_last_widget_idx: None,
            island_switch_start: None,
            island_switch_dir: 1.0,
            island_hover_since: None,
            island_leave_since: None,
            island_drag: None,
            island_origin: (0.0, 0.0),

            open_curtains: HashSet::new(),
            curtain_suppressed: HashSet::new(),
            container_suppressed: HashSet::new(),
            open_android: None,
            new_name: String::new(),
            new_path: String::new(),
            snap_name: String::new(),
            passthrough: true,
            dragging: false,
            dash_page: DashPage::Dashboard,
            selected_container: None,
            selected_gadget: None,
            island_selected_widget: None,
            search_open: HashSet::new(),
            editing_title: None,
            edit_focus_pending: false,
            unlocked_pw: HashMap::new(),
            lock_inputs: HashMap::new(),
            lock_failed: None,
            unlocked,
            selected_item: None,
            clipboard: Vec::new(),
            clipboard_seq: 0,
            undo_delete: None,
            menu_for: None,
            hamburger_menu_pos: None,
            item_date_cache: HashMap::new(),
            ctx_menu_for: None,
            item_menu: None,
            widget_menu: None,
            new_menu: None,
            snap_rename: None,
            snap_preview: None,
            snap_preview_guard: false,
            svg_edit_index: None,
            shell_menu_tx: shell_menu_tx.clone(),
            shell_menu_rx,
            shell_delete_prompt: None,
            autosort_rx,
            autosort_ignore,
            suspended: false,
            auto_suspended: false,
            last_fullscreen_check: Instant::now(),
            fullscreen_pending_since: None,
            ui_ppp: 1.0,
            dash_container_list: false,
            dash_search: String::new(),
            dash_page_search: String::new(),
            dash_toc_open: false,
            dash_toc_expanded: HashSet::new(),
            dash_page_strict: false,
            dash_default_type: "container".to_string(),
            dash_match_key: String::new(),
            dash_match_index: 0,
            dash_highlight_label: None,
            dash_scroll_label: None,
            menu_rect: None,
            portal_cache: HashMap::new(),
            quit_requested: false,
            restore_phase: 0,
            overlay_restack_deadline: None,
            overlay_restack_left: 0,
            lock_new_pw: String::new(),
            lock_confirm_pw: String::new(),
            container_anims: anim::HeightAnimator::default(),
            android_anim: anim::ExpandAnimator::default(),
            android_closing: false,
            android_rename: None,
            frame_stats: framestats::FrameStats::from_env(),
            prof_enabled: std::env::var("PALISADES_PROFILE")
                .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes"))
                .unwrap_or(false),
            prof_prev_start: None,
            prof_prev_end: None,
            prof_prev_update_end: None,
            prof_prev_upd_ms: 0.0,
            prof_prev_anim: false,
            auto_hide_leave: HashMap::new(),
            unlocked_at: HashMap::new(),
            drag_idx: None,
            drag_last: None,
            snap_guides: None,
            drag_origin: None,
            resize_origin: None,
            curtain_drag: None,
            last_backup: Instant::now(),
            config_io_path,
            config_io_msg: String::new(),
            config_io_dialog: None,
            hotkey_sig: String::new(),
            hotkey_targets: HashMap::new(),
            macro_recording: None,
            macro_record_egui: EguiRecord::default(),
            ambient_screen_open: true,
            ambient_screen_visible: false,
            ambient_closing: false,
            last_football_refresh: Instant::now(),
            new_theme_name: String::new(),
            theme_status: String::new(),
            theme_source_idx: None,
            theme_checked: HashSet::new(),
            plugin_selected: None,
            search_activity: HashMap::new(),
            editing_widget_title: None,
            postit_menu: None,
            desktop_icons: Vec::new(),
            container_selected: HashMap::new(),
            container_rect_sel: None,
            shortcut_drag: None,
            shortcut_drop_target: None,
            shortcut_insert: None,
            container_item_rects: HashMap::new(),
            container_content_rects: HashMap::new(),
            android_panel_rect: None,
            overlay_sel_container: None,
            desktop_selected: HashSet::new(),
            desktop_drag: None,
            desktop_last_click: None,
            desk_wheel_last: None,
            ambient_fade: Default::default(),
            ambient_deferred: Arc::new(Mutex::new(None)),
            ambient_overlay_external: false,
            ambient_deferred_styled: false,
            ambient_deferred_wake_us: 0,
            desktop_press_launch: None,
            desktop_scan_at: Instant::now() - Duration::from_secs(10),
            draw_rect: None,
            draw_rect_menu: None,
            paste_toast: None,
            fx: anim::Fx::default(),
            delete_ghosts: Vec::new(),
            dash_delete_ghosts: Vec::new(),
            dash_toast: None,
            container_frame_rects: HashMap::new(),
            desktop_menu: None,
            desktop_rename: None,
            np_bar_menu: None,
            np_bar_drag: None,
            np_bar_resize: None,
            island_menu: None,
            overlay_ctx: None,
            copy_source_container: None,
            default_source_container: None,
            dash_logo: HashMap::new(),
            screenshots_enabled: runtime,
            menu_outside_since: None,
            menu_fade_start: None,
        }
    }
    /// Instance sans workers ni tray pour les tests headless (aucune fenêtre).
    #[cfg(test)]
    fn for_test(config: AppConfig) -> Self {
        let path = std::env::temp_dir().join("palisades_test_config.json");
        let mut app = Self::build(config, path, false);
        app.dashboard_open = false;
        // Aucun log de framestats même si PALISADES_FRAMESTATS est défini.
        app.frame_stats = framestats::FrameStats::disabled();
        app.prof_enabled = false;
        app
    }
    fn mark_dirty(&mut self) {
        self.dirty = true;
    }
    /// Date de modification (ou « Link ») mise en cache pour le mode Details + Date.
    fn cached_item_date(&mut self, item: &Item) -> String {
        let key = if item_is_link(item) {
            format!("url:{}", item.url_target)
        } else if !item.shortcut_path.is_empty() {
            item.shortcut_path.clone()
        } else {
            item.target_path.clone()
        };
        if let Some(v) = self.item_date_cache.get(&key) {
            return v.clone();
        }
        let v = item_date_label(item);
        self.item_date_cache.insert(key, v.clone());
        v
    }
    /// Vide immédiatement tous les menus overlay (sans fade).
    fn clear_overlay_menus_now(&mut self) {
        self.menu_for = None;
        self.hamburger_menu_pos = None;
        self.ctx_menu_for = None;
        self.item_menu = None;
        self.widget_menu = None;
        self.draw_rect_menu = None;
        self.desktop_menu = None;
        self.np_bar_menu = None;
        self.island_menu = None;
        self.menu_outside_since = None;
        self.menu_fade_start = None;
        self.menu_rect = None;
    }
    /// Ferme les menus overlay avec un fade-out (sauf si déjà en cours).
    fn close_overlay_menus(&mut self) {
        if anim::disabled() {
            self.clear_overlay_menus_now();
            return;
        }
        if self.menu_fade_start.is_none() && self.menu_rect.is_some() {
            self.menu_fade_start = Some(Instant::now());
            self.menu_outside_since = None;
            if let Some(ctx) = &self.overlay_ctx {
                ctx.request_repaint();
            }
        } else if self.menu_fade_start.is_none() {
            self.clear_overlay_menus_now();
        }
    }
    /// Chemins ciblés par le menu d'une icône (sélection multiple prise en compte).
    fn desktop_menu_targets(&self, path: &str) -> Vec<String> {
        if self.desktop_selected.contains(path) && self.desktop_selected.len() > 1 {
            let mut v: Vec<String> = self
                .desktop_icons
                .iter()
                .filter(|i| self.desktop_selected.contains(&i.path))
                .map(|i| i.path.clone())
                .collect();
            if v.is_empty() {
                v.push(path.to_string());
            }
            v
        } else {
            vec![path.to_string()]
        }
    }
    fn start_desktop_rename(&mut self, path: &str) {
        if is_recycle_bin_path(path) {
            return;
        }
        let Some(ic) = self.desktop_icons.iter().find(|i| i.path == path) else {
            return;
        };
        let raw_name = std::path::Path::new(path)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| ic.item.display_name());
        let name = crate::core::encoding::repair_mojibake(&raw_name);
        self.desktop_menu = None;
        self.menu_rect = None;
        self.menu_outside_since = None;
        // Le renommage inline exige le focus clavier de l'overlay.
        dwm::focus_keyboard();
        self.fx.trigger("drename");
        self.desktop_rename = Some(DesktopRename {
            path: path.to_string(),
            name,
            just_opened: true,
        });
    }
    fn commit_desktop_rename(&mut self, old_path: &str, new_name: &str) {
        let new_name = new_name.trim();
        if new_name.is_empty()
            || new_name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|'])
        {
            return;
        }
        let old = std::path::Path::new(old_path);
        let Some(parent) = old.parent() else {
            return;
        };
        let new_path = parent.join(new_name);
        let new_s = new_path.to_string_lossy().to_string();
        if new_s.eq_ignore_ascii_case(old_path) || new_path.exists() {
            return;
        }
        if std::fs::rename(old, &new_path).is_err() {
            return;
        }
        autosort::mark_ignored(&self.autosort_ignore, &new_s);
        let old_pos = self
            .config
            .desktop_icon_positions
            .remove(old_path)
            .or_else(|| {
                self.desktop_icons
                    .iter()
                    .find(|i| i.path == old_path)
                    .map(|i| [i.pos.x, i.pos.y])
            });
        if let Some(pos) = old_pos {
            self.config.desktop_icon_positions.insert(new_s.clone(), pos);
            self.mark_dirty();
        }
        let was_shortcut = old_path.to_lowercase().ends_with(".lnk")
            || old_path.to_lowercase().ends_with(".url");
        if let Some(ic) = self.desktop_icons.iter_mut().find(|i| i.path == old_path) {
            ic.path = new_s.clone();
            ic.item.target_path = new_s.clone();
            if was_shortcut {
                ic.item.shortcut_path = new_s.clone();
                let lower = new_s.to_lowercase();
                if lower.ends_with(".lnk") || lower.ends_with(".url") {
                    ic.item.name = new_name[..new_name.len().saturating_sub(4)].to_string();
                } else {
                    ic.item.name = new_name.to_string();
                }
            } else {
                ic.item.name = new_name.to_string();
            }
        }
        if self.desktop_selected.remove(old_path) {
            self.desktop_selected.insert(new_s.clone());
        }
        self.desktop_last_click = None;
        self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
    }
    fn delete_desktop_paths(&mut self, paths: &[String]) {
        let mut deleted: HashSet<String> = HashSet::new();
        for p in paths {
            if is_recycle_bin_path(p) {
                continue;
            }
            if shell::recycle_path(p) {
                deleted.insert(p.clone());
            }
        }
        if deleted.is_empty() {
            return;
        }
        let ghost_rects: Vec<Rect> = self
            .desktop_icons
            .iter()
            .filter(|i| deleted.contains(&i.path))
            .map(|i| Self::desktop_icon_rect(i.pos))
            .collect();
        for r in ghost_rects {
            self.spawn_delete_ghost(r);
        }
        self.desktop_icons.retain(|i| !deleted.contains(&i.path));
        for p in &deleted {
            self.desktop_selected.remove(p);
            self.config.desktop_icon_positions.remove(p);
        }
        self.desktop_last_click = None;
        self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
        self.mark_dirty();
    }
    /// Crée un nouvel élément (dossier/fichier) sur le bureau, place son icône
    /// à la case libre la plus proche du clic droit puis lance le renommage inline.
    fn create_desktop_new(&mut self, kind: &str, origin: Pos2, sw: f32, sh: f32) {
        let Some(dir) = Self::desktop_dirs()
            .into_iter()
            .next()
            .map(|p| p.to_string_lossy().to_string())
        else {
            return;
        };
        let Some(path) = shell::create_new_item(&dir, kind) else {
            return;
        };
        autosort::mark_ignored(&self.autosort_ignore, &path);
        self.refresh_desktop_icons(sw, sh);
        // L'icône doit apparaître là où le clic droit a été fait (case libre la plus proche).
        let blocked = self.desktop_blocked_rects(sw, sh);
        let cols = (((sw - 24.0) / DESKTOP_ICON_W).floor() as i32).max(1);
        let rows = (((sh - 24.0) / DESKTOP_ICON_H).floor() as i32).max(1);
        let occupied: HashSet<(i32, i32)> = self
            .desktop_icons
            .iter()
            .filter(|i| i.path != path)
            .map(|i| desktop_pos_cell(i.pos))
            .collect();
        let desired = desktop_pos_cell(origin);
        let cell = if desktop_cell_free(desired, &occupied, &blocked, sw, sh, cols, rows) {
            desired
        } else {
            nearest_free_cell(desired, &occupied, &blocked, sw, sh, cols, rows)
        };
        let pos = desktop_cell_pos(cell.0, cell.1);
        if let Some(ic) = self.desktop_icons.iter_mut().find(|i| i.path == path) {
            ic.pos = pos;
        }
        self.config.desktop_icon_positions.insert(path.clone(), [pos.x, pos.y]);
        self.fx.trigger(format!("dfx:{}", path));
        self.mark_dirty();
        self.start_desktop_rename(&path);
    }
    /// Crée un nouvel élément dans le dossier source d'un container Folder Portal.
    fn create_portal_new(&mut self, idx: usize, kind: &str) {
        let dir = self
            .config
            .containers
            .get(idx)
            .map(|c| c.folder_portal_path.clone())
            .unwrap_or_default();
        if shell::create_new_item(&dir, kind).is_some() {
            self.portal_cache.remove(&dir);
            self.mark_dirty();
        }
    }
    /// Crée un container autour d'une sélection d'icônes du bureau (menu multi-sélection).
    fn create_container_with_paths(&mut self, paths: &[String], origin: Pos2) {
        let mut base = self.config.default_for_type("container");
        base.id = crate::core::container::new_id();
        if base.name.is_empty() || base.name == "New Container" {
            base.name = "New Container".to_string();
        }
        base.x = origin.x.clamp(0.0, 1800.0);
        base.y = origin.y.clamp(0.0, 1000.0);
        base.width = 320.0;
        base.height = 220.0;
        base.is_expanded = true;
        base.is_visible = true;
        base.is_curtain_mode = false;
        base.auto_hide = false;
        let mut removed: HashSet<String> = HashSet::new();
        for p in paths {
            if let Some(idx) = self.desktop_icons.iter().position(|i| &i.path == p) {
                base.shortcuts.push(self.desktop_icons[idx].item.clone());
                removed.insert(p.clone());
            }
        }
        if removed.is_empty() {
            return;
        }
        self.desktop_icons.retain(|i| !removed.contains(&i.path));
        for p in &removed {
            self.desktop_selected.remove(p);
            self.config.desktop_icon_positions.remove(p);
        }
        self.config.containers.push(base);
        let idx = self.config.containers.len() - 1;
        self.sync_screen_profile(idx);
        self.selected_container = Some(idx);
        self.selected_gadget = None;
        self.desktop_last_click = None;
        self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
        self.mark_dirty();
    }
    fn apply_desktop_icon_menu(&mut self, id: &str, path: &str, ctx: &egui::Context, mpos: Pos2) {
        let targets = self.desktop_menu_targets(path);
        if let Some(kind) = id.strip_prefix("newinfolder:") {
            if shell::create_new_item(path, kind).is_some() {
                self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
            }
            return;
        }
        match id {
            "open" => {
                let launch = self
                    .desktop_icons
                    .iter()
                    .find(|i| i.path == path)
                    .map(|ic| (ic.path.clone(), ic.item.launch_path()));
                match launch {
                    Some((ip, lp)) => {
                        self.fx.trigger(format!("dlbx:{}", ip));
                        ctx.request_repaint();
                        shell::launch(&lp);
                    }
                    None => shell::launch(path),
                }
            }
            "openall" => {
                for p in &targets {
                    let found = self
                        .desktop_icons
                        .iter()
                        .find(|i| &i.path == p)
                        .map(|ic| (ic.path.clone(), ic.item.launch_path()));
                    if let Some((ip, lp)) = found {
                        self.fx.trigger(format!("dlbx:{}", ip));
                        shell::launch(&lp);
                    } else {
                        shell::launch(p);
                    }
                }
                ctx.request_repaint();
            }
            "create_with" => self.create_container_with_paths(&targets, mpos),
            "loc" => shell::open_containing_folder(path),
            "admin" => shell::launch_admin(path),
            "openwith" => shell::open_with(path),
            "cut" => {
                let files: Vec<String> = targets.iter().filter(|p| !is_recycle_bin_path(p)).cloned().collect();
                if !files.is_empty() {
                    let _ = shell::copy_files_to_clipboard(&files, true);
                }
            }
            "copy" => {
                let files: Vec<String> = targets.iter().filter(|p| !is_recycle_bin_path(p)).cloned().collect();
                if !files.is_empty() {
                    let _ = shell::copy_files_to_clipboard(&files, false);
                }
            }
            "paste" => {
                // Comme le .NET : sur un dossier on colle dedans, sinon sur le bureau.
                let is_folder = std::path::Path::new(path).is_dir();
                let dest = if is_folder {
                    path.to_string()
                } else {
                    Self::desktop_dirs()
                        .into_iter()
                        .next()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default()
                };
                let paths = shell::clipboard_file_paths();
                let label = Self::paste_files_label(&paths);
                let before = if is_folder {
                    HashSet::new()
                } else {
                    Self::desktop_entry_paths()
                };
                if !dest.is_empty() && shell::paste_files_into(&dest) {
                    let screen = ctx.content_rect();
                    if !is_folder {
                        let after = Self::desktop_entry_paths();
                        let mut created: Vec<String> =
                            after.difference(&before).cloned().collect();
                        created.sort();
                        self.place_pasted_desktop_icons(
                            &created,
                            mpos,
                            screen.width(),
                            screen.height(),
                        );
                        for p in &created {
                            autosort::mark_ignored(&self.autosort_ignore, p);
                            self.fx.trigger(format!("dfx:{}", p));
                        }
                    }
                    self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
                    self.refresh_desktop_icons(screen.width(), screen.height());
                    self.mark_dirty();
                    self.show_paste_toast(mpos, label);
                }
            }
            "copypath" => {
                if let Some(ic) = self.desktop_icons.iter().find(|i| i.path == path) {
                    ctx.copy_text(ic.item.launch_path());
                } else {
                    ctx.copy_text(path.to_string());
                }
            }
            "copyname" => {
                if let Some(n) = std::path::Path::new(path).file_name() {
                    ctx.copy_text(n.to_string_lossy().to_string());
                }
            }
            "copynameext" => {
                if let Some(n) = std::path::Path::new(path).file_stem() {
                    ctx.copy_text(n.to_string_lossy().to_string());
                }
            }
            "rename" => self.start_desktop_rename(path),
            "delete" => self.delete_desktop_paths(&targets),
            "props" => shell::show_properties(path),
            "more" => self.open_shell_menu(path.to_string(), false, false),
            "desk_display" => shell::launch("ms-settings:display"),
            "desk_personalize" => shell::launch("ms-settings:personalization"),
            "desk_shell" => {
                let dir = Self::desktop_dirs()
                    .into_iter()
                    .next()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_default();
                if !dir.is_empty() {
                    self.open_shell_menu(dir, true, false);
                }
            }
            _ => {}
        }
    }
    fn apply_item_menu(&mut self, id: &str, im: &ItemMenuState, ctx: &egui::Context) {
        if let Some(kind) = id.strip_prefix("newinfolder:") {
            let dir = im.item.launch_path();
            if shell::create_new_item(&dir, kind).is_some() {
                self.portal_cache.clear();
                self.mark_dirty();
            }
            return;
        }
        let item = &im.item;
        match id {
            "open" | "loc" | "admin" => {
                self.fx.trigger(format!("lbx:{}:{}", im.container, item.display_name()));
                ctx.request_repaint();
                match id {
                    "open" => shell::launch(&item.launch_path()),
                    "loc" => shell::open_containing_folder(&item.launch_path()),
                    _ => shell::launch_admin(&item.launch_path()),
                }
            }
            "copypath" => {
                ctx.copy_text(item.launch_path());
            }
            "copy" => {
                // Presse-papiers interne (coller dans un container) + CF_HDROP Windows.
                let p = item.launch_path();
                if !p.is_empty() {
                    let _ = shell::copy_files_to_clipboard(&[p], false);
                }
                self.clipboard = vec![item.clone()];
                self.clipboard_seq = shell::clipboard_sequence();
            }
            "paste" => {
                self.paste_clipboard_into_container(im.container, None);
            }
            "delete" => {
                if let Some(orig) = im.orig {
                    self.delete_item_ghost(im.container, orig);
                    if let Some(c) = self.config.containers.get_mut(im.container) {
                        if orig < c.shortcuts.len() {
                            let removed = c.shortcuts.remove(orig);
                            self.undo_delete = Some((im.container, removed, orig));
                            self.selected_item = None;
                            self.mark_dirty();
                        }
                    }
                }
            }
            "move_first" | "move_last" | "move_prev" | "move_next" => {
                if let Some(orig) = im.orig {
                    if let Some(c) = self.config.containers.get_mut(im.container) {
                        let n = c.shortcuts.len();
                        if orig < n && n > 1 {
                            let to = match id {
                                "move_first" => 0,
                                "move_last" => n - 1,
                                "move_prev" => orig.saturating_sub(1),
                                _ => (orig + 1).min(n - 1),
                            };
                            if to != orig {
                                let it = c.shortcuts.remove(orig);
                                c.shortcuts.insert(to, it);
                                self.selected_item = Some((im.container, to));
                                self.container_selected.remove(&im.container);
                                self.mark_dirty();
                            }
                        }
                    }
                }
            }
            "props" => shell::show_properties(&item.launch_path()),
            "editsvg" => {
                self.selected_container = Some(im.container);
                self.selected_gadget = None;
                self.svg_edit_index = im.orig;
                self.dash_page = DashPage::Containers;
                self.dashboard_open = true;
                self.dashboard_focus = 3;
            }
            _ => {}
        }
    }
    fn apply_widget_menu(&mut self, id: &str, gi: usize) {
        if gi >= self.config.gadgets.len() {
            return;
        }
        let set_custom = |g: &mut GadgetInstance, key: &str, val: serde_json::Value| {
            if !g.custom.is_object() {
                g.custom = serde_json::json!({});
            }
            g.custom[key] = val;
        };
        match id {
            "rename" => {
                let t = self.config.gadgets[gi].title.clone();
                if self.config.gadgets[gi].custom.get("hide_header").and_then(|v| v.as_bool()).unwrap_or(false) {
                    let g = &mut self.config.gadgets[gi];
                    set_custom(g, "hide_header", serde_json::json!(false));
                    self.mark_dirty();
                }
                self.editing_widget_title = Some((gi, t));
            }
            "edit" => {
                self.selected_gadget = Some(gi);
                self.selected_container = None;
                self.island_selected_widget = None;
                self.dash_page = DashPage::Dashboard;
                self.dashboard_open = true;
                self.dashboard_focus = 3;
            }
            "header" => {
                let g = &mut self.config.gadgets[gi];
                let cur = g.custom.get("hide_header").and_then(|v| v.as_bool()).unwrap_or(false);
                set_custom(g, "hide_header", serde_json::json!(!cur));
                self.mark_dirty();
            }
            "lock" => {
                self.config.gadgets[gi].locked = !self.config.gadgets[gi].locked;
                self.mark_dirty();
            }
            "pin" => {
                self.config.settings.now_playing_bar = !self.config.settings.now_playing_bar;
                self.mark_dirty();
            }
            "clock_sec" => {
                let g = &mut self.config.gadgets[gi];
                let cur = g.custom.get("show_seconds").and_then(|v| v.as_bool()).unwrap_or(true);
                set_custom(g, "show_seconds", serde_json::json!(!cur));
                self.mark_dirty();
            }
            "clock_24" => {
                let g = &mut self.config.gadgets[gi];
                let cur = g.custom.get("is_24hour").and_then(|v| v.as_bool()).unwrap_or(true);
                set_custom(g, "is_24hour", serde_json::json!(!cur));
                self.mark_dirty();
            }
            "fb_refresh" => {
                self.football_refresh_now();
            }
            "fb_fav" => {
                self.football_open_favorites();
            }
            "delete" => {
                self.config.gadgets.remove(gi);
                if self.selected_gadget == Some(gi) {
                    self.selected_gadget = None;
                } else if let Some(s) = self.selected_gadget {
                    if s > gi {
                        self.selected_gadget = Some(s - 1);
                    }
                }
                self.mark_dirty();
            }
            other => {
                if let Some(hex) = other.strip_prefix("clock_color:") {
                    let g = &mut self.config.gadgets[gi];
                    set_custom(g, "text_color", serde_json::json!(hex));
                    self.mark_dirty();
                } else if let Some(sz) = other.strip_prefix("clock_size:") {
                    let g = &mut self.config.gadgets[gi];
                    let v: f64 = sz.parse().unwrap_or(36.0);
                    set_custom(g, "font_size", serde_json::json!(v));
                    self.mark_dirty();
                } else if let Some(src) = other.strip_prefix("np_src:") {
                    let target = if src.is_empty() || src == "none" { None } else { Some(src.to_string()) };
                    self.config.settings.nowplaying_pinned_source = match &target {
                        Some(s) => s.clone(),
                        None => "none".to_string(),
                    };
                    self.mark_dirty();
                    let _ = self.media_cmd.send(nowplaying::MediaCmd::PinSource(target));
                } else if other == "sys_cpu" || other == "sys_mem" {
                    let g = &mut self.config.gadgets[gi];
                    let key = if other == "sys_cpu" { "show_cpu" } else { "show_mem" };
                    let cur = g.custom.get(key).and_then(|v| v.as_bool()).unwrap_or(true);
                    set_custom(g, key, serde_json::json!(!cur));
                    self.mark_dirty();
                } else if let Some(v) = other.strip_prefix("sys_rate:") {
                    let g = &mut self.config.gadgets[gi];
                    let v: f64 = v.parse().unwrap_or(1.5);
                    set_custom(g, "interval", serde_json::json!(v));
                    self.mark_dirty();
                } else if let Some(hex) = other.strip_prefix("postit_bg:") {
                    let g = &mut self.config.gadgets[gi];
                    set_custom(g, "bg_color", serde_json::json!(hex));
                    self.mark_dirty();
                } else if let Some(hex) = other.strip_prefix("postit_fg:") {
                    let g = &mut self.config.gadgets[gi];
                    set_custom(g, "text_color", serde_json::json!(hex));
                    self.mark_dirty();
                } else if other.starts_with("wnp_") {
                    let settings = self.config.settings.clone();
                    let g = &mut self.config.gadgets[gi];
                    if nowplaying::apply_custom_menu_action(&mut g.custom, other, &settings) {
                        self.mark_dirty();
                    }
                } else {
                    self.apply_np_global_menu(other);
                }
            }
        }
    }
    /// Applique une action des menus Now Playing / Radio / barre (réglages globaux).
    fn apply_np_global_menu(&mut self, id: &str) -> bool {
        let s = &mut self.config.settings;
        match id {
            "pin" | "np_pin" => s.now_playing_bar = !s.now_playing_bar,
            "np_unpin" => s.now_playing_bar = false,
            "np_show_seek" => s.nowplaying_show_seek_bar = !s.nowplaying_show_seek_bar,
            "np_show_controls" => s.nowplaying_show_controls = !s.nowplaying_show_controls,
            "np_show_app" => s.nowplaying_show_app_label = !s.nowplaying_show_app_label,
            "np_show_cover" => s.nowplaying_show_cover = !s.nowplaying_show_cover,
            "np_dark" => s.nowplaying_dark_mode = !s.nowplaying_dark_mode,
            "np_neutral" => s.nowplaying_neutral_colors = !s.nowplaying_neutral_colors,
            "np_bar_center" => s.nowplaying_bar_pos_x = None,
            "np_bar_reset" => {
                s.nowplaying_bar_width = 580.0;
                s.nowplaying_bar_height = 0.0;
                s.nowplaying_bar_scale = 1.0;
                s.nowplaying_bar_corner_radius = 20.0;
                s.nowplaying_bar_full_width = false;
                s.nowplaying_bar_pos_x = None;
            }
            "np_bar_resize" => s.nowplaying_bar_show_resize_handle = !s.nowplaying_bar_show_resize_handle,
            "np_bar_full" => s.nowplaying_bar_full_width = !s.nowplaying_bar_full_width,
            "np_bar_hide_fs" => s.nowplaying_bar_hide_fullscreen = !s.nowplaying_bar_hide_fullscreen,
            "radio_np" => s.radio_show_in_nowplaying = !s.radio_show_in_nowplaying,
            "radio_discord" => s.radio_show_on_discord = !s.radio_show_on_discord,
            "np_edit" => {
                // Edit Properties de la barre : édite la barre de tâches
                // (Desk Settings onglet Now Playing), pas le widget du bureau.
                self.selected_container = None;
                self.island_selected_widget = None;
                self.dash_page = DashPage::DeskSettings;
                self.dashboard_open = true;
                self.dashboard_focus = 3;
            }
            _ => {
                if let Some(l) = id.strip_prefix("np_layout:") {
                    s.nowplaying_layout = l.to_string();
                } else if let Some(st) = id.strip_prefix("np_style:") {
                    s.nowplaying_style = st.to_string();
                } else if let Some(v) = id.strip_prefix("np_bar_width:") {
                    if let Ok(w) = v.parse::<f32>() {
                        s.nowplaying_bar_width = w.clamp(240.0, 2400.0);
                        s.nowplaying_bar_full_width = false;
                    }
                } else if let Some(v) = id.strip_prefix("np_bar_height:") {
                    if let Ok(h) = v.parse::<f32>() {
                        s.nowplaying_bar_height = h.clamp(0.0, 240.0);
                    }
                } else if let Some(v) = id.strip_prefix("np_bar_scale:") {
                    if let Ok(sc) = v.parse::<f32>() {
                        s.nowplaying_bar_scale = sc.clamp(0.6, 1.8);
                    }
                } else if let Some(v) = id.strip_prefix("np_bar_radius:") {
                    if let Ok(r) = v.parse::<f32>() {
                        s.nowplaying_bar_corner_radius = r.clamp(0.0, 80.0);
                    }
                } else if let Some(hex) = id.strip_prefix("np_accent:") {
                    s.nowplaying_accent_color = hex.to_string();
                } else if let Some(hex) = id.strip_prefix("np_buttons:") {
                    s.nowplaying_buttons_color = hex.to_string();
                } else if let Some(hex) = id.strip_prefix("np_text:") {
                    s.nowplaying_text_color = hex.to_string();
                } else if let Some(src) = id.strip_prefix("np_src:") {
                    let target = if src.is_empty() || src == "none" {
                        None
                    } else {
                        Some(src.to_string())
                    };
                    self.config.settings.nowplaying_pinned_source = match &target {
                        Some(v) => v.clone(),
                        None => "none".to_string(),
                    };
                    let _ = self.media_cmd.send(nowplaying::MediaCmd::PinSource(target));
                } else if let Some(v) = id.strip_prefix("radio_art:") {
                    s.radio_artwork_source = v.to_string();
                } else if let Some(hex) = id.strip_prefix("radio_accent:") {
                    s.radio_accent_color = hex.to_string();
                } else {
                    return false;
                }
            }
        }
        self.mark_dirty();
        true
    }
    fn np_layout_entries(&self) -> Vec<menu::Entry> {
        let cur = self.config.settings.nowplaying_layout.to_lowercase();
        [
            ("Classic", "Classic"),
            ("Compact", "Compact"),
            ("Fluent", "Fluent"),
            ("Taskbar", "Taskbar"),
            ("TaskbarSlim", "Taskbar Slim"),
        ]
        .into_iter()
        .map(|(val, label)| {
            menu::Entry::check(
                &format!("np_layout:{}", val),
                label,
                cur == val.to_lowercase(),
            )
        })
        .collect()
    }
    fn np_style_entries(&self) -> Vec<menu::Entry> {
        let cur = self.config.settings.nowplaying_style.to_lowercase();
        [("Glass", "Glass"), ("Mica", "Mica"), ("Transparent", "Transparent"), ("Minimal", "Minimal")]
            .into_iter()
            .map(|(val, label)| {
                menu::Entry::check(&format!("np_style:{}", val), label, cur == val.to_lowercase())
            })
            .collect()
    }
    fn np_source_entries(&self) -> Vec<menu::Entry> {
        let mut v = vec![menu::Entry::check(
            "np_src:",
            "Automatic (active app)",
            self.media.pinned.is_empty(),
        )];
        for s in self.media.sources.clone() {
            let id = format!("np_src:{}", s);
            let label = short_app_name(&s);
            let checked = self.media.pinned == s;
            v.push(menu::Entry::check(&id, &label, checked));
        }
        v
    }
    fn np_media_settings_entries(&self) -> Vec<menu::Entry> {
        let s = &self.config.settings;
        let accent_menu: Vec<menu::Entry> = NP_COLORS
            .iter()
            .map(|(label, hex)| {
                menu::Entry::check(
                    &format!("np_accent:{}", hex),
                    label,
                    s.nowplaying_accent_color.eq_ignore_ascii_case(hex),
                )
            })
            .collect();
        let buttons_menu: Vec<menu::Entry> = std::iter::once(("Default", "#A0FFFFFF"))
            .chain(NP_COLORS.iter().copied())
            .map(|(label, hex)| {
                menu::Entry::check(
                    &format!("np_buttons:{}", hex),
                    label,
                    s.nowplaying_buttons_color.eq_ignore_ascii_case(hex),
                )
            })
            .collect();
        let text_menu: Vec<menu::Entry> = std::iter::once(("Default", "#FFF0F0F0"))
            .chain(NP_COLORS.iter().copied())
            .map(|(label, hex)| {
                menu::Entry::check(
                    &format!("np_text:{}", hex),
                    label,
                    s.nowplaying_text_color.eq_ignore_ascii_case(hex),
                )
            })
            .collect();
        vec![
            menu::Entry::sub("Layout", self.np_layout_entries()),
            menu::Entry::sub("Style", self.np_style_entries()),
            menu::Entry::check("np_show_seek", "Show Seek Bar", s.nowplaying_show_seek_bar),
            menu::Entry::check("np_show_controls", "Show Controls", s.nowplaying_show_controls),
            menu::Entry::check("np_show_app", "Show App Label", s.nowplaying_show_app_label),
            menu::Entry::check("np_show_cover", "Show Album Cover", s.nowplaying_show_cover),
            menu::Entry::check("np_neutral", "Neutral colors", s.nowplaying_neutral_colors),
            menu::Entry::check("np_dark", "Dark mode", s.nowplaying_dark_mode),
            menu::Entry::sub("Accent color", accent_menu),
            menu::Entry::sub("Buttons color", buttons_menu),
            menu::Entry::sub("Text color", text_menu),
        ]
    }
    /// Réglages du widget Now Playing du bureau : mêmes options que la barre
    /// mais stockées dans le `custom` du widget (`wnp_*`) pour ne pas toucher
    /// la barre de tâches.
    fn np_widget_media_settings_entries(&self, custom: &serde_json::Value) -> Vec<menu::Entry> {
        let a = nowplaying::NpAppearance::resolve(custom, &self.config.settings);
        let layout_menu: Vec<menu::Entry> = [
            ("Classic", "Classic"),
            ("Compact", "Compact"),
            ("Fluent", "Fluent"),
            ("Taskbar", "Taskbar"),
            ("TaskbarSlim", "Taskbar Slim"),
        ]
        .into_iter()
        .map(|(val, label)| {
            menu::Entry::check(
                &format!("wnp_layout:{}", val),
                label,
                a.layout.eq_ignore_ascii_case(val),
            )
        })
        .collect();
        let style_menu: Vec<menu::Entry> = ["Glass", "Mica", "Transparent", "Minimal"]
            .into_iter()
            .map(|s| {
                menu::Entry::check(
                    &format!("wnp_style:{}", s),
                    s,
                    a.style.eq_ignore_ascii_case(s),
                )
            })
            .collect();
        let accent_menu: Vec<menu::Entry> = NP_COLORS
            .iter()
            .map(|(label, hex)| {
                menu::Entry::check(
                    &format!("wnp_accent:{}", hex),
                    label,
                    a.accent_color.eq_ignore_ascii_case(hex),
                )
            })
            .collect();
        let buttons_menu: Vec<menu::Entry> = std::iter::once(("Default", "#A0FFFFFF"))
            .chain(NP_COLORS.iter().copied())
            .map(|(label, hex)| {
                menu::Entry::check(
                    &format!("wnp_buttons:{}", hex),
                    label,
                    a.buttons_color.eq_ignore_ascii_case(hex),
                )
            })
            .collect();
        let text_menu: Vec<menu::Entry> = std::iter::once(("Default", "#FFF0F0F0"))
            .chain(NP_COLORS.iter().copied())
            .map(|(label, hex)| {
                menu::Entry::check(
                    &format!("wnp_text:{}", hex),
                    label,
                    a.text_color.eq_ignore_ascii_case(hex),
                )
            })
            .collect();
        vec![
            menu::Entry::sub("Layout", layout_menu),
            menu::Entry::sub("Style", style_menu),
            menu::Entry::check("wnp_show_seek", "Show Seek Bar", a.show_seek_bar),
            menu::Entry::check("wnp_show_controls", "Show Controls", a.show_controls),
            menu::Entry::check("wnp_show_app", "Show App Label", a.show_app_label),
            menu::Entry::check("wnp_show_cover", "Show Album Cover", a.show_cover),
            menu::Entry::check("wnp_neutral", "Neutral colors", a.neutral_colors),
            menu::Entry::check("wnp_dark", "Dark mode", a.dark_mode),
            menu::Entry::sub("Accent color", accent_menu),
            menu::Entry::sub("Buttons color", buttons_menu),
            menu::Entry::sub("Text color", text_menu),
        ]
    }
    fn np_bar_menu_entries(&self) -> Vec<menu::Entry> {
        let s = &self.config.settings;
        let width_cur = s.nowplaying_bar_width;
        let width_menu = [280.0f32, 320.0, 420.0, 580.0, 760.0, 900.0, 1100.0, 1400.0, 1800.0]
            .into_iter()
            .map(|w| {
                menu::Entry::check(
                    &format!("np_bar_width:{}", w),
                    &format!("{} px", w as i32),
                    (width_cur - w).abs() < 0.5,
                )
            })
            .collect();
        let height_cur = s.nowplaying_bar_height;
        let height_menu = [
            (0.0f32, "Auto (taskbar)"),
            (28.0, "Slim (28 px)"),
            (36.0, "Small (36 px)"),
            (44.0, "Compact (44 px)"),
            (56.0, "Medium (56 px)"),
            (72.0, "Large (72 px)"),
            (96.0, "XL (96 px)"),
        ]
        .into_iter()
        .map(|(h, label)| {
            menu::Entry::check(
                &format!("np_bar_height:{}", h),
                label,
                (height_cur - h).abs() < 0.5 || (h <= 1.0 && height_cur <= 1.0),
            )
        })
        .collect();
        let scale_cur = s.nowplaying_bar_scale;
        let scale_menu = [0.8f32, 0.9, 1.0, 1.1, 1.25, 1.5]
            .into_iter()
            .map(|sc| {
                menu::Entry::check(
                    &format!("np_bar_scale:{}", sc),
                    &format!("{} %", (sc * 100.0).round() as i32),
                    (scale_cur - sc).abs() < 0.01,
                )
            })
            .collect();
        let rad_cur = s.nowplaying_bar_corner_radius;
        let radius_menu = [0.0f32, 6.0, 12.0, 16.0, 20.0, 24.0, 32.0, 40.0, 48.0]
            .into_iter()
            .map(|r| {
                menu::Entry::check(
                    &format!("np_bar_radius:{}", r),
                    &format!("{} px", r as i32),
                    (rad_cur - r).abs() < 0.5,
                )
            })
            .collect();
        // Menu compact : le layout, le style, la visibilité et les couleurs
        // sont regroupés dans « Design » (un seul niveau de menu principal)
        // pour tenir sur tous les écrans sans doublon « Design ».
        let mut v = vec![
            menu::Entry::sub("Design", self.np_media_settings_entries()),
            menu::Entry::sub("Media Source", self.np_source_entries()),
            menu::Entry::sep(),
        ];
        v.push(menu::Entry::sub("Bar width", width_menu));
        v.push(menu::Entry::sub("Bar height", height_menu));
        v.push(menu::Entry::sub("Bar scale", scale_menu));
        v.push(menu::Entry::sub("Bar corner radius", radius_menu));
        v.push(menu::Entry::item("np_bar_center", "Center on taskbar"));
        v.push(menu::Entry::item("np_bar_reset", "Reset bar size"));
        v.push(menu::Entry::sep());
        v.push(menu::Entry::check(
            "np_bar_resize",
            "Show resize handle",
            s.nowplaying_bar_show_resize_handle,
        ));
        v.push(menu::Entry::check(
            "np_bar_full",
            "Full width",
            s.nowplaying_bar_full_width,
        ));
        v.push(menu::Entry::check(
            "np_bar_hide_fs",
            "Hide in fullscreen",
            s.nowplaying_bar_hide_fullscreen,
        ));
        v.push(menu::Entry::item("np_unpin", "Unpin from taskbar"));
        v.push(menu::Entry::item("np_edit", "Edit Bar Settings..."));
        v
    }
    fn radio_settings_entries(&self) -> Vec<menu::Entry> {
        let s = &self.config.settings;
        let art_cur = s.radio_artwork_source.to_lowercase();
        let accent_menu: Vec<menu::Entry> = RADIO_COLORS
            .iter()
            .map(|(label, hex)| {
                menu::Entry::check(
                    &format!("radio_accent:{}", hex),
                    label,
                    s.radio_accent_color.eq_ignore_ascii_case(hex),
                )
            })
            .collect();
        vec![menu::Entry::sub(
            "Radio Settings...",
            vec![
                menu::Entry::check("radio_np", "Show in Now Playing", s.radio_show_in_nowplaying),
                menu::Entry::check("radio_discord", "Show on Discord", s.radio_show_on_discord),
                menu::Entry::sub(
                    "Artwork",
                    vec![
                        menu::Entry::check("radio_art:favicon", "Station logo", art_cur == "favicon"),
                        menu::Entry::check("radio_art:itunes", "iTunes cover", art_cur == "itunes"),
                    ],
                ),
                menu::Entry::sub("Accent color", accent_menu),
            ],
        )]
    }
    fn sysmon_settings_entries(&self, custom: &serde_json::Value) -> Vec<menu::Entry> {
        let cpu = custom.get("show_cpu").and_then(|v| v.as_bool()).unwrap_or(true);
        let mem = custom.get("show_mem").and_then(|v| v.as_bool()).unwrap_or(true);
        let interval = custom.get("interval").and_then(|v| v.as_f64()).unwrap_or(1.5);
        let rates = [
            (0.5, "Fast (0.5s)"),
            (1.0, "Normal (1.0s)"),
            (1.5, "Medium (1.5s)"),
            (2.0, "Slow (2.0s)"),
            (5.0, "Very Slow (5.0s)"),
        ];
        let rate_items: Vec<menu::Entry> = rates
            .iter()
            .map(|(r, label)| {
                menu::Entry::check(
                    &format!("sys_rate:{}", r),
                    label,
                    (interval - r).abs() < 0.05,
                )
            })
            .collect();
        vec![
            menu::Entry::check("sys_cpu", "Show CPU Utilization", cpu),
            menu::Entry::check("sys_mem", "Show Memory Utilization", mem),
            menu::Entry::sub("Refresh Rate", rate_items),
        ]
    }
    /// Sous-menus de réglages spécifiques d'un widget (WidgetSettingsMenu.Build du .NET).
    fn widget_settings_entries(
        &self,
        kind: &GadgetKind,
        custom: &serde_json::Value,
    ) -> Vec<menu::Entry> {
        let mut v = Vec::new();
        match kind {
            GadgetKind::NowPlaying => {
                v.push(menu::Entry::sep());
                v.push(menu::Entry::sub("Media Source", self.np_source_entries()));
                v.push(menu::Entry::sub(
                    "Media Settings...",
                    self.np_widget_media_settings_entries(custom),
                ));
            }
            GadgetKind::Radio => {
                v.push(menu::Entry::sep());
                v.extend(self.radio_settings_entries());
            }
            GadgetKind::Clock => {
                v.push(menu::Entry::sep());
                let show_sec = custom.get("show_seconds").and_then(|x| x.as_bool()).unwrap_or(true);
                let is24 = custom.get("is_24hour").and_then(|x| x.as_bool()).unwrap_or(true);
                let col = custom
                    .get("text_color")
                    .and_then(|x| x.as_str())
                    .unwrap_or("#7DD3FC")
                    .to_uppercase();
                let fsz = custom.get("font_size").and_then(|x| x.as_f64()).unwrap_or(36.0);
                v.push(menu::Entry::sub(
                    "Clock Settings...",
                    vec![
                        menu::Entry::check("clock_sec", "Show Seconds", show_sec),
                        menu::Entry::check("clock_24", "24-Hour Format", is24),
                        menu::Entry::sub(
                            "Clock Color",
                            vec![
                                menu::Entry::check("clock_color:#7DD3FC", "Ice Blue", col == "#7DD3FC"),
                                menu::Entry::check("clock_color:#FFFFFF", "White", col == "#FFFFFF"),
                                menu::Entry::check("clock_color:#4AF626", "Matrix Green", col == "#4AF626"),
                                menu::Entry::check("clock_color:#FFB000", "Amber Orange", col == "#FFB000"),
                                menu::Entry::check("clock_color:#FF3E3E", "Cyber Red", col == "#FF3E3E"),
                            ],
                        ),
                        menu::Entry::sub(
                            "Font Size",
                            vec![
                                menu::Entry::check("clock_size:24", "Small (24pt)", (fsz - 24.0).abs() < 0.1),
                                menu::Entry::check("clock_size:36", "Medium (36pt)", (fsz - 36.0).abs() < 0.1),
                                menu::Entry::check("clock_size:48", "Large (48pt)", (fsz - 48.0).abs() < 0.1),
                                menu::Entry::check("clock_size:64", "Huge (64pt)", (fsz - 64.0).abs() < 0.1),
                            ],
                        ),
                    ],
                ));
            }
            GadgetKind::Sysmon => {
                v.push(menu::Entry::sep());
                v.push(menu::Entry::sub(
                    "System Monitor Settings...",
                    self.sysmon_settings_entries(custom),
                ));
            }
            GadgetKind::Football => {
                v.push(menu::Entry::sep());
                v.push(menu::Entry::item("fb_refresh", "Refresh now"));
                v.push(menu::Entry::item("fb_fav", "Favorites…"));
            }
            GadgetKind::PostIt => {
                v.push(menu::Entry::sep());
                let bg_cur = custom
                    .get("bg_color")
                    .and_then(|x| x.as_str())
                    .unwrap_or("#FFE39C")
                    .to_uppercase();
                let fg_cur = custom
                    .get("text_color")
                    .and_then(|x| x.as_str())
                    .unwrap_or("#000000")
                    .to_uppercase();
                let bg_colors = [
                    ("Yellow Notes", "#FFE39C"),
                    ("Pink Notes", "#FFCCD5"),
                    ("Green Notes", "#D4ECD5"),
                    ("Blue Notes", "#CFE8FC"),
                    ("Purple Notes", "#ECD4FC"),
                    ("Dark Notes", "#FF2B2B2B"),
                    ("Dark Blue Notes", "#FF1E3A5F"),
                    ("Dark Purple Notes", "#FF3A1E5F"),
                    ("Dark Green Notes", "#FF1E4A3A"),
                ];
                let fg_colors = [
                    ("Black Text", "#000000"),
                    ("Red Text", "#EF4444"),
                    ("Blue Text", "#3B82F6"),
                    ("Green Text", "#10B981"),
                    ("White Text", "#FFFFFF"),
                ];
                v.push(menu::Entry::sub(
                    "Note Color",
                    bg_colors
                        .iter()
                        .map(|(label, hex)| {
                            menu::Entry::check(
                                &format!("postit_bg:{}", hex),
                                label,
                                bg_cur == hex.to_uppercase(),
                            )
                        })
                        .collect(),
                ));
                v.push(menu::Entry::sub(
                    "Text Color",
                    fg_colors
                        .iter()
                        .map(|(label, hex)| {
                            menu::Entry::check(
                                &format!("postit_fg:{}", hex),
                                label,
                                fg_cur == hex.to_uppercase(),
                            )
                        })
                        .collect(),
                ));
            }
        }
        v
    }
    /// CustomData effectif d'un widget de l'îlot : celui du gadget du même type
    /// sur le bureau s'il existe (réglages partagés comme le .NET), sinon le
    /// stockage par type de l'îlot (Settings.island_widget_custom).
    pub(super) fn island_widget_custom(&self, key: &str) -> serde_json::Value {
        if let Some(kind) = island_key_kind(key) {
            if let Some(g) = self.config.gadgets.iter().find(|g| g.kind == kind) {
                return normalize_custom_object(&g.custom);
            }
        }
        self.config
            .settings
            .island_widget_custom
            .get(&island_custom_key(key))
            .map(normalize_custom_object)
            .unwrap_or_else(|| serde_json::json!({}))
    }
    /// Menu de l'Island déployée : réglages du widget actif + retrait + édition.
    fn island_widget_menu_entries(&self, key: &str) -> Vec<menu::Entry> {
        let mut v = Vec::new();
        let (kind, custom) = match island_key_kind(key) {
            Some(k) => (Some(k), self.island_widget_custom(key)),
            None => (None, serde_json::json!({})),
        };
        if let Some(k) = kind {
            let mut extras = self.widget_settings_entries(&k, &custom);
            // Pas de séparateur en tête pour l'Island.
            if matches!(extras.first(), Some(menu::Entry::Separator)) {
                extras.remove(0);
            }
            v.extend(extras);
        }
        if let Some(cid) = key.strip_prefix("ContainerPortal:") {
            let s = self
                .config
                .settings
                .island_portals
                .get(&cid.to_lowercase())
                .cloned()
                .unwrap_or_default();
            let style_cur = s.style.to_lowercase();
            let mut sub = Vec::new();
            sub.push(menu::Entry::sub(
                "Display",
                ["Grid", "Compact", "List", "Details"]
                    .iter()
                    .map(|style| {
                        menu::Entry::check(
                            &format!("portal_style:{}", style),
                            style,
                            style_cur == style.to_lowercase(),
                        )
                    })
                    .collect(),
            ));
            sub.push(menu::Entry::check(
                "portal_labels",
                "Show labels",
                s.show_labels,
            ));
            sub.push(menu::Entry::sub(
                "Icon size",
                [24.0f32, 32.0, 40.0, 48.0, 64.0]
                    .iter()
                    .map(|sz| {
                        menu::Entry::check(
                            &format!("portal_icon:{}", *sz as i32),
                            &format!("{}", *sz as i32),
                            (s.icon_size - *sz).abs() < 0.6,
                        )
                    })
                    .collect(),
            ));
            let mut cols = vec![menu::Entry::check("portal_cols:0", "Auto", s.columns == 0)];
            for c in [2u32, 3, 4, 5, 6] {
                cols.push(menu::Entry::check(
                    &format!("portal_cols:{}", c),
                    &c.to_string(),
                    s.columns == c,
                ));
            }
            sub.push(menu::Entry::sub("Columns", cols));
            sub.push(menu::Entry::sub(
                "Spacing",
                [4.0f32, 6.0, 8.0, 12.0, 16.0]
                    .iter()
                    .map(|g| {
                        menu::Entry::check(
                            &format!("portal_gap:{}", *g as i32),
                            &format!("{}", *g as i32),
                            (s.gap - *g).abs() < 0.6,
                        )
                    })
                    .collect(),
            ));
            sub.push(menu::Entry::sub(
                "Background opacity",
                [0i32, 25, 50, 75, 100]
                    .iter()
                    .map(|p| {
                        menu::Entry::check(
                            &format!("portal_opacity:{}", p),
                            &format!("{}%", p),
                            (s.bg_opacity - (*p as f32 / 100.0)).abs() < 0.02,
                        )
                    })
                    .collect(),
            ));
            v.push(menu::Entry::sub("Portal settings", sub));
        }
        v.push(menu::Entry::sep());
        v.push(menu::Entry::item("island_remove", "Remove from island"));
        v.push(menu::Entry::item("island_edit", "Edit Properties..."));
        v
    }
    /// Entrées du menu contextuel de l'Island (pilule repliée ou widget déployé).
    fn island_menu_entries(&self, expanded: bool, key: &str) -> Vec<menu::Entry> {
        if expanded {
            self.island_widget_menu_entries(key)
        } else if self.config.settings.island_pin_taskbar {
            vec![menu::Entry::item("island_unpin", "Unpin Dynamic Island")]
        } else {
            let s = &self.config.settings;
            vec![
                menu::Entry::item("island_props", "Edit Properties..."),
                menu::Entry::sep(),
                menu::Entry::check(
                    "island_pin",
                    "Pin in front of the taskbar",
                    s.island_pin_taskbar,
                ),
                menu::Entry::check("island_up", "Expand upwards", s.island_expand_up),
                menu::Entry::check(
                    "island_hover",
                    "Expand on mouse hover",
                    s.island_expand_on_hover,
                ),
            ]
        }
    }
    fn apply_island_menu(&mut self, id: &str, key: &str) {
        if id.starts_with("portal_") {
            if let Some(cid) = key.strip_prefix("ContainerPortal:") {
                let cid = cid.to_lowercase();
                let s = self.config.settings.island_portals.entry(cid).or_default();
                if let Some(v) = id.strip_prefix("portal_style:") {
                    s.style = v.to_string();
                } else if id == "portal_labels" {
                    s.show_labels = !s.show_labels;
                } else if let Some(v) = id.strip_prefix("portal_icon:") {
                    if let Ok(n) = v.parse::<f32>() {
                        s.icon_size = n;
                    }
                } else if let Some(v) = id.strip_prefix("portal_cols:") {
                    if let Ok(n) = v.parse::<u32>() {
                        s.columns = n;
                    }
                } else if let Some(v) = id.strip_prefix("portal_gap:") {
                    if let Ok(n) = v.parse::<f32>() {
                        s.gap = n;
                    }
                } else if let Some(v) = id.strip_prefix("portal_opacity:") {
                    if let Ok(n) = v.parse::<f32>() {
                        s.bg_opacity = n / 100.0;
                    }
                }
                self.mark_dirty();
                return;
            }
        }
        if id == "island_unpin" {
            self.config.settings.island_pin_taskbar = false;
            self.mark_dirty();
            return;
        }
        if id == "island_remove" {
            self.config.settings.island_widgets.retain(|k| k != key);
            let n = self.config.settings.island_widgets.len();
            if n == 0 {
                self.island.index = 0;
                self.config.settings.island_selected_index = 0;
            } else if self.island.index >= n {
                self.island.index = n - 1;
                self.config.settings.island_selected_index = self.island.index;
            }
            self.mark_dirty();
            return;
        }
        if id == "island_edit" {
            self.dashboard_open = true;
            self.dashboard_focus = 3;
            self.open_island_widget_editor(key);
            return;
        }
        if id == "island_props" {
            self.dash_page = DashPage::Island;
            self.dashboard_open = true;
                self.dashboard_focus = 3;
            return;
        }
        if id == "island_pin" {
            self.config.settings.island_pin_taskbar = !self.config.settings.island_pin_taskbar;
            self.mark_dirty();
            return;
        }
        if id == "island_up" {
            self.config.settings.island_expand_up = !self.config.settings.island_expand_up;
            self.mark_dirty();
            return;
        }
        if id == "island_hover" {
            self.config.settings.island_expand_on_hover = !self.config.settings.island_expand_on_hover;
            self.mark_dirty();
            return;
        }
        // Réglages widget : gadget du même type s'il existe, sinon stockage
        // par type de l'îlot (mêmes options même sans widget bureau).
        if let Some(k) = island_key_kind(key) {
            if let Some(gi) = self.config.gadgets.iter().position(|g| g.kind == k) {
                self.apply_widget_menu(id, gi);
            } else {
                self.apply_island_only_widget_menu(id, key);
            }
        }
    }
    /// Rafraîchit immédiatement les scores Football (menu contextuel).
    fn football_refresh_now(&mut self) {
        let cmd = self.foot_cmd.clone();
        self.football.refresh(&cmd);
    }
    /// Ouvre la fenêtre Favorites (Follow teams) et charge les équipes ESPN.
    fn football_open_favorites(&mut self) {
        self.football.show_favorites = true;
        self.football.fav_search.clear();
        self.football.fav_focus_pending = true;
        self.football.fav_loading = true;
        let leagues: Vec<String> = football_g::CURATED_LEAGUES
            .iter()
            .map(|(s, _)| s.to_string())
            .collect();
        let _ = self
            .foot_cmd
            .send(football_api::FootballCmd::FetchTeams { leagues });
    }
    /// Applique une option de widget quand il n'y a pas de gadget bureau du
    /// même type : réglages custom dans Settings.island_widget_custom, le reste
    /// dans les réglages globaux (même logique que apply_widget_menu).
    fn apply_island_only_widget_menu(&mut self, id: &str, key: &str) {
        match id {
            "fb_refresh" => {
                self.football_refresh_now();
                return;
            }
            "fb_fav" => {
                self.football_open_favorites();
                return;
            }
            _ => {}
        }
        let mut handled_custom = false;
        if id.starts_with("wnp_") {
            let settings = self.config.settings.clone();
            let entry = self
                .config
                .settings
                .island_widget_custom
                .entry(island_custom_key(key))
                .or_insert_with(|| serde_json::json!({}));
            handled_custom = nowplaying::apply_custom_menu_action(entry, id, &settings);
        } else if id.starts_with("clock_") || id.starts_with("sys_") || id.starts_with("postit_") {
            let entry = self
                .config
                .settings
                .island_widget_custom
                .entry(island_custom_key(key))
                .or_insert_with(|| serde_json::json!({}));
            if !entry.is_object() {
                *entry = serde_json::json!({});
            }
            let obj = entry.as_object_mut().unwrap();
            let toggle = |obj: &mut serde_json::Map<String, serde_json::Value>,
                          k: &str,
                          def: bool| {
                let cur = obj.get(k).and_then(|v| v.as_bool()).unwrap_or(def);
                obj.insert(k.to_string(), serde_json::json!(!cur));
            };
            if id == "clock_sec" {
                toggle(obj, "show_seconds", true);
                handled_custom = true;
            } else if id == "clock_24" {
                toggle(obj, "is_24hour", true);
                handled_custom = true;
            } else if let Some(hex) = id.strip_prefix("clock_color:") {
                obj.insert("text_color".to_string(), serde_json::json!(hex));
                handled_custom = true;
            } else if let Some(sz) = id.strip_prefix("clock_size:") {
                let v: f64 = sz.parse().unwrap_or(36.0);
                obj.insert("font_size".to_string(), serde_json::json!(v));
                handled_custom = true;
            } else if id == "sys_cpu" || id == "sys_mem" {
                let k = if id == "sys_cpu" { "show_cpu" } else { "show_mem" };
                toggle(obj, k, true);
                handled_custom = true;
            } else if let Some(v) = id.strip_prefix("sys_rate:") {
                let v: f64 = v.parse().unwrap_or(1.5);
                obj.insert("interval".to_string(), serde_json::json!(v));
                handled_custom = true;
            } else if let Some(hex) = id.strip_prefix("postit_bg:") {
                obj.insert("bg_color".to_string(), serde_json::json!(hex));
                handled_custom = true;
            } else if let Some(hex) = id.strip_prefix("postit_fg:") {
                obj.insert("text_color".to_string(), serde_json::json!(hex));
                handled_custom = true;
            }
        }
        if handled_custom {
            self.mark_dirty();
        } else {
            self.apply_np_global_menu(id);
        }
    }
    /// Mémorise la position courante du container sous la signature écran active.
    fn sync_screen_profile(&mut self, idx: usize) {
        let sig = self.screen_sig.clone();
        if let Some(c) = self.config.containers.get_mut(idx) {
            c.resolution_positions
                .insert(sig, [c.x, c.y, c.width, c.height]);
        }
    }
    fn desktop_dirs() -> Vec<PathBuf> {
        let mut v = Vec::new();
        if let Some(up) = std::env::var_os("USERPROFILE") {
            v.push(PathBuf::from(up).join("Desktop"));
        }
        if let Some(pubd) = std::env::var_os("PUBLIC") {
            let p = PathBuf::from(pubd).join("Desktop");
            if !v.contains(&p) {
                v.push(p);
            }
        }
        v
    }
    fn is_desktop_dir(dir: &str) -> bool {
        let norm = |s: &str| {
            s.trim_end_matches(|c| c == '\\' || c == '/')
                .to_lowercase()
        };
        let target = norm(dir);
        !target.is_empty()
            && Self::desktop_dirs()
                .iter()
                .any(|d| norm(&d.to_string_lossy()) == target)
    }
    /// Marque comme "faits par Palisades" les fichiers apparus sur le bureau
    /// pendant une operation (deplacement/copie/raccourci) pour que le tri
    /// auto du bureau ne les re-triangule pas dans un conteneur.
    fn ignore_new_desktop_paths(&self, before: Option<&HashSet<String>>) {
        let Some(before) = before else {
            return;
        };
        let after = Self::desktop_entry_paths();
        for p in after.difference(before) {
            autosort::mark_ignored(&self.autosort_ignore, p);
        }
    }
    fn desktop_icon_rect(pos: Pos2) -> Rect {
        Rect::from_min_size(pos, Vec2::new(DESKTOP_ICON_W, DESKTOP_ICON_H))
    }
    /// Reconstruit la liste des icônes du bureau non assignées à un container
    /// (équivalent .NET `UnassignedShortcuts` + `RebuildDesktopIcons`).
    fn refresh_desktop_icons(&mut self, sw: f32, sh: f32) {
        let mut assigned: HashSet<String> = HashSet::new();
        for c in &self.config.containers {
            for it in &c.shortcuts {
                for p in [&it.shortcut_path, &it.target_path, &it.icon_path] {
                    if !p.is_empty() {
                        assigned.insert(p.to_lowercase());
                    }
                }
            }
        }
        // Private Box verrouille : ses raccourcis chiffres ne sont plus dans
        // `shortcuts`, on masque leurs fichiers du bureau via leurs empreintes.
        let locked_hashes = private_locked_path_hashes(&self.config.containers);
        let mut old_pos: HashMap<String, Pos2> =
            self.desktop_icons.iter().map(|i| (i.path.clone(), i.pos)).collect();
        let mut seen: HashSet<String> = HashSet::new();
        let mut scanned: Vec<(String, Item)> = Vec::new();
        for dir in Self::desktop_dirs() {
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            for entry in rd.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                let lower = name.to_lowercase();
                if name.starts_with('.')
                    || lower == "desktop.ini"
                    || lower == "thumbs.db"
                {
                    continue;
                }
                let path = entry.path();
                let ps = path.to_string_lossy().to_string();
                let key = ps.to_lowercase();
                if assigned.contains(&key)
                    || (!locked_hashes.is_empty()
                        && locked_hashes.contains(&crypto::hash_path(&key)))
                    || !seen.insert(key)
                {
                    continue;
                }
                let is_shortcut = lower.ends_with(".lnk") || lower.ends_with(".url");
                let display = if is_shortcut && name.len() > 4 {
                    name[..name.len() - 4].to_string()
                } else {
                    name.clone()
                };
                let display = crate::core::encoding::repair_mojibake(&display);
                let shortcut = if is_shortcut { ps.clone() } else { String::new() };
                let item = Item {
                    name: display,
                    target_path: ps.clone(),
                    shortcut_path: shortcut,
                    ..Default::default()
                };
                scanned.push((ps, item));
            }
        }
        scanned.sort_by(|a, b| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase()));
        // Corbeille : icône virtuelle en tête (comme RebuildDesktopIcons du .NET),
        // affichée quand Defaults > Behavior > Show Recycle Bin est actif.
        if self.config.defaults.show_recycle_bin {
            let rb = Item {
                name: "Recycle Bin".to_string(),
                target_path: RECYCLE_BIN_PATH.to_string(),
                icon_path: RECYCLE_BIN_PATH.to_string(),
                shortcut_path: RECYCLE_BIN_PATH.to_string(),
                ..Default::default()
            };
            scanned.insert(0, (RECYCLE_BIN_PATH.to_string(), rb));
        }
        let blocked = self.desktop_blocked_rects(sw, sh);
        let cols = (((sw - 24.0) / DESKTOP_ICON_W).floor() as i32).max(1);
        let rows = (((sh - 24.0) / DESKTOP_ICON_H).floor() as i32).max(1);
        // Grille Windows 11 : chaque icône occupe une case, aucun chevauchement.
        // 1) on garde les icônes qui ont déjà une position (mémorisée ou en session),
        //    recalée sur la case libre la plus proche si elle est prise par un autre ;
        let mut occupied: HashSet<(i32, i32)> = HashSet::new();
        let mut placed: Vec<Option<DesktopIcon>> = Vec::with_capacity(scanned.len());
        for (path, item) in scanned {
            let known = old_pos
                .remove(&path)
                .or_else(|| {
                    self.config
                        .desktop_icon_positions
                        .get(&path)
                        .map(|[x, y]| Pos2::new(*x, *y))
                });
            if let Some(p) = known {
                let cell = desktop_pos_cell(p);
                // Une icône connue garde sa case même si un container la recouvre
                // (comme le .NET : les containers ne déplacent pas les icônes du
                // bureau ; seule une autre icône ou un bord d'écran la décale).
                let cell = known_icon_cell(cell, &occupied, sw, sh, cols, rows);
                occupied.insert(cell);
                placed.push(Some(DesktopIcon {
                    path,
                    item,
                    pos: desktop_cell_pos(cell.0, cell.1),
                }));
            } else {
                placed.push(Some(DesktopIcon {
                    path,
                    item,
                    pos: Pos2::ZERO,
                }));
            }
        }
        // 2) les nouvelles icônes remplissent les premières cases libres, colonne
        //    par colonne de haut en bas (ordre Windows 11), en évitant containers.
        let mut new_icons: Vec<DesktopIcon> = Vec::with_capacity(placed.len());
        for slot in placed.into_iter().flatten() {
            if slot.pos != Pos2::ZERO {
                new_icons.push(slot);
            } else {
                let cell = first_free_cell(&occupied, &blocked, sw, sh, cols, rows)
                    .unwrap_or(nearest_free_cell((0, 0), &occupied, &blocked, sw, sh, cols, rows));
                occupied.insert(cell);
                new_icons.push(DesktopIcon {
                    path: slot.path,
                    item: slot.item,
                    pos: desktop_cell_pos(cell.0, cell.1),
                });
            }
        }
        let keep: HashSet<String> = new_icons.iter().map(|i| i.path.clone()).collect();
        self.desktop_selected.retain(|p| keep.contains(p));
        self.desktop_icons = new_icons;
        self.desktop_scan_at = Instant::now();
    }
    /// Rectangles occupés par les containers et gadgets visibles (cases interdites).
    fn desktop_blocked_rects(&self, sw: f32, sh: f32) -> Vec<Rect> {
        let mut blocked: Vec<Rect> = Vec::new();
        for c in &self.config.containers {
            if !c.is_visible {
                continue;
            }
            let open = self.open_curtains.contains(&c.id);
            let wb = overlay_work_bottom(sh);
            let (rx, ry, rw, rh) = overlay::container_rect(c, open, sw, sh, wb);
            let full_h = if c.is_expanded { c.height } else { rh };
            blocked.push(Rect::from_min_size(Pos2::new(rx, ry), Vec2::new(rw, full_h.max(rh))));
        }
        for g in &self.config.gadgets {
            blocked.push(Rect::from_min_size(
                Pos2::new(g.x, g.y),
                Vec2::new(g.width, g.height.max(80.0)),
            ));
        }
        blocked
    }
    fn desktop_icon_at(&self, p: Pos2) -> Option<usize> {
        if self.config.settings.desktop_overlay_hidden {
            return None;
        }
        self.desktop_icons
            .iter()
            .rposition(|i| Self::desktop_icon_rect(i.pos).contains(p))
    }
    /// Bascule l'affichage des conteneurs et raccourcis du bureau (double-clic
    /// sur l'overlay vide, menu clic droit ou reglage Desk Settings).
    fn toggle_desktop_items(&mut self, ctx: &egui::Context) {
        self.config.settings.desktop_overlay_hidden = !self.config.settings.desktop_overlay_hidden;
        let hidden = self.config.settings.desktop_overlay_hidden;
        self.clear_overlay_menus_now();
        self.draw_rect = None;
        self.desktop_drag = None;
        self.desktop_press_launch = None;
        self.desktop_selected.clear();
        self.container_selected.clear();
        self.shortcut_drag = None;
        self.container_rect_sel = None;
        self.selected_item = None;
        self.overlay_sel_container = None;
        if hidden {
            self.open_android = None;
            self.android_closing = false;
            self.android_rename = None;
            self.island_menu = None;
            self.np_bar_menu = None;
        }
        self.mark_dirty();
        ctx.request_repaint();
    }
    /// Peint les icônes du bureau non assignées (couche sous les containers).
    fn draw_desktop_icons(&mut self, ctx: &egui::Context, pointer: Pos2, sw: f32, sh: f32) {
        // La couche est toujours créée (même vide) pour rester sous les tuiles
        // Android et les containers dans l'ordre de dessin d'egui.
        let hidden = self.config.settings.desktop_overlay_hidden;
        let drag_paths: HashSet<String> = if self.desktop_drag.as_ref().is_some_and(|d| d.moved) {
            self.desktop_drag
                .as_ref()
                .map(|d| {
                    d.originals
                        .iter()
                        .filter_map(|(i, _)| self.desktop_icons.get(*i).map(|ic| ic.path.clone()))
                        .collect()
                })
                .unwrap_or_default()
        } else {
            HashSet::new()
        };
        let list: Vec<(String, Pos2, Item, bool, bool, Option<f32>, Option<f32>, bool)> = if hidden {
            Vec::new()
        } else {
            self.desktop_icons
                .iter()
                .map(|i| {
                    let hovered = Self::desktop_icon_rect(i.pos).contains(pointer);
                    let fx_t = self.fx.progress(&format!("dfx:{}", i.path), 0.80);
                    let launch_t = self.fx.progress(&format!("dlbx:{}", i.path), 0.26);
                    if fx_t.is_some() || launch_t.is_some() {
                        ctx.request_repaint();
                    }
                    (
                        i.path.clone(),
                        i.pos,
                        i.item.clone(),
                        self.desktop_selected.contains(&i.path),
                        hovered,
                        fx_t,
                        launch_t,
                        drag_paths.contains(&i.path),
                    )
                })
                .collect()
        };
        let icons = &mut self.icons;
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(sw.max(1.0), sh.max(1.0)));
        egui::Area::new(Id::new("desktop_icons"))
            .fixed_pos(Pos2::ZERO)
            .constrain(false)
            // Middle : toujours au-dessus de l'ambiance (Background) et sous
            // les containers (crees apres, meme ordre), donc raccourcis visibles.
            .order(egui::Order::Middle)
            .show(ctx, |ui| {
                let mut p = ui.painter().clone();
                p.set_clip_rect(screen);
                for (path, pos, item, selected, hovered, fx_t, launch_t, dragging) in list {
                    let cell = Self::desktop_icon_rect(pos);
                    if !cell.intersects(screen) {
                        continue;
                    }
                    let sel_t = anim::bool_time(
                        ctx,
                        Id::new(("dhicon_sel", path.as_str())),
                        selected,
                        0.12,
                    );
                    let hover_t = anim::bool_time(
                        ctx,
                        Id::new(("dhicon_hover", path.as_str())),
                        hovered,
                        0.12,
                    );
                    if sel_t > 0.01 {
                        p.rect_filled(
                            cell,
                            CornerRadius::same(6),
                            Color32::from_rgba_unmultiplied(125, 211, 252, (46.0 * sel_t) as u8),
                        );
                        p.rect_stroke(
                            cell,
                            CornerRadius::same(6),
                            Stroke::new(
                                1.0,
                                Color32::from_rgba_unmultiplied(125, 211, 252, (190.0 * sel_t) as u8),
                            ),
                            egui::StrokeKind::Inside,
                        );
                    } else if hover_t > 0.01 {
                        p.rect_filled(
                            cell,
                            CornerRadius::same(6),
                            Color32::from_rgba_unmultiplied(255, 255, 255, (22.0 * hover_t) as u8),
                        );
                    }
                    let (fx_dx, fx_scale) = match fx_t {
                        Some(pv) => (
                            anim::wiggle(pv, 2.5, 5.0),
                            0.45 + 0.55 * anim::ease_out_back((pv / 0.5).clamp(0.0, 1.0)),
                        ),
                        None => (0.0, 1.0),
                    };
                    let base_img_rect = Rect::from_center_size(
                        Pos2::new(cell.center().x, cell.top() + 27.0),
                        Vec2::new(44.0, 44.0),
                    );
                    // Lévitation pendant un drag : ombre + léger flottement.
                    let (lift_dy, drag_scale) = if dragging {
                        let no_anim = anim::disabled();
                        let t = if no_anim {
                            0.0
                        } else {
                            ctx.request_repaint();
                            ctx.input(|i| i.time) as f32
                        };
                        let sh = Rect::from_center_size(
                            Pos2::new(cell.center().x, base_img_rect.bottom() - 1.0),
                            Vec2::new(42.0, 10.0),
                        );
                        p.rect_filled(
                            sh,
                            CornerRadius::same(6),
                            Color32::from_black_alpha(80),
                        );
                        let bob = if no_anim { 0.0 } else { (t * 10.0).sin() * 1.8 };
                        (-5.0 + bob, 1.08)
                    } else {
                        (0.0, 1.0)
                    };
                    let bounce_scale = launch_t
                        .map(|lp| 1.0 - 0.18 * (lp * std::f32::consts::PI).sin())
                        .unwrap_or(1.0);
                    let img_rect = Rect::from_center_size(
                        base_img_rect.center() + Vec2::new(fx_dx, lift_dy),
                        base_img_rect.size()
                            * (fx_scale * drag_scale * bounce_scale * (1.0 + 0.08 * hover_t)),
                    );
                    if dragging {
                        p.rect_stroke(
                            img_rect.expand(3.0),
                            CornerRadius::same(9),
                            Stroke::new(1.5, Color32::from_rgba_unmultiplied(125, 211, 252, 200)),
                            egui::StrokeKind::Inside,
                        );
                    }
                    if let Some(pv) = fx_t {
                        let a = ((1.0 - pv).clamp(0.0, 1.0) * 180.0) as u8;
                        p.rect_stroke(
                            cell.expand(2.0),
                            CornerRadius::same(8),
                            Stroke::new(2.0, Color32::from_rgba_unmultiplied(125, 211, 252, a)),
                            egui::StrokeKind::Inside,
                        );
                    }
                    if let Some(t) = icons.get(ctx, &item.icon_source()) {
                        p.image(
                            t.id,
                            img_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        p.rect_filled(img_rect, CornerRadius::same(6), category_color(item.category()));
                        let initials: String = item
                            .display_name()
                            .chars()
                            .filter(|c| c.is_alphanumeric())
                            .take(2)
                            .collect::<String>()
                            .to_uppercase();
                        p.text(
                            img_rect.center(),
                            Align2::CENTER_CENTER,
                            if initials.is_empty() { "?".to_string() } else { initials },
                            FontId::proportional(16.0),
                            Color32::WHITE,
                        );
                    }
                    for (li, line) in desktop_label_lines(&item.display_name()).iter().enumerate() {
                        let lp = Pos2::new(
                            cell.center().x + fx_dx,
                            cell.top() + 52.0 + li as f32 * 13.0 + lift_dy,
                        );
                        p.text(
                            lp + Vec2::new(1.0, 1.0),
                            Align2::CENTER_TOP,
                            line,
                            FontId::proportional(11.0),
                            Color32::from_black_alpha(190),
                        );
                        p.text(
                            lp,
                            Align2::CENTER_TOP,
                            line,
                            FontId::proportional(11.0),
                            Color32::WHITE,
                        );
                    }
                }
            });
    }
    /// Interactions souris sur le bureau : sélection / drag des icônes et tracé
    /// du rectangle de création au clic gauche maintenu sur une zone vide.
    fn desktop_pointer(
        &mut self,
        ctx: &egui::Context,
        on_overlay_ui: bool,
        menus_open: bool,
        pointer: Pos2,
        sw: f32,
        sh: f32,
    ) {
        let (pressed, released, down, pos, ctrl, secondary_pressed) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.pointer.primary_down(),
                i.pointer.latest_pos().unwrap_or(pointer),
                i.modifiers.ctrl || i.modifiers.command,
                i.pointer.secondary_pressed(),
            )
        });
        // Un conteneur est en cours de drag/resize ou un raccourci est glissé :
        // ne jamais dessiner de rectangle de sélection bureau par-dessus.
        let wb_hit = overlay_work_bottom(sh);
        let container_zone = !self.suspended
            && self.config.containers.iter().filter(|c| c.is_visible).any(|c| {
                let open = self.open_curtains.contains(&c.id);
                let (rx, ry, rw, rh) = overlay::container_rect(c, open, sw, sh, wb_hit);
                Rect::from_min_size(Pos2::new(rx, ry), Vec2::new(rw, rh))
                    .expand(10.0)
                    .contains(pos)
            });
        let container_busy = self.resize_origin.is_some()
            || self.shortcut_drag.is_some()
            || self.dragging;
        let on_overlay_ui = on_overlay_ui || container_zone || container_busy;
        if container_busy {
            self.draw_rect = None;
        }
        // Double-clic (bouton configurable dans Desk Settings) sur le bureau
        // vide : masque/affiche conteneurs et raccourcis de l'overlay.
        let toggle_key = crate::core::config::desktop_toggle_button_key(
            &self.config.settings.desktop_toggle_button,
        );
        let empty_desktop = !self.suspended
            && !on_overlay_ui
            && !menus_open
            && self.desktop_icon_at(pos).is_none();
        if empty_desktop {
            let mut toggle = false;
            match toggle_key {
                "Left" => {
                    toggle = ctx.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary));
                }
                "Middle" => {
                    toggle = ctx.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Middle));
                }
                "Mouse4" => {
                    toggle = ctx.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Extra1));
                }
                "Mouse5" => {
                    toggle = ctx.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Extra2));
                }
                "WheelUp" | "WheelDown" => {
                    let want: i8 = if toggle_key == "WheelUp" { 1 } else { -1 };
                    let mut dir = 0i8;
                    ctx.input(|i| {
                        for ev in &i.events {
                            if let egui::Event::MouseWheel { delta, .. } = ev {
                                if delta.y > 0.0 {
                                    dir = 1;
                                } else if delta.y < 0.0 {
                                    dir = -1;
                                }
                            }
                        }
                    });
                    if dir != 0 {
                        if dir == want {
                            let now = Instant::now();
                            if let Some((ld, lt)) = self.desk_wheel_last {
                                if ld == want
                                    && now.saturating_duration_since(lt) <= Duration::from_millis(500)
                                {
                                    toggle = true;
                                    self.desk_wheel_last = None;
                                } else {
                                    self.desk_wheel_last = Some((want, now));
                                }
                            } else {
                                self.desk_wheel_last = Some((want, now));
                            }
                        } else {
                            self.desk_wheel_last = None;
                        }
                    }
                }
                _ => {}
            }
            if toggle {
                self.toggle_desktop_items(ctx);
                return;
            }
        }
        // Clic droit sur le bureau vide : même menu de création, centré sur le clic.
        if secondary_pressed && !self.suspended && !on_overlay_ui && !menus_open {
            if let Some(icon_idx) = self.desktop_icon_at(pos) {
                let path = self.desktop_icons[icon_idx].path.clone();
                self.selected_item = None;
                self.container_selected.clear();
                self.overlay_sel_container = None;
                if !self.desktop_selected.contains(&path) {
                    self.desktop_selected.clear();
                    self.desktop_selected.insert(path.clone());
                }
                self.desktop_menu = Some((pos, path));
                self.menu_outside_since = None;
            } else {
                if !self.desktop_selected.is_empty() {
                    self.desktop_selected.clear();
                }
                self.draw_rect_menu = Some((pos, None));
            }
        }
        if pressed && !self.suspended {
            self.desktop_press_launch = None;
            if !on_overlay_ui && !menus_open {
                if let Some(icon_idx) = self.desktop_icon_at(pos) {
                    let path = self.desktop_icons[icon_idx].path.clone();
                    // Une sélection d'icône bureau remplace la sélection de
                    // raccourcis/conteneur (sinon Suppr visait encore l'ancien item).
                    self.selected_item = None;
                    self.container_selected.clear();
                    self.overlay_sel_container = None;
                    let now = Instant::now();
                    let double = self
                        .desktop_last_click
                        .as_ref()
                        .map(|(p, t)| *p == path && t.elapsed() < Duration::from_millis(450))
                        .unwrap_or(false);
                    if ctrl {
                        if self.desktop_selected.contains(&path) {
                            self.desktop_selected.remove(&path);
                        } else {
                            self.desktop_selected.insert(path.clone());
                        }
                    } else if !self.desktop_selected.contains(&path) {
                        self.desktop_selected.clear();
                        self.desktop_selected.insert(path.clone());
                    }
                    let single_click = self.config.settings.desktop_single_click;
                    // En mode 1 clic, le lancement se fait au relâchement (sauf
                    // si c'est le 2e clic rapide d'un double-clic déjà lancé).
                    let launch_now = if single_click { !ctrl && !double } else { double };
                    if launch_now {
                        if single_click {
                            self.desktop_press_launch = Some(path.clone());
                            self.desktop_last_click = None;
                            let originals: Vec<(usize, Pos2)> = self
                                .desktop_icons
                                .iter()
                                .enumerate()
                                .filter(|(_, i)| self.desktop_selected.contains(&i.path))
                                .map(|(i, ic)| (i, ic.pos))
                                .collect();
                            self.desktop_drag = Some(DesktopDrag {
                                start: pos,
                                originals,
                                moved: false,
                            });
                        } else {
                            self.desktop_last_click = None;
                            let item = self.desktop_icons[icon_idx].item.clone();
                            if let Some(ic) = self.desktop_icons.get(icon_idx) {
                                self.fx.trigger(format!("dlbx:{}", ic.path));
                            }
                            shell::launch(&item.launch_path());
                        }
                    } else {
                        self.desktop_last_click = Some((path, now));
                        let originals: Vec<(usize, Pos2)> = self
                            .desktop_icons
                            .iter()
                            .enumerate()
                            .filter(|(_, i)| self.desktop_selected.contains(&i.path))
                            .map(|(i, ic)| (i, ic.pos))
                            .collect();
                        self.desktop_drag = Some(DesktopDrag {
                            start: pos,
                            originals,
                            moved: false,
                        });
                    }
                } else {
                    if !ctrl {
                        self.desktop_selected.clear();
                    }
                    self.selected_item = None;
                    self.container_selected.clear();
                    self.overlay_sel_container = None;
                    self.draw_rect = Some((pos, pos));
                }
            }
        }
        if down {
            if let Some(drag) = self.desktop_drag.as_mut() {
                let delta = pos - drag.start;
                if delta.length() > 4.0 {
                    drag.moved = true;
                }
                for (idx, orig) in &drag.originals {
                    if let Some(ic) = self.desktop_icons.get_mut(*idx) {
                        ic.pos = Pos2::new(
                            (orig.x + delta.x).clamp(0.0, (sw - DESKTOP_ICON_W).max(0.0)),
                            (orig.y + delta.y).clamp(0.0, (sh - DESKTOP_ICON_H).max(0.0)),
                        );
                    }
                }
            }
            if let Some((start, _)) = self.draw_rect {
                let end = Pos2::new(pos.x.clamp(0.0, sw), pos.y.clamp(0.0, sh));
                self.draw_rect = Some((start, end));
            }
        }
        if released {
            let pending_launch = self.desktop_press_launch.take();
            if let Some(drag) = self.desktop_drag.take() {
                if !drag.moved {
                    if let Some(path) = pending_launch {
                        if let Some(ic) = self.desktop_icons.iter().find(|i| i.path == path) {
                            let item = ic.item.clone();
                            self.fx.trigger(format!("dlbx:{}", ic.path));
                            shell::launch(&item.launch_path());
                        }
                        if self.config.settings.desktop_single_click {
                            self.desktop_last_click = Some((path, Instant::now()));
                        }
                    }
                }
                if drag.moved {
                    // Dépôt sur un conteneur, un dossier du bureau ou la Corbeille.
                    let dragged: HashSet<String> = self.desktop_selected.clone();
                    let paths: Vec<String> = self
                        .desktop_selected
                        .iter()
                        .filter(|p| !is_recycle_bin_path(p))
                        .cloned()
                        .collect();
                    let target = self.desktop_drop_target_at(pos, sw, sh, &dragged);
                    let dropped = match target {
                        Some(t) => self.drop_desktop_paths_on_target(&t, &paths, sw, sh),
                        None => false,
                    };
                    if !dropped {
                        // Relâchement : aimanté sur la grille, sans chevauchement
                        // (comme Windows 11 : si la case est prise, la plus proche libre).
                        let blocked = self.desktop_blocked_rects(sw, sh);
                        let cols = (((sw - 24.0) / DESKTOP_ICON_W).floor() as i32).max(1);
                        let rows = (((sh - 24.0) / DESKTOP_ICON_H).floor() as i32).max(1);
                        let mut occupied: HashSet<(i32, i32)> = self
                            .desktop_icons
                            .iter()
                            .filter(|i| !self.desktop_selected.contains(&i.path))
                            .map(|i| desktop_pos_cell(i.pos))
                            .collect();
                        let mut chosen: Vec<(String, (i32, i32))> = Vec::new();
                        for idx in self.desktop_selected.clone() {
                            if let Some(ic) = self.desktop_icons.iter().find(|i| i.path == idx) {
                                let desired = desktop_pos_cell(ic.pos);
                                let cell = if desktop_cell_free(desired, &occupied, &blocked, sw, sh, cols, rows) {
                                    desired
                                } else {
                                    nearest_free_cell(desired, &occupied, &blocked, sw, sh, cols, rows)
                                };
                                occupied.insert(cell);
                                chosen.push((idx, cell));
                            }
                        }
                        for (path, cell) in chosen {
                            let p = desktop_cell_pos(cell.0, cell.1);
                            if let Some(ic) = self.desktop_icons.iter_mut().find(|i| i.path == path) {
                                ic.pos = p;
                            }
                            self.config
                                .desktop_icon_positions
                                .insert(path, [p.x, p.y]);
                        }
                        self.mark_dirty();
                    }
                }
            }
            self.desktop_press_launch = None;
            if let Some((start, end)) = self.draw_rect.take() {
                let r = Rect::from_two_pos(start, end);
                if r.width() >= 5.0 || r.height() >= 5.0 {
                    let hit: Vec<String> = self
                        .desktop_icons
                        .iter()
                        .filter(|i| Self::desktop_icon_rect(i.pos).intersects(r))
                        .map(|i| i.path.clone())
                        .collect();
                    if !hit.is_empty() {
                        for p in hit {
                            self.desktop_selected.insert(p);
                        }
                    } else if r.width() >= 50.0 && r.height() >= 50.0 {
                        self.draw_rect_menu = Some((pos, Some(r)));
                    }
                }
            }
        }
    }
    /// Crée un container ou un widget à partir du rectangle tracé sur le bureau.
    fn create_from_rect(&mut self, id: &str, origin: Pos2, rect: Option<Rect>, sw: f32, sh: f32) {
        let (ox, oy) = match rect {
            Some(r) => (r.left(), r.top()),
            None => (origin.x, origin.y),
        };
        let x = ox.clamp(0.0, (sw - 60.0).max(0.0));
        let y = oy.clamp(0.0, (sh - 50.0).max(0.0));
        if let Some(kind) = id.strip_prefix("w:") {
            let (kind, title, dw, dh) = match kind {
                "Clock" => (GadgetKind::Clock, "Clock Gadget", 270.0, 100.0),
                "Sysmon" => (GadgetKind::Sysmon, "System Monitor", 240.0, 96.0),
                "PostIt" => (GadgetKind::PostIt, "Post-it Note", 260.0, 190.0),
                "NowPlaying" => (GadgetKind::NowPlaying, "Now Playing", 300.0, 110.0),
                "Radio" => (GadgetKind::Radio, "Radio", 380.0, 300.0),
                _ => (GadgetKind::Football, "Football", 380.0, 300.0),
            };
            let mut g = GadgetInstance::new(kind, title, x, y);
            let (gw, gh) = if let Some(r) = rect {
                (r.width().clamp(160.0, sw).max(120.0), r.height().clamp(110.0, sh).max(80.0))
            } else {
                (dw, dh)
            };
            g.width = gw;
            g.height = gh;
            match kind {
                GadgetKind::PostIt => {
                    g.custom = serde_json::json!({ "text": "Note...", "font_size": 16.0 })
                }
                GadgetKind::Clock => {
                    g.custom =
                        serde_json::json!({ "show_seconds": true, "font_size": 36.0, "text_color": "#7DD3FC" })
                }
                _ => {}
            }
            self.config.gadgets.push(g);
            self.selected_gadget = Some(self.config.gadgets.len() - 1);
            self.selected_container = None;
            self.mark_dirty();
            return;
        }
        let kind = match id {
            "svg" => "svg",
            "android" => "android",
            "portal" => "portal",
            _ => "container",
        };
        let mut base = self.config.default_for_type(kind);
        base.id = crate::core::container::new_id();
        if base.name.is_empty() || base.name == "New Container" {
            base.name = "New Container".to_string();
        }
        let (rw, rh) = if let Some(r) = rect {
            (r.width().clamp(160.0, sw), r.height().clamp(110.0, sh))
        } else {
            (base.width.clamp(220.0, sw), base.height.clamp(140.0, sh))
        };
        let (w, h) = (rw, rh);
        base.x = x;
        base.y = y;
        base.width = w;
        base.height = h;
        base.is_expanded = true;
        base.is_visible = true;
        base.is_curtain_mode = false;
        base.auto_hide = false;
        match id {
            "svg" => {
                base.is_svg_button_container = true;
                base.is_android_folder = false;
            }
            "android" => {
                // .NET : la tuile Android fait toujours 96x96, centrée sur le
                // clic / le rectangle tracé (App.xaml.cs SelectedContainerType.AndroidFolder).
                const TILE: f32 = 96.0;
                let (rw, rh) = rect.map(|r| (r.width(), r.height())).unwrap_or((0.0, 0.0));
                base.is_android_folder = true;
                base.is_svg_button_container = false;
                base.width = TILE;
                base.height = TILE;
                base.x = (ox + ((rw - TILE) * 0.5).max(0.0)).clamp(0.0, (sw - TILE).max(0.0));
                base.y = (oy + ((rh - TILE) * 0.5).max(0.0)).clamp(0.0, (sh - TILE).max(0.0));
            }
            "portal" => {
                if base.folder_portal_path.is_empty() {
                    base.folder_portal_path = Self::desktop_dirs()
                        .into_iter()
                        .next()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_else(|| "C:\\".to_string());
                }
                base.is_android_folder = false;
                base.is_svg_button_container = false;
            }
            _ => {
                base.is_android_folder = false;
                base.is_svg_button_container = false;
            }
        }
        self.config.containers.push(base);
        let idx = self.config.containers.len() - 1;
        self.sync_screen_profile(idx);
        self.selected_container = Some(idx);
        self.selected_gadget = None;
        self.mark_dirty();
        self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
    }
    /// Profils par résolution/écran (comme le .NET sur DisplaySettingsChanged) :
    /// si la signature change, sauve les positions sous l'ancienne et restaure
    /// celles de la nouvelle, puis redimensionne l'overlay à la nouvelle taille.
    /// Rebase les positions (containers, gadgets, icones) quand le bureau
    /// virtuel change d'origine (moniteur secondaire a gauche/haut).
    fn rebase_desktop_coords(&mut self, dx: f32, dy: f32) {
        if dx.abs() < 0.01 && dy.abs() < 0.01 {
            return;
        }
        for c in &mut self.config.containers {
            c.x += dx;
            c.y += dy;
            for v in c.resolution_positions.values_mut() {
                v[0] += dx;
                v[1] += dy;
            }
        }
        for g in &mut self.config.gadgets {
            g.x += dx;
            g.y += dy;
        }
        for p in self.config.desktop_icon_positions.values_mut() {
            p[0] += dx;
            p[1] += dy;
        }
    }

    /// Recalcule la geometrie du bureau virtuel multi-ecrans : overlay couvrant
    /// l'union de tous les moniteurs, rectangle du moniteur principal (island /
    /// barre Now Playing) et espace de coordonnees local.
    fn update_desk_geometry(&mut self, ppp: f32) {
        let ppp = ppp.max(0.01);
        let mons = dwm::monitors_with_primary();
        let (vx, vy, vw, vh) = dwm::union_bounds(&mons);
        let origin = (vx as f32 / ppp, vy as f32 / ppp);
        let old = (
            self.config.settings.desk_origin_x,
            self.config.settings.desk_origin_y,
        );
        if (old.0 - origin.0).abs() > 0.01 || (old.1 - origin.1).abs() > 0.01 {
            self.rebase_desktop_coords(old.0 - origin.0, old.1 - origin.1);
            self.config.settings.desk_origin_x = origin.0;
            self.config.settings.desk_origin_y = origin.1;
            self.mark_dirty();
        }
        let (px, py, pw, ph) = mons
            .iter()
            .find(|m| m.4)
            .copied()
            .or_else(|| mons.first().copied())
            .map(|(x, y, w, h, _)| (x, y, w, h))
            .unwrap_or((vx, vy, vw, vh));
        self.desk_origin = origin;
        self.desk_size = (
            (vw as f32 / ppp).max(1.0),
            (vh as f32 / ppp).max(1.0),
        );
        self.primary_rect = Rect::from_min_size(
            Pos2::new(px as f32 / ppp - origin.0, py as f32 / ppp - origin.1),
            Vec2::new((pw as f32 / ppp).max(1.0), (ph as f32 / ppp).max(1.0)),
        );
        self.desk_geom_ppp = ppp;
    }

    fn refresh_screen_profile(&mut self) {
        let ppp = self.ui_ppp.max(0.01);
        self.update_desk_geometry(ppp);
        let sig = dwm::screen_signature();
        if sig == self.screen_sig {
            return;
        }
        if self.config.settings.auto_snapshot_enabled {
            let name = format!("Auto - {}", sig);
            self.push_snapshot("Auto", Some(name));
        }
        let old = std::mem::replace(&mut self.screen_sig, sig.clone());
        crate::core::container::switch_screen_profile(&mut self.config.containers, &old, &sig);
        if !dwm::is_minimized("Palisades Overlay") {
            let (vx, vy, vw, vh) = dwm::virtual_desktop();
            dwm::set_window_rect("Palisades Overlay", vx, vy, vw.max(1), (vh - 1).max(1));
        }
        self.mark_dirty();
    }
    /// Suspend ou reprend Palisades (tray, ou mode Performance plein écran).
    fn set_suspended_mode(&mut self, suspend: bool) {
        self.suspended = suspend;
        if suspend {
            self.dashboard_open = false;
            let _ = desktop::show_icons();
        } else {
            let _ = desktop::hide_icons();
        }
        if let Some(t) = self.tray.as_ref() {
            t.set_suspended(suspend);
        }
    }
    /// Capture le bureau pour un snapshot (uniquement en mode runtime).
    fn take_snapshot_screenshot(&self, id: &str) -> Option<String> {
        if !self.screenshots_enabled {
            return None;
        }
        crate::platform::screenshot::capture_snapshot(id)
    }
    /// Capture un snapshot (layout + thème + opacité globale) puis applique la
    /// limite `max_snapshots` (les plus anciens sont supprimés en premier).
    fn push_snapshot(&mut self, kind: &str, name: Option<String>) {
        let (y, mo, d, h, mi, s, _) = clock::now_parts();
        let stamp = format!("{:04}-{:02}-{:02} {:02}:{:02}", y, mo, d, h, mi);
        let _ = s;
        let default_name = crate::i18n::tr_fmt("Snapshot {}", &[(self.config.snapshots.len() + 1).to_string()]);
        let (_, _, scr_w, scr_h) = dwm::virtual_desktop();
        let (scr_w, scr_h) = (scr_w.max(1), scr_h.max(1));
        let ppp = self.ui_ppp.max(0.01);
        let id = crate::core::container::new_id();
        let screenshot_path = self.take_snapshot_screenshot(&id);
        let snap = crate::core::config::Snapshot {
            id,
            name: name.unwrap_or(default_name),
            created_at: stamp,
            containers: self.config.containers.clone(),
            gadgets: self.config.gadgets.clone(),
            kind: kind.to_string(),
            theme_name: self.config.settings.theme_name.clone(),
            global_opacity: self.config.settings.global_opacity,
            screen_w: scr_w as f32 / ppp,
            screen_h: scr_h as f32 / ppp,
            screenshot_path,
        };
        self.config.snapshots.push(snap);
        self.trim_snapshots();
    }
    fn trim_snapshots(&mut self) {
        let max = self.config.settings.max_snapshots.max(1);
        while self.config.snapshots.len() > max {
            let s = self.config.snapshots.remove(0);
            crate::platform::screenshot::remove_snapshot_file(s.screenshot_path.as_deref());
        }
    }
    /// Auto-hide réel : un container `auto_hide` se replie après son délai
    /// d'inactivité et se rouvre au survol (animation de hauteur existante).
    fn update_auto_hide(&mut self, pointer: Pos2, ctx: &egui::Context) {
        if self.config.settings.desktop_overlay_hidden {
            return;
        }
        let now = Instant::now();
        let mut changed = false;
        let ui_hover = ctx.input(|i| i.pointer.hover_pos());
        for idx in 0..self.config.containers.len() {
            let (id, auto, visible, curtain, android, expanded, delay_ms) = {
                let c = &self.config.containers[idx];
                (
                    c.id.clone(),
                    c.auto_hide,
                    c.is_visible,
                    c.is_curtain_mode,
                    c.is_android_folder,
                    c.is_expanded,
                    c.auto_hide_delay_ms,
                )
            };
            let menu_open_this =
                self.menu_for == Some(idx) || self.ctx_menu_for.map(|(i, _)| i) == Some(idx);
            let search_active_this = self.search_open.contains(&id);
            if !visible || curtain {
                self.auto_hide_leave.remove(&id);
                self.container_suppressed.remove(&id);
                continue;
            }
            if android {
                // Dossier Android : Auto-Hide ferme le panneau ouvert après un
                // délai sans mouvement/saisie souris (même réglage que les
                // conteneurs classiques).
                let open_this =
                    self.open_android.as_deref() == Some(id.as_str()) && !self.android_closing;
                if open_this && search_active_this {
                    // Recherche ouverte dans le panneau : ne pas fermer tant
                    // qu'elle est active, meme si la souris sort du panneau.
                    self.auto_hide_leave.remove(&id);
                } else if open_this && auto {
                    let active = menu_open_this
                        || ctx.input(|i| {
                            i.pointer.delta() != Vec2::ZERO
                                || i.pointer.any_pressed()
                                || i.smooth_scroll_delta != Vec2::ZERO
                                || !i.events.is_empty()
                        });
                    if active {
                        self.auto_hide_leave.insert(id.clone(), now);
                    }
                    let last = *self.auto_hide_leave.entry(id.clone()).or_insert(now);
                    let delay = Duration::from_secs_f32((delay_ms.max(0.0)) / 1000.0);
                    let elapsed = now.saturating_duration_since(last);
                    if elapsed >= delay
                        && !ctx.input(|i| i.pointer.primary_down())
                        && !(delay.is_zero() && active)
                    {
                        self.android_closing = true;
                        self.android_rename = None;
                        if self.menu_for == Some(idx) {
                            self.menu_for = None;
                        }
                        self.search_open.remove(&id);
                        self.search_activity.remove(&id);
                        self.config.containers[idx].filter_pattern.clear();
                        self.config.containers[idx].filter_enabled = false;
                        let dur = self.config.containers[idx].android_animation_duration_ms;
                        self.android_anim.update(false, now, dur);
                        self.auto_hide_leave.remove(&id);
                        ctx.request_repaint();
                    } else if !active {
                        ctx.request_repaint_after(delay.saturating_sub(elapsed));
                    }
                } else {
                    self.auto_hide_leave.remove(&id);
                }
                self.container_suppressed.remove(&id);
                continue;
            }
            let c_now = &self.config.containers[idx];
            // Bande repliée du container (indépendante de l'état expanded).
            let collapsed_rect = (
                c_now.x,
                c_now.y,
                c_now.width,
                if c_now.is_expanded { c_now.height } else { c_now.collapsed_height.max(36.0) },
            );
            // Replié au clic chevron : ne pas rouvrir au survol tant que la
            // souris n'a pas quitté la bande repliée.
            if self.container_suppressed.contains(&id) {
                let still_on = overlay::point_in_rect(pointer.x, pointer.y, collapsed_rect)
                    || ui_hover.is_some_and(|p| overlay::point_in_rect(p.x, p.y, collapsed_rect));
                self.auto_hide_leave.remove(&id);
                if still_on {
                    if self.config.containers[idx].is_expanded {
                        self.config.containers[idx].is_expanded = false;
                        changed = true;
                    }
                    continue;
                }
                self.container_suppressed.remove(&id);
            }
            if !auto {
                self.auto_hide_leave.remove(&id);
                continue;
            }
            let rect = overlay::container_rect(&self.config.containers[idx], false, 1.0, 1.0, 1.0);
            let hovered = menu_open_this
                || search_active_this
                || overlay::point_in_rect(pointer.x, pointer.y, rect)
                || ui_hover.is_some_and(|p| overlay::point_in_rect(p.x, p.y, rect));
            let delay = Duration::from_secs_f32((delay_ms.max(0.0)) / 1000.0);
            if hovered {
                // Conteneur classique : la souris dessus le garde ouvert (aucune
                // fermeture par inactivité tant qu'elle est dessus) ; la fermeture
                // se déclenche après le délai quand la souris quitte la zone.
                self.auto_hide_leave.remove(&id);
                if !expanded {
                    self.config.containers[idx].is_expanded = true;
                    changed = true;
                }
            } else if expanded {
                let since = *self.auto_hide_leave.entry(id.clone()).or_insert(now);
                let elapsed = now.saturating_duration_since(since);
                if elapsed >= delay {
                    self.config.containers[idx].is_expanded = false;
                    self.auto_hide_leave.remove(&id);
                    changed = true;
                } else {
                    ctx.request_repaint_after(delay - elapsed);
                }
            }
        }
        // Recherche de container : fermeture automatique après 3 s d'inactivité.
        let stale: Vec<String> = self
            .search_open
            .iter()
            .filter(|id| {
                self.search_activity
                    .get(*id)
                    .map(|t| now.saturating_duration_since(*t) >= Duration::from_secs(3))
                    .unwrap_or(true)
            })
            .cloned()
            .collect();
        for id in stale {
            self.search_open.remove(&id);
            self.search_activity.remove(&id);
            if let Some(cc) = self.config.containers.iter_mut().find(|cc| cc.id == id) {
                cc.filter_pattern.clear();
                cc.filter_enabled = false;
            }
            changed = true;
        }
        for id in &self.search_open {
            if let Some(t) = self.search_activity.get(id) {
                let el = now.saturating_duration_since(*t);
                if el < Duration::from_secs(3) {
                    ctx.request_repaint_after(Duration::from_secs(3) - el);
                }
            }
        }
        if changed {
            self.mark_dirty();
        }
    }
    /// Private Box auto-lock : re-verrouille un container déverrouillé après
    /// `private_box_auto_lock_seconds` d'inactivité (le survol du container
    /// remet le compteur à zéro ; 0 = désactivé).
    /// Re-verrouille un Private Box : re-chiffre les raccourcis avec le mot de
    /// passe garde en RAM, vide les raccourcis en clair et retire l'acces.
    fn relock_container(&mut self, idx: usize) {
        let Some(id) = self.config.containers.get(idx).map(|c| c.id.clone()) else {
            return;
        };
        if let Some(pw) = self.unlocked_pw.remove(&id) {
            let c = &mut self.config.containers[idx];
            if !c.password_hash.is_empty() {
                let json = serde_json::to_string(&c.shortcuts).unwrap_or_default();
                c.encrypted_shortcuts = Some(crypto::encrypt_string(&json, &pw));
                // Empreintes des chemins pour que leurs icones du bureau ne
                // reapparaissent pas dans l'overlay tant que c'est verrouille.
                c.locked_path_hashes = c.current_path_hashes();
                c.shortcuts.clear();
            }
        }
        self.unlocked.remove(&id);
        self.unlocked_at.remove(&id);
        self.lock_inputs.remove(&id);
        self.lock_failed = None;
        self.search_open.remove(&id);
        self.search_activity.remove(&id);
        let c = &mut self.config.containers[idx];
        c.filter_pattern.clear();
        c.filter_enabled = false;
        if self.editing_title.as_ref().map(|(i, _)| *i) == Some(idx) {
            self.editing_title = None;
            self.edit_focus_pending = false;
        }
        self.mark_dirty();
        let (sw, sh) = self.desk_size;
        if sw > 0.0 && sh > 0.0 {
            self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
            self.refresh_desktop_icons(sw, sh);
        }
    }
    fn update_auto_lock(&mut self, _pointer: Pos2, ctx: &egui::Context) {
        let secs = self.config.settings.private_box_auto_lock_seconds;
        if secs == 0 {
            return;
        }
        let dur_ms = secs as u64 * 1000;
        let idle_ms = dwm::last_input_idle_ms();
        let now = Instant::now();
        let mut watched: Vec<(usize, String)> = Vec::new();
        for (idx, c) in self.config.containers.iter().enumerate() {
            if c.is_password_locked && self.unlocked.contains(&c.id) {
                watched.push((idx, c.id.clone()));
            }
        }
        let mut relock: Vec<usize> = Vec::new();
        let mut next_check: Option<u64> = None;
        for (idx, id) in watched {
            let since = *self.unlocked_at.entry(id.clone()).or_insert(now);
            let elapsed_ms = now.saturating_duration_since(since).as_millis() as u64;
            // L'inactivite systeme peut avoir commence avant le deblocage :
            // on la borne par le temps ecoule depuis le deblocage.
            let idle_for = idle_ms.min(elapsed_ms);
            if idle_for >= dur_ms {
                relock.push(idx);
            } else {
                let rem = dur_ms - idle_for;
                next_check = Some(next_check.map(|d| d.min(rem)).unwrap_or(rem));
            }
        }
        for idx in relock {
            self.relock_container(idx);
        }
        if let Some(rem_ms) = next_check {
            ctx.request_repaint_after(Duration::from_millis(rem_ms.max(20)));
        }
    }
    /// Synchronise les raccourcis globaux (hook clavier WH_KEYBOARD_LL) avec
    /// les raccourcis configurés et lance l'action déclenchée.
    fn sync_hotkeys(&mut self, ctx: &egui::Context) {
        for chord in hotkeys::take_triggers() {
            crate::platform::dwm::log_line(&format!("hotkey triggered: {}", chord));
            if let Some(action) = self.hotkey_targets.get(&chord).cloned() {
                if let HotkeyAction::Macro {
                    name, action, target, ..
                } = &action
                {
                    if self.config.settings.macro_sound {
                        crate::platform::notify::play_macro_sound();
                    }
                    if self.config.settings.macro_notifications {
                        let macro_name = if name.trim().is_empty() {
                            "Macro"
                        } else {
                            name.trim()
                        };
                        let title = format!("Macro: {}", macro_name);
                        let body = format!(
                            "{}  •  {}: {}",
                            chord,
                            macro_action_label_plain(action),
                            target.trim()
                        );
                        crate::platform::notify::notify_macro(&title, &body);
                    }
                }
                run_hotkey_action(&action);
            }
        }
        let mut bindings: Vec<(String, String, HotkeyAction)> = Vec::new();
        for c in &self.config.containers {
            for it in &c.shortcuts {
                let text = it.hotkey.trim();
                if text.is_empty() {
                    continue;
                }
                if let Some(chord) = hotkeys::normalize_chord(text) {
                    let path = it.launch_path();
                    let token = format!("shortcut:{}:{}", chord, path);
                    bindings.push((chord, token, HotkeyAction::Launch(path)));
                }
            }
        }
        // Plugin Macro : desactive par defaut, hotkeys enregistres uniquement
        // quand le plugin est actif.
        if self.config.settings.plugin_enabled(PLUGIN_MACRO) {
            for m in &self.config.macros {
                if !m.enabled {
                    continue;
                }
                let text = m.hotkey.trim();
                let empty_target = if m.action == "text" {
                    m.target.is_empty()
                } else {
                    m.target.trim().is_empty()
                };
                if text.is_empty() || empty_target {
                    continue;
                }
                if let Some(chord) = hotkeys::normalize_chord(text) {
                    let shell_name = if m.shell.is_empty() {
                        "cmd".to_string()
                    } else {
                        m.shell.clone()
                    };
                    let token = format!(
                        "macro:{}:{}:{}:{}:{}:{}",
                        chord,
                        m.name,
                        m.action,
                        m.run_as_admin,
                        shell_name,
                        m.target
                    );
                    bindings.push((
                        chord,
                        token,
                        HotkeyAction::Macro {
                            name: m.name.clone(),
                            action: m.action.clone(),
                            target: m.target.clone(),
                            run_as_admin: m.run_as_admin,
                            shell: shell_name,
                        },
                    ));
                }
            }
        }
        let sig = bindings
            .iter()
            .map(|b| b.1.clone())
            .collect::<Vec<_>>()
            .join(",");
        if sig == self.hotkey_sig {
            return;
        }
        self.hotkey_sig = sig;
        self.hotkey_targets.clear();
        let chords: Vec<String> = bindings.iter().map(|b| b.0.clone()).collect();
        for (chord, _token, action) in bindings {
            self.hotkey_targets.entry(chord).or_insert(action);
        }
        hotkeys::set_bindings(chords);
        ctx.request_repaint();
    }
    fn poll_channels(&mut self, ctx: &egui::Context) {
        let mut got_media = false;
        while let Ok(mut st) = self.media_rx.try_recv() {
            got_media = true;
            match &st.thumbnail {
                Some(bytes) => {
                    let k = hash_bytes(bytes);
                    if k != self.media_thumb_key && !bytes.is_empty() {
                        if let Ok(img) = image::load_from_memory(bytes) {
                            let img = img.to_rgba8();
                            let (w, h) = (img.width() as usize, img.height() as usize);
                            let color = egui::ColorImage::from_rgba_unmultiplied([w, h], img.as_raw());
                            st.palette = Some(nowplaying::NpPalette::from_rgba(&img));
                            self.media_tex = Some(ctx.load_texture("np-thumb", color, egui::TextureOptions::default()));
                            self.media_thumb_key = k;
                        }
                    } else {
                        st.palette = self.media.palette;
                    }
                }
                None => {
                    if self.media.title != st.title {
                        self.media_tex = None;
                        self.media_thumb_key = 0;
                    }
                    st.palette = None;
                }
            }
            self.media = st;
        }
        if got_media {
            ctx.request_repaint();
        }
        while let Ok(ev) = self.radio_rx.try_recv() {
            self.radio.apply_event(ev);
        }
        while let Ok(ev) = self.update_rx.try_recv() {
            match ev {
                update::UpdateEvent::Ready { version, path } => {
                    self.update_state.apply(update::UpdateEvent::Ready {
                        version: version.clone(),
                        path: path.clone(),
                    });
                    // Installation et relance automatiques, sans clic : apres
                    // un court delai pour laisser la config se sauvegarder.
                    if self.pending_update_install.is_none()
                        && update::auto_install_allowed(&version, update::now_unix())
                    {
                        self.pending_update_install = Some((
                            version.clone(),
                            path,
                            Instant::now() + update::AUTO_INSTALL_DELAY,
                        ));
                        self.update_state
                            .apply(update::UpdateEvent::Installing { version });
                        ctx.request_repaint_after(update::AUTO_INSTALL_DELAY);
                    }
                }
                other => self.update_state.apply(other),
            }
        }
        while let Ok(p) = self.autosort_rx.try_recv() {
            if autosort::consume_ignored(&self.autosort_ignore, &p) {
                continue;
            }
            if autosort::sort_new_file(&mut self.config, &p).is_some() {
                self.mark_dirty();
            }
        }
        while let Ok(ev) = self.foot_rx.try_recv() {
            match ev {
                football_api::FootballEvent::Matches(res) => match res {
                    Ok(list) => {
                        self.football.matches = list;
                        self.football.loaded = true;
                        self.football.loading = false;
                        self.football.status.clear();
                    }
                    Err(_e) => {
                        self.football.loaded = true;
                        self.football.loading = false;
                        self.football.status = "Offline - cannot reach ESPN.".to_string();
                    }
                },
                football_api::FootballEvent::Teams(list) => {
                    self.football.known_teams = list
                        .into_iter()
                        .map(|t| football_g::FootballTeam {
                            name: t.name,
                            league_slug: t.league_slug,
                        })
                        .collect();
                    self.football.fav_loading = false;
                }
            }
        }
        if let Some(action) = self.tray.as_ref().and_then(|t| t.poll()) {
            let ppp_t = ctx.pixels_per_point().max(0.01);
            let (_px, _py, pw, _ph) = dwm::primary_bounds();
            let sw = pw as f32 / ppp_t;
            match action {
                tray::TrayAction::Dashboard => self.dashboard_open = !self.dashboard_open,
                tray::TrayAction::Quit => self.quit_requested = true,
                tray::TrayAction::ToggleSuspend => {
                    let next = !self.suspended;
                    if !next {
                        self.auto_suspended = false;
                    }
                    self.set_suspended_mode(next);
                    // Les viewports enfants sont retires/recreees par update_impl ;
                    // ne jamais masquer l'hote racine (la boucle UI s'arreterait).
                }
                tray::TrayAction::ToggleDiscord => {
                    self.config.discord.enabled = !self.config.discord.enabled;
                    let disabled = !self.config.discord.enabled;
                    if let Some(t) = self.tray.as_ref() {
                        t.set_presence_disabled(disabled);
                    }
                    self.mark_dirty();
                }
                tray::TrayAction::NewContainer => {
                    let mut c = Container::default();
                    c.name = "New Container".to_string();
                    c.auto_hide = false;
                    let t = theme::by_name(&self.config.settings.theme_name);
                    c.header_color = t.header.to_string();
                    c.body_color = t.body.to_string();
                    c.title_color = t.title.to_string();
                    c.labels_color = t.labels.to_string();
                    c.x = ((sw as f32 - c.width) / 2.0).max(0.0);
                    c.y = 20.0;
                    self.config.containers.push(c);
                    self.dashboard_open = true;
                self.dashboard_focus = 3;
                    self.mark_dirty();
                }
                tray::TrayAction::ToggleContainers => {
                    let any_visible = self.config.containers.iter().any(|c| c.is_visible);
                    for c in self.config.containers.iter_mut() {
                        c.is_visible = !any_visible;
                    }
                    self.mark_dirty();
                }
                tray::TrayAction::ToggleDesktopIcons => {
                    let _ = desktop::toggle_icons();
                }
                tray::TrayAction::InstallContextMenu => {
                    let _ = install_desktop_context_menu();
                }
                tray::TrayAction::Restart => {
                    if let Ok(exe) = std::env::current_exe() {
                        let args: Vec<String> = std::env::args().skip(1).collect();
                        let _ = std::process::Command::new(exe).arg("--restart").args(args).spawn();
                    }
                    self.quit_requested = true;
                }
            }
            let _ = sw;
        }
        let d = &self.config.discord;
        {
            let has_track = !self.media.title.is_empty() || !self.media.artist.is_empty();
            let app = short_app_name(&self.media.app);
            let blocked = d.source_blocked(&self.media.app, &app);
            let show_track = has_track && (self.media.playing || d.show_when_paused);
            let idle = !show_track || blocked;
            let visible = d.enabled && !blocked && (!idle || d.show_when_idle);
            let key = format!(
                "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                d.client_id.trim(),
                self.media.title,
                self.media.artist,
                app,
                self.media.playing,
                visible,
                idle,
                blocked,
                d.private_mode,
                d.show_cover,
                d.buttons_enabled,
                d.button1_label,
                d.button1_url,
                d.button2_label,
                d.button2_url,
                d.show_elapsed,
                d.show_app
            );
            if key != self.last_discord_key {
                self.last_discord_key = key;
                let _ = self.discord_tx.send(discord_pf::DiscordUpdate {
                    client_id: d.client_id.trim().to_string(),
                    title: self.media.title.clone(),
                    artist: self.media.artist.clone(),
                    app,
                    playing: self.media.playing,
                    position_s: self.media.position_s,
                    visible,
                    idle,
                    private: d.private_mode,
                    show_cover: d.show_cover,
                    buttons_enabled: d.buttons_enabled,
                    button1_label: d.button1_label.clone(),
                    button1_url: d.button1_url.clone(),
                    button2_label: d.button2_label.clone(),
                    button2_url: d.button2_url.clone(),
                    show_elapsed: d.show_elapsed,
                    show_app: d.show_app,
                });
            }
        }
        let sys_interval = self
            .config
            .gadgets
            .iter()
            .find(|g| g.kind == GadgetKind::Sysmon)
            .and_then(|g| g.custom.get("interval").and_then(|v| v.as_f64()))
            .unwrap_or(1.5);
        if self.last_sysmon_update.elapsed() >= Duration::from_secs_f64(sys_interval.max(0.25)) {
            self.sysmon.update();
            self.last_sysmon_update = Instant::now();
        }
        let fb_minutes = self.football.cfg.refresh_minutes.max(1);
        if self.last_football_refresh.elapsed() >= Duration::from_secs(fb_minutes as u64 * 60) {
            self.football.loading = true;
            self.football.spin_until = Some(Instant::now() + Duration::from_millis(700));
            let _ = self.foot_cmd.send(football_api::FootballCmd::Refresh {
                leagues: self.football.cfg.leagues.clone(),
            });
            self.last_football_refresh = Instant::now();
        }
    }
    /// Ajoute des fichiers/dossiers deposes depuis l'Explorateur (ou une
    /// autre app) : conteneur sous le curseur, sinon premier conteneur visible.
    /// Un Folder Portal recoit une copie reelle des fichiers dans son dossier.
    fn drop_external_paths(
        &mut self,
        paths: &[PathBuf],
        pointer: Pos2,
        sw: f32,
        sh: f32,
    ) -> bool {
        if paths.is_empty() || self.config.settings.desktop_overlay_hidden {
            return false;
        }
        let mut target = self.container_at_drop_pos_for_desktop(pointer, sw, sh);
        if let Some((ci, r)) = self.android_panel_rect {
            if r.contains(pointer) && ci < self.config.containers.len() {
                target = Some(ci);
            }
        }
        let idx = match target {
            Some(i)
                if i < self.config.containers.len() && !self.container_locked_private(i) =>
            {
                i
            }
            _ => {
                let free = self.config.containers.iter().enumerate().position(|(i, c)| {
                    c.is_visible && !self.container_locked_private(i)
                });
                match free {
                    Some(i) => i,
                    None => {
                        let mut c = Container::default();
                        let (sw_i, sh_i) = (sw as i32, sh as i32);
                        c.x = ((sw_i - c.width as i32) / 2).max(0) as f32;
                        c.y = ((sh_i - c.height as i32) / 2).max(0) as f32;
                        self.config.containers.push(c);
                        self.config.containers.len() - 1
                    }
                }
            }
        };
        let portal_dir = self.config.containers[idx]
            .folder_portal_path
            .trim()
            .to_string();
        if !portal_dir.is_empty() && std::path::Path::new(&portal_dir).is_dir() {
            let srcs: Vec<String> = paths
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .filter(|p| {
                    !p.is_empty()
                        && std::path::Path::new(p).exists()
                        && !path_within(p, &portal_dir)
                })
                .collect();
            if srcs.is_empty() {
                return false;
            }
            if shell::copy_paths_into(&portal_dir, &srcs) {
                self.portal_cache.remove(&portal_dir);
                self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
                self.mark_dirty();
                return true;
            }
            return false;
        }
        let mut added = 0usize;
        let mut first_new = None;
        for p in paths {
            let raw = p.to_string_lossy().to_string();
            if raw.is_empty() {
                continue;
            }
            let file_name = p
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let lower = file_name.to_lowercase();
            let name =
                if (lower.ends_with(".lnk") || lower.ends_with(".url")) && file_name.len() > 4 {
                    file_name[..file_name.len() - 4].to_string()
                } else {
                    file_name
                };
            let name = crate::core::encoding::repair_mojibake(&name);
            let exists = self.config.containers[idx].shortcuts.iter().any(|it| {
                let cur = if !it.target_path.is_empty() {
                    &it.target_path
                } else {
                    &it.shortcut_path
                };
                cur.eq_ignore_ascii_case(&raw)
            });
            if exists {
                continue;
            }
            if first_new.is_none() {
                first_new = Some(self.config.containers[idx].shortcuts.len());
            }
            self.config.containers[idx].shortcuts.push(Item {
                name,
                target_path: raw,
                ..Default::default()
            });
            added += 1;
        }
        if added == 0 {
            return false;
        }
        if let Some(si) = first_new {
            self.selected_item = Some((idx, si));
        }
        self.mark_dirty();
        true
    }
    fn handle_dropped(&mut self, ctx: &egui::Context, pointer: Pos2, sw: f32, sh: f32) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| {
                    let p = f.path();
                    if p.as_os_str().is_empty() {
                        None
                    } else {
                        Some(p.to_path_buf())
                    }
                })
                .collect()
        });
        if dropped.is_empty() {
            return;
        }
        if self.drop_external_paths(&dropped, pointer, sw, sh) {
            ctx.request_repaint();
        }
    }
    /// Supprime la sélection courante de raccourcis (mono ou multi, conteneur
    /// classique, panneau Android ou dossier portail). Retourne vrai si quelque
    /// chose a été supprimé.
    fn delete_selected_shortcuts(&mut self) -> bool {
        let mut targets: Vec<(usize, Vec<usize>)> = Vec::new();
        for (ci, set) in &self.container_selected {
            if !set.is_empty() && *ci < self.config.containers.len() {
                targets.push((*ci, set.iter().copied().collect()));
            }
        }
        if targets.is_empty() {
            if let Some((ci, ii)) = self.selected_item {
                if ci < self.config.containers.len() {
                    targets.push((ci, vec![ii]));
                }
            }
        }
        let mut any = false;
        for (ci, mut idxs) in targets {
            idxs.sort_unstable();
            idxs.dedup();
            for &ii in &idxs {
                self.delete_item_ghost(ci, ii);
            }
            let portal = !self.config.containers[ci].folder_portal_path.trim().is_empty();
            if portal {
                let c = self.config.containers[ci].clone();
                if let Some(items) = self.portal_items_if_any(&c) {
                    idxs.sort_unstable();
                    idxs.dedup();
                    let mut removed_any = false;
                    for &ii in idxs.iter().rev() {
                        if let Some(it) = items.get(ii) {
                            let path = if !it.shortcut_path.is_empty() {
                                it.shortcut_path.clone()
                            } else {
                                it.target_path.clone()
                            };
                            if !path.is_empty() && shell::recycle_path(&path) {
                                removed_any = true;
                            }
                        }
                    }
                    if removed_any {
                        self.portal_cache.remove(&c.folder_portal_path);
                        self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
                        any = true;
                    }
                }
            } else {
                idxs.sort_unstable();
                idxs.dedup();
                let len = self.config.containers[ci].shortcuts.len();
                idxs.retain(|&i| i < len);
                let mut last_removed = None;
                for &ii in idxs.iter().rev() {
                    let removed = self.config.containers[ci].shortcuts.remove(ii);
                    last_removed = Some((ci, removed, ii));
                }
                if let Some(u) = last_removed {
                    self.undo_delete = Some(u);
                    any = true;
                }
            }
            self.container_selected.remove(&ci);
            if self.selected_item.map(|(c, _)| c) == Some(ci) {
                self.selected_item = None;
            }
        }
        if any {
            self.mark_dirty();
        }
        any
    }
    fn handle_keyboard(&mut self, ctx: &egui::Context, sw: f32, sh: f32) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let (del, f2, enter, alt, ctrl, z, kc, kx, kv, ev_copy, ev_cut, ev_paste) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Delete),
                i.key_pressed(egui::Key::F2),
                i.key_pressed(egui::Key::Enter),
                i.modifiers.alt,
                i.modifiers.ctrl,
                i.key_pressed(egui::Key::Z),
                i.key_pressed(egui::Key::C),
                i.key_pressed(egui::Key::X),
                i.key_pressed(egui::Key::V),
                i.events.iter().any(|e| matches!(e, egui::Event::Copy)),
                i.events.iter().any(|e| matches!(e, egui::Event::Cut)),
                i.events.iter().any(|e| matches!(e, egui::Event::Paste(_))),
            )
        });
        // Le pont presse-papiers transforme Ctrl+C/X/V en événements egui
        // Copy/Cut/Paste (pour les champs texte) : l'overlay doit accepter les deux.
        let c = (ctrl && kc) || ev_copy;
        let x = (ctrl && kx) || ev_cut;
        let v = (ctrl && kv) || ev_paste;
        let desktop_single: Option<String> = if self.desktop_selected.len() == 1 {
            self.desktop_selected.iter().next().cloned()
        } else {
            None
        };
        if del {
            let mut handled = self.delete_selected_shortcuts();
            if !handled && !self.desktop_selected.is_empty() {
                let paths: Vec<String> = self
                    .desktop_icons
                    .iter()
                    .filter(|i| self.desktop_selected.contains(&i.path))
                    .map(|i| i.path.clone())
                    .collect();
                self.delete_desktop_paths(&paths);
                handled = true;
            }
            if !handled {
                if let Some(ci) = self.overlay_sel_container {
                    if ci < self.config.containers.len() {
                        if let Some(r) = self.container_ghost_rect(ci) {
                            self.spawn_delete_ghost(r);
                        }
                        let removed_id = self.config.containers[ci].id.clone();
                        self.config.containers.remove(ci);
                        if self.open_android.as_deref() == Some(removed_id.as_str()) {
                            self.open_android = None;
                            self.android_closing = false;
                            self.android_rename = None;
                        }
                        self.container_selected.clear();
                        self.container_rect_sel = None;
                        self.shortcut_drag = None;
                        self.selected_item = None;
                        self.overlay_sel_container = None;
                        if self.selected_container == Some(ci) {
                            self.selected_container = None;
                        } else if let Some(s) = self.selected_container {
                            if s > ci {
                                self.selected_container = Some(s - 1);
                            }
                        }
                        self.mark_dirty();
                    }
                }
            }
        }
        if self.selected_item.is_none() {
            if let Some(p) = &desktop_single {
                if f2 {
                    self.start_desktop_rename(p);
                } else if enter && !alt {
                    if let Some(ic) = self.desktop_icons.iter().find(|i| &i.path == p) {
                        self.fx.trigger(format!("dlbx:{}", ic.path));
                        shell::launch(&ic.item.launch_path());
                    }
                } else if alt && enter {
                    shell::show_properties(p);
                }
            }
        }
        if ctrl && z {
            if let Some((ci, item, at)) = self.undo_delete.take() {
                if ci < self.config.containers.len() {
                    let pos = at.min(self.config.containers[ci].shortcuts.len());
                    self.config.containers[ci].shortcuts.insert(pos, item);
                    self.mark_dirty();
                }
            }
        }
        if c || x {
            if !self.container_selected.is_empty() {
                let mut copied: Vec<Item> = Vec::new();
                let mut cis: Vec<usize> = self.container_selected.keys().cloned().collect();
                cis.sort_unstable();
                for ci in cis {
                    if let Some(c) = self.config.containers.get(ci) {
                        let mut idxs: Vec<usize> = self
                            .container_selected
                            .get(&ci)
                            .map(|s| s.iter().cloned().collect())
                            .unwrap_or_default();
                        idxs.sort_unstable();
                        for ii in idxs {
                            if let Some(it) = c.shortcuts.get(ii) {
                                copied.push(it.clone());
                            }
                        }
                    }
                }
                if !copied.is_empty() {
                    let paths: Vec<String> = copied
                        .iter()
                        .filter_map(|it| {
                            let p = if !it.shortcut_path.is_empty() {
                                it.shortcut_path.clone()
                            } else if !it.target_path.is_empty() {
                                it.target_path.clone()
                            } else if it.is_url {
                                it.url_target.clone()
                            } else {
                                it.launch_path()
                            };
                            if p.is_empty() || is_recycle_bin_path(&p) {
                                None
                            } else {
                                Some(p)
                            }
                        })
                        .collect();
                    if !paths.is_empty() {
                        let _ = shell::copy_files_to_clipboard(&paths, x);
                    }
                    self.clipboard = copied;
                    self.clipboard_seq = shell::clipboard_sequence();
                    if x {
                        let mut ghosts = Vec::new();
                        for (&ci, set) in &self.container_selected {
                            for &ii in set {
                                if let Some(r) = self.item_ghost_rect(ci, ii) {
                                    ghosts.push(r);
                                }
                            }
                        }
                        for r in ghosts {
                            self.spawn_delete_ghost(r);
                        }
                        for (&ci, set) in &self.container_selected {
                            if let Some(c) = self.config.containers.get_mut(ci) {
                                let mut idxs: Vec<usize> = set.iter().cloned().collect();
                                idxs.sort_unstable();
                                for ii in idxs.into_iter().rev() {
                                    if ii < c.shortcuts.len() {
                                        c.shortcuts.remove(ii);
                                    }
                                }
                            }
                        }
                        self.container_selected.clear();
                        self.selected_item = None;
                        self.undo_delete = None;
                        self.mark_dirty();
                    }
                }
            } else if let Some((ci, ii)) = self.selected_item {
                if ci < self.config.containers.len() && ii < self.config.containers[ci].shortcuts.len() {
                    let item = self.config.containers[ci].shortcuts[ii].clone();
                    let p = item.launch_path();
                    if !p.is_empty() {
                        let _ = shell::copy_files_to_clipboard(&[p], x);
                    }
                    self.clipboard = vec![item];
                    self.clipboard_seq = shell::clipboard_sequence();
                    if x {
                        self.delete_item_ghost(ci, ii);
                        let removed = self.config.containers[ci].shortcuts.remove(ii);
                        self.undo_delete = Some((ci, removed, ii));
                        self.selected_item = None;
                        self.mark_dirty();
                    }
                }
            } else if !self.desktop_selected.is_empty() {
                let paths: Vec<String> = self
                    .desktop_icons
                    .iter()
                    .filter(|i| self.desktop_selected.contains(&i.path) && !is_recycle_bin_path(&i.path))
                    .map(|i| i.path.clone())
                    .collect();
                if !paths.is_empty() {
                    let _ = shell::copy_files_to_clipboard(&paths, x);
                    self.clipboard.clear();
                    self.clipboard_seq = shell::clipboard_sequence();
                }
            }
        }
        if v {
            // Le presse-papiers Windows a pu changer (copie dans l'Explorateur
            // ou une autre appli) : le clipboard interne n'est valable que
            // s'il correspond encore au numero de sequence courant.
            let seq = shell::clipboard_sequence();
            if self.clipboard_seq != seq {
                self.clipboard.clear();
                self.clipboard_seq = seq;
            }
            // Ctrl+V colle toujours sous la souris : conteneur/panneau Android
            // survolé, sinon le bureau — comme le point d'ancrage du popup.
            // Position Win32 réelle (le pointeur egui peut être figé/absent
            // quand l'overlay n'a pas le focus souris).
            let ppp = ctx.pixels_per_point().max(0.01);
            let (cx, cy) = dwm::cursor_pos();
            let pos = Pos2::new(
                cx / ppp - self.desk_origin.0,
                cy / ppp - self.desk_origin.1,
            );
            self.paste_clipboard_at(pos, sw, sh);
        }
    }

    /// Affiche le petit popup de collage au point `pos`, avec fondu de sortie.
    fn show_paste_toast(&mut self, pos: Pos2, text: String) {
        self.paste_toast = Some(PasteToast {
            text,
            pos,
            start: Instant::now(),
        });
    }

    /// Libellé du popup pour des fichiers/dossiers réels copiés (portail/bureau).
    fn paste_files_label(paths: &[String]) -> String {
        if paths.len() <= 1 {
            let is_dir = paths
                .first()
                .map(|p| std::path::Path::new(p).is_dir())
                .unwrap_or(false);
            if is_dir {
                crate::i18n::tr("Copied folder")
            } else if paths.is_empty() {
                crate::i18n::tr("Copied")
            } else {
                crate::i18n::tr("Copied file")
            }
        } else {
            crate::i18n::tr_fmt("Copied {} items", &[paths.len().to_string()])
        }
    }

    /// Libellé du popup pour des raccourcis ajoutés à un conteneur.
    fn paste_shortcuts_label(count: usize) -> String {
        if count <= 1 {
            crate::i18n::tr("Copied shortcut")
        } else {
            crate::i18n::tr_fmt("Copied {} shortcuts", &[count.to_string()])
        }
    }

    /// Nom unique dans un conteneur : `Nom`, puis `Nom (1)`, `Nom (2)`...
    fn unique_item_name(used: &mut HashSet<String>, base: &str) -> String {
        let base = if base.trim().is_empty() { "Shortcut" } else { base };
        if used.insert(base.to_lowercase()) {
            return base.to_string();
        }
        let p = std::path::Path::new(base);
        let (stem, ext) = if p.extension().is_some() {
            (
                p.file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| base.to_string()),
                format!(
                    ".{}",
                    p.extension()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default()
                ),
            )
        } else {
            (base.to_string(), String::new())
        };
        for n in 1..10000u32 {
            let cand = format!("{} ({}){}", stem, n, ext);
            if used.insert(cand.to_lowercase()) {
                return cand;
            }
        }
        base.to_string()
    }

    /// Colle le presse-papiers sous la souris : conteneur ou panneau Android
    /// survolé, sinon bureau.
    fn paste_clipboard_at(&mut self, pos: Pos2, sw: f32, sh: f32) -> bool {
        let mut target = None;
        if let Some((ci, pr)) = self.android_panel_rect {
            if pr.contains(pos) {
                target = Some(ci);
            }
        }
        if target.is_none() {
            let work_bottom = overlay_work_bottom(sh);
            target = self.config.containers.iter().position(|c| {
                if !c.is_visible {
                    return false;
                }
                let open = c.is_curtain_pinned
                    || self.open_curtains.contains(&c.id);
                let rect = overlay::container_rect(c, open, sw, sh, work_bottom);
                overlay::point_in_rect(pos.x, pos.y, rect)
            });
        }
        if let Some(t) = target {
            self.paste_clipboard_into_container(t, Some(pos))
        } else {
            self.paste_clipboard_to_desktop(sw, sh, Some(pos))
        }
    }

    /// Point d'ancrage par défaut du popup : centre du conteneur ou du panneau Android.
    fn paste_anchor_container(&self, ci: usize) -> Pos2 {
        if let Some((ci_p, pr)) = self.android_panel_rect {
            if ci_p == ci {
                return pr.center();
            }
        }
        if let Some(c) = self.config.containers.get(ci) {
            let ch = if c.is_expanded {
                c.height
            } else {
                c.collapsed_height.max(36.0)
            };
            return Pos2::new(c.x + c.width * 0.5, c.y + ch * 0.5);
        }
        Pos2::new(120.0, 120.0)
    }

    /// Colle le presse-papiers (interne Palisades ou fichiers/dossiers CF_HDROP
    /// copies dans l'Explorateur ou n'importe quelle appli) dans un conteneur.
    fn paste_clipboard_into_container(&mut self, ci: usize, anchor: Option<Pos2>) -> bool {
        if ci >= self.config.containers.len() {
            return false;
        }
        let at = anchor.unwrap_or_else(|| self.paste_anchor_container(ci));
        let seq = shell::clipboard_sequence();
        if self.clipboard_seq != seq {
            self.clipboard.clear();
            self.clipboard_seq = seq;
        }
        let portal_dir = self.config.containers[ci].folder_portal_path.trim().to_string();
        if !portal_dir.is_empty() {
            let paths = shell::clipboard_file_paths();
            let label = Self::paste_files_label(&paths);
            if shell::paste_files_into(&portal_dir) {
                self.portal_cache.remove(&portal_dir);
                self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
                self.mark_dirty();
                self.fx.trigger(format!("cfx:{}", ci));
                self.show_paste_toast(at, label);
                return true;
            }
            return false;
        }
        let mut used: HashSet<String> = self.config.containers[ci]
            .shortcuts
            .iter()
            .map(|it| it.display_name().to_lowercase())
            .collect();
        if !self.clipboard.is_empty() {
            let mut items = self.clipboard.clone();
            let count = items.len();
            let mut names = Vec::new();
            for it in &mut items {
                let base = it.display_name();
                it.name = Self::unique_item_name(&mut used, &base);
                names.push(it.display_name());
            }
            self.config.containers[ci].shortcuts.extend(items);
            self.mark_dirty();
            self.fx.trigger(format!("cfx:{}", ci));
            for name in names {
                self.fx.trigger(format!("ifx:{}:{}", ci, name));
            }
            let label = Self::paste_shortcuts_label(count);
            self.show_paste_toast(at, label);
            return true;
        }
        let paths = shell::clipboard_file_paths();
        let mut added = 0usize;
        let mut added_names = Vec::new();
        for p in paths {
            if p.trim().is_empty() || is_recycle_bin_path(&p) {
                continue;
            }
            let mut item = Self::item_from_path(&p);
            let base = item.display_name();
            item.name = Self::unique_item_name(&mut used, &base);
            added_names.push(item.display_name());
            self.config.containers[ci].shortcuts.push(item);
            added += 1;
        }
        if added > 0 {
            self.mark_dirty();
            self.fx.trigger(format!("cfx:{}", ci));
            for name in added_names {
                self.fx.trigger(format!("ifx:{}:{}", ci, name));
            }
            let label = Self::paste_shortcuts_label(added);
            self.show_paste_toast(at, label);
            true
        } else {
            false
        }
    }

    /// Chemins des entrees visibles du/des dossier(s) Bureau Windows.
    fn desktop_entry_paths() -> HashSet<String> {
        let mut set = HashSet::new();
        for dir in Self::desktop_dirs() {
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            for entry in rd.flatten() {
                set.insert(entry.path().to_string_lossy().to_string());
            }
        }
        set
    }

    /// Place les nouvelles icones collees sur le bureau a la case libre la plus
    /// proche du pointeur (comme le popup de collage).
    fn place_pasted_desktop_icons(
        &mut self,
        new_paths: &[String],
        at: Pos2,
        sw: f32,
        sh: f32,
    ) {
        if new_paths.is_empty() {
            return;
        }
        let blocked = self.desktop_blocked_rects(sw, sh);
        let cols = (((sw - 24.0) / DESKTOP_ICON_W).floor() as i32).max(1);
        let rows = (((sh - 24.0) / DESKTOP_ICON_H).floor() as i32).max(1);
        let mut occupied: HashSet<(i32, i32)> = self
            .desktop_icons
            .iter()
            .map(|i| desktop_pos_cell(i.pos))
            .collect();
        let desired = desktop_pos_cell(Pos2::new(
            at.x - DESKTOP_ICON_W * 0.5,
            at.y - DESKTOP_ICON_H * 0.5,
        ));
        for path in new_paths {
            let cell = if desktop_cell_free(desired, &occupied, &blocked, sw, sh, cols, rows) {
                desired
            } else {
                nearest_free_cell(desired, &occupied, &blocked, sw, sh, cols, rows)
            };
            occupied.insert(cell);
            let pos = desktop_cell_pos(cell.0, cell.1);
            self.config
                .desktop_icon_positions
                .insert(path.clone(), [pos.x, pos.y]);
        }
    }

    /// Colle les fichiers/dossiers du presse-papiers Windows sur le bureau
    /// (dossier Desktop de l'utilisateur) puis rafraichit les icones overlay.
    fn paste_clipboard_to_desktop(&mut self, sw: f32, sh: f32, anchor: Option<Pos2>) -> bool {
        let dir = Self::desktop_dirs()
            .into_iter()
            .next()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        if dir.is_empty() || !shell::clipboard_has_files() {
            return false;
        }
        let paths = shell::clipboard_file_paths();
        let label = Self::paste_files_label(&paths);
        let before = Self::desktop_entry_paths();
        if shell::paste_files_into(&dir) {
            let after = Self::desktop_entry_paths();
            let mut created: Vec<String> = after.difference(&before).cloned().collect();
            created.sort();
            let at = anchor.unwrap_or_else(|| Pos2::new(sw * 0.5, sh * 0.5));
            self.place_pasted_desktop_icons(&created, at, sw, sh);
            for p in &created {
                autosort::mark_ignored(&self.autosort_ignore, p);
                self.fx.trigger(format!("dfx:{}", p));
            }
            self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
            self.refresh_desktop_icons(sw, sh);
            self.mark_dirty();
            self.show_paste_toast(at, label);
            true
        } else {
            false
        }
    }

    /// Peint le popup de collage au-dessus de tout, avec apparition rapide et
    /// fondu de sortie. Programme les réveils nécessaires sans polling continu.
    fn spawn_delete_ghost(&mut self, rect: Rect) {
        if rect.is_positive() {
            self.delete_ghosts.push(DeleteGhost {
                rect,
                start: Instant::now(),
            });
        }
    }
    fn item_ghost_rect(&self, ci: usize, orig: usize) -> Option<Rect> {
        self.container_item_rects
            .get(&ci)?
            .iter()
            .find(|(i, _)| *i == orig)
            .map(|(_, r)| *r)
    }
    fn delete_item_ghost(&mut self, ci: usize, orig: usize) {
        if let Some(r) = self.item_ghost_rect(ci, orig) {
            self.spawn_delete_ghost(r);
        }
    }
    fn container_ghost_rect(&self, idx: usize) -> Option<Rect> {
        if let Some(r) = self.container_frame_rects.get(&idx) {
            return Some(*r);
        }
        if let Some(r) = self.container_content_rects.get(&idx) {
            return Some(*r);
        }
        if let Some((pi, r)) = self.android_panel_rect {
            if pi == idx {
                return Some(r);
            }
        }
        let c = self.config.containers.get(idx)?;
        Some(Rect::from_min_size(
            Pos2::new(c.x, c.y),
            Vec2::new(c.width.max(48.0), c.height.max(48.0)),
        ))
    }
    fn spawn_dash_ghost(&mut self, rect: Rect) {
        if rect.is_positive() {
            self.dash_delete_ghosts.push(DeleteGhost {
                rect,
                start: Instant::now(),
            });
        }
    }
    fn show_dash_toast(&mut self, text: &str) {
        if !text.trim().is_empty() {
            self.dash_toast = Some((text.to_string(), Instant::now()));
        }
    }
    fn draw_delete_ghosts(&mut self, ctx: &egui::Context) {
        paint_ghost_layer(
            ctx,
            egui::LayerId::new(egui::Order::Tooltip, Id::new("delete_ghosts")),
            &mut self.delete_ghosts,
        );
    }
    fn draw_dash_ghosts(&mut self, ctx: &egui::Context) {
        paint_ghost_layer(
            ctx,
            egui::LayerId::new(egui::Order::Tooltip, Id::new("dash_delete_ghosts")),
            &mut self.dash_delete_ghosts,
        );
    }
    fn draw_paste_toast(&mut self, ctx: &egui::Context, sw: f32, sh: f32) {
        const FADE_IN: f32 = 0.10;
        const HOLD: f32 = 1.20;
        const FADE_OUT: f32 = 0.55;
        let Some(toast) = self.paste_toast.clone() else {
            return;
        };
        let elapsed = toast.start.elapsed().as_secs_f32();
        let no_anim = anim::disabled();
        let total = if no_anim { HOLD } else { HOLD + FADE_OUT };
        if elapsed >= total {
            self.paste_toast = None;
            return;
        }
        let alpha = if no_anim {
            1.0
        } else if elapsed < FADE_IN {
            (elapsed / FADE_IN).clamp(0.0, 1.0)
        } else if elapsed < HOLD {
            1.0
        } else {
            (1.0 - (elapsed - HOLD) / FADE_OUT).clamp(0.0, 1.0)
        };
        let layer = egui::LayerId::new(egui::Order::Tooltip, Id::new("paste_toast"));
        let p = ctx.layer_painter(layer);
        // Pop d'apparition + petit wiggle amorti du popup.
        let pop = if no_anim {
            1.0
        } else {
            anim::pop_scale((elapsed / 0.42).clamp(0.0, 1.0))
        };
        let wig = if no_anim {
            0.0
        } else {
            anim::wiggle((elapsed / 0.62).clamp(0.0, 1.0), 2.2, 3.5)
        };
        let font_size = 13.0 * (0.78 + 0.22 * pop.min(1.18));
        let pad = Vec2::new(14.0, 8.0) * (0.80 + 0.20 * pop.min(1.12));
        let galley = p.layout_no_wrap(
            toast.text.clone(),
            FontId::proportional(font_size),
            Color32::WHITE,
        );
        let size = galley.size() + pad * 2.0;
        let hw = size.x * 0.5;
        let hh = size.y * 0.5;
        let cx = (toast.pos.x + wig).clamp(hw + 8.0, (sw - hw - 8.0).max(hw + 8.0));
        let cy = toast.pos.y.clamp(hh + 8.0, (sh - hh - 8.0).max(hh + 8.0));
        let rect = Rect::from_center_size(Pos2::new(cx, cy), size);
        if !no_anim && elapsed < 0.62 {
            let ga = ((1.0 - elapsed / 0.62).clamp(0.0, 1.0) * 130.0) as u8;
            p.rect_stroke(
                rect.expand(3.0),
                CornerRadius::same(13),
                Stroke::new(2.0, Color32::from_rgba_unmultiplied(125, 211, 252, ga)),
                egui::StrokeKind::Inside,
            );
        }
        let shadow = Color32::from_black_alpha((70.0 * alpha) as u8);
        p.rect_filled(
            rect.translate(Vec2::new(0.0, 2.0)).expand(1.0),
            CornerRadius::same(10),
            shadow,
        );
        p.rect(
            rect,
            CornerRadius::same(10),
            Color32::from_rgba_unmultiplied(18, 22, 28, (225.0 * alpha) as u8),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, (65.0 * alpha) as u8)),
            egui::StrokeKind::Inside,
        );
        let text_pos = rect.center() - galley.size() * 0.5;
        p.galley(text_pos, galley, Color32::from_white_alpha((255.0 * alpha) as u8));
        // Pendant le maintien, un seul réveil à la fin ; pendant les fondus,
        // rafraîchissement ~60 i/s le temps du fondu uniquement.
        let next = if no_anim {
            Duration::from_secs_f32((total - elapsed).max(0.004))
        } else if elapsed < 0.62 || elapsed >= HOLD {
            Duration::from_secs_f32(0.016)
        } else {
            Duration::from_secs_f32((HOLD - elapsed).max(0.004))
        };
        let next = next.min(Duration::from_secs_f32((total - elapsed).max(0.004)));
        ctx.request_repaint_after(next);
    }

    fn item_from_path(path: &str) -> Item {
        let p = std::path::Path::new(path);
        let file_name = p
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string());
        let lower = file_name.to_lowercase();
        let is_shortcut = lower.ends_with(".lnk") || lower.ends_with(".url");
        let display = if is_shortcut && file_name.len() > 4 {
            file_name[..file_name.len() - 4].to_string()
        } else {
            file_name
        };
        let display = crate::core::encoding::repair_mojibake(&display);
        Item {
            name: display,
            target_path: path.to_string(),
            shortcut_path: if is_shortcut { path.to_string() } else { String::new() },
            ..Default::default()
        }
    }
    fn update_impl(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let prof_upd_start = Instant::now();
        let no_anim = self.config.settings.disable_animations;
        anim::set_disabled(no_anim);
        ctx.all_styles_mut(|s| {
            s.animation_time = if no_anim { 0.0 } else { 0.18 };
            s.scroll_animation = if no_anim {
                egui::style::ScrollAnimation::none()
            } else {
                egui::style::ScrollAnimation::default()
            };
        });
        if let Ok(mut slot) = self.media_wake.lock() {
            if slot.is_none() {
                *slot = Some(ctx.clone());
            }
        }
        // La fenetre overlay est creee par eframe a la fin du 1er frame, apres que
        // winit lui ait pose WS_EX_LAYERED (with_mouse_passthrough) et avant la
        // creation de sa surface GL. On retire WS_EX_TRANSPARENT et on active
        // l'alpha des que la fenetre existe, avant son premier swap.
        if !self.overlay_styled && dwm::has_window("Palisades Overlay") {
            dwm::enforce_desktop_window("Palisades Overlay");
            dwm::install_no_minimize("Palisades Overlay");
            self.overlay_styled = true;
        }
        if !self.fonts_ready {
            self.fonts_ready = true;
            install_system_fonts(ctx);
        }

        self.poll_channels(ctx);
        let ppp_now = ctx.pixels_per_point().max(0.01);
        self.ui_ppp = ppp_now;
        // Les raccourcis/macros globaux restent actifs meme en mode Performance
        // (app plein ecran au premier plan, ex. anime/jeu) : ils sont traites
        // avant le retour anticipe qui masque les overlays.
        self.sync_hotkeys(ctx);
        if self.suspended {
            // Retour anticipe : les viewports enfants ne sont pas appeles ce frame
            // et eframe ferme leurs fenetres (overlay, island, barre, dashboard).
            self.overlay_styled = false;
            if let Ok(mut slot) = self.ambient_deferred.lock() {
                *slot = None;
            }
            self.ambient_deferred_styled = false;
            self.ambient_deferred_wake_us = 0;
            // La fenetre hote reste le point de reveil du hook clavier.
            dwm::install_no_minimize("Palisades Host");
            // Aucun overlay affiche : le hook souris ne doit rien reveiller.
            self.passthrough = true;
            dwm::set_mouse_passthrough(true);
            dwm::set_interactive_rects(&[]);
            // Reveil periodique pour detecter la sortie du plein ecran.
            ctx.request_repaint_after(Duration::from_millis(HOUSEKEEPING_MS));
            return;
        }
        // Résultats du menu shell natif (thread worker COM).
        while let Ok(out) = self.shell_menu_rx.try_recv() {
            if let shellmenu::ShellMenuOutcome::Delete { path } = out {
                let mut found = None;
                'find: for (ci, c) in self.config.containers.iter().enumerate() {
                    for (si, it) in c.shortcuts.iter().enumerate() {
                        let p = if !it.shortcut_path.is_empty() {
                            it.shortcut_path.clone()
                        } else if it.is_url {
                            it.url_target.clone()
                        } else {
                            it.target_path.clone()
                        };
                        if p.eq_ignore_ascii_case(&path) {
                            found = Some((ci, si));
                            break 'find;
                        }
                    }
                }
                if let Some((ci, si)) = found {
                    self.shell_delete_prompt = Some((ci, si, path));
                }
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F9)) {
            self.dashboard_open = !self.dashboard_open;
        }
        // L'overlay est rendu dans un viewport enfant transparent : sur AMD/Windows,
        // le viewport racine d'eframe glow rend un fond opaque noir malgre
        // clear_color alpha=0. L'hote racine est une fenetre 1x1, donc la taille
        // de l'ecran vient de Win32 (pixels -> points egui), pas de content_rect().
        let ppp = ctx.pixels_per_point().max(0.01);
        if self.desk_geom_ppp <= 0.0 || (self.desk_geom_ppp - ppp).abs() > 0.001 {
            self.update_desk_geometry(ppp);
        }
        let sw = self.desk_size.0;
        let sh = self.desk_size.1;
        let (ov_x, ov_y) = self.desk_origin;
        // 1 px plus court que l'ecran : une fenetre plein ecran au premier plan
        // fait perdre WS_EX_TOPMOST a la barre des taches (Shell la detruit en
        // plein ecran), l'overlay passait alors au-dessus et avalait le 1er clic
        // sur la taskbar. Avec 1 px de marge, Shell ne detecte pas le plein ecran.
        let (ov_w, ov_h) = (sw, (sh - 1.0 / ppp).max(1.0));
        // Expand/collapse animé de l'Island (ease-out-cubic, IslandExpandMs) : la
        // progression et la géométrie (taille + position centrée) sont mises à jour
        // avant le rendu de l'overlay pour que les framestats voient l'état exact.
        // Widgets masques avec le bureau si l'option est active : Island, menus
        // flottants, favoris Football et barre Now Playing.
        let widgets_hidden = self.config.settings.desktop_overlay_hidden
            && self.config.settings.desktop_hide_widgets;
        if widgets_hidden {
            self.island_menu = None;
            self.np_bar_menu = None;
        }
        let island_geom = if self.config.settings.plugin_enabled(PLUGIN_ISLAND) && !widgets_hidden {
            let pinned = self.config.settings.island_pin_taskbar;
            let hide_fs = self.config.settings.island_bar_hide_fullscreen
                && dwm::foreground_is_fullscreen();
            if hide_fs {
                None
            } else {
                // L'Island reste sur le moniteur principal (pas etiree sur le
                // bureau virtuel multi-ecrans).
                let pr = self.primary_rect;
                let psw = pr.width().max(1.0);
                let psh = pr.height().max(1.0);
                let pox = pr.left();
                let poy = pr.top();
                let widgets = &self.config.settings.island_widgets;
                let n = widgets.len();
                let active_key = if n > 0 {
                    widgets[self.island.current(n)].as_str()
                } else {
                    ""
                };
                let widget_h = self
                    .config
                    .settings
                    .island_widget_heights
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(active_key))
                    .map(|(_, v)| (*v).clamp(120.0, 700.0))
                    .unwrap_or(260.0);
                let np_pinned = widgets.iter().any(|w| w.eq_ignore_ascii_case("NowPlaying"));
                let current_is_np = active_key.eq_ignore_ascii_case("NowPlaying");
                let chrome = if np_pinned && !current_is_np { 228.0 } else { 166.0 };
                let exp_h = (widget_h + chrome).min(psh - 12.0).max(180.0);
                let raw_w = if self.config.settings.island_width > 0.0 {
                    self.config.settings.island_width
                } else {
                    self.config.settings.island_max_width
                };
                let width = raw_w.clamp(180.0, 1600.0).min(psw);
                let expand_up = pinned || self.config.settings.island_expand_up;
                let placement = self.config.settings.island_placement.clone();
                let off_x = self.config.settings.island_offset_x;
                let off_y = self.config.settings.island_offset_y;
                let bottom_anchored = placement.starts_with("Bottom");
                let (ax, ay) = if pinned {
                    match (
                        self.config.settings.island_bar_left,
                        self.config.settings.island_bar_top,
                    ) {
                        (Some(x), Some(y))
                            if x >= -2.0 && y >= -2.0 && x <= sw + 2.0 && y <= sh + 2.0 =>
                        {
                            (x, y)
                        }
                        _ => (
                            pox + ((psw - width) * 0.5).max(0.0),
                            poy + (psh - 44.0).max(0.0),
                        ),
                    }
                } else {
                    let (lx, ly) = island::placement_xy_custom(
                        &placement,
                        psw,
                        psh,
                        (width, 44.0),
                        off_x,
                        off_y,
                        self.config.settings.island_custom_left,
                        self.config.settings.island_custom_top,
                    );
                    (pox + lx, poy + ly)
                };
                self.island_origin = (ax, ay);
                self.island.set_spring(
                    self.config.settings.island_spring_stiffness,
                    self.config.settings.island_spring_bounce,
                );
                let (size, pos, animating) = self.island.viewport_configured(
                    Instant::now(),
                    self.config.settings.island_expand_duration_ms as f32,
                    sw,
                    sh,
                    width,
                    exp_h,
                    (ax, ay),
                    expand_up,
                    bottom_anchored,
                );
                if animating {
                    ctx.request_repaint();
                }
                Some((size, pos))
            }
        } else {
            None
        };        let prof_t_overlay = Instant::now();
        let prof_top_ms = prof_t_overlay.saturating_duration_since(prof_upd_start).as_secs_f64() * 1000.0;
        // Scene overlay opaque (fond non transparent, sans carte media) :
        // deleguee a un viewport differe opaque pour ne pas re-rendre la
        // fenetre overlay transparente (layered) a chaque frame. Les cas
        // transparent_bg / media restent dessines dans l'overlay (controles
        // cliquables et transparence sur le fond d'ecran Windows).
        {
            let s = &self.config.settings;
            self.ambient_overlay_external =
                ambient_overlay_uses_deferred(s, ctx.embed_viewports());
        }
        let app = &mut *self;
        ctx.show_viewport_immediate(
            overlay_id(),
            with_logo_icon(egui::ViewportBuilder::default())
                .with_title("Palisades Overlay")
                .with_decorations(false)
                .with_transparent(true)
                .with_taskbar(false)
                // Force winit a poser WS_EX_LAYERED des la creation, avant la
                // surface OpenGL : sur AMD (triple buffering/HDR), le driver
                // presente sinon via DXGI et ignore l'alpha (fond noir opaque).
                .with_mouse_passthrough(true)
                .with_position([ov_x, ov_y])
                .with_inner_size([ov_w, ov_h]),
            move |ctx2, _class| {
                clipboard_bridge_begin(ctx2);
                app.overlay_frame(ctx2);
                clipboard_bridge_end(ctx2);
            },
        );
        let prof_overlay_call_ms = prof_t_overlay.elapsed().as_secs_f64() * 1000.0;
        // ---------- Plugin Ambient : mode plein ecran sur le moniteur choisi ----------
        let amb_time = ctx.input(|i| i.time);
        let amb_base_on = self.config.settings.plugin_enabled(PLUGIN_AMBIENT)
            && self.config.settings.ambient_scene_enabled;
        let amb_target_ref = crate::window::ambient::resolve_active_scene(&self.config.settings);
        let amb_frame = self.ambient_fade.step(
            amb_time,
            &amb_target_ref,
            self.config.settings.ambient_fade_seconds,
        );
        let screen_scene_on = amb_base_on
            && self.ambient_screen_open
            && self.config.settings.ambient_target.eq_ignore_ascii_case("screen")
            && !amb_frame.layers.is_empty();
        // Transition plein ecran : fondu d'ouverture (0,45 s) et de fermeture (0,22 s).
        if screen_scene_on && !self.ambient_screen_visible {
            self.fx.trigger("amb_open");
            self.ambient_closing = false;
            ctx.request_repaint();
        }
        self.ambient_screen_visible = screen_scene_on;
        if !self.ambient_screen_open {
            self.ambient_closing = false;
        }
        let amb_open_p = self.fx.progress("amb_open", 0.45).unwrap_or(1.0);
        let amb_close_p = if self.ambient_closing {
            self.fx.progress("amb_close", 0.22).unwrap_or(1.0)
        } else {
            0.0
        };
        if amb_open_p < 1.0 || self.ambient_closing {
            ctx.request_repaint();
        }
        let amb_open_e = crate::core::anim::ease_out_cubic(amb_open_p);
        let amb_close_e = crate::core::anim::ease_out_cubic(amb_close_p);
        if screen_scene_on {
            let mons = dwm::monitors();
            let idx = self.config.settings.ambient_monitor.min(mons.len().saturating_sub(1));
            let (mx, my, mw, mh) = mons[idx];
            let ppp_amb = ctx.pixels_per_point().max(0.01);
            let screen_cur_ref = amb_frame
                .layers
                .last()
                .map(|(r, _)| r.clone())
                .unwrap_or_default();
            let screen_opacity = amb_frame
                .layers
                .last()
                .map(|(_, o)| *o)
                .unwrap_or(1.0)
                * amb_open_e
                * (1.0 - amb_close_e);
            let prev_info = if amb_frame.layers.len() > 1 {
                let (p_ref, p_op) = &amb_frame.layers[0];
                Some((p_ref.clone(), *p_op))
            } else {
                None
            };
            let already_closing = self.ambient_closing;
            let ((mx, my, mw, mh), app) = (
                (
                    mx as f32 / ppp_amb,
                    my as f32 / ppp_amb,
                    mw as f32 / ppp_amb,
                    mh as f32 / ppp_amb,
                ),
                &mut *self,
            );
            let screen_settings = crate::window::ambient::apply_scene_ref(
                &app.config.settings,
                &screen_cur_ref,
            );
            let screen_prev = prev_info.map(|(p_ref, p_op)| {
                (
                    crate::window::ambient::apply_scene_ref(&app.config.settings, &p_ref),
                    p_op,
                )
            });
            let mut close_ambient = false;
            ctx.show_viewport_immediate(
                ambient_vp_id(),
                with_logo_icon(egui::ViewportBuilder::default())
                    .with_title("Palisades Ambient")
                    .with_decorations(false)
                    .with_taskbar(false)
                    .with_always_on_top()
                    .with_inner_size([mw, mh])
                    .with_position([mx, my]),
                |ctx2, _class| {
                    let settings = &screen_settings;
                    let media = app.media.clone();
                    let tex = app.media_tex.clone();
                    let cmd = app.media_cmd.clone();
                    let esc = ctx2.input(|i| i.key_pressed(egui::Key::Escape));
                    egui::CentralPanel::default()
                        .frame(egui::Frame::new().fill(Color32::BLACK))
                        .show(ctx2, |ui| {
                            let screen =
                                Rect::from_min_size(Pos2::ZERO, Vec2::new(mw, mh));
                            let closed = crate::window::ambient::draw_ambient(
                                ui,
                                screen,
                                settings,
                                screen_prev.as_ref().map(|(s, o)| (s, *o)),
                                &media,
                                tex.as_ref(),
                                Some(&cmd),
                                screen_opacity,
                                true,
                            );
                            if (closed || esc) && !already_closing {
                                close_ambient = true;
                            }
                        });
                    let frame_us = crate::window::ambient::frame_interval_us(
                        settings,
                        dwm::last_input_idle_ms(),
                    );
                    ctx2.request_repaint_after(Duration::from_micros(frame_us));
                },
            );
            if close_ambient && !self.ambient_closing {
                // Fondu de fermeture avant de masquer le viewport.
                self.ambient_closing = true;
                self.fx.trigger("amb_close");
                ctx.request_repaint();
            } else if self.ambient_closing
                && self.fx.progress("amb_close", 0.22).is_none()
            {
                // Fermer la fenetre plein ecran ne desactive plus le plugin :
                // on garde la page Ambient accessible et on peut la rouvrir.
                self.ambient_screen_open = false;
                self.ambient_screen_visible = false;
                self.ambient_closing = false;
                self.mark_dirty();
                ctx.request_repaint();
            }
        }
        let prof_t_dash = Instant::now();
        let mut prof_dash_ms = 0.0;
        // ---------- Fenêtres enfants : dashboard, island, barre Now Playing ----------
        if self.dashboard_open {
            // Taille initiale bornée au bureau virtuel courant : sur 1366x768
            // ou 1024x600 le dashboard reste entièrement visible.
            let (sw_pt, sh_pt) = self.desk_size;
            let dash_w = 1100.0f32.min((sw_pt - 40.0).max(900.0));
            let dash_h = 720.0f32.min((sh_pt - 80.0).max(550.0));
            let dash_x = 70.0f32.min((sw_pt - dash_w - 10.0).max(0.0));
            let dash_y = 30.0f32.min((sh_pt - dash_h - 56.0).max(0.0));
            let (dash_x, dash_y) = self.dash_pos.unwrap_or((dash_x, dash_y));
            let app = &mut *self;
            ctx.show_viewport_immediate(
                dashboard_id(),
                with_logo_icon(egui::ViewportBuilder::default())
                    .with_title("Palisades Dashboard")
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_inner_size([dash_w, dash_h])
                    .with_min_inner_size([900.0, 550.0])
                    .with_position([dash_x, dash_y]),
                move |ctx2, _class| {
                    clipboard_bridge_begin(ctx2);
                    app.draw_dashboard(ctx2);
                    clipboard_bridge_end(ctx2);
                },
            );
        }
        if self.dashboard_focus > 0 {
            if self.dashboard_open {
                ctx.send_viewport_cmd_to(dashboard_id(), egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd_to(dashboard_id(), egui::ViewportCommand::Focus);
                dwm::focus_window("Palisades Dashboard");
                self.dashboard_focus = self.dashboard_focus.saturating_sub(1);
                ctx.request_repaint();
            } else {
                self.dashboard_focus = 0;
            }
        }
        prof_dash_ms = prof_t_dash.elapsed().as_secs_f64() * 1000.0;
        let prof_t_island = Instant::now();
        let mut prof_island_ms = 0.0;
        if let Some(((iw, ih), (island_x, island_y))) = island_geom {
            let app = &mut *self;
            ctx.show_viewport_immediate(
                island_id(),
                with_logo_icon(egui::ViewportBuilder::default())
                    .with_title("Palisades Island")
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_taskbar(false)
                    .with_always_on_top()
                    .with_inner_size([iw, ih])
                    .with_position([ov_x + island_x, ov_y + island_y]),
                move |ctx2, _class| {
                    clipboard_bridge_begin(ctx2);
                    app.draw_island(ctx2);
                    clipboard_bridge_end(ctx2);
                },
            );
            // La fenêtre Island change de taille pendant l'animation : on
            // réapplique le découpage 1 px (ligne blanche DWM) dès que la
            // taille réelle a changé.
            dwm::cut_top_line("Palisades Island");
        }
        // Menu contextuel de l'Island : dessiné dans une fenêtre popup always-on-top
        // dédiée (sinon il passe derrière la fenêtre îlot always-on-top).
        if let Some((mpos, expanded, key)) = self.island_menu.clone() {
            if self.menu_fade_start.is_none() {
                let entries = self.island_menu_entries(expanded, &key);
                let (pw, ph) = menu::popup_size(ctx, &entries, 230.0);
                let (sw_pt, sh_pt) = self.desk_size;
                let px = (mpos.x - 8.0).clamp(0.0, (sw_pt - pw).max(0.0));
                let py = (mpos.y - 8.0).clamp(0.0, (sh_pt - ph).max(0.0));
                let entries_ref = &entries;
                let clicked_cell = std::cell::RefCell::new(None::<String>);
                let rect_cell = std::cell::RefCell::new(Rect::NOTHING);
                ctx.show_viewport_immediate(
                    island_menu_id(),
                    with_logo_icon(egui::ViewportBuilder::default())
                        .with_title("Palisades Island Menu")
                        .with_decorations(false)
                        .with_transparent(true)
                        .with_taskbar(false)
                        .with_always_on_top()
                        .with_inner_size([pw, ph])
                        .with_position([ov_x + px, ov_y + py]),
                    |ctx2, _class| {
                        egui::CentralPanel::default()
                            .frame(egui::Frame::new().fill(Color32::TRANSPARENT))
                            .show(ctx2, |_ui| {});
                        let (r, c) = menu::show(
                            ctx2,
                            Id::new("island_menu"),
                            Pos2::new(8.0, 8.0),
                            entries_ref,
                            230.0,
                        );
                        *rect_cell.borrow_mut() = r.translate(Vec2::new(px, py));
                        let mut out = c;
                        // Clic dans la zone transparente du popup (hors menu) : fermer.
                        if out.is_none() {
                            let click = ctx2.input(|i| {
                                if i.pointer.any_click() {
                                    i.pointer.interact_pos()
                                } else {
                                    None
                                }
                            });
                            if let Some(p) = click {
                                if !r.contains(p) {
                                    out = Some("__close".to_string());
                                }
                            }
                        }
                        *clicked_cell.borrow_mut() = out;
                    },
                );
                dwm::enforce_tool_window("Palisades Island Menu");
                let r = *rect_cell.borrow();
                if r != Rect::NOTHING {
                    self.menu_rect = Some(r);
                }
                let clicked = clicked_cell.borrow_mut().take();
                if let Some(id) = clicked {
                    if id == "__close" {
                        self.island_menu = None;
                        self.menu_outside_since = None;
                    } else {
                        self.apply_island_menu(&id, &key);
                        self.island_menu = None;
                        self.menu_outside_since = None;
                    }
                }
            }
        }
        // Recherche Radio (RadioSearchWindow du .NET) : viewport dédié
        // always-on-top pour rester utilisable depuis l'îlot sans être rognée.
        if self.radio.show_search {
            let (vw, vh) = (372.0f32, 492.0f32);
            let pr = self.primary_rect;
            let px = pr.left() + ((pr.width() - vw) * 0.5).max(0.0);
            let py = pr.top() + ((pr.height() - vh) * 0.5).max(0.0);
            let app = &mut *self;
            let cmd = app.radio_cmd.clone();
            let opts = radio_g::RadioOptions {
                accent_hex: app.config.settings.radio_accent_color.clone(),
                card_opacity: 1.0,
            };
            ctx.show_viewport_immediate(
                radio_search_id(),
                with_logo_icon(egui::ViewportBuilder::default())
                    .with_title("Palisades Radio Search")
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_taskbar(false)
                    .with_always_on_top()
                    .with_inner_size([vw, vh])
                    .with_position([ov_x + px, ov_y + py]),
                move |ctx2, _class| {
                    app.radio.draw_search_viewport(ctx2, &cmd, &opts);
                },
            );
        }
        // Follow teams Football (FootballTeamSearchWindow du .NET) : viewport dédié.
        if self.football.show_favorites && !widgets_hidden {
            let (vw, vh) = (380.0f32, 520.0f32);
            let pr = self.primary_rect;
            let px = pr.left() + ((pr.width() - vw) * 0.5).max(0.0);
            let py = pr.top() + ((pr.height() - vh) * 0.5).max(0.0);
            let app = &mut *self;
            let cmd = app.foot_cmd.clone();
            ctx.show_viewport_immediate(
                football_fav_id(),
                with_logo_icon(egui::ViewportBuilder::default())
                    .with_title("Palisades Football Favorites")
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_taskbar(false)
                    .with_always_on_top()
                    .with_inner_size([vw, vh])
                    .with_position([ov_x + px, ov_y + py]),
                move |ctx2, _class| {
                    app.football.draw_favorites_viewport(ctx2, &cmd);
                },
            );
        }
        prof_island_ms = prof_t_island.elapsed().as_secs_f64() * 1000.0;
        let prof_t_bar = Instant::now();
        let mut prof_bar_ms = 0.0;
        // Barre Now Playing épinglée au-dessus de la taskbar, masquée quand une
        // app plein écran (jeu, vidéo) a le focus.
        let bar_visible = self.config.settings.now_playing_bar
            && self.config.settings.plugin_enabled("NowPlaying")
            && !widgets_hidden
            && (!self.config.settings.nowplaying_bar_hide_fullscreen
                || !dwm::foreground_is_fullscreen());
        if bar_visible {
            // Barre toujours sur le moniteur principal.
            let pr = self.primary_rect;
            let st = &self.config.settings;
            let (bar_w, left_rel) = nowplaying::bar_layout(
                pr.width(),
                st.nowplaying_bar_full_width,
                st.nowplaying_bar_width,
                st.nowplaying_bar_pos_x,
            );
            let bar_x = pr.left() + left_rel;
            // Ancree SUR la barre des taches : hauteur = celle de la barre des
            // taches (inset bas du moniteur principal, fiable multi-ecrans/DPI),
            // ou hauteur personnalisee ; collee au bas du moniteur principal.
            let taskbar_h = dwm::taskbar_height_px() as f32 / ppp.max(0.01);
            let bar_h = nowplaying::bar_height(pr.height(), taskbar_h, st.nowplaying_bar_height);
            let bar_y = ov_y + pr.top() + (pr.height() - bar_h).max(0.0);
            let app = &mut *self;
            ctx.show_viewport_immediate(
                bar_id(),
                with_logo_icon(egui::ViewportBuilder::default())
                    .with_title("Palisades Now Playing")
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_taskbar(false)
                    .with_always_on_top()
                    .with_inner_size([bar_w, bar_h])
                    .with_position([ov_x + bar_x, bar_y]),
                move |ctx2, _class| {
                    clipboard_bridge_begin(ctx2);
                    app.draw_nowplaying_bar(ctx2);
                    clipboard_bridge_end(ctx2);
                },
            );
            dwm::cut_top_line("Palisades Now Playing");
            // Réaffirme immédiatement le style fenêtre outil + retire de la
            // barre des tâches : au retour d'une appli plein écran, Windows
            // réinscrit brièvement la barre et affiche son info-bulle de titre.
            dwm::enforce_tool_window("Palisades Now Playing");
            // Reste au-dessus de la barre des taches meme quand le menu
            // Demarrer active la bande shell.
            dwm::adopt_taskbar_owner("Palisades Now Playing");
        }
        // Menu contextuel de la barre Now Playing : popup always-on-top dedie
        // (sinon il serait dessine dans l'overlay, sous la barre et la taskbar).
        if let Some(mpos) = self.np_bar_menu {
            if self.menu_fade_start.is_none() {
                let entries = self.np_bar_menu_entries();
                let (pw, ph) = menu::popup_size(ctx, &entries, 230.0);
                let (sw_pt, sh_pt) = self.desk_size;
                let px = (mpos.x - 8.0).clamp(0.0, (sw_pt - pw).max(0.0));
                let py = (mpos.y - 8.0).clamp(0.0, (sh_pt - ph).max(0.0));
                let entries_ref = &entries;
                let clicked_cell = std::cell::RefCell::new(None::<String>);
                let rect_cell = std::cell::RefCell::new(Rect::NOTHING);
                ctx.show_viewport_immediate(
                    np_bar_menu_id(),
                    with_logo_icon(egui::ViewportBuilder::default())
                        .with_title("Palisades Now Playing Menu")
                        .with_decorations(false)
                        .with_transparent(true)
                        .with_taskbar(false)
                        .with_always_on_top()
                        .with_inner_size([pw, ph])
                        .with_position([ov_x + px, ov_y + py]),
                    |ctx2, _class| {
                        egui::CentralPanel::default()
                            .frame(egui::Frame::new().fill(Color32::TRANSPARENT))
                            .show(ctx2, |_ui| {});
                        let (r, c) =
                            menu::show(ctx2, Id::new("np_bar_menu"), Pos2::new(8.0, 8.0), entries_ref, 230.0);
                        *rect_cell.borrow_mut() = r.translate(Vec2::new(px, py));
                        let mut out = c;
                        if out.is_none() {
                            let click = ctx2.input(|i| {
                                if i.pointer.any_click() {
                                    i.pointer.interact_pos()
                                } else {
                                    None
                                }
                            });
                            if let Some(p) = click {
                                if !r.contains(p) {
                                    out = Some("__close".to_string());
                                }
                            }
                        }
                        *clicked_cell.borrow_mut() = out;
                    },
                );
                dwm::enforce_tool_window("Palisades Now Playing Menu");
                let r = *rect_cell.borrow();
                if r != Rect::NOTHING {
                    self.menu_rect = Some(r);
                }
                let clicked = clicked_cell.borrow_mut().take();
                if let Some(id) = clicked {
                    if id == "__close" {
                        self.np_bar_menu = None;
                        self.menu_outside_since = None;
                    } else {
                        self.apply_np_global_menu(&id);
                        self.np_bar_menu = None;
                        self.menu_outside_since = None;
                    }
                }
            }
        }
        prof_bar_ms = prof_t_bar.elapsed().as_secs_f64() * 1000.0;
        let prof_t_rest = Instant::now();
        if !self.started {
            self.started = true;
            if let Some(t) = self.tray.as_ref() {
                t.set_presence_disabled(!self.config.discord.enabled);
            }
            dwm::enforce_desktop_window("Palisades Overlay");
            dwm::enforce_tool_window("Palisades Host");
            dwm::enforce_tool_window("Palisades Island");
            dwm::enforce_tool_window("Palisades Now Playing");
            dwm::enforce_tool_window("Palisades Island Menu");
            dwm::enforce_tool_window("Palisades Now Playing Menu");
            dwm::set_mouse_passthrough(self.passthrough);
            dwm::install_mouse_hook(ctx.clone());
            dwm::install_foreground_hook();
            crate::platform::hotkeys::install_keyboard_hook();
            dwm::raise_floating_windows();
        }
        if self.last_bottom.elapsed() >= Duration::from_millis(HOUSEKEEPING_MS) {
            // winit réapplique ses propres styles à chaque changement d'état :
            // on réaffirme le "vrai overlay de bureau" à chaque tick.
            dwm::enforce_desktop_window("Palisades Overlay");
            dwm::enforce_tool_window("Palisades Host");
            dwm::park_host("Palisades Host");
            dwm::enforce_tool_window("Palisades Island");
            dwm::enforce_tool_window("Palisades Now Playing");
            dwm::enforce_tool_window("Palisades Island Menu");
            dwm::enforce_tool_window("Palisades Now Playing Menu");
            // La taskbar peut repasser au-dessus de nos viewports flottants
            // (Show Desktop, clic sur la taskbar) : les reaffirmer au tick.
            dwm::raise_floating_windows();
            // Les viewports enfants naissent apres le premier frame : on (re)installe
            // le sous-classement (idempotent) a chaque tick, y compris apres recreation.
            dwm::install_no_minimize("Palisades Host");
            dwm::install_no_minimize("Palisades Overlay");
            dwm::install_no_minimize("Palisades Island");
            dwm::install_no_minimize("Palisades Now Playing");
            if dwm::is_minimized("Palisades Overlay") {
                dwm::restore_and_bottom("Palisades Overlay");
            } else {
                // Toujours en bas du z-order, y compris quand le dashboard
                // (meme processus) est au premier plan : sinon l'overlay peut
                // passer au-dessus de la barre des taches et avaler le 1er clic.
                dwm::send_to_bottom("Palisades Overlay");
            }
            if self.ambient_overlay_external {
                if dwm::is_minimized("Palisades Ambient Overlay") {
                    dwm::restore_window("Palisades Ambient Overlay");
                }
                if dwm::enforce_ambient_bottom_window(
                    "Palisades Ambient Overlay",
                    "Palisades Overlay",
                ) {
                    self.ambient_deferred_styled = true;
                }
                dwm::install_no_minimize("Palisades Ambient Overlay");
            }
            self.last_bottom = Instant::now();
        }
        // Pas d'écriture disque par frame pendant un drag/resize (sauvegarde au
        // relâchement) : sinon le JSON + rename ralentit fortement les frames.
        if self.dirty && !self.dragging {
            let _ = self.config.save(&self.path);
            self.dirty = false;
        }
        if self.last_backup.elapsed() >= Duration::from_secs(300) {
            let _ = AppConfig::backup_configs(&self.path, 20);
            self.last_backup = Instant::now();
        }
        if self.quit_requested {
            let _ = self.config.save(&self.path);
            let _ = desktop::show_icons();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        // Repos : 1 Hz de secours (horloge, sysmon, workers, tray). Le passthrough
        // n'a plus de polling 100 ms : le hook souris (dwm::install_mouse_hook)
        // réveille l'UI dès que le curseur entre ou sort d'une zone interactive.
        let mut repaint_ms = 1000u64;
        if self.media.playing {
            repaint_ms = repaint_ms.min(500);
        }
        ctx.request_repaint_after(Duration::from_millis(repaint_ms));
        let prof_upd_end = Instant::now();
        self.prof_prev_upd_ms = prof_upd_end.saturating_duration_since(prof_upd_start).as_secs_f64() * 1000.0;
        if self.prof_enabled && self.prof_prev_anim {
            use std::io::Write as _;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(std::env::temp_dir().join("palisades_profile.log"))
            {
                let _ = writeln!(
                    f,
                    "[upd] top={:.2}ms overlay={:.2}ms dash={:.2}ms island={:.2}ms bar={:.2}ms rest={:.2}ms total={:.2}ms",
                    prof_top_ms,
                    prof_overlay_call_ms,
                    prof_dash_ms,
                    prof_island_ms,
                    prof_bar_ms,
                    prof_t_rest.elapsed().as_secs_f64() * 1000.0,
                    self.prof_prev_upd_ms
                );
            }
        }
        self.prof_prev_update_end = Some(prof_upd_end);
    }
    fn overlay_frame(&mut self, ctx: &egui::Context) {
        self.fx.cleanup(4.0);
        // Instrumentation P0.1 : PALISADES_FRAMESTATS=1 (docs/PERF.md). Le résumé est
        // enregistré en fin de frame, uniquement pendant les animations.
        let frame_now = Instant::now();
        // L'animation d'expand/collapse de l'Island est avancée dans update_impl juste
        // avant ce rendu : on la compte dans les rafales actives.
        let mut any_anim = self.config.settings.plugin_enabled(PLUGIN_ISLAND) && self.island.is_animating();
        self.container_anims.retain(|id| self.config.containers.iter().any(|c| c.id == id));
        self.container_frame_rects.clear();
        let screen = ctx.content_rect();
        let (sw, sh) = (screen.width(), screen.height());
        // Bas de la zone de travail en points egui (hors barre des tâches).
        let work_bottom = overlay_work_bottom(sh);
        // Tout clic reçu par l'overlay (bureau vide, icône, menu) lui donne le
        // focus clavier : la saisie ne part plus dans une autre application.
        if self.overlay_styled && ctx.input(|i| i.pointer.any_pressed()) {
            dwm::focus_keyboard();
        }
        self.handle_keyboard(ctx, sw, sh);
        let ppp = ctx.pixels_per_point().max(0.01);
        let (cur_x, cur_y) = dwm::cursor_pos();
        let pointer = Pos2::new(
            cur_x / ppp - self.desk_origin.0,
            cur_y / ppp - self.desk_origin.1,
        );
        let was_dragging = self.drag_last;
        self.drag_idx = None;
        self.snap_guides = None;
        self.container_item_rects.clear();
        self.container_content_rects.clear();
        self.android_panel_rect = None;
        self.update_auto_hide(pointer, ctx);
        self.update_auto_lock(pointer, ctx);
        let mut any_menu_open = self.menu_for.is_some()
            || self.ctx_menu_for.is_some()
            || self.item_menu.is_some()
            || self.widget_menu.is_some()
            || self.draw_rect_menu.is_some()
            || self.desktop_menu.is_some()
            || self.np_bar_menu.is_some()
            || self.island_menu.is_some();
        // Clic gauche hors d'un menu ouvert : fermer immediatement (sans
        // fade) pour que le meme appui puisse deja commencer un nouveau trace
        // de rectangle / une nouvelle selection.
        if any_menu_open && ctx.input(|i| i.pointer.primary_pressed()) {
            let pos = ctx.input(|i| i.pointer.latest_pos());
            let outside = match (pos, self.menu_rect) {
                (Some(p), Some(r)) => !r.contains(p),
                _ => true,
            };
            if outside {
                self.clear_overlay_menus_now();
                any_menu_open = false;
            }
        }
        // Fade-out des menus : opacité décroissante avant de vider les états.
        const MENU_FADE_MS: u64 = 180;
        if any_menu_open {
            if let Some(t0) = self.menu_fade_start {
                let t = if anim::disabled() {
                    1.0
                } else {
                    t0.elapsed().as_secs_f32() * 1000.0 / MENU_FADE_MS as f32
                };
                if t >= 1.0 {
                    self.clear_overlay_menus_now();
                    ctx.data_mut(|d| d.insert_temp(Id::new("menu_fade_alpha"), 1.0f32));
                } else {
                    let a = (1.0 - t).clamp(0.0, 1.0);
                    ctx.data_mut(|d| d.insert_temp(Id::new("menu_fade_alpha"), a));
                    ctx.request_repaint();
                }
            } else {
                ctx.data_mut(|d| d.insert_temp(Id::new("menu_fade_alpha"), 1.0f32));
            }
        } else {
            self.menu_fade_start = None;
            ctx.data_mut(|d| d.insert_temp(Id::new("menu_fade_alpha"), 1.0f32));
        }
        let any_menu_open = self.menu_for.is_some()
            || self.ctx_menu_for.is_some()
            || self.item_menu.is_some()
            || self.widget_menu.is_some()
            || self.draw_rect_menu.is_some()
            || self.desktop_menu.is_some()
            || self.np_bar_menu.is_some()
            || self.island_menu.is_some();
        self.overlay_ctx = Some(ctx.clone());
        if any_menu_open && ctx.input(|i| i.pointer.any_click()) {
            if let (Some(p), Some(r)) = (ctx.input(|i| i.pointer.latest_pos()), self.menu_rect) {
                if !r.contains(p) {
                    self.close_overlay_menus();
                }
            }
        }
        // Fermeture automatique quand la souris s'éloigne du menu : il faut
        // sortir d'une marge de 120 px autour du panneau (pour laisser le temps
        // d'atteindre un sous-menu ou de bouger un peu), puis grâce de 300 ms
        // avant le fade-out.
        if any_menu_open && self.menu_fade_start.is_none() {
            const MENU_CLOSE_MARGIN: f32 = 120.0;
            let ptr = ctx.input(|i| i.pointer.latest_pos());
            let outside = matches!(
                (ptr, self.menu_rect),
                (Some(p), Some(r)) if !r.expand(MENU_CLOSE_MARGIN).contains(p)
            );
            if outside {
                let since = *self.menu_outside_since.get_or_insert_with(Instant::now);
                let grace = Duration::from_millis(300);
                if since.elapsed() >= grace {
                    self.close_overlay_menus();
                } else {
                    ctx.request_repaint_after(grace - since.elapsed());
                }
            } else {
                self.menu_outside_since = None;
            }
        } else {
            self.menu_outside_since = None;
        }
        let primary_down = ctx.input(|i| i.pointer.primary_down());
        if !primary_down {
            self.resize_origin = None;
        }
        let hide_items = self.config.settings.desktop_overlay_hidden;
        let curtain_ids: Vec<(usize, String)> = if hide_items {
            Vec::new()
        } else {
            self.config
                .containers
                .iter()
                .enumerate()
                .filter(|(_, c)| c.is_curtain_mode && !c.is_curtain_pinned)
                .map(|(i, c)| (i, c.id.clone()))
                .collect()
        };
        for (ci, id) in curtain_ids {
            if self.curtain_drag == Some(ci) || (primary_down && was_dragging == Some(ci)) {
                continue;
            }
            let c = self.config.containers.iter().find(|c| c.id == id).unwrap().clone();
            let tab = overlay::container_rect(&c, false, sw, sh, work_bottom);
            let open_rect = overlay::container_rect(&c, true, sw, sh, work_bottom);
            // Vient d'être refermé au clic sur le chevron : ne pas rouvrir tant
            // que la souris n'a pas quitté la zone du conteneur.
            if self.curtain_suppressed.contains(&id) {
                if overlay::point_in_rect(pointer.x, pointer.y, open_rect) {
                    self.open_curtains.remove(&id);
                    continue;
                }
                self.curtain_suppressed.remove(&id);
            }
            let menu_keeps_open = self.menu_for == Some(ci)
                || self.ctx_menu_for.map(|(i, _)| i) == Some(ci)
                || self.search_open.contains(&id);
            if menu_keeps_open || overlay::point_in_rect(pointer.x, pointer.y, tab) {
                self.open_curtains.insert(id.clone());
            } else if !overlay::point_in_rect(pointer.x, pointer.y, open_rect) {
                self.open_curtains.remove(&id);
            }
        }
        let ui_ptr = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(pointer);
        let widgets_hidden = self.config.settings.desktop_overlay_hidden
            && self.config.settings.desktop_hide_widgets;
        let gadget_hit = !widgets_hidden
            && self.config.gadgets.iter().any(|g| {
                ui_ptr.x >= g.x && ui_ptr.x <= g.x + g.width && ui_ptr.y >= g.y && ui_ptr.y <= g.y + g.height.max(80.0)
            });
        let container_hit = !self.config.settings.desktop_overlay_hidden
            && overlay::any_hit(ui_ptr.x, ui_ptr.y, &self.config.containers, &self.open_curtains, sw, sh, work_bottom);
        let fav_hit = !widgets_hidden
            && self.football.show_favorites
            && self
                .football
                .fav_rect
                .map_or(false, |r| r.contains(pointer) || r.contains(ui_ptr));
        // Panneau Android ouvert = modal : le clic hors panneau ferme le panneau,
        // il ne doit pas lancer le rectangle de sélection du bureau par-dessus.
        let android_modal = !self.config.settings.desktop_overlay_hidden && self.open_android.is_some();
        let shortcut_busy = self.shortcut_drag.is_some() || self.container_rect_sel.is_some();
        // Couche bureau : l'overlay reste cliquable sur tout l'ecran (il est en bas
        // du z-order, donc les fenetres au-dessus gardent leurs clics) pour le trace
        // de rectangle au clic gauche et les icones du bureau.
        let want_passthrough = false;
        if want_passthrough != self.passthrough {
            self.passthrough = want_passthrough;
            dwm::set_mouse_passthrough(want_passthrough);
        }
        // Tout l'ecran est interactif : le hook souris n'a plus de bascule a faire.
        dwm::set_interactive_rects(&[(0, 0, (sw * ppp).ceil() as i32, (sh * ppp).ceil() as i32)]);
        if self.embedded && self.desktop_scan_at.elapsed() >= Duration::from_secs(2) {
            self.refresh_desktop_icons(sw, sh);
        }
        if self.config.settings.ambient_schedule_enabled {
            ctx.request_repaint_after(Duration::from_secs(
                crate::window::ambient::seconds_until_next_minute(),
            ));
        }
        let amb_overlay_time = ctx.input(|i| i.time);
        let amb_idle_ms = dwm::last_input_idle_ms();
        let amb_overlay_on = self.config.settings.plugin_enabled(PLUGIN_AMBIENT)
            && self.config.settings.ambient_scene_enabled
            && self.config.settings.ambient_target.eq_ignore_ascii_case("overlay")
            && !self.ambient_overlay_external;
        let amb_overlay_target =
            crate::window::ambient::resolve_active_scene(&self.config.settings);
        let amb_overlay_frame = self.ambient_fade.step(
            amb_overlay_time,
            &amb_overlay_target,
            self.config.settings.ambient_fade_seconds,
        );
        let amb_overlay_fading = amb_overlay_frame.animating;
        let ambient_overlay = amb_overlay_on && !amb_overlay_frame.layers.is_empty();
        let amb_fade_tick = self.config.settings.plugin_enabled(PLUGIN_AMBIENT)
            && self.config.settings.ambient_scene_enabled;
        if amb_overlay_fading && amb_fade_tick {
            let fade_us = crate::window::ambient::frame_interval_us(
                &self.config.settings,
                amb_idle_ms,
            );
            ctx.request_repaint_after(Duration::from_micros(fade_us));
        }
        let mut ambient_media_hit = false;
        if ambient_overlay {
            let base = &self.config.settings;
            let (cur_ref, cur_op) = match amb_overlay_frame.layers.last() {
                Some((r, o)) => (r.clone(), *o),
                None => (String::new(), 1.0),
            };
            let settings = crate::window::ambient::apply_scene_ref(base, &cur_ref);
            let prev_settings = if amb_overlay_frame.layers.len() > 1 {
                let (p_ref, p_op) = &amb_overlay_frame.layers[0];
                Some((
                    crate::window::ambient::apply_scene_ref(base, p_ref),
                    *p_op,
                ))
            } else {
                None
            };
            let media = self.media.clone();
            let tex = self.media_tex.clone();
            let cmd = self.media_cmd.clone();
            let ambient_frame_us = crate::window::ambient::frame_interval_us(
                &self.config.settings,
                amb_idle_ms,
            );
            egui::Area::new(Id::new("ambient_overlay_layer"))
                .fixed_pos(Pos2::ZERO)
                .constrain(false)
                .order(egui::Order::Background)
                .show(ctx, |ui| {
                    crate::window::ambient::draw_ambient(
                        ui,
                        screen,
                        &settings,
                        prev_settings.as_ref().map(|(s, o)| (s, *o)),
                        &media,
                        tex.as_ref(),
                        Some(&cmd),
                        cur_op,
                        false,
                    );
                });
            ambient_media_hit = cur_op > 0.5
                && self.config.settings.ambient_media_enabled
                && crate::window::ambient::media_rect(screen, &self.config.settings)
                    .contains(ui_ptr);
            let wait_us = ambient_frame_us;
            ctx.request_repaint_after(Duration::from_micros(wait_us));
        } else if self.ambient_overlay_external && !amb_overlay_frame.layers.is_empty() {
            let base = &self.config.settings;
            let (cur_ref, cur_op) = match amb_overlay_frame.layers.last() {
                Some((r, o)) => (r.clone(), *o),
                None => (String::new(), 1.0),
            };
            let settings = crate::window::ambient::apply_scene_ref(base, &cur_ref);
            let prev_settings = if amb_overlay_frame.layers.len() > 1 {
                let (p_ref, p_op) = &amb_overlay_frame.layers[0];
                Some((
                    crate::window::ambient::apply_scene_ref(base, p_ref),
                    *p_op,
                ))
            } else {
                None
            };
            let frame_us = crate::window::ambient::frame_interval_us(base, amb_idle_ms);
            let snapshot = Arc::new(AmbientDeferredFrame {
                screen,
                settings,
                prev: prev_settings,
                opacity: cur_op,
                media: self.media.clone(),
                tex: self.media_tex.clone(),
                frame_us,
            });
            if let Ok(mut slot) = self.ambient_deferred.lock() {
                *slot = Some(snapshot);
            }
            let shared = self.ambient_deferred.clone();
            ctx.show_viewport_deferred(
                ambient_overlay_vp_id(),
                with_logo_icon(egui::ViewportBuilder::default())
                    .with_title("Palisades Ambient Overlay")
                    .with_decorations(false)
                    .with_transparent(false)
                    .with_active(false)
                    .with_taskbar(false)
                    .with_window_level(egui::WindowLevel::AlwaysOnBottom)
                    .with_position([self.desk_origin.0, self.desk_origin.1])
                    .with_inner_size([screen.width(), screen.height()]),
                move |ui, _class| {
                    let frame = shared.lock().ok().and_then(|slot| slot.clone());
                    let Some(frame) = frame else {
                        ui.ctx().request_repaint_after(Duration::from_millis(100));
                        return;
                    };
                    egui::CentralPanel::default()
                        .frame(egui::Frame::new().fill(Color32::BLACK))
                        .show(ui, |ui| {
                            crate::window::ambient::draw_ambient(
                                ui,
                                frame.screen,
                                &frame.settings,
                                frame.prev.as_ref().map(|(s, o)| (s, *o)),
                                &frame.media,
                                frame.tex.as_ref(),
                                None,
                                frame.opacity,
                                false,
                            );
                        });
                    ui.ctx()
                        .request_repaint_after(Duration::from_micros(frame.frame_us));
                },
            );
            if self.ambient_deferred_wake_us != frame_us {
                self.ambient_deferred_wake_us = frame_us;
                ctx.request_repaint_of(ambient_overlay_vp_id());
            }
            if !self.ambient_deferred_styled {
                if dwm::enforce_ambient_bottom_window(
                    "Palisades Ambient Overlay",
                    "Palisades Overlay",
                ) {
                    self.ambient_deferred_styled = true;
                    dwm::install_no_minimize("Palisades Ambient Overlay");
                } else {
                    ctx.request_repaint_after(Duration::from_millis(40));
                }
            }
        } else if self.ambient_overlay_external {
            if let Ok(mut slot) = self.ambient_deferred.lock() {
                *slot = None;
            }
            self.ambient_deferred_styled = false;
            self.ambient_deferred_wake_us = 0;
        } else {
            if let Ok(mut slot) = self.ambient_deferred.lock() {
                *slot = None;
            }
            self.ambient_deferred_styled = false;
            self.ambient_deferred_wake_us = 0;
        }
        self.desktop_pointer(ctx, container_hit || gadget_hit || fav_hit || android_modal || shortcut_busy || ambient_media_hit, any_menu_open, pointer, sw, sh);
        self.dragging = false;
        let th = theme::by_name(&self.config.settings.theme_name);
        let global_alpha = (self.config.settings.global_opacity.clamp(0.0, 100.0) / 100.0) as f32;
        let prof_t_icons = Instant::now();
        self.draw_desktop_icons(ctx, pointer, sw, sh);
        let prof_icons_ms = prof_t_icons.elapsed().as_secs_f64() * 1000.0;
        let prof_t_cont = Instant::now();
        if let Some((a, b)) = self.draw_rect {
            let r = Rect::from_two_pos(a, b);
            let no_anim = anim::disabled();
            let pulse = if no_anim {
                0.5
            } else {
                0.5 + 0.5 * (ctx.input(|i| i.time) as f32 * 6.0).sin()
            };
            let p = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                Id::new("draw_rect_visual"),
            ));
            p.rect_filled(
                r,
                CornerRadius::same(0),
                Color32::from_rgba_unmultiplied(125, 211, 252, (18.0 + 16.0 * pulse) as u8),
            );
            p.rect_stroke(
                r,
                CornerRadius::same(0),
                Stroke::new(
                    1.5,
                    Color32::from_rgba_unmultiplied(125, 211, 252, (195.0 + 55.0 * pulse) as u8),
                ),
                egui::StrokeKind::Inside,
            );
            if !no_anim {
                ctx.request_repaint();
            }
        }
        // ---------- Containers ----------
        let n_containers = self.config.containers.len();
        let mut prof_cont_items: Vec<(String, f64)> = Vec::new();
        // Les dossiers Android (tuile) sont peints en premier pour rester SOUS
        // les autres containers (un container ouvert par-dessus doit les couvrir).
        let mut cont_order: Vec<usize> = (0..n_containers).collect();
        cont_order.sort_by_key(|&i| {
            if self.config.containers[i].is_android_folder {
                0u8
            } else {
                1u8
            }
        });
        for idx in cont_order {
            let prof_t_one = Instant::now();
            let c = self.config.containers[idx].clone();
            if !c.is_visible || self.config.settings.desktop_overlay_hidden {
                continue;
            }
            let curtain_open = self.open_curtains.contains(&c.id);
            let single_click_cont =
                self.config.settings.containers_single_click || !c.open_on_double_click;
            let curtain_side = if c.is_curtain_mode {
                overlay::curtain_side(&c.curtain_direction)
            } else {
                ""
            };
            let is_side_curtain = curtain_side == "left" || curtain_side == "right";
            let curtain_dragging_now = self.curtain_drag == Some(idx);
            let closed_rect = overlay::container_rect(&c, false, sw, sh, work_bottom);
            let open_rect = overlay::container_rect(&c, true, sw, sh, work_bottom);
            let anim_t = if c.is_curtain_mode && !c.is_curtain_pinned {
                anim::bool_time(ctx, Id::new(("curtain_anim", idx)), curtain_open || curtain_dragging_now, (c.animation_speed_ms.max(50.0) / 1000.0) as f32)
            } else {
                1.0
            };
            // Collapse/expand : animation temporelle (smoothstep, durée AnimationSpeedMs)
            // sur la hauteur visible ; le contenu garde sa hauteur pleine et est clippé
            // (équivalent WPF ClipHeight : aucun re-layout pendant l'animation).
            let target_h = if c.is_expanded { c.height } else { c.collapsed_height.max(36.0) };
            let (height_now, animating) = if c.is_curtain_mode {
                (target_h, false)
            } else {
                self.container_anims.height(
                    &c.id,
                    c.is_expanded,
                    target_h,
                    c.animation_speed_ms,
                    Instant::now(),
                )
            };
            let (rx, ry, rw, rh) = if c.is_curtain_mode && curtain_dragging_now {
                // Pendant le drag d'un curtain, on déplace la bande fermée
                // librement sur l'écran (ré-ancrage au bord le plus proche au relâchement).
                if is_side_curtain {
                    (
                        c.x,
                        c.y,
                        overlay::CURTAIN_STRIP,
                        c.height.max(150.0).min(sh),
                    )
                } else {
                    (
                        c.x,
                        c.y,
                        c.width.max(200.0).min(sw),
                        c.collapsed_height.max(52.0).min(work_bottom),
                    )
                }
            } else if c.is_curtain_mode {
                (
                    closed_rect.0 + (open_rect.0 - closed_rect.0) * anim_t,
                    closed_rect.1 + (open_rect.1 - closed_rect.1) * anim_t,
                    closed_rect.2 + (open_rect.2 - closed_rect.2) * anim_t,
                    closed_rect.3 + (open_rect.3 - closed_rect.3) * anim_t,
                )
            } else {
                (c.x, c.y, c.width, height_now)
            };
            // Wiggle d'un conteneur verrouillé quand on essaie de le déplacer.
            let lock_wdx = if let Some(p) = self.fx.progress(&format!("lockfx:{}", idx), 0.48) {
                ctx.request_repaint();
                anim::wiggle(p, 3.0, 6.0)
            } else {
                0.0
            };
            // Secousse quand le mot de passe saisi est incorrect.
            let fail_wdx = if self.lock_failed.as_deref() == Some(c.id.as_str()) {
                if let Some(p) = self.fx.progress(&format!("pwfail:{}", c.id), 0.45) {
                    ctx.request_repaint();
                    anim::wiggle(p, 3.0, 8.0)
                } else {
                    0.0
                }
            } else {
                0.0
            };
            let rx = rx + lock_wdx + fail_wdx;
            // Hauteur de mise en page : pleine hauteur tant qu'une animation est active.
            let layout_fh = if animating {
                (c.height.max(c.collapsed_height.max(36.0)) - 14.0).max(40.0)
            } else {
                (rh - 14.0).max(1.0)
            };
            // Curtain horizontal (BottomToTop/TopToBottom) fermé : layout normal du
            // .NET (NormalLayoutRoot) — header standard, contenu masqué, header
            // transparent (fond du corps) comme le DataTrigger IsVisuallyCollapsed.
            let bottom_curtain_closed = c.is_curtain_mode
                && !is_side_curtain
                && (curtain_dragging_now
                    || (anim_t < 0.05 && !(curtain_open || c.is_curtain_pinned)));
            // Pendant un repli, is_expanded est déjà false : on continue d'afficher le
            // contenu tant que le clip se referme.
            let content_expanded = if is_side_curtain {
                true
            } else if c.is_curtain_mode {
                !bottom_curtain_closed
            } else {
                c.is_expanded || animating
            };
            let curtain_animating =
                c.is_curtain_mode && !c.is_curtain_pinned && anim_t > 0.001 && anim_t < 0.999;
            if animating || curtain_animating {
                any_anim = true;
                ctx.request_repaint();
            }
            let full_rect = Rect::from_min_size(Pos2::new(rx, ry), Vec2::new(rw, rh));
            // WPF : ContainerControl = Grid Margin="7" -> la coque visible est en
            // retrait de 7 px dans les bounds du contrôle. On reproduit la même géométrie.
            let frame = full_rect.shrink(7.0);
            let (fx, fy, fw, fh) = (frame.left(), frame.top(), frame.width(), frame.height());
            // Survol fiable : curseur Win32 (overlay) OU pointeur egui (même frame,
            // tests headless et événements souris winit).
            let ui_pointer = ctx.input(|i| i.pointer.hover_pos()).unwrap_or(pointer);
            let hovered = frame.contains(pointer) || frame.contains(ui_pointer);
            // Transitions hover (fondu 180 ms) : opacité idle <-> active et bordure.
            let idle_a = if c.idle_opacity > 0.0 {
                (c.idle_opacity / 100.0).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let active_a = if c.active_opacity > 0.0 {
                (c.active_opacity / 100.0).clamp(0.0, 1.0)
            } else {
                idle_a
            };
            let hover_changes_alpha = (active_a - idle_a).abs() > 0.001;
            let hover_t = if hover_changes_alpha || c.show_border {
                hover_fade(ctx, Id::new(("chover_anim", idx)), hovered, &mut any_anim)
            } else if hovered {
                1.0
            } else {
                0.0
            };
            let state_alpha = if hover_changes_alpha {
                idle_a + (active_a - idle_a) * hover_t
            } else if hovered && c.active_opacity > 0.0 {
                active_a
            } else {
                idle_a
            };
            let alpha = (c.body_alpha() * global_alpha * state_alpha).clamp(0.0, 1.0);
            let radius = if c.rounded_corners { c.corner_radius.clamp(0.0, 32.0) } else { 0.0 };
            let radius_u8 = radius.min(255.0) as u8;
            let body_c = theme::parse_color(&c.body_color, alpha);
            let header_c = theme::parse_color(&c.header_color, alpha);
            let title_c = theme::parse_color(&c.title_color, alpha.max(0.45));
            let shortcut_theme_color = self.resolve_shortcut_theme(&c);
            let labels_base = theme::parse_color(&c.labels_color, alpha.max(0.45));
            let labels_c = match shortcut_theme_color {
                Some(sc) => Color32::from_rgba_unmultiplied(sc.r(), sc.g(), sc.b(), labels_base.a()),
                None => labels_base,
            };
            let gradient_end = c.gradient_end_color.as_ref().map(|g| theme::parse_color(g, alpha));
            // Dossier Android : tuile verre 96x96 avec aperçu 2x2 des 4 premiers
            // raccourcis (AndroidLayoutRoot du .NET). Jamais rendu comme un
            // container normal.
            if c.is_android_folder {
                let open_this = self.open_android.as_deref() == Some(c.id.as_str());
                let open_p = self.android_anim.value().clamp(0.0, 1.0);
                // Tuile masquée pendant l'ouverture ; réapparaît dans les ~45 %
                // finaux de la fermeture (cross-fade avec le panneau).
                let tile_alpha = if open_this {
                    if self.android_closing {
                        ((0.45 - open_p) / 0.45).clamp(0.0, 1.0)
                    } else {
                        (1.0 - open_p * 2.5).clamp(0.0, 1.0)
                    }
                } else {
                    1.0
                };
                let closed_alpha = (tile_alpha * (c.android_closed_opacity.clamp(0.0, 100.0) / 100.0)).clamp(0.0, 1.0);
                if open_this && closed_alpha <= 0.001 {
                    continue;
                }
                let tile_w = c.width.max(48.0);
                let tile_h = c.height.max(48.0);
                let tile_base = Rect::from_min_size(Pos2::new(c.x, c.y), Vec2::new(tile_w, tile_h));
                let hovered_tile = !open_this
                    && (tile_base.contains(pointer) || tile_base.contains(ui_pointer));
                let hov_t = anim::value_time(
                    ctx,
                    Id::new(("android_thover", idx)),
                    if hovered_tile { 1.0 } else { 0.0 },
                    0.12,
                );
                let scale = (1.0 + 0.05 * hov_t) * (0.75 + 0.25 * tile_alpha);
                let tr = Rect::from_center_size(tile_base.center(), tile_base.size() * scale);
                let mut clicked_open = false;
                let mut ctx_req: Option<Pos2> = None;
                let mut drag_moved = Vec2::ZERO;
                let tile_items: Vec<Item> = self
                    .portal_items_if_any(&c)
                    .unwrap_or_else(|| c.shortcuts.clone());
                let icons = &mut self.icons;
                egui::Area::new(Id::new(("android_tile", idx)))
                    .fixed_pos(tr.min)
                    .constrain(false)
                    // Middle : au-dessus de l'ambiance overlay (Background).
                    .order(egui::Order::Middle)
                    .show(ctx, |ui| {
                        let sense = if open_this { Sense::hover() } else { Sense::click_and_drag() };
                        let (r, resp) = ui.allocate_exact_size(tr.size(), sense);
                        if !open_this {
                            if resp.clicked() {
                                clicked_open = true;
                            }
                            if resp.dragged() && !c.is_locked {
                                drag_moved = resp.drag_delta();
                            }
                            if resp.clicked_by(egui::PointerButton::Secondary) {
                                ctx_req = resp.interact_pointer_pos();
                            }
                            if resp.hovered() && !c.is_locked {
                                ctx.set_cursor_icon(egui::CursorIcon::AllScroll);
                            } else if resp.hovered() {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                        }
                        let painter = ui.painter().clone();
                        let rad = CornerRadius::same(c.android_tile_corner_radius.clamp(0.0, 40.0) as u8);
                        // Tuile verre teintée : même couleur/dégradé que le panneau
                        // (alpha 230 × opacité tuile fermée), sans voile sombre.
                        let (tile_start, tile_end, tile_gradient) =
                            android_tile_fill_colors(&c, closed_alpha);
                        if tile_gradient {
                            gradient_rounded_rect(
                                &painter,
                                r,
                                rad,
                                tile_start,
                                tile_end,
                                c.android_panel_gradient_angle,
                            );
                        } else {
                            painter.rect_filled(r, rad, tile_start);
                        }
                        // Reflet verre en haut.
                        let sheen = Rect::from_min_size(r.min, Vec2::new(r.width(), r.height() * 0.45));
                        let sheen_c = Color32::from_rgba_unmultiplied(255, 255, 255, (14.0 * closed_alpha) as u8);
                        painter.rect_filled(
                            sheen,
                            CornerRadius { nw: rad.nw, ne: rad.ne, sw: 0, se: 0 },
                            sheen_c,
                        );
                        if c.android_tile_show_border {
                            painter.rect_stroke(
                                r,
                                rad,
                                Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(255, 255, 255, (0x2E as f32 * closed_alpha) as u8),
                                ),
                                egui::StrokeKind::Inside,
                            );
                        }
                        // Mini-grille 2x2 des 4 premiers raccourcis (26x26, marge 3).
                        let f = (r.width().min(r.height()) / 96.0).clamp(0.45, 2.5);
                        let cell = 26.0 * f;
                        let slot = (26.0 + 6.0) * f;
                        for k in 0..4usize {
                            let Some(item) = tile_items.get(k) else { break };
                            let col = (k % 2) as f32;
                            let row = (k / 2) as f32;
                            let center = Pos2::new(
                                r.center().x - slot * 0.5 + col * slot,
                                r.center().y - slot * 0.5 + row * slot,
                            );
                            let ic = Rect::from_center_size(center, Vec2::splat(cell));
                            if let Some(t) = icons.get(ui.ctx(), &item.icon_source()) {
                                painter.image(
                                    t.id,
                                    ic,
                                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                    Color32::from_white_alpha((255.0 * closed_alpha) as u8),
                                );
                            }
                        }
                        // Étiquette sous la tuile : pilule noire #A6000000, radius 8,
                        // padding 8,3, texte 11 px blanc.
                        if c.android_show_label && closed_alpha > 0.05 {
                            let col = Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * closed_alpha) as u8);
                            let font = FontId::proportional(11.0);
                            let max_lines = c.android_title_max_lines();
                            let mut job = egui::text::LayoutJob::simple(
                                c.name.clone(),
                                font,
                                col,
                                150.0,
                            );
                            job.wrap.max_rows = max_lines;
                            job.wrap.break_anywhere = max_lines == 1;
                            job.wrap.overflow_character = Some('…');
                            job.halign = egui::Align::Center;
                            let galley = painter.layout_job(job);
                            let gap_y = c.android_label_gap.max(-10.0);
                            let pill_top = r.bottom() + 3.0 + gap_y;
                            let pill = Rect::from_center_size(
                                Pos2::new(r.center().x, pill_top + galley.size().y * 0.5 + 3.0),
                                Vec2::new(galley.size().x + 16.0, galley.size().y + 6.0),
                            );
                            painter.rect_filled(
                                pill,
                                CornerRadius::same(8),
                                Color32::from_rgba_unmultiplied(0, 0, 0, (0xA6 as f32 * closed_alpha) as u8),
                            );
                            painter.galley(
                                Pos2::new(
                                    pill.center().x,
                                    pill.center().y - galley.size().y * 0.5,
                                ),
                                galley,
                                col,
                            );
                        }
                    });
                if drag_moved != Vec2::ZERO && self.shortcut_drag.is_none() {
                    let cc = &mut self.config.containers[idx];
                    cc.x = (cc.x + drag_moved.x).clamp(0.0, (sw - tile_w).max(0.0));
                    cc.y = (cc.y + drag_moved.y).clamp(0.0, (sh - tile_h).max(0.0));
                    self.dragging = true;
                    self.drag_idx = Some(idx);
                    self.mark_dirty();
                }
                // Un panneau déjà ouvert est modal : ignorer les clics sur une autre
                // tuile (sinon le clic hors panneau fermerait le nouveau panneau).
                if clicked_open && self.open_android.is_none() {
                    self.open_android = Some(c.id.clone());
                    self.android_closing = false;
                    self.android_rename = None;
                    self.overlay_sel_container = Some(idx);
                    self.desktop_selected.clear();
                    self.selected_item = None;
                    self.container_selected.remove(&idx);
                    self.auto_hide_leave.insert(c.id.clone(), Instant::now());
                    self.android_anim = anim::ExpandAnimator::default();
                    self.android_anim.update(true, Instant::now(), c.android_animation_duration_ms);
                    ctx.request_repaint();
                }
                if let Some(p) = ctx_req {
                    self.clear_overlay_menus_now();
                    self.ctx_menu_for = Some((idx, p));
                }
                if self.ctx_menu_for.map(|(i, _)| i) == Some(idx) {
                    let mpos = self.ctx_menu_for.unwrap().1;
                    let mut entries = vec![
                        menu::Entry::check("lock", "Lock", c.is_locked),
                        menu::Entry::check("autohide", "Auto-Hide", c.auto_hide),
                        menu::Entry::sep(),
                    ];
                    if shell::clipboard_has_files() {
                        entries.push(
                            menu::Entry::item("paste", "Paste")
                                .with_icon("paste")
                                .with_hint("Ctrl+V"),
                        );
                        entries.push(menu::Entry::sep());
                    }
                    entries.extend([
                        menu::Entry::item("rename", "Rename"),
                        menu::Entry::item("edit", "Edit Properties"),
                        menu::Entry::item("duplicate", "Duplicate"),
                        menu::Entry::item("duplicate_clean", "Duplicate without shortcuts"),
                        menu::Entry::item("delete", "Delete Container"),
                    ]);
                    let (rect, clicked) = menu::show(ctx, Id::new(("ctxmenu", idx)), mpos, &entries, 218.0);
                    self.menu_rect = Some(rect);
                    if let Some(id) = clicked {
                        self.ctx_menu_for = None;
                        if id == "paste" {
                            self.paste_clipboard_into_container(idx, None);
                        } else {
                            let ma = match id.as_str() {
                                "lock" => ContainerMenuAction::ToggleLock,
                                "autohide" => ContainerMenuAction::ToggleAutoHide,
                                "rename" => ContainerMenuAction::Rename,
                                "edit" => ContainerMenuAction::EditProperties,
                                "duplicate" => ContainerMenuAction::Duplicate,
                                "duplicate_clean" => ContainerMenuAction::DuplicateWithoutShortcuts,
                                _ => ContainerMenuAction::Delete,
                            };
                            if self.apply_container_menu_action(idx, ma) {
                                break;
                            }
                        }
                    }
                }
                continue;
            }
            // Items affichés (portail dossier vivant si aucun raccourci)
            let portal_items = self.portal_items_if_any(&c);
            let portal_mode = portal_items.is_some();
            let display_items: Vec<Item> = match portal_items {
                Some(items) => items,
                None => c.filtered_items().into_iter().cloned().collect(),
            };
            let filt_p = self.fx.progress(&format!("flt:{}", idx), 0.16);
            let filt_e = filt_p.map(anim::ease_out_cubic).unwrap_or(1.0);
            if filt_p.is_some() {
                ctx.request_repaint();
            }
            let item_dates: Vec<String> = if c.view_mode == "DetailsDate" {
                display_items
                    .iter()
                    .map(|it| self.cached_item_date(it))
                    .collect()
            } else {
                Vec::new()
            };
            let mut pos_delta = Vec2::ZERO;
            let mut size_delta = Vec2::ZERO;
            let mut size_x_shift = 0.0f32;
            let mut size_y_shift = 0.0f32;
            let mut resize_origin_set: Option<(usize, ResizeEdge, f32, f32, f32, f32, Pos2)> = None;
            let mut item_action: Option<(ItemAction, usize)> = None;
            let mut menu_action: Option<ContainerMenuAction> = None;
            let mut hm_action: Option<HamburgerAction> = None;
            let mut search_toggle = false;
            let mut hamburger_clicked = false;
            let mut collapse_toggle = false;
            let mut edit_start = false;
            let mut edit_commit: Option<String> = None;
            let mut edit_cancel = false;
            let mut search_change: Option<String> = None;
            let mut search_touch = false;
            let mut search_close = false;
            let mut unlock_attempt: Option<String> = None;
            let mut relock_request = false;
            let mut ctx_menu_open: Option<Pos2> = None;
            let mut select_container_click = false;
            let is_locked_screen = c.is_password_locked && !self.unlocked.contains(&c.id);
            let lock_pw_initial = self.lock_inputs.get(&c.id).cloned().unwrap_or_default();
            let mut lock_pw = lock_pw_initial.clone();
            let editing_this = self.editing_title.as_ref().map(|(i, _)| *i == idx).unwrap_or(false);
            let edit_glow = anim::bool_time(ctx, Id::new(("cedit_glow", idx)), editing_this, 0.20);
            let mut edit_buf = self.editing_title.as_ref().and_then(|(i, s)| if *i == idx { Some(s.clone()) } else { None }).unwrap_or_else(|| c.name.clone());
            let sel_set: HashSet<usize> = self.container_selected.get(&idx).cloned().unwrap_or_default();
            let mut content_zone_frame: Option<Rect> = None;
            let mut item_rects_frame: Vec<(usize, Rect)> = Vec::new();
            let icons = &mut self.icons;
            let mut drag_active = false;
            let mut click_strip_open = false;
            let mut locked_wiggle_req = false;
            // Curtain latéral : bande verticale 34 px côté écran + zone de contenu
            // à côté (comme CurtainLayoutRoot du XAML). La zone de contenu a une
            // largeur nulle quand le curtain est fermé.
            let (strip_rect, layout_rect) = if is_side_curtain {
                let swidth = 34.0f32.min(fw);
                let sr = if curtain_side == "left" {
                    Rect::from_min_size(Pos2::new(fx, fy), Vec2::new(swidth, fh))
                } else {
                    Rect::from_min_size(Pos2::new(fx + fw - swidth, fy), Vec2::new(swidth, fh))
                };
                let lr = if curtain_side == "left" {
                    Rect::from_min_max(Pos2::new(fx + swidth, fy), Pos2::new(fx + fw, fy + fh))
                } else {
                    Rect::from_min_max(Pos2::new(fx, fy), Pos2::new(fx + fw - swidth, fy + fh))
                };
                (sr, lr)
            } else {
                (Rect::NOTHING, frame)
            };
            let lw = layout_rect.width().max(0.0);
            let lh = layout_rect.height().max(0.0);
            let ctrl_bar_rect = if is_side_curtain {
                Rect::from_min_size(layout_rect.min, Vec2::new(lw, 34.0f32.min(lh)))
            } else {
                Rect::from_min_size(Pos2::new(fx, fy), Vec2::new(fw, 34.0))
            };
            egui::Area::new(Id::new(("container", idx)))
                .fixed_pos(Pos2::new(rx, ry))
                // Ne jamais ramener un container d'un autre ecran dans le viewport.
                .constrain(false)
                // Middle : toujours au-dessus des tuiles Android / icones bureau
                // (Background), quel que soit l'historique d'ordre des couches egui.
                .order(egui::Order::Middle)
                .show(ctx, |ui| {
                    // Pendant une animation de hauteur, le contenu garde sa taille pleine
                    // et n'est visible que dans le cadre animé (pas de re-layout).
                    ui.set_clip_rect(full_rect.intersect(ui.clip_rect()));
                    // click_and_drag : sans le sens click, clicked_by(Secondary) n'est
                    // jamais vrai (clic droit cassé sur les containers et widgets).
                    let drag_resp = ui.interact(full_rect, Id::new(("cdrag", idx)), Sense::click_and_drag());
                    if drag_resp.dragged() && c.is_locked && drag_resp.drag_delta() != Vec2::ZERO {
                        locked_wiggle_req = true;
                    }
                    if drag_resp.clicked() {
                        select_container_click = true;
                    }
                    let header_drag_zone = Rect::from_min_size(Pos2::new(fx, fy), Vec2::new(fw, 34.0));
                    let press_origin = ctx.input(|i| i.pointer.press_origin());
                    // Conteneur avec raccourcis : le corps sert au rectangle de
                    // sélection / drag des raccourcis ; seul le header déplace le
                    // conteneur (comme le .NET). Sans raccourci, drag partout.
                    let content_has_items = !display_items.is_empty()
                        && content_expanded
                        && !c.is_android_folder
                        && !is_locked_screen;
                    let drag_in_zone = if !c.is_curtain_mode {
                        match press_origin {
                            Some(p) if content_has_items => header_drag_zone.contains(p),
                            _ => true,
                        }
                    } else {
                        press_origin
                            .map(|p| {
                                if is_side_curtain {
                                    strip_rect.contains(p)
                                        || (lw > 12.0 && ctrl_bar_rect.contains(p))
                                } else {
                                    header_drag_zone.contains(p)
                                }
                            })
                            .unwrap_or(true)
                    };
                    if drag_resp.dragged() && drag_in_zone {
                        drag_active = true;
                        pos_delta += drag_resp.drag_delta();
                    }
                    if is_side_curtain && drag_resp.clicked() {
                        if let Some(pp) = drag_resp.interact_pointer_pos() {
                            if strip_rect.contains(pp) && !c.is_curtain_pinned {
                                click_strip_open = true;
                            }
                        }
                    }
                    if is_side_curtain && drag_resp.hovered() && !c.is_curtain_pinned {
                        if let Some(pp) = ctx.input(|i| i.pointer.hover_pos()) {
                            if strip_rect.contains(pp) {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                        }
                    }
                    if drag_resp.clicked_by(egui::PointerButton::Secondary) {
                        if let Some(p) = drag_resp.interact_pointer_pos() {
                            ctx_menu_open = Some(p);
                        }
                    }
                    let painter = ui.painter().clone();
                    match (c.body_gradient_enabled, gradient_end) {
                        (true, Some(end_c)) => {
                            gradient_rounded_rect(&painter, frame, CornerRadius::same(radius_u8), body_c, end_c, c.gradient_angle)
                        }
                        _ => {
                            painter.rect_filled(frame, CornerRadius::same(radius_u8), body_c);
                        }
                    }
                    // Curtain latéral : bande (titre vertical) dessinée côté écran.
                    if is_side_curtain {
                        let strip_round = if fw <= 35.0 {
                            CornerRadius::same(radius_u8)
                        } else if curtain_side == "left" {
                            CornerRadius { nw: radius_u8, ne: 0, sw: radius_u8, se: 0 }
                        } else {
                            CornerRadius { nw: 0, ne: radius_u8, sw: 0, se: radius_u8 }
                        };
                        // Le header (bande verticale du curtain latéral) suit le même
                        // dégradé que le corps/header normal quand le thème l'active.
                        match (c.header_gradient_enabled, gradient_end) {
                            (true, Some(end_c)) => {
                                gradient_rounded_rect(&painter, strip_rect, strip_round, header_c, end_c, c.gradient_angle)
                            }
                            _ => {
                                painter.rect_filled(strip_rect, strip_round, header_c);
                            }
                        }
                        let mode = c.curtain_header_mode.to_lowercase();
                        if mode != "hidden" && strip_rect.width() > 4.0 && strip_rect.height() > 12.0 {
                            let tsize = if c.title_font_size > 1.0 { c.title_font_size } else { 14.0 };
                            let tfont = FontId::new(tsize.clamp(9.0, 20.0), egui::FontFamily::Name("semibold".into()));
                            if mode == "stacked" {
                                let step = (tsize * 1.12).max(10.0);
                                let max_chars = ((strip_rect.height() - 8.0) / step).max(1.0) as usize;
                                let chars: Vec<char> = c.name.chars().take(max_chars).collect();
                                let start_y = strip_rect.center().y - (chars.len() as f32 - 1.0) * step * 0.5;
                                for (i, ch) in chars.iter().enumerate() {
                                    painter.text(
                                        Pos2::new(strip_rect.center().x, start_y + i as f32 * step),
                                        Align2::CENTER_CENTER,
                                        ch.to_string(),
                                        tfont.clone(),
                                        title_c,
                                    );
                                }
                            } else {
                                // LayoutTransform RotateTransform -90 (gauche) / +90 (droite) :
                                // le titre est penché à 90° selon le côté de l'écran.
                                let txt = dashboard::truncate_to_width(ui, &c.name, tfont.clone(), (strip_rect.height() - 12.0).max(12.0));
                                let galley = painter.layout_no_wrap(txt, tfont, title_c);
                                let angle = if curtain_side == "left" {
                                    -std::f32::consts::FRAC_PI_2
                                } else {
                                    std::f32::consts::FRAC_PI_2
                                };
                                let rv = egui::emath::Rot2::from_angle(angle) * galley.rect.center().to_vec2();
                                let pos = strip_rect.center() - rv;
                                painter.add(egui::Shape::Text(
                                    egui::epaint::TextShape::new(pos, galley, title_c).with_angle(angle),
                                ));
                            }
                        }
                        // Double-clic sur la bande : renommage en place (comme les
                        // conteneurs classiques via leur header).
                        if drag_resp.double_clicked() {
                            if let Some(p) = drag_resp.interact_pointer_pos() {
                                if strip_rect.contains(p) {
                                    edit_start = true;
                                }
                            }
                        }
                    }
                    // Replié (AutoHide/collapsed) : le header occupe toute la hauteur
                    // visible du conteneur et arrondit ses 4 coins, y compris quand
                    // la coque fait exactement la taille du header (fh ~ 34-41 px).
                    // Hors animation seulement : pendant le repli, le contenu reste
                    // visible sous le header de 34 px.
                    let collapsed_header = !is_side_curtain
                        && !c.is_curtain_mode
                        && !animating
                        && (fh <= 34.5 || !content_expanded || !c.is_expanded);
                    let collapsed_header_rect = if collapsed_header {
                        Rect::from_min_size(Pos2::new(fx, fy), Vec2::new(fw, fh.max(34.0)))
                    } else {
                        Rect::NOTHING
                    };
                    if (c.show_title || is_side_curtain) && (!is_side_curtain || lw > 12.0) {
                        let header_rect = if is_side_curtain {
                            ctrl_bar_rect
                        } else if collapsed_header {
                            collapsed_header_rect
                        } else {
                            Rect::from_min_size(Pos2::new(fx, fy), Vec2::new(fw, 34.0))
                        };
                        let top_rounding = if collapsed_header {
                            CornerRadius::same(radius_u8)
                        } else {
                            CornerRadius { nw: radius_u8, ne: radius_u8, sw: 0, se: 0 }
                        };
                        // Curtain horizontal fermé : header transparent (fond du corps
                        // arrondi visible), comme le DataTrigger multi IsCurtainMode +
                        // IsVisuallyCollapsed du XAML.
                        if !bottom_curtain_closed {
                            match (c.header_gradient_enabled, gradient_end) {
                                (true, Some(end_c)) => {
                                    gradient_rounded_rect(&painter, header_rect, top_rounding, header_c, end_c, c.gradient_angle)
                                }
                                _ => {
                                    painter.rect_filled(header_rect, top_rounding, header_c);
                                }
                            }
                            // Header survolé : WPF bascule la barre de titre en #FF303030 (fondu).
                            if c.title_hover_effect {
                                let ht = hover_fade(
                                    ctx,
                                    Id::new(("ctitle_hover_anim", idx)),
                                    header_rect.contains(pointer),
                                    &mut any_anim,
                                );
                                if ht > 0.001 {
                                    painter.rect_filled(header_rect, top_rounding, Color32::from_rgba_unmultiplied(0x30, 0x30, 0x30, (255.0 * ht * alpha.min(1.0)) as u8));
                                }
                            }
                        }
                    }
                    if c.show_border {
                        let base_bc = theme::parse_color(
                            if c.border_color.is_empty() { "#25FFFFFF" } else { &c.border_color },
                            alpha,
                        );
                        let hover_bc = Color32::from_rgba_unmultiplied(255, 255, 255, (0x45 as f32 * alpha) as u8);
                        let bc = theme::lerp_color(base_bc, hover_bc, hover_t);
                        let border_rect = if collapsed_header {
                            collapsed_header_rect
                        } else {
                            frame
                        };
                        painter.rect(border_rect, CornerRadius::same(radius_u8), Color32::TRANSPARENT, Stroke::new(1.0, bc), egui::StrokeKind::Inside);
                    }
                    if let Some(fp) = self.fx.progress(&format!("cfx:{}", idx), 0.55) {
                        let pulse = 1.0 - fp;
                        let wrap = frame.expand(2.0 + 4.0 * (1.0 - pulse));
                        painter.rect_stroke(
                            wrap,
                            CornerRadius::same((radius_u8 as f32 + 2.0) as u8),
                            Stroke::new(
                                2.0,
                                Color32::from_rgba_unmultiplied(
                                    125,
                                    211,
                                    252,
                                    (pulse.clamp(0.0, 1.0) * 200.0) as u8,
                                ),
                            ),
                            egui::StrokeKind::Inside,
                        );
                        ctx.request_repaint();
                    }
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(layout_rect)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                        |ui| {
                            ui.set_clip_rect(frame.intersect(ui.clip_rect()));
                            ui.set_width(lw);
                            ui.set_min_height(lh.max(layout_fh.min(lh.max(1.0))));
                            if !is_side_curtain || (lw > 12.0 && lh > 16.0) {
                            if c.show_title || is_side_curtain {
                                // XAML : les boutons du header (hamburger/recherche/lock/chevron)
                                // sont invisibles (opacity 0, non cliquables) tant que le
                                // container n'est pas survolé, sauf en AutoHide/Curtain.
                                let header_controls = hovered || c.auto_hide || c.is_curtain_mode;
                                // Fondu des boutons du header (apparaissent au survol).
                                let controls_t = hover_fade(
                                    ctx,
                                    Id::new(("chdr_anim", idx)),
                                    header_controls,
                                    &mut any_anim,
                                );
                                let ctrl_c = Color32::from_rgba_unmultiplied(
                                    title_c.r(),
                                    title_c.g(),
                                    title_c.b(),
                                    (title_c.a() as f32 * controls_t) as u8,
                                );
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                                    ui.add_space(2.0);
                                    let icon_len = c.header_icon_size.max(6.0).clamp(8.0, 20.0);
                                    if c.show_hamburger {
                                    let (menu_rect, menu_resp) = ui.allocate_exact_size(Vec2::new(34.0, 30.0), Sense::click());
                                    if controls_t > 0.01 {
                                        let p = ui.painter();
                                        let cx = menu_rect.center().x;
                                        for dy in [-4.5f32, 0.0, 4.5] {
                                            let y = menu_rect.center().y + dy * (icon_len / 9.0);
                                            p.line_segment(
                                                [Pos2::new(cx - icon_len / 2.0, y), Pos2::new(cx + icon_len / 2.0, y)],
                                                Stroke::new(1.4, ctrl_c),
                                            );
                                        }
                                    }
                                    if header_controls && menu_resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if header_controls && menu_resp.clicked() {
                                        hamburger_clicked = true;
                                        // marqueur: ouvre le menu hamburger via menu_for (appliqué après Area)
                                    }
                                    }
                                    if c.show_search {
                                    let (search_rect, search_resp) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::click());
                                    if controls_t > 0.01 {
                                        let p = ui.painter();
                                        let ctr = Pos2::new(search_rect.center().x - 2.0, search_rect.center().y - 2.0);
                                        let r = (icon_len * 0.32).max(3.0);
                                        p.circle_stroke(ctr, r, Stroke::new(1.4, ctrl_c));
                                        p.line_segment(
                                            [Pos2::new(ctr.x + r * 0.7, ctr.y + r * 0.7), Pos2::new(ctr.x + r + 2.0, ctr.y + r + 2.0)],
                                            Stroke::new(1.4, ctrl_c),
                                        );
                                    }
                                    if header_controls && search_resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if header_controls && search_resp.clicked() {
                                        search_toggle = true;
                                    }
                                    }
                                    // Largeur du titre calculée pour pousser le chevron tout
                                    // à droite (marge droite 2 px comme le XAML), au lieu de
                                    // laisser un vide à droite occupé visuellement par le grip.
                                    let right_extra = if c.is_password_locked { 30.0 } else { 0.0 };
                                    let menu_w = if c.show_hamburger { 34.0 } else { 0.0 };
                                    let search_w = if c.show_search { 30.0 } else { 0.0 };
                                    let chev_w = if c.show_collapse_button { 34.0 } else { 0.0 };
                                    let title_w = (lw - 2.0 - menu_w - search_w - right_extra - chev_w - 2.0).max(10.0);
                                    let search_active = c.show_search && self.search_open.contains(&c.id);
                                    if search_active {
                                        // Hybride recherche .NET : champ intégré à la place du
                                        // titre (pill #33FFFFFF, bord #66FFFFFF, rayon 10,
                                        // glyphe ⌕ + texte blanc), focus auto, Escape/Entrée/
                                        // perte de focus/inactivité 3 s ferment et vident.
                                        let (pill, pill_resp) = ui.allocate_exact_size(Vec2::new(title_w, 30.0), Sense::click());
                                        let pill_r = pill.shrink2(Vec2::new(0.0, 2.0));
                                        let pp = ui.painter().clone();
                                        pp.rect_filled(pill_r, CornerRadius::same(10), Color32::from_rgba_unmultiplied(255, 255, 255, 0x33));
                                        pp.rect_stroke(pill_r, CornerRadius::same(10), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x66)), egui::StrokeKind::Inside);
                                        if let Some(pv) = self.fx.progress(&format!("sfx:{}", c.id), 0.26) {
                                            let e = anim::ease_out_cubic(pv);
                                            pp.rect_stroke(
                                                pill_r.expand(1.0 + 6.0 * e),
                                                CornerRadius::same(12),
                                                Stroke::new(
                                                    2.0,
                                                    Color32::from_rgba_unmultiplied(
                                                        125,
                                                        211,
                                                        252,
                                                        ((1.0 - pv) * 220.0) as u8,
                                                    ),
                                                ),
                                                egui::StrokeKind::Inside,
                                            );
                                            ctx.request_repaint();
                                        }
                                        pp.text(Pos2::new(pill_r.left() + 8.0, pill_r.center().y), Align2::LEFT_CENTER, "⌕", FontId::proportional(15.0), Color32::from_rgba_unmultiplied(255, 255, 255, 220));
                                        let text_rect = Rect::from_min_max(
                                            Pos2::new(pill_r.left() + 24.0, pill_r.top() + 1.0),
                                            Pos2::new(pill_r.right() - 4.0, pill_r.bottom() - 1.0),
                                        );
                                        let mut q = c.filter_pattern.clone();
                                        let just_opened = self
                                            .search_activity
                                            .get(&c.id)
                                            .map(|t| t.elapsed() < Duration::from_millis(250))
                                            .unwrap_or(false);
                                        let out = ui
                                            .scope(|ui| {
                                                ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
                                                ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
                                                ui.visuals_mut().widgets.hovered.bg_fill = Color32::TRANSPARENT;
                                                ui.visuals_mut().widgets.active.bg_fill = Color32::TRANSPARENT;
                                                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
                                                ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
                                                ui.visuals_mut().widgets.active.bg_stroke = Stroke::NONE;
                                                ui.visuals_mut().selection.bg_fill = Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 90);
                                                let te = egui::TextEdit::singleline(&mut q)
                                                    .frame(egui::Frame::NONE)
                                                    .desired_width((text_rect.width() - 4.0).max(20.0))
                                                    .font(FontId::proportional(13.0))
                                                    .text_color(Color32::WHITE)
                                                    .hint_text(egui::RichText::new(crate::i18n::tr("Search...")).color(Color32::from_rgba_unmultiplied(255, 255, 255, 120)));
                                                let mut r = ui.put(text_rect, te);
                                                if just_opened {
                                                    r.request_focus();
                                                }
                                                if textedit::context_menu(ui, &r, &mut q, false) {
                                                    r.mark_changed();
                                                }
                                                r
                                            })
                                            .inner;
                                        if out.changed() {
                                            search_change = Some(q);
                                            search_touch = true;
                                        }
                                        if out.lost_focus() && !just_opened {
                                            search_close = true;
                                        }
                                        let active_this = out.has_focus();
                                        let enter_esc = ctx.input(|i| {
                                            i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape)
                                        });
                                        if enter_esc && (active_this || just_opened) {
                                            search_close = true;
                                        }
                                        let _ = pill_resp;
                                    } else if editing_this && !is_side_curtain {
                                        let (title_rect, _) = ui.allocate_exact_size(Vec2::new(title_w, 30.0), Sense::click());
                                        let edit_id = Id::new(("ctitle_edit", idx));
                                        let mut out = ui.put(
                                            title_rect,
                                            egui::TextEdit::singleline(&mut edit_buf)
                                                .id(edit_id)
                                                .desired_width(title_w)
                                                .margin(egui::Margin::symmetric(4, 2)),
                                        );
                                        if self.edit_focus_pending {
                                            self.edit_focus_pending = false;
                                            out.request_focus();
                                            let n = edit_buf.chars().count();
                                            let mut st = egui::text_edit::TextEditState::load(ui.ctx(), edit_id)
                                                .unwrap_or_default();
                                            st.cursor.set_char_range(Some(
                                                egui::text::CCursorRange::two(
                                                    egui::text::CCursor::new(0),
                                                    egui::text::CCursor::new(n),
                                                ),
                                            ));
                                            st.store(ui.ctx(), edit_id);
                                        } else if !out.has_focus() && !out.lost_focus() {
                                            out.request_focus();
                                        }
                                        if edit_glow > 0.01 {
                                            ui.painter().rect_stroke(
                                                out.rect.expand(2.0),
                                                CornerRadius::same(5),
                                                Stroke::new(
                                                    1.0 + edit_glow,
                                                    Color32::from_rgba_unmultiplied(
                                                        125,
                                                        211,
                                                        252,
                                                        (edit_glow * 210.0) as u8,
                                                    ),
                                                ),
                                                egui::StrokeKind::Inside,
                                            );
                                        }
                                        let ctx_changed = textedit::context_menu(ui, &out, &mut edit_buf, false);
                                        if ctx_changed {
                                            out.mark_changed();
                                        }
                                        let (enter, esc) = ui.input(|i| {
                                            (
                                                i.key_pressed(egui::Key::Enter),
                                                i.key_pressed(egui::Key::Escape),
                                            )
                                        });
                                        if esc {
                                            edit_cancel = true;
                                        } else if enter || (out.lost_focus() && !ctx_changed) {
                                            edit_commit = Some(edit_buf.clone());
                                        }
                                    } else {
                                        // Sense::hover uniquement : le titre ne doit pas
                                        // voler le drag au header (drag_resp couvre full_rect).
                                        // Double-clic (renommage) et clic droit du titre sont
                                        // détectés via drag_resp + title_rect.
                                        let (title_rect, _title_resp) = ui.allocate_exact_size(Vec2::new(title_w, 30.0), Sense::hover());
                                        if !is_side_curtain {
                                            // WPF : HeaderBar 34 px, titre dans un Grid ColumnSpan=3
                                            // HorizontalAlignment/VerticalAlignment=Center, SemiBold
                                            // -> centré horizontalement sur tout le header et
                                            // verticalement au milieu de la barre (17 px), pas au
                                            // milieu de la cellule entre les boutons (15 px, décalé).
                                            let header_cy = if collapsed_header {
                                                fy + fh.max(34.0) * 0.5
                                            } else {
                                                fy + 17.0
                                            };
                                            let align_center = Pos2::new(fx + fw * 0.5, header_cy);
                                            // WPF : FontSize = TitleFontSize tel quel (14.7 chez l'utilisateur).
                                            let font_size = if c.title_font_size > 1.0 { c.title_font_size } else { 14.0 };
                                            let display_title = if c.show_counter {
                                                format!("{} ({})", truncate_name(&c.name, 26), display_items.len())
                                            } else {
                                                c.name.clone()
                                            };
                                            let tfont = semibold(font_size.clamp(9.0, 20.0));
                                            let display_title = dashboard::truncate_to_width(ui, &display_title, tfont.clone(), title_w.max(20.0));
                                            ui.painter().text(align_center, Align2::CENTER_CENTER, display_title, tfont, title_c);
                                            let hover_pos = ui.ctx().input(|i| i.pointer.hover_pos()).unwrap_or(Pos2::ZERO);
                                            if title_rect.contains(hover_pos) {
                                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                            }
                                            if drag_resp.double_clicked() {
                                                if let Some(p) = drag_resp.interact_pointer_pos() {
                                                    if title_rect.contains(p) {
                                                        edit_start = true;
                                                    }
                                                }
                                            }
                                            if drag_resp.clicked_by(egui::PointerButton::Secondary) {
                                                if let Some(p) = drag_resp.interact_pointer_pos() {
                                                    if title_rect.contains(p) {
                                                        ctx_menu_open = Some(p);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if c.is_password_locked {
                                        let can_relock = !is_locked_screen;
                                        let (lock_rect, lock_resp) = ui.allocate_exact_size(
                                            Vec2::new(30.0, 30.0),
                                            if can_relock { Sense::click() } else { Sense::hover() },
                                        );
                                        if can_relock && lock_resp.hovered() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                        }
                                        if can_relock && lock_resp.clicked() {
                                            relock_request = true;
                                        }
                                        if controls_t > 0.01 {
                                            let p = ui.painter();
                                            if can_relock && lock_resp.hovered() {
                                                p.rect_filled(
                                                    lock_rect.shrink(2.0),
                                                    CornerRadius::same(6),
                                                    Color32::from_rgba_unmultiplied(255, 255, 255, 0x24),
                                                );
                                            }
                                            let cx = lock_rect.center().x;
                                            let cy = lock_rect.center().y;
                                            if can_relock {
                                                // Cadenas ouvert : re-verrouiller.
                                                p.circle_stroke(
                                                    Pos2::new(cx + 1.5, cy - 4.0),
                                                    3.6,
                                                    Stroke::new(1.3, ctrl_c),
                                                );
                                                p.line_segment(
                                                    [Pos2::new(cx - 2.5, cy - 2.0), Pos2::new(cx - 2.5, cy - 0.5)],
                                                    Stroke::new(1.3, ctrl_c),
                                                );
                                            } else {
                                                p.circle_stroke(Pos2::new(cx, cy - 3.0), 4.0, Stroke::new(1.3, ctrl_c));
                                            }
                                            p.rect_filled(Rect::from_min_size(Pos2::new(cx - 5.0, cy - 1.0), Vec2::new(10.0, 8.0)), CornerRadius::same(2), ctrl_c);
                                        }
                                    }
                                    if c.show_collapse_button {
                                    let (chev_rect, chev_resp) = ui.allocate_exact_size(Vec2::new(34.0, 30.0), Sense::click());
                                    if controls_t > 0.01 {
                                        let p = ui.painter();
                                        let ctr = chev_rect.center();
                                        let open_now = curtain_open || c.is_curtain_pinned;
                                        // ChevronAngle du ViewModel .NET : -90/+90 pour les
                                        // curtains latéraux, 0/180 sinon.
                                        let deg: f32 = if is_side_curtain {
                                            if curtain_side == "left" {
                                                if open_now { 90.0 } else { -90.0 }
                                            } else if open_now { -90.0 } else { 90.0 }
                                        } else if c.is_curtain_mode {
                                            if open_now { 0.0 } else { 180.0 }
                                        } else if c.is_expanded {
                                            0.0
                                        } else {
                                            180.0
                                        };
                                        let a = deg.to_radians();
                                        let rot = |x: f32, y: f32| -> Pos2 {
                                            Pos2::new(
                                                ctr.x + x * a.cos() - y * a.sin(),
                                                ctr.y + x * a.sin() + y * a.cos(),
                                            )
                                        };
                                        p.line_segment([rot(-5.0, -2.5), rot(0.0, 2.5)], Stroke::new(1.5, ctrl_c));
                                        p.line_segment([rot(0.0, 2.5), rot(5.0, -2.5)], Stroke::new(1.5, ctrl_c));
                                    }
                                    if header_controls && chev_resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if header_controls && chev_resp.clicked() {
                                        collapse_toggle = true;
                                    }
                                    }
                                    ui.add_space(2.0);
                                });
                            }
                            ui.add_space(4.0);
                            if is_locked_screen {
                                ui.vertical_centered(|ui| {
                                    ui.add_space((layout_fh * 0.28).max(8.0));
                                    ui.label(egui::RichText::new(crate::i18n::tr("This container is locked")).color(labels_c));
                                    ui.add_space(8.0);
                                    let pw_id = Id::new(("lock_pw_edit", idx));
                                    let pw_resp = ui.add(
                                        egui::TextEdit::singleline(&mut lock_pw)
                                            .id(pw_id)
                                            .password(true)
                                            .desired_width(180.0),
                                    );
                                    if !pw_resp.has_focus()
                                        && !pw_resp.lost_focus()
                                        && ui.ctx().memory(|m| m.focused().is_none())
                                    {
                                        pw_resp.request_focus();
                                    }
                                    let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                                    if enter && (pw_resp.has_focus() || pw_resp.lost_focus()) {
                                        unlock_attempt = Some(lock_pw.clone());
                                    }
                                    if self.config.settings.private_box_auto_unlock
                                        && !lock_pw.is_empty()
                                        && lock_pw != lock_pw_initial
                                        && crypto::verify_password(&lock_pw, &c.password_hash)
                                    {
                                        unlock_attempt = Some(lock_pw.clone());
                                    }
                                    ui.add_space(6.0);
                                    if ui.add(egui::Button::new(egui::RichText::new(crate::i18n::tr("Unlock")).color(Color32::WHITE)).fill(Color32::from_rgb(46, 125, 50))).clicked() {
                                        unlock_attempt = Some(lock_pw.clone());
                                    }
                                    if self.lock_failed.as_deref() == Some(c.id.as_str()) {
                                        ui.label(egui::RichText::new(crate::i18n::tr("Incorrect password.")).color(Color32::from_rgb(248, 113, 113)));
                                    }
                                });
                            } else if content_expanded {
                                let zone = ui.available_rect_before_wrap().intersect(frame);
                                content_zone_frame = Some(Rect::from_min_max(
                                    Pos2::new(zone.left() + 1.0, zone.top()),
                                    Pos2::new(
                                        (zone.right() - 12.0).max(zone.left() + 1.0),
                                        zone.bottom(),
                                    ),
                                ));
                                let icon_sz = (if c.is_curtain_mode { c.curtain_shortcut_icon_size } else { c.shortcut_icon_size }).clamp(20.0, 72.0);
                                let avail_h = (lh - 44.0).max(30.0);
                                if c.view_mode == "Details" || c.view_mode == "DetailsDate" {
                                    let with_date = c.view_mode == "DetailsDate";
                                    egui::ScrollArea::vertical()
                                        .id_salt(("cdetails", idx))
                                        .auto_shrink([false, false])
                                        .max_height(avail_h)
                                        .max_width(lw.max(40.0))
                                        .show(ui, |ui| {
                                            ui.multiply_opacity(0.55 + 0.45 * filt_e);
                                            for (di, item) in display_items.iter().enumerate() {
                                                let row_w = (lw - 14.0).max(80.0);
                                                let (row_rect, resp) = ui.allocate_exact_size(Vec2::new(row_w, 28.0), Sense::click());
                                                let orig = if portal_mode { di } else { item_idx_in_original(&c, di) };
                                                let clipped = row_rect.intersect(ui.clip_rect());
                                                if clipped.is_positive() {
                                                    item_rects_frame.push((orig, clipped));
                                                }
                                                let p = ui.painter().clone();
                                                let sel = self.selected_item == Some((idx, orig)) || sel_set.contains(&orig);
                                                if sel {
                                                    p.rect_filled(row_rect, CornerRadius::same(4), Color32::from_rgba_unmultiplied(125, 211, 252, 70));
                                                } else if resp.hovered() {
                                                    p.rect_filled(row_rect, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 0x25));
                                                }
                                                let ic_rect = Rect::from_min_size(Pos2::new(row_rect.left() + 6.0, row_rect.center().y - 11.0), Vec2::new(22.0, 22.0));
                                                if let Some(t) = icons.get(ui.ctx(), &item.icon_source()) {
                                                    p.image(
                                                        t.id,
                                                        ic_rect,
                                                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                                        shortcut_theme_color.unwrap_or(Color32::WHITE),
                                                    );
                                                } else {
                                                    p.rect_filled(
                                                        ic_rect,
                                                        CornerRadius::same(4),
                                                        shortcut_theme_color.unwrap_or_else(|| category_color(item.category())),
                                                    );
                                                }
                                                p.text(
                                                    Pos2::new(ic_rect.right() + 8.0, row_rect.center().y),
                                                    Align2::LEFT_CENTER,
                                                    truncate_name(
                                                        &item.display_name(),
                                                        if with_date {
                                                            ((row_w - 130.0) / 7.0).clamp(8.0, 40.0)
                                                                as usize
                                                        } else {
                                                            40
                                                        },
                                                    ),
                                                    FontId::proportional(12.0),
                                                    labels_c,
                                                );
                                                if with_date {
                                                    if let Some(date) = item_dates.get(di) {
                                                        if !date.is_empty() {
                                                            p.text(
                                                                Pos2::new(
                                                                    row_rect.right() - 8.0,
                                                                    row_rect.center().y,
                                                                ),
                                                                Align2::RIGHT_CENTER,
                                                                date,
                                                                FontId::proportional(11.0),
                                                                Color32::from_rgba_unmultiplied(
                                                                    labels_c.r(),
                                                                    labels_c.g(),
                                                                    labels_c.b(),
                                                                    170,
                                                                ),
                                                            );
                                                        }
                                                    }
                                                }
                                                if resp.hovered() {
                                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                                }
                                                if resp.double_clicked() || (resp.clicked() && single_click_cont) {
                                                    item_action = Some((ItemAction::Launch, di));
                                                } else if resp.clicked() {
                                                    item_action = Some((ItemAction::Select, di));
                                                }
                                                if resp.secondary_clicked() { item_action = Some((ItemAction::Context, di)); }
                                            }
                                        });
                                } else {
                                    egui::ScrollArea::vertical()
                                        .id_salt(("cscroll", idx))
                                        .auto_shrink([false, false])
                                        .max_height(avail_h)
                                        .max_width(lw.max(40.0))
                                        .show(ui, |ui| {
                                            ui.multiply_opacity(0.55 + 0.45 * filt_e);
                                            let cell_w = icon_sz + 16.0;
                                            let cols = (((lw - 8.0) / cell_w) as i32).max(1) as usize;
                                            let mut offset = 0usize;
                                            for row in display_items.chunks(cols) {
                                                ui.horizontal(|ui| {
                                                    for (off, item) in row.iter().enumerate() {
                                                        let di = offset + off;
                                                        let orig = if portal_mode { di } else { item_idx_in_original(&c, di) };
                                                        let item_fx = self.fx.progress(
                                                            &format!("ifx:{}:{}", idx, item.display_name()),
                                                            0.80,
                                                        );
                                                        let launch_fx = self.fx.progress(
                                                            &format!("lbx:{}:{}", idx, item.display_name()),
                                                            0.26,
                                                        );
                                                        if item_fx.is_some() || launch_fx.is_some() {
                                                            ui.ctx().request_repaint();
                                                        }
                                                        let (act, cell_rect) = draw_item_cell(
                                                            ui, item, icons, icon_sz,
                                                            c.shortcut_max_lines(), !single_click_cont,
                                                            labels_c,
                                                            shortcut_theme_color,
                                                            sel_set.contains(&orig) || self.selected_item == Some((idx, orig)),
                                                            c.show_shortcut_arrow,
                                                            item_fx,
                                                            launch_fx,
                                                        );
                                                        let clipped = cell_rect.intersect(ui.clip_rect());
                                                        if clipped.is_positive() {
                                                            item_rects_frame.push((orig, clipped));
                                                        }
                                                        if let Some(a) = act {
                                                            item_action = Some((a, di));
                                                        }
                                                    }
                                                });
                                                offset += row.len();
                                            }
                                        });
                                }
                            }
                            // Poignée de resize uniquement quand le contenu est déployé :
                            // replié (AutoHide/collapsed), le fond fait ~40 px et la
                            // poignée recouvrait le chevron du header, rendant la flèche
                            // incliquable (le drag resize volait le clic).
                            let side_curtain_closed = is_side_curtain
                                && !curtain_dragging_now
                                && !(curtain_open || c.is_curtain_pinned)
                                && anim_t < 0.05;
                            // Le resize reste actif même si la poignée est masquée
                            // (Show resize handle = affichage du grip uniquement).
                            if !c.is_locked
                                && !bottom_curtain_closed
                                && !side_curtain_closed
                                && (c.is_curtain_mode || c.is_expanded)
                                && !animating
                            {
                                // Tous les curtains : bandes de 6 px comme les bords
                                // ResizeTop/Bottom/Left/Right du .NET.
                                // - Bas/haut : bord libre = haut (bas) pour la hauteur
                                //   ouverte ; gauche/droite pour la largeur (le bord
                                //   gauche déplace aussi X).
                                // - Gauche/droite : haut/bas pour la hauteur (longueur
                                //   de la bande/header) ; bord intérieur pour la
                                //   largeur ouverte (CurtainOpenWidth).
                                if c.is_curtain_mode {
                                    let side = overlay::curtain_side(&c.curtain_direction);
                                    let top_edge = Rect::from_min_size(Pos2::new(fx, fy), Vec2::new(fw, 6.0));
                                    let bottom_edge = Rect::from_min_size(Pos2::new(fx, fy + fh - 6.0), Vec2::new(fw, 6.0));
                                    let left_edge = Rect::from_min_size(Pos2::new(fx, fy), Vec2::new(6.0, fh));
                                    let right_edge = Rect::from_min_size(Pos2::new(fx + fw - 6.0, fy), Vec2::new(6.0, fh));
                                    if side == "bottom" || side == "top" {
                                        let (v_edge, v_sign) = if side == "bottom" {
                                            (top_edge, -1.0f32)
                                        } else {
                                            (bottom_edge, 1.0f32)
                                        };
                                        let rv = ui.interact(v_edge, Id::new(("resize_v", idx)), Sense::drag());
                                        if rv.hovered() || rv.dragged() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                                        }
                                        if rv.dragged() {
                                            size_delta.y += v_sign * rv.drag_delta().y;
                                        }
                                        let rl = ui.interact(left_edge, Id::new(("resize_l", idx)), Sense::drag());
                                        if rl.hovered() || rl.dragged() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                        }
                                        if rl.dragged() {
                                            let dx = rl.drag_delta().x;
                                            size_delta.x -= dx;
                                            size_x_shift += dx;
                                        }
                                        let rr = ui.interact(right_edge, Id::new(("resize_r", idx)), Sense::drag());
                                        if rr.hovered() || rr.dragged() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                        }
                                        if rr.dragged() {
                                            size_delta.x += rr.drag_delta().x;
                                        }
                                    } else {
                                        let rt = ui.interact(top_edge, Id::new(("resize_t", idx)), Sense::drag());
                                        if rt.hovered() || rt.dragged() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                                        }
                                        if rt.dragged() {
                                            size_delta.y -= rt.drag_delta().y;
                                        }
                                        let rb = ui.interact(bottom_edge, Id::new(("resize_b", idx)), Sense::drag());
                                        if rb.hovered() || rb.dragged() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                                        }
                                        if rb.dragged() {
                                            size_delta.y += rb.drag_delta().y;
                                        }
                                        let (h_edge, h_sign) = if side == "left" {
                                            (right_edge, 1.0f32)
                                        } else {
                                            (left_edge, -1.0f32)
                                        };
                                        let rh = ui.interact(h_edge, Id::new(("resize_h", idx)), Sense::drag());
                                        if rh.hovered() || rh.dragged() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                        }
                                        if rh.dragged() {
                                            size_delta.x += h_sign * rh.drag_delta().x;
                                        }
                                    }
                                } else {
                                    // Conteneur classique : bords de 6 px (gauche, droite,
                                    // haut, bas) comme les curtains + coin bas-droit, avec
                                    // surbrillance au survol pour rendre la zone visible.
                                    let left_edge = Rect::from_min_size(Pos2::new(fx, fy), Vec2::new(6.0, fh));
                                    let right_edge = Rect::from_min_size(Pos2::new(fx + fw - 6.0, fy), Vec2::new(6.0, fh));
                                    let top_edge = Rect::from_min_size(Pos2::new(fx, fy), Vec2::new(fw, 6.0));
                                    let bottom_edge = Rect::from_min_size(Pos2::new(fx, fy + fh - 6.0), Vec2::new(fw, 6.0));
                                    let corner = Rect::from_min_size(Pos2::new(fx + fw - 18.0, fy + fh - 18.0), Vec2::new(18.0, 18.0));
                                    if c.show_resize_handle && self.config.settings.show_desktop_resize_handle {
                                        let p = ui.painter().clone();
                                        p.line_segment([Pos2::new(corner.right() - 3.0, corner.bottom() - 10.0), Pos2::new(corner.right() - 10.0, corner.bottom() - 3.0)], Stroke::new(1.5, labels_c));
                                        p.line_segment([Pos2::new(corner.right() - 3.0, corner.bottom() - 16.0), Pos2::new(corner.right() - 16.0, corner.bottom() - 3.0)], Stroke::new(1.5, labels_c));
                                    }
                                    let mut edge_origin = |resp: &egui::Response, edge: ResizeEdge, cursor: egui::CursorIcon| {
                                        if resp.hovered() || resp.dragged() {
                                            ui.ctx().set_cursor_icon(cursor);
                                        }
                                        if resp.drag_started() {
                                            let p0 = ctx
                                                .input(|i| i.pointer.press_origin())
                                                .or_else(|| ctx.input(|i| i.pointer.latest_pos()))
                                                .unwrap_or(pointer);
                                            resize_origin_set = Some((idx, edge, c.x, c.y, c.width, c.height, p0));
                                        }
                                    };
                                    let rl = ui.interact(left_edge, Id::new(("resize_l", idx)), Sense::drag());
                                    edge_origin(&rl, ResizeEdge::Left, egui::CursorIcon::ResizeHorizontal);
                                    let rr = ui.interact(right_edge, Id::new(("resize_r", idx)), Sense::drag());
                                    edge_origin(&rr, ResizeEdge::Right, egui::CursorIcon::ResizeHorizontal);
                                    let rt = ui.interact(top_edge, Id::new(("resize_t", idx)), Sense::drag());
                                    edge_origin(&rt, ResizeEdge::Top, egui::CursorIcon::ResizeVertical);
                                    let rb = ui.interact(bottom_edge, Id::new(("resize_b", idx)), Sense::drag());
                                    edge_origin(&rb, ResizeEdge::Bottom, egui::CursorIcon::ResizeVertical);
                                    let r = ui.interact(corner, Id::new(("resize", idx)), Sense::drag());
                                    edge_origin(&r, ResizeEdge::Corner, egui::CursorIcon::ResizeNwSe);
                                    let dragged_resp = [&rl, &rr, &rt, &rb, &r].into_iter().find(|x| x.dragged());
                                    if let Some(resp) = dragged_resp {
                                        let ptr_now = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(pointer);
                                        if let Some((ri, edge, x0, y0, w0, h0, p0)) = resize_origin_set.or(self.resize_origin) {
                                            if ri == idx {
                                                let total = ptr_now - p0;
                                                let (mut tw, mut th) = (c.width, c.height);
                                                match edge {
                                                    ResizeEdge::Left => tw = w0 - total.x,
                                                    ResizeEdge::Right => tw = w0 + total.x,
                                                    ResizeEdge::Top => th = h0 - total.y,
                                                    ResizeEdge::Bottom => th = h0 + total.y,
                                                    ResizeEdge::Corner => {
                                                        tw = w0 + total.x;
                                                        th = h0 + total.y;
                                                    }
                                                }
                                                let nw = tw.clamp(160.0, sw.max(160.0));
                                                let nh = th.clamp(120.0, sh.max(120.0));
                                                if matches!(edge, ResizeEdge::Left | ResizeEdge::Right | ResizeEdge::Corner) {
                                                    size_delta.x = nw - c.width;
                                                }
                                                if matches!(edge, ResizeEdge::Top | ResizeEdge::Bottom | ResizeEdge::Corner) {
                                                    size_delta.y = nh - c.height;
                                                }
                                                if edge == ResizeEdge::Left {
                                                    size_x_shift = (x0 + w0 - nw) - c.x;
                                                }
                                                if edge == ResizeEdge::Top {
                                                    size_y_shift = (y0 + h0 - nh) - c.y;
                                                }
                                                let _ = resp;
                                            }
                                        }
                                    }
                                }
                            }
                            }
                        });
                });
            if locked_wiggle_req && self.fx.progress(&format!("lockfx:{}", idx), 0.48).is_none() {
                self.fx.trigger(format!("lockfx:{}", idx));
                ctx.request_repaint();
            }
            if let Some(o) = resize_origin_set {
                self.resize_origin = Some(o);
            }
            if select_container_click {
                self.overlay_sel_container = Some(idx);
                self.desktop_selected.clear();
                self.selected_item = None;
                self.container_selected.remove(&idx);
            }
            self.container_frame_rects.insert(idx, frame);
            if let Some(z) = content_zone_frame {
                self.container_content_rects.insert(idx, z);
            }
            if !item_rects_frame.is_empty() {
                self.container_item_rects.insert(idx, item_rects_frame);
            }
            if lock_pw != lock_pw_initial {
                self.lock_inputs.insert(c.id.clone(), lock_pw);
            }
            if click_strip_open {
                self.curtain_suppressed.remove(&c.id);
                self.open_curtains.insert(c.id.clone());
                ctx.request_repaint();
            }
            // Menu hamburger ouvert via bouton menu : hm_action RenameTitle est un marqueur, on ouvre le menu
            let open_hamburger = hamburger_clicked;
            if open_hamburger {
                self.menu_for = Some(idx);
                self.hamburger_menu_pos = Some(Pos2::new(fx + 8.0, fy + 38.0));
            }
            // Drag actif tant que le bouton est tenu, même si le curseur ne bouge
            // pas pendant une frame (avant, une frame sans mouvement était prise
            // pour un relâchement : collision + réinit de l'origine, et l'aimant
            // décalait le container du curseur à chaque reprise).
            let pointer_down = ctx.input(|i| i.pointer.primary_down());
            let continuing_drag = self.drag_origin.is_some() && pointer_down && was_dragging == Some(idx);
            if (pos_delta != Vec2::ZERO || continuing_drag || (c.is_curtain_mode && drag_active))
                && !c.is_locked
                && self.shortcut_drag.is_none()
            {
                if c.is_curtain_mode {
                    // Drag libre comme le .NET : on déplace la bande sur les deux axes,
                    // puis au relâchement (post-boucle) on ré-ancre au bord le plus proche.
                    let ptr_now = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(pointer);
                    let strip_w = if is_side_curtain {
                        overlay::CURTAIN_STRIP
                    } else {
                        c.width.max(200.0).min(sw)
                    };
                    let strip_h = if is_side_curtain {
                        c.height.max(150.0).min(sh)
                    } else {
                        c.collapsed_height.max(52.0).min(work_bottom)
                    };
                    if self.drag_origin.is_none() {
                        let start_ptr = ctx
                            .input(|i| i.pointer.press_origin())
                            .unwrap_or(ptr_now - pos_delta);
                        // Curtain bas/haut : la bande pendant le drag part de sa
                        // position ancrée en bas (même si le panneau était ouvert).
                        let oy = if is_side_curtain {
                            c.y
                        } else {
                            (work_bottom - strip_h).max(0.0)
                        };
                        self.drag_origin = Some((c.x, oy, start_ptr));
                    }
                    let (ox, oy, op) = self.drag_origin.unwrap();
                    self.config.containers[idx].x = (ox + (ptr_now.x - op.x)).clamp(0.0, (sw - strip_w).max(0.0));
                    self.config.containers[idx].y = (oy + (ptr_now.y - op.y)).clamp(0.0, (work_bottom - strip_h).max(0.0));
                    self.curtain_drag = Some(idx);
                    self.dragging = true;
                    self.drag_idx = Some(idx);
                    self.mark_dirty();
                    // Pas de snap/collision pour les curtains.
                } else {
                let w = self.config.containers[idx].width;
                let h = if self.config.containers[idx].is_expanded {
                    self.config.containers[idx].height
                } else {
                    self.config.containers[idx].collapsed_height.max(36.0)
                };
                // Position proposée recalculée depuis l'origine (position du container
                // + curseur au clic) : l'aimant ne décale jamais durablement le
                // container par rapport au curseur, dès qu'on tire il se décolle.
                let ptr_now = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(pointer);
                if self.drag_origin.is_none() {
                    let start_ptr = ptr_now - pos_delta;
                    self.drag_origin = Some((self.config.containers[idx].x, self.config.containers[idx].y, start_ptr));
                }
                let (ox, oy, op) = self.drag_origin.unwrap();
                let raw_x = ox + (ptr_now.x - op.x);
                let raw_y = oy + (ptr_now.y - op.y);
                let alt = ctx.input(|i| i.modifiers.alt);
                let mut nx = raw_x;
                let mut ny = raw_y;
                let mut guides = (None, None);
                if self.config.settings.snap_enabled && !alt {
                    let others: Vec<(f32, f32, f32, f32)> = self
                        .config
                        .containers
                        .iter()
                        .enumerate()
                        .filter(|(i, cc)| *i != idx && cc.is_visible && !cc.is_curtain_mode)
                        .map(|(_, cc)| {
                            let ch = if cc.is_expanded { cc.height } else { cc.collapsed_height.max(36.0) };
                            (cc.x, cc.y, cc.width, ch)
                        })
                        .collect();
                    let ppp_snap = ctx.pixels_per_point().max(0.01);
                    let mons_snap = crate::platform::dwm::monitors_with_primary();
                    let mons_local: Vec<(f32, f32, f32, f32)> = mons_snap
                        .iter()
                        .map(|(mx, my, mw, mh, _)| {
                            (
                                *mx as f32 / ppp_snap - self.desk_origin.0,
                                *my as f32 / ppp_snap - self.desk_origin.1,
                                *mw as f32 / ppp_snap,
                                *mh as f32 / ppp_snap,
                            )
                        })
                        .collect();
                    let (sx, sy, gx, gy) = overlay::snap_position_monitors(
                        raw_x,
                        raw_y,
                        w,
                        h,
                        &others,
                        sw,
                        sh,
                        &mons_local,
                        overlay::SNAP_THRESHOLD,
                    );
                    nx = sx;
                    ny = sy;
                    if (nx - raw_x).abs() > 0.5 || (ny - raw_y).abs() > 0.5 {
                        guides = (gx, gy);
                    }
                }
                self.config.containers[idx].x = nx;
                self.config.containers[idx].y = ny;
                self.dragging = true;
                self.drag_idx = Some(idx);
                self.snap_guides = if guides.0.is_some() || guides.1.is_some() { Some(guides) } else { None };
                self.sync_screen_profile(idx);
                self.mark_dirty();
                }
            }
            if (size_delta != Vec2::ZERO || size_x_shift != 0.0) && !c.is_locked {
                if self.config.containers[idx].is_curtain_mode {
                    let side = overlay::curtain_side(&self.config.containers[idx].curtain_direction);
                    if side == "bottom" || side == "top" {
                        // Curtain bas/haut : la hauteur visible = CurtainClosedHeight +
                        // CurtainOpenHeight (le champ `height` n'est pas utilisé par le
                        // rendu) ; largeur continue (pas de snap par frame : avec des
                        // deltas souris de 1-3 px, l'arrondi au pas d'icônes ramenait
                        // toujours la largeur à la même valeur).
                        let closed_h = self.config.containers[idx].collapsed_height.max(52.0).min(work_bottom);
                        let max_open = (work_bottom - closed_h).max(100.0);
                        let oh = self.config.containers[idx].curtain_open_height.max(100.0);
                        let noh = (oh + size_delta.y).clamp(100.0, max_open);
                        let nw = (self.config.containers[idx].width + size_delta.x).clamp(200.0, sw.max(200.0));
                        self.config.containers[idx].curtain_open_height = noh;
                        self.config.containers[idx].height = closed_h + noh;
                        self.config.containers[idx].width = nw;
                        if size_x_shift != 0.0 {
                            self.config.containers[idx].x = (self.config.containers[idx].x + size_x_shift)
                                .clamp(0.0, (sw - nw).max(0.0));
                        }
                    } else {
                        // Curtain latéral : `height` = longueur de la bande (bord
                        // haut/bas), `curtain_open_width` = largeur ouverte (bord
                        // intérieur), comme les setters Width/Height du .NET.
                        let nh = (self.config.containers[idx].height + size_delta.y).clamp(150.0, sh.max(150.0));
                        let max_open = (sw - overlay::CURTAIN_STRIP).max(100.0);
                        let ow = (self.config.containers[idx].curtain_open_width.max(100.0) + size_delta.x)
                            .clamp(100.0, max_open);
                        self.config.containers[idx].height = nh;
                        self.config.containers[idx].curtain_open_width = ow;
                        self.config.containers[idx].width = overlay::CURTAIN_STRIP + ow;
                    }
                } else {
                    // Resize aimanté sur les multiples de la cellule d'icônes.
                    // Conteneur classique : resize continu (comme les curtains),
                    // largeur min 160 / hauteur min 120, bords gauche/haut déplacent X/Y.
                    let nw = (self.config.containers[idx].width + size_delta.x).clamp(160.0, sw.max(160.0));
                    let nh = (self.config.containers[idx].height + size_delta.y).clamp(120.0, sh.max(120.0));
                    self.config.containers[idx].width = nw;
                    self.config.containers[idx].height = nh;
                    if size_x_shift != 0.0 {
                        self.config.containers[idx].x = (self.config.containers[idx].x + size_x_shift)
                            .clamp(0.0, (sw - nw).max(0.0));
                    }
                    if size_y_shift != 0.0 {
                        self.config.containers[idx].y = (self.config.containers[idx].y + size_y_shift)
                            .clamp(0.0, (sh - nh).max(0.0));
                    }
                }
                self.dragging = true;
                self.sync_screen_profile(idx);
                self.mark_dirty();
            }
            if search_toggle {
                if self.search_open.contains(&c.id) {
                    self.search_open.remove(&c.id);
                    self.search_activity.remove(&c.id);
                    self.config.containers[idx].filter_pattern.clear();
                    self.config.containers[idx].filter_enabled = false;
                    self.fx.trigger(format!("flt:{}", idx));
                    ctx.request_repaint();
                    self.mark_dirty();
                } else {
                    self.search_open.insert(c.id.clone());
                    self.search_activity.insert(c.id.clone(), Instant::now());
                    self.fx.trigger(format!("sfx:{}", c.id));
                    ctx.request_repaint();
                }
            }
            if search_touch {
                self.search_activity.insert(c.id.clone(), Instant::now());
            }
            if let Some(q) = search_change {
                self.config.containers[idx].filter_pattern = q.clone();
                self.config.containers[idx].filter_enabled = !q.is_empty();
                self.fx.trigger(format!("flt:{}", idx));
                ctx.request_repaint();
                self.mark_dirty();
            }
            if search_close {
                self.search_open.remove(&c.id);
                self.search_activity.remove(&c.id);
                self.config.containers[idx].filter_pattern.clear();
                self.config.containers[idx].filter_enabled = false;
                self.fx.trigger(format!("flt:{}", idx));
                ctx.request_repaint();
                self.mark_dirty();
            }
            if collapse_toggle {
                // ToggleCollapseCommand du .NET : curtain = épingler/désépingler,
                // AutoHide = désactiver, sinon = replier + activer AutoHide.
                let cid = c.id.clone();
                let cc = &mut self.config.containers[idx];
                if cc.is_curtain_mode {
                    cc.is_curtain_pinned = !cc.is_curtain_pinned;
                    if cc.is_curtain_pinned {
                        // Épinglé : reste ouvert.
                        self.curtain_suppressed.remove(&cid);
                        self.open_curtains.insert(cid.clone());
                    } else {
                        // Désépinglé au clic : on referme tout de suite et on
                        // empêche le survol de le rouvrir tant que la souris
                        // est encore sur le conteneur.
                        self.curtain_suppressed.insert(cid.clone());
                        self.open_curtains.remove(&cid);
                        ctx.request_repaint();
                    }
                } else if cc.is_expanded {
                    // Conteneur ouvert : le clic referme et le maintient replié
                    // tant que la souris reste dessus (sinon update_auto_hide le
                    // rouvrirait au survol).
                    cc.auto_hide = true;
                    cc.is_expanded = false;
                    self.auto_hide_leave.remove(&cid);
                    self.container_suppressed.insert(cid.clone());
                    ctx.request_repaint();
                } else {
                    // Replié : le clic rouvre et désactive l'AutoHide (reste ouvert).
                    cc.auto_hide = false;
                    cc.is_expanded = true;
                    self.auto_hide_leave.remove(&cid);
                    self.container_suppressed.remove(&cid);
                }
                self.mark_dirty();
            }
            if editing_this && !is_side_curtain && edit_commit.is_none() && !edit_cancel {
                self.editing_title = Some((idx, edit_buf.clone()));
            }
            if edit_start {
                self.start_title_edit(idx);
            }
            if edit_cancel {
                self.editing_title = None;
                self.edit_focus_pending = false;
            }
            if let Some(new_name) = edit_commit {
                let trimmed = new_name.trim();
                if !trimmed.is_empty() {
                    self.config.containers[idx].name = trimmed.to_string();
                }
                self.editing_title = None;
                self.edit_focus_pending = false;
                self.mark_dirty();
            }
            if relock_request {
                self.relock_container(idx);
            }
            if let Some(pw) = unlock_attempt {
                if crypto::verify_password(&pw, &c.password_hash) {
                    self.unlocked.insert(c.id.clone());
                    self.unlocked_at.insert(c.id.clone(), Instant::now());
                    self.unlocked_pw.insert(c.id.clone(), pw.clone());
                    self.lock_failed = None;
                    self.lock_inputs.remove(&c.id);
                    if let Some(enc) = c.encrypted_shortcuts.clone() {
                        if let Some(pt) = crypto::decrypt_string(&enc, &pw) {
                            let items = import_legacy::parse_shortcuts_json(&pt);
                            if !items.is_empty() {
                                self.config.containers[idx].shortcuts = items;
                            }
                            self.config.containers[idx].encrypted_shortcuts = None;
                        }
                    }
                    self.config.containers[idx].locked_path_hashes.clear();
                    self.mark_dirty();
                    let (dsw, dsh) = self.desk_size;
                    if dsw > 0.0 && dsh > 0.0 {
                        self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
                        self.refresh_desktop_icons(dsw, dsh);
                    }
                } else {
                    self.lock_failed = Some(c.id.clone());
                    self.fx.trigger(format!("pwfail:{}", c.id));
                    ctx.request_repaint();
                }
            }
            if let Some((act, di)) = item_action {
                if di < display_items.len() {
                    let item = display_items[di].clone();
                    match act {
                        ItemAction::Launch => {
                            self.fx.trigger(format!("lbx:{}:{}", idx, item.display_name()));
                            ctx.request_repaint();
                            shell::launch(&item.launch_path());
                        }
                        ItemAction::Admin => {
                            self.fx.trigger(format!("lbx:{}:{}", idx, item.display_name()));
                            ctx.request_repaint();
                            shell::launch_admin(&item.launch_path());
                        }
                        ItemAction::Folder => {
                            self.fx.trigger(format!("lbx:{}:{}", idx, item.display_name()));
                            ctx.request_repaint();
                            shell::open_containing_folder(&item.launch_path());
                        }
                        ItemAction::Select => {
                            let orig = if portal_mode { di } else { item_idx_in_original(&c, di) };
                            self.selected_item = Some((idx, orig));
                            let mut s = HashSet::new();
                            s.insert(orig);
                            self.container_selected.insert(idx, s);
                            self.desktop_selected.clear();
                            self.overlay_sel_container = None;
                        }
                        ItemAction::Remove => {
                            if !portal_mode {
                                let orig = item_idx_in_original(&c, di);
                                if orig < self.config.containers[idx].shortcuts.len() {
                                    self.delete_item_ghost(idx, orig);
                                    let removed = self.config.containers[idx].shortcuts.remove(orig);
                                    self.undo_delete = Some((idx, removed, orig));
                                    self.selected_item = None;
                                    self.container_selected.remove(&idx);
                                    self.mark_dirty();
                                }
                            }
                        }
                        ItemAction::Context => {
                            let orig = if portal_mode { None } else { Some(item_idx_in_original(&c, di)) };
                            self.menu_for = None;
                            self.ctx_menu_for = None;
                            self.widget_menu = None;
                            let use_native = !portal_mode
                                && self
                                    .config
                                    .containers
                                    .get(idx)
                                    .map(|cc| cc.use_shell_context_menu && !cc.is_svg_button_container)
                                    .unwrap_or(false);
                            if use_native {
                                self.item_menu = None;
                                let path = item.launch_path();
                                if !path.is_empty() {
                                    self.open_shell_menu(path, false, true);
                                }
                            } else {
                                self.item_menu = Some(ItemMenuState {
                                    container: idx,
                                    orig,
                                    item: item.clone(),
                                    pos: pointer,
                                });
                            }
                        }
                    }
                }
            }
            // Menu contextuel du container (clic droit) — style Kali, libellés .NET.
            if self.ctx_menu_for.map(|(i, _)| i) == Some(idx) {
                let mpos = self.ctx_menu_for.unwrap().1;
                let mut entries = vec![
                    menu::Entry::item("lock", "Lock"),
                    menu::Entry::item("autohide", "Auto-Hide"),
                    menu::Entry::check("curtain", "Curtain Mode", c.is_curtain_mode),
                    menu::Entry::sep(),
                ];
                if shell::clipboard_has_files() {
                    entries.push(
                        menu::Entry::item("paste", "Paste")
                            .with_icon("paste")
                            .with_hint("Ctrl+V"),
                    );
                    entries.push(menu::Entry::sep());
                }
                if !c.folder_portal_path.is_empty() {
                    entries.push(
                        menu::Entry::sub(
                            "New",
                            vec![
                                menu::Entry::item("newfolder", "Folder").with_icon("folder"),
                                menu::Entry::item("newtxt", "Text Document"),
                                menu::Entry::item("newzip", "Compressed Folder (.zip)"),
                            ],
                        )
                        .with_icon("folder"),
                    );
                    entries.push(menu::Entry::sep());
                }
                entries.extend([
                    menu::Entry::item("edit", "Edit Properties"),
                    menu::Entry::item("duplicate", "Duplicate"),
                    menu::Entry::item("duplicate_clean", "Duplicate without shortcuts"),
                    menu::Entry::item("delete", "Delete Container"),
                ]);
                let (rect, clicked) = menu::show(ctx, Id::new(("ctxmenu", idx)), mpos, &entries, 218.0);
                self.menu_rect = Some(rect);
                if let Some(id) = clicked {
                    self.ctx_menu_for = None;
                    if id == "paste" {
                        self.paste_clipboard_into_container(idx, None);
                    } else {
                        menu_action = Some(match id.as_str() {
                            "lock" => ContainerMenuAction::ToggleLock,
                            "autohide" => ContainerMenuAction::ToggleAutoHide,
                            "curtain" => ContainerMenuAction::ToggleCurtain,
                            "edit" => ContainerMenuAction::EditProperties,
                            "duplicate" => ContainerMenuAction::Duplicate,
                            "duplicate_clean" => ContainerMenuAction::DuplicateWithoutShortcuts,
                            "newfolder" => ContainerMenuAction::NewFolder,
                            "newtxt" => ContainerMenuAction::NewTxt,
                            "newzip" => ContainerMenuAction::NewZip,
                            _ => ContainerMenuAction::Delete,
                        });
                    }
                }
            }
            if let Some(p) = ctx_menu_open {
                if item_action.map(|(a, _)| a) != Some(ItemAction::Context) {
                    self.ctx_menu_for = Some((idx, p));
                    self.menu_for = None;
                    self.item_menu = None;
                }
            }
            // Menu hamburger — structure et libellés exacts du .NET.
            if self.menu_for == Some(idx) {
                let filter = |val: &str, label: &str| {
                    menu::Entry::check(&format!("filter:{}", val), label, c.filter_type == val)
                };
                let entries = vec![
                    menu::Entry::item("create", "Create shortcut"),
                    menu::Entry::sep(),
                    menu::Entry::sub("Display", vec![
                        menu::Entry::sub("Filter", vec![
                            filter("All", "All"),
                            filter("Applications", "Programs"),
                            filter("Documents", "Documents"),
                            filter("Folders", "Folders"),
                        ]),
                        menu::Entry::sep(),
                        menu::Entry::check("counter", "Show counters", c.show_counter),
                        menu::Entry::sep(),
                        menu::Entry::sub("View mode", vec![
                            menu::Entry::check(
                                "view:Icons",
                                "Icons",
                                c.view_mode != "Details" && c.view_mode != "DetailsDate",
                            ),
                            menu::Entry::check("view:Details", "Details", c.view_mode == "Details"),
                            menu::Entry::check(
                                "view:DetailsDate",
                                "Details + Date",
                                c.view_mode == "DetailsDate",
                            ),
                        ]),
                        menu::Entry::sep(),
                        menu::Entry::sub("Icon size", vec![
                            menu::Entry::item("size:24", "Small (24)"),
                            menu::Entry::item("size:36", "Medium (36)"),
                            menu::Entry::item("size:48", "Large (48)"),
                            menu::Entry::item("size:64", "X-Large (64)"),
                        ]),
                    ]).with_icon("🎨"),
                    menu::Entry::sub("Options", vec![
                        menu::Entry::check("autohide", "Auto-hide", c.auto_hide),
                        menu::Entry::check("lock", "Lock", c.is_locked),
                        menu::Entry::check("svg", "SVG Button Mode", c.is_svg_button_container),
                        menu::Entry::sep(),
                        menu::Entry::check("rounded", "Rounded corners", c.rounded_corners),
                        menu::Entry::check("titlehover", "Title bar highlight", c.title_hover_effect),
                        menu::Entry::check("border", "Border", c.show_border),
                        menu::Entry::sep(),
                        menu::Entry::sub("Animation speed", vec![
                            menu::Entry::item("anim:200", "Fast (200ms)"),
                            menu::Entry::item("anim:400", "Normal (400ms)"),
                            menu::Entry::item("anim:600", "Slow (600ms)"),
                        ]),
                    ]).with_icon("⚙"),
                    menu::Entry::sep(),
                    menu::Entry::sub("Actions", vec![
                        menu::Entry::item("sort", "Sort all"),
                        menu::Entry::item("refresh", "Refresh"),
                        menu::Entry::item("rename", "Rename"),
                    ]).with_icon("⚡"),
                    menu::Entry::sub("Configuration", vec![
                        menu::Entry::item("settings", "Settings"),
                        menu::Entry::item("rules", "Sort rules"),
                        menu::Entry::sep(),
                        menu::Entry::item("setdefault", "Set as default"),
                    ]).with_icon("🔧"),
                    menu::Entry::sep(),
                    menu::Entry::item("delete", "Delete"),
                ];
                let menu_pos = self
                    .hamburger_menu_pos
                    .unwrap_or_else(|| Pos2::new(fx + 8.0, fy + 38.0));
                let (rect, clicked) = menu::show(
                    ctx,
                    Id::new(("hamburgermenu", idx)),
                    menu_pos,
                    &entries,
                    218.0,
                );
                self.menu_rect = Some(rect);
                if let Some(id) = clicked {
                    hm_action = Some(match id.as_str() {
                        "create" => HamburgerAction::CreateShortcut,
                        "counter" => HamburgerAction::ToggleCounter,
                        "autohide" => HamburgerAction::ToggleAutoHide,
                        "lock" => HamburgerAction::ToggleLock,
                        "svg" => HamburgerAction::ToggleSvg,
                        "rounded" => HamburgerAction::ToggleRounded,
                        "titlehover" => HamburgerAction::ToggleTitleHover,
                        "border" => HamburgerAction::ToggleBorder,
                        "sort" => HamburgerAction::SortNow,
                        "refresh" => HamburgerAction::RefreshIcons,
                        "rename" => HamburgerAction::RenameTitle,
                        "settings" | "rules" => HamburgerAction::EditProperties,
                        "setdefault" => HamburgerAction::SetAsDefault,
                        "delete" => HamburgerAction::Delete,
                        other => {
                            if let Some(v) = other.strip_prefix("filter:") {
                                HamburgerAction::SetFilter(v.to_string())
                            } else if let Some(v) = other.strip_prefix("view:") {
                                HamburgerAction::SetView(v.to_string())
                            } else if let Some(v) = other.strip_prefix("size:") {
                                HamburgerAction::SetIconSize(v.parse().unwrap_or(36.0))
                            } else if let Some(v) = other.strip_prefix("anim:") {
                                HamburgerAction::SetAnimSpeed(v.parse().unwrap_or(400.0))
                            } else {
                                HamburgerAction::CreateShortcut
                            }
                        }
                    });
                    self.menu_for = None;
                    self.hamburger_menu_pos = None;
                }
            }
            if let Some(ma) = menu_action {
                if self.apply_container_menu_action(idx, ma) {
                    break;
                }
            }
            if let Some(act) = hm_action {
                if act != HamburgerAction::RenameTitle {
                    match act {
                        HamburgerAction::CreateShortcut => {
                            self.selected_container = Some(idx);
                            self.selected_gadget = None;
                            self.dash_page = DashPage::Containers;
                            self.dashboard_open = true;
                self.dashboard_focus = 3;
                        }
                        HamburgerAction::SetFilter(v) => { self.config.containers[idx].filter_type = v; }
                        HamburgerAction::ToggleCounter => { self.config.containers[idx].show_counter = !self.config.containers[idx].show_counter; }
                        HamburgerAction::SetView(v) => { self.config.containers[idx].view_mode = v; }
                        HamburgerAction::SetIconSize(v) => { self.config.containers[idx].shortcut_icon_size = v; }
                        HamburgerAction::ToggleAutoHide => { self.config.containers[idx].auto_hide = !self.config.containers[idx].auto_hide; }
                        HamburgerAction::ToggleLock => { self.config.containers[idx].is_locked = !self.config.containers[idx].is_locked; }
                        HamburgerAction::ToggleSvg => { self.config.containers[idx].is_svg_button_container = !self.config.containers[idx].is_svg_button_container; }
                        HamburgerAction::ToggleRounded => { self.config.containers[idx].rounded_corners = !self.config.containers[idx].rounded_corners; }
                        HamburgerAction::ToggleTitleHover => { self.config.containers[idx].title_hover_effect = !self.config.containers[idx].title_hover_effect; }
                        HamburgerAction::ToggleBorder => { self.config.containers[idx].show_border = !self.config.containers[idx].show_border; }
                        HamburgerAction::SetAnimSpeed(v) => { self.config.containers[idx].animation_speed_ms = v; }
                        HamburgerAction::SortNow => {
                            self.config.containers[idx].shortcuts.sort_by(|a, b| {
                                a.category().cmp(b.category()).then_with(|| a.display_name().to_lowercase().cmp(&b.display_name().to_lowercase()))
                            });
                        }
                        HamburgerAction::RefreshIcons => { self.icons = IconCache::default(); }
                        HamburgerAction::RenameTitle => {}
                        HamburgerAction::EditProperties => {
                            self.selected_container = Some(idx);
                            self.selected_gadget = None;
                            self.dash_page = DashPage::Containers;
                            self.dashboard_open = true;
                self.dashboard_focus = 3;
                        }
                        HamburgerAction::SetAsDefault => {
                            let c = self.config.containers[idx].clone();
                            self.config.set_default_for_container(&c);
                        }
                        HamburgerAction::Delete => {
                            if let Some(r) = self.container_ghost_rect(idx) {
                                self.spawn_delete_ghost(r);
                            }
                            let removed_id = self.config.containers[idx].id.clone();
                            self.config.containers.remove(idx);
                            self.container_selected.clear();
                            self.container_rect_sel = None;
                            self.shortcut_drag = None;
                            if self.open_android.as_deref() == Some(removed_id.as_str()) {
                                self.open_android = None;
                                self.android_closing = false;
                                self.android_rename = None;
                            }
                            self.overlay_sel_container = None;
                            self.mark_dirty();
                            break;
                        }
                    }
                    self.mark_dirty();
                } else {
                    self.start_title_edit(idx);
                }
            }
            if self.prof_enabled {
                prof_cont_items.push((c.name.clone(), prof_t_one.elapsed().as_secs_f64() * 1000.0));
            }
        }
        let prof_cont_ms = prof_t_cont.elapsed().as_secs_f64() * 1000.0;
        // Renommage en place d'un curtain lateral (colle au bord de l'ecran) :
        // la bande de 34 px est trop etroite pour le champ, on l'affiche a cote.
        if let Some((ei, mut buf)) = self.editing_title.clone() {
            if let Some(cc) = self.config.containers.get(ei).cloned() {
                if cc.is_curtain_mode && cc.is_visible {
                    let side = overlay::curtain_side(&cc.curtain_direction);
                    if side == "left" || side == "right" {
                        let (rx, ry, rw, _rh) = overlay::container_rect(&cc, true, sw, sh, work_bottom);
                        let edit_w = 200.0f32;
                        let edit_h = 26.0f32;
                        let raw_pos = if side == "left" {
                            Pos2::new(rx + overlay::CURTAIN_STRIP + 6.0, ry + 8.0)
                        } else {
                            Pos2::new(rx + rw - overlay::CURTAIN_STRIP - edit_w - 6.0, ry + 8.0)
                        };
                        let edit_pos = Pos2::new(
                            raw_pos.x.clamp(0.0, (sw - edit_w).max(0.0)),
                            raw_pos.y.clamp(0.0, (sh - edit_h).max(0.0)),
                        );
                        let mut commit = false;
                        let mut cancel = false;
                        let select_all = self.edit_focus_pending;
                        self.edit_focus_pending = false;
                        let edit_id = Id::new(("curtain_title_edit_field", ei));
                        egui::Area::new(Id::new(("curtain_title_edit", ei)))
                            .fixed_pos(edit_pos)
                            .constrain(false)
                            .order(egui::Order::Foreground)
                            .show(ctx, |ui| {
                                let er = Rect::from_min_size(edit_pos, Vec2::new(edit_w, edit_h));
                                let out = ui.put(
                                    er,
                                    egui::TextEdit::singleline(&mut buf)
                                        .id(edit_id)
                                        .font(semibold(11.0))
                                        .text_color(Color32::WHITE)
                                        .margin(egui::Margin::symmetric(4, 2)),
                                );
                                if select_all || (!out.has_focus() && !out.lost_focus() && !cancel && !commit) {
                                    out.request_focus();
                                    if select_all {
                                        let n = buf.chars().count();
                                        let mut st = egui::text_edit::TextEditState::load(ui.ctx(), edit_id)
                                            .unwrap_or_default();
                                        st.cursor.set_char_range(Some(
                                            egui::text::CCursorRange::two(
                                                egui::text::CCursor::new(0),
                                                egui::text::CCursor::new(n),
                                            ),
                                        ));
                                        st.store(ui.ctx(), edit_id);
                                    }
                                }
                                let ctx_changed = textedit::context_menu(ui, &out, &mut buf, false);
                                let (enter, esc) = ui.input(|i| {
                                    (
                                        i.key_pressed(egui::Key::Enter),
                                        i.key_pressed(egui::Key::Escape),
                                    )
                                });
                                if esc {
                                    cancel = true;
                                } else if enter || (out.lost_focus() && !ctx_changed) {
                                    commit = true;
                                }
                            });
                        if cancel {
                            self.editing_title = None;
                        } else if commit {
                            let trimmed = buf.trim();
                            if !trimmed.is_empty() {
                                self.config.containers[ei].name = trimmed.to_string();
                            }
                            self.editing_title = None;
                            self.mark_dirty();
                        } else {
                            self.editing_title = Some((ei, buf));
                        }
                    }
                }
            }
        }
        let prof_t_postcont = Instant::now();
        // Relâchement d'un drag : clamp + anti-collision une seule fois (comme le
        // .NET : ResolveCollisions au MouseUp), puis sauvegarde.
        if let (Some(idx), None) = (was_dragging, self.drag_idx) {
            if idx < self.config.containers.len() {
                let c = self.config.containers[idx].clone();
                if c.is_curtain_mode {
                    // Relâchement d'un curtain : Alt = sortir du mode curtain sur place,
                    // sinon ré-ancrage au bord le plus proche (gauche/droite/bas) comme
                    // DockCurtainToScreenEdge du .NET.
                    let alt = ctx.input(|i| i.modifiers.alt);
                    if alt {
                        self.config.containers[idx].is_curtain_mode = false;
                        self.config.containers[idx].is_curtain_pinned = false;
                        let cc = &mut self.config.containers[idx];
                        cc.x = cc.x.clamp(40.0 - cc.width, (sw - 40.0).max(40.0 - cc.width));
                        cc.y = cc.y.clamp(40.0 - cc.height, (sh - 40.0).max(40.0 - cc.height));
                        self.open_curtains.remove(&c.id);
                    } else {
                        let side = overlay::curtain_side(&c.curtain_direction);
                        let (cx, cy) = if c.is_curtain_mode && self.curtain_drag.is_some() {
                            // Position libre du drag : bande 48 px pour les côtés,
                            // bande basse (CurtainClosedHeight) pour bas/haut.
                            if side == "left" || side == "right" {
                                (
                                    c.x + overlay::CURTAIN_STRIP * 0.5,
                                    c.y + c.height.max(150.0).min(sh) * 0.5,
                                )
                            } else {
                                (
                                    c.x + c.width.max(200.0).min(sw) * 0.5,
                                    c.y + c.collapsed_height.max(52.0).min(work_bottom) * 0.5,
                                )
                            }
                        } else {
                            let r = overlay::container_rect(&c, true, sw, sh, work_bottom);
                            (r.0 + r.2 * 0.5, r.1 + r.3 * 0.5)
                        };
                        let d_left = cx.abs();
                        let d_right = (sw - cx).abs();
                        let d_bottom = (work_bottom - cy).abs();
                        let mut best = "bottom";
                        let mut min_d = d_bottom;
                        if d_left < min_d {
                            min_d = d_left;
                            best = "left";
                        }
                        if d_right < min_d {
                            best = "right";
                        }
                        let dir = match best {
                            "left" => "LeftToRight",
                            "right" => "RightToLeft",
                            _ => "BottomToTop",
                        };
                        let cc = &mut self.config.containers[idx];
                        cc.curtain_direction = dir.to_string();
                        match best {
                            "left" => {
                                cc.x = 0.0;
                                let h = cc.height.max(150.0).min(sh);
                                cc.y = cc.y.clamp(0.0, (work_bottom - h).max(0.0));
                            }
                            "right" => {
                                cc.x = (sw - overlay::CURTAIN_STRIP).max(0.0);
                                let h = cc.height.max(150.0).min(sh);
                                cc.y = cc.y.clamp(0.0, (work_bottom - h).max(0.0));
                            }
                            _ => {
                                cc.width = cc.width.max(200.0).min(sw);
                                if cc.curtain_open_height < 100.0 {
                                    cc.curtain_open_height = 300.0;
                                }
                                cc.x = cc.x.clamp(0.0, (sw - cc.width).max(0.0));
                                let ch = cc.collapsed_height.max(52.0).min(work_bottom);
                                cc.y = (work_bottom - ch).max(0.0);
                            }
                        }
                        let c2 = self.config.containers[idx].clone();
                        let open_r = overlay::container_rect(&c2, true, sw, sh, work_bottom);
                        let ptr = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(Pos2::ZERO);
                        if overlay::point_in_rect(ptr.x, ptr.y, open_r) {
                            self.open_curtains.insert(c2.id.clone());
                        } else if !c2.is_curtain_pinned {
                            self.open_curtains.remove(&c2.id);
                        }
                        self.sync_screen_profile(idx);
                    }
                    self.mark_dirty();
                } else if !c.is_locked {
                    let others: Vec<(f32, f32, f32, f32)> = self
                        .config
                        .containers
                        .iter()
                        .enumerate()
                        .filter(|(i, cc)| *i != idx && cc.is_visible && !cc.is_curtain_mode)
                        .map(|(_, cc)| {
                            let ch = if cc.is_expanded { cc.height } else { cc.collapsed_height.max(36.0) };
                            (cc.x, cc.y, cc.width, ch)
                        })
                        .collect();
                    let margin = 40.0f32;
                    let ch = if c.is_expanded { c.height } else { c.collapsed_height.max(36.0) };
                    let sx = c.x.clamp(margin - c.width, (sw - margin).max(margin - c.width));
                    let sy = c.y.clamp(margin - ch, (sh - margin).max(margin - ch));
                    let (cx, cy) = overlay::resolve_collision(sx, sy, c.width, ch, &others, 0.0);
                    self.config.containers[idx].x = cx.clamp(margin - c.width, (sw - margin).max(margin - c.width));
                    self.config.containers[idx].y = cy.clamp(margin - ch, (sh - margin).max(margin - ch));
                    self.sync_screen_profile(idx);
                    self.mark_dirty();
                }
            }
            self.snap_guides = None;
            self.drag_origin = None;
            self.resize_origin = None;
            self.curtain_drag = None;
        }
        self.drag_last = self.drag_idx;
        // Guides d'aimantation (snap) pendant le drag d'un container.
        if let Some((gx, gy)) = self.snap_guides {
            let p = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                Id::new("snap_guides"),
            ));
            let col = Color32::from_rgba_unmultiplied(59, 130, 246, 180);
            if let Some(x) = gx {
                p.line_segment([Pos2::new(x, 0.0), Pos2::new(x, sh)], Stroke::new(1.0, col));
            }
            if let Some(y) = gy {
                p.line_segment([Pos2::new(0.0, y), Pos2::new(sw, y)], Stroke::new(1.0, col));
            }
        }
        // Panneau Android : progression d'ouverture/fermeture (0..1) pilotée par
        // android_animation_duration_ms ; le panneau reste monté pendant le repli
        // et n'est démonté qu'une fois la fermeture terminée.
        if let Some(android_id) = self.open_android.clone() {
            if let Some(c) = self.config.containers.iter().find(|c| c.id == android_id) {
                let target_open = !self.android_closing;
                let (t, animating) = self.android_anim.update(
                    target_open,
                    Instant::now(),
                    c.android_animation_duration_ms,
                );
                if animating {
                    any_anim = true;
                    ctx.request_repaint();
                }
                if self.android_closing && !animating && t <= 0.001 {
                    self.open_android = None;
                    self.android_closing = false;
                    self.android_rename = None;
                }
            } else {
                self.open_android = None;
                self.android_closing = false;
                self.android_rename = None;
            }
        }
        // Panneau Android ouvert (masque avec les conteneurs si bureau masque)
        if let Some(android_id) = self.open_android.clone() {
            if self.config.settings.desktop_overlay_hidden {
                self.open_android = None;
                self.android_closing = false;
                self.android_rename = None;
            } else if let Some(pos) = self.config.containers.iter().position(|c| c.id == android_id) {
                self.draw_android_panel(ctx, pos, sw, sh);
            } else {
                self.open_android = None;
                self.android_closing = false;
                self.android_rename = None;
            }
        }
        // Sélection rectangle + drag des raccourcis (conteneurs classiques et
        // panneau Android) : traité après le rendu pour connaître les rectangles
        // exacts des cellules cette frame.
        self.shortcut_pointer(ctx, pointer, sw, sh);
        self.paint_shortcut_interactions(ctx, sw, sh);
        let prof_postcont_ms = prof_t_postcont.elapsed().as_secs_f64() * 1000.0;
        let prof_t_gad = Instant::now();
        // ---------- Gadgets (wrapper fidèle à PluginGadgetWrapper.xaml) ----------
        let widgets_hidden = self.config.settings.desktop_overlay_hidden
            && self.config.settings.desktop_hide_widgets;
        let n_gadgets = self.config.gadgets.len();
        let mut delete_gadget: Option<usize> = None;
        for gi in 0..n_gadgets {
            if widgets_hidden {
                continue;
            }
            let g = self.config.gadgets[gi].clone();
            let is_postit = g.kind == GadgetKind::PostIt;
            // Post-it : le .NET stocke le texte dans XamlText (FlowDocument). Sans
            // migration, text=None -> cadre vide de 0px de haut qui restait colle au
            // bord de l'ecran (le fameux "tiret jaune").
            let mut postit_text = if is_postit {
                Some(postit_plain_text(&g.custom))
            } else {
                g.custom.get("text").and_then(|v| v.as_str()).map(|s| s.to_string())
            };
            let mut postit_font = g.custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(16.0) as f32;
            let mut postit_sizes: Vec<f32> = g
                .custom
                .get("char_sizes")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect())
                .unwrap_or_default();
            let mut postit_bg = g
                .custom
                .get("bg_color")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("#FFE39C")
                .to_string();
            let mut postit_fg = g
                .custom
                .get("text_color")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("#000000")
                .to_string();
            let mut postit_menu_local: Option<u8> = match self.postit_menu {
                Some((i, k)) if i == gi => Some(k),
                _ => None,
            };
            let editing_this = self
                .editing_widget_title
                .as_ref()
                .filter(|(i, _)| *i == gi)
                .map(|(_, s)| s.clone());
            let mut title_buf = editing_this.clone().unwrap_or_else(|| g.title.clone());
            let mg = |k: &str| g.custom.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let (ml, mt, mr, mb) = (
                mg("margin_left").clamp(0.0, 60.0),
                mg("margin_top").clamp(0.0, 60.0),
                mg("margin_right").clamp(0.0, 60.0),
                mg("margin_bottom").clamp(0.0, 60.0),
            );
            let (pl, pt, pr, pb) = (
                mg("padding_left").clamp(0.0, 120.0),
                mg("padding_top").clamp(0.0, 120.0),
                mg("padding_right").clamp(0.0, 120.0),
                mg("padding_bottom").clamp(0.0, 120.0),
            );
            let media_clone = self.media.clone();
            let media_cmd = self.media_cmd.clone();
            let thumb_clone = self.media_tex.clone();
            // Apparence propre au widget bureau (custom) ; la barre de tâches
            // garde ses propres réglages (settings.nowplaying_*). Tant qu'une
            // option n'est pas modifiée sur le widget, elle reprend celle de
            // la barre (comportement existant conservé).
            let np_app = nowplaying::NpAppearance::resolve(&g.custom, &self.config.settings);
            let np_layout = np_app.layout.clone();
            let (np_style, np_bg_c, np_fg_c, np_accent_c, np_buttons_c) = nowplaying::resolve_style(
                &np_app.style,
                np_app.neutral_colors,
                np_app.dark_mode,
                &np_app.bg_color,
                &np_app.text_color,
                &np_app.accent_color,
                &np_app.buttons_color,
            );
            let np_radius = g
                .custom
                .get("radius")
                .or_else(|| g.custom.get("corner_radius"))
                .and_then(|v| v.as_f64())
                .map(|v| v as f32)
                .unwrap_or(-1.0);
            // Propriétés du widget (Dashboard > Personnalisation du Widget) :
            // fond, opacité du fond et bordure doivent aussi piloter la carte
            // Now Playing, pas seulement le wrapper générique masqué par elle.
            let np_custom_bg = g
                .custom
                .get("bg_color")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|h| theme::parse_color(h, 1.0));
            let np_border_set = g.custom.get("border_width").is_some()
                || g
                    .custom
                    .get("border_color")
                    .and_then(|v| v.as_str())
                    .is_some_and(|s| !s.is_empty());
            let np_border_w = g
                .custom
                .get("border_width")
                .and_then(|v| v.as_f64())
                .map(|v| v as f32)
                .unwrap_or(1.0);
            let np_border_c = g
                .custom
                .get("border_color")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|h| theme::parse_color(h, 1.0))
                .unwrap_or_else(|| Color32::from_white_alpha(90));
            let np_minimal = np_style == nowplaying::NpStyle::Minimal;
            let np_opts = np_app.apply_to_options(nowplaying::NpOptions {
                buttons: np_buttons_c,
                style: np_style,
                corner_radius: np_radius,
                opacity: (g.opacity.clamp(0.0, 100.0) / 100.0) * global_alpha.clamp(0.0, 1.0),
                bg_override: if np_minimal { None } else { np_custom_bg },
                border_override: if np_minimal || !np_border_set {
                    None
                } else {
                    Some((np_border_c, np_border_w))
                },
                palette: self.media.palette,
                ..Default::default()
            });
            let fb_cfg = football_g::config_from_custom(
                &g.custom,
                &self.config.settings.football_card_style,
                self.config.settings.football_show_crests,
                self.config.settings.football_refresh_minutes,
            );
            let radio_cmd = self.radio_cmd.clone();
            let radio_opts = radio_g::RadioOptions {
                accent_hex: self.config.settings.radio_accent_color.clone(),
                card_opacity: g
                    .custom
                    .get("card_opacity")
                    .or_else(|| g.custom.get("CardOpacity"))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1.0) as f32,
            };
            let foot_cmd = self.foot_cmd.clone();
            let sysmon_ref = &self.sysmon;
            self.football.cfg = fb_cfg.clone();
            let radio_ref = &mut self.radio;
            let foot_ref = &mut self.football;
            let crest_ref = &mut self.crest_cache;
            let mut bar_local = self.config.settings.now_playing_bar;
            // Opacité globale : opacité du gadget × opacité globale overlay.
            let g_op = (g.opacity.clamp(0.0, 100.0) / 100.0) * global_alpha;
            let g_alpha = g_op.clamp(0.0, 1.0);
            let radius_g = g
                .custom
                .get("radius")
                .or_else(|| g.custom.get("corner_radius"))
                .and_then(|v| v.as_f64())
                .unwrap_or(8.0)
                .clamp(0.0, 64.0) as u8;
            let default_bg = Color32::from_rgba_unmultiplied(0, 0, 0, (255.0 * 0.15 * g_op) as u8);
            let bg_fill = if !is_postit {
                if let Some(hex) = g.custom.get("bg_color").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
                    theme::parse_color(hex, g_alpha)
                } else {
                    default_bg
                }
            } else {
                default_bg
            };
            let border_w = g.custom.get("border_width").and_then(|v| v.as_f64()).unwrap_or(1.5) as f32;
            let border_c = g
                .custom
                .get("border_color")
                .and_then(|v| v.as_str())
                .map(|h| theme::parse_color(h, g_alpha))
                .unwrap_or_else(|| theme::parse_color("#35FFFFFF", g_alpha));
            let hide_header = g.custom.get("hide_header").and_then(|v| v.as_bool()).unwrap_or(false);
            let title_color_g = g
                .custom
                .get("title_color")
                .and_then(|v| v.as_str())
                .map(|h| theme::parse_color(h, 1.0))
                .unwrap_or_else(|| Color32::from_rgb(0x7D, 0xD3, 0xFC));
            let rect = Rect::from_min_size(
                Pos2::new(g.x + ml, g.y + mt),
                Vec2::new((g.width - ml - mr).max(120.0), (g.height - mt - mb).max(80.0)),
            );
            let mut pos_delta = Vec2::ZERO;
            let mut size_delta = Vec2::ZERO;
            let mut widget_ctx: Option<Pos2> = None;
            let mut delete_clicked = false;
            let mut rename_start = false;
            let mut rename_commit: Option<String> = None;
            let mut rename_cancel = false;
            let mut postit_changed = false;
            egui::Area::new(Id::new(("gadget", gi)))
                .fixed_pos(rect.min)
                // Sinon egui ramene le gadget (ex: Post-it sur le 2e ecran) dans le
                // viewport et le dessine au bord droit de l'ecran principal.
                .constrain(false)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    // click_and_drag sur tout le wrapper : clic droit = menu contextuel.
                    let body = ui.interact(rect, Id::new(("gdrag", gi)), Sense::click_and_drag());
                    if body.clicked_by(egui::PointerButton::Secondary) {
                        widget_ctx = body.interact_pointer_pos();
                    }
                    // Header masqué : tout le corps du widget sert de zone de drag.
                    if hide_header {
                        if body.dragged() && !g.locked {
                            pos_delta += body.drag_delta();
                        }
                        if body.hovered() && !g.locked {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::AllScroll);
                        }
                    }
                    let p = ui.painter().clone();
                    // Now Playing peint sa propre carte (fond, opacité, bordure,
                    // rayon) pour les styles Glass/Mica/Transparent : ne pas
                    // dessiner le wrapper générique carré derrière les coins.
                    if !(g.kind == GadgetKind::NowPlaying && np_opts.style != nowplaying::NpStyle::Minimal) {
                        p.rect(
                            rect,
                            CornerRadius::same(radius_g),
                            bg_fill,
                            Stroke::new(border_w.max(0.0), border_c),
                            egui::StrokeKind::Inside,
                        );
                    }
                    let mut header_h = 0.0f32;
                    if !hide_header {
                        header_h = 28.0;
                        let hdr = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 28.0));
                        let top_r = CornerRadius { nw: radius_g, ne: radius_g, sw: 0, se: 0 };
                        p.rect_filled(hdr, top_r, theme::parse_color("#25101520", g_alpha));
                        p.line_segment(
                            [Pos2::new(hdr.left() + 1.0, hdr.bottom() - 0.5), Pos2::new(hdr.right() - 1.0, hdr.bottom() - 0.5)],
                            Stroke::new(1.0, theme::parse_color("#20FFFFFF", g_alpha)),
                        );
                        // Drag uniquement via le header, hors zone du bouton ✕ (30 px).
                        let hdrag = Rect::from_min_max(
                            rect.min,
                            Pos2::new((rect.right() - 30.0).max(rect.left()), rect.top() + 28.0),
                        );
                        let head = ui.interact(hdrag, Id::new(("ghead", gi)), Sense::click_and_drag());
                        if head.dragged() && !g.locked {
                            pos_delta += head.drag_delta();
                        }
                        if head.clicked_by(egui::PointerButton::Secondary) {
                            widget_ctx = head.interact_pointer_pos();
                        }
                        if head.hovered() && !g.locked {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::AllScroll);
                        }
                        let title_area = Rect::from_min_max(
                            Pos2::new(rect.left() + 8.0, rect.top()),
                            Pos2::new((rect.right() - 30.0).max(rect.left() + 8.0), rect.top() + 28.0),
                        );
                        if editing_this.is_some() {
                            let er = Rect::from_min_size(
                                Pos2::new(rect.left() + 6.0, rect.top() + 4.0),
                                Vec2::new((rect.width() - 6.0 - 30.0 - 4.0).max(20.0), 20.0),
                            );
                            let mut out = ui.scope(|ui| {
                                ui.visuals_mut().extreme_bg_color = Color32::from_rgba_unmultiplied(0, 0, 0, 0x20);
                                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x50));
                                ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x50));
                                ui.visuals_mut().widgets.active.bg_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x50));
                                ui.put(
                                    er,
                                    egui::TextEdit::singleline(&mut title_buf)
                                        .font(semibold(11.0))
                                        .text_color(Color32::WHITE)
                                        .margin(egui::Margin::symmetric(4, 1)),
                                )
                            })
                            .inner;
                            let ctx_changed = textedit::context_menu(ui, &out, &mut title_buf, false);
                            if ctx_changed {
                                out.mark_changed();
                            }
                            if !out.has_focus() && !out.lost_focus() {
                                out.request_focus();
                            }
                            let esc = ui.ctx().input(|i| i.key_pressed(egui::Key::Escape));
                            if esc {
                                rename_cancel = true;
                            } else if out.lost_focus() && !ctx_changed {
                                rename_commit = Some(title_buf.clone());
                            }
                        } else {
                            let max_chars = ((title_area.width() / 6.2) as usize).max(4);
                            p.text(
                                Pos2::new(title_area.left(), title_area.center().y),
                                Align2::LEFT_CENTER,
                                truncate_name(&g.title, max_chars),
                                semibold(11.0),
                                title_color_g,
                            );
                            if head.double_clicked() {
                                if let Some(pp) = head.interact_pointer_pos() {
                                    if title_area.contains(pp) {
                                        rename_start = true;
                                    }
                                }
                            }
                        }
                        // Bouton ✕ 20x20, marge droite 6, fond #40663333, radius 4.
                        let xr = Rect::from_min_size(
                            Pos2::new(rect.right() - 6.0 - 20.0, rect.top() + 4.0),
                            Vec2::new(20.0, 20.0),
                        );
                        let xresp = ui.interact(xr, Id::new(("gclose", gi)), Sense::click());
                        p.rect_filled(
                            xr,
                            CornerRadius::same(4),
                            theme::parse_color("#40663333", if xresp.hovered() { (g_alpha * 1.4).min(1.0) } else { g_alpha }),
                        );
                        let xc = if xresp.hovered() {
                            Color32::WHITE
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 235)
                        };
                        let xm = xr.center();
                        p.line_segment(
                            [Pos2::new(xm.x - 4.0, xm.y - 4.0), Pos2::new(xm.x + 4.0, xm.y + 4.0)],
                            Stroke::new(1.4, xc),
                        );
                        p.line_segment(
                            [Pos2::new(xm.x - 4.0, xm.y + 4.0), Pos2::new(xm.x + 4.0, xm.y - 4.0)],
                            Stroke::new(1.4, xc),
                        );
                        if xresp.clicked() {
                            delete_clicked = true;
                        }
                        if xresp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                    }
                    // Contenu (ChildContainer) : padding par gadget.
                    let cx0 = (rect.left() + pl).min(rect.right() - 12.0);
                    let cy0 = (rect.top() + header_h + pt).min(rect.bottom() - 12.0);
                    let cx1 = (rect.right() - pr).max(cx0 + 12.0);
                    let cy1 = (rect.bottom() - pb).max(cy0 + 12.0);
                    let content_rect = Rect::from_min_max(Pos2::new(cx0, cy0), Pos2::new(cx1, cy1));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                        ui.set_clip_rect(content_rect.intersect(ui.clip_rect()));
                        match g.kind {
                            GadgetKind::Clock => {
                                let show_s = g.custom.get("show_seconds").and_then(|v| v.as_bool()).unwrap_or(true);
                                let is24 = g.custom.get("is_24hour").and_then(|v| v.as_bool()).unwrap_or(true);
                                let fsize = g.custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(36.0) as f32;
                                let tcol = g
                                    .custom
                                    .get("text_color")
                                    .and_then(|v| v.as_str())
                                    .map(|h| theme::parse_color(h, 1.0))
                                    .unwrap_or_else(|| Color32::from_rgb(0x7D, 0xD3, 0xFC));
                                clock::draw(ui, show_s, is24, fsize, tcol);
                            }
                            GadgetKind::Sysmon => {
                                let show_cpu = g.custom.get("show_cpu").and_then(|v| v.as_bool()).unwrap_or(true);
                                let show_mem = g.custom.get("show_mem").and_then(|v| v.as_bool()).unwrap_or(true);
                                sysmon_ref.draw(ui, show_cpu, show_mem);
                            }
                            GadgetKind::PostIt => {
                                if let Some(text) = postit_text.as_mut() {
                                    if postit::draw(
                                        ui,
                                        postit::PostItView {
                                            title: &g.title,
                                            text,
                                            font_size: &mut postit_font,
                                            char_sizes: &mut postit_sizes,
                                            bg_color: &mut postit_bg,
                                            text_color: &mut postit_fg,
                                            menu: &mut postit_menu_local,
                                        },
                                    ) {
                                        postit_changed = true;
                                    }
                                }
                            }
                            GadgetKind::NowPlaying => nowplaying::draw_styled(
                                ui,
                                &media_clone,
                                &media_cmd,
                                thumb_clone.as_ref(),
                                &mut bar_local,
                                &np_layout,
                                np_bg_c,
                                np_fg_c,
                                np_accent_c,
                                &np_opts,
                            ),
                            GadgetKind::Radio => radio_ref.draw(ui, &radio_cmd, &radio_opts),
                            GadgetKind::Football => foot_ref.draw(ui, &foot_cmd, crest_ref, &fb_cfg, true),
                        }
                    });
                    // Poignée de resize 12x12 en bas à droite (toujours active même
                    // masquée visuellement), 3 traits #50FFFFFF.
                    let rr = Rect::from_min_size(Pos2::new(rect.right() - 14.0, rect.bottom() - 14.0), Vec2::new(12.0, 12.0));
                    let rresp = ui.interact(rr, Id::new(("gresize", gi)), Sense::drag());
                    // Poignée visuelle masquable via Settings > Show resize handle ;
                    // la zone de resize reste active même masquée (comme le .NET).
                    if self.config.settings.show_desktop_resize_handle {
                        let grip = Stroke::new(1.2, theme::parse_color("#50FFFFFF", g_alpha));
                        p.line_segment([Pos2::new(rr.left() + 8.0, rr.bottom()), Pos2::new(rr.right(), rr.top() + 8.0)], grip);
                        p.line_segment([Pos2::new(rr.left() + 4.0, rr.bottom()), Pos2::new(rr.right(), rr.top() + 4.0)], grip);
                        p.line_segment([Pos2::new(rr.left(), rr.bottom()), Pos2::new(rr.right(), rr.top())], grip);
                    }
                    if rresp.dragged() && !g.locked {
                        size_delta += rresp.drag_delta();
                    }
                    if rresp.hovered() && !g.locked {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
                    }
                });
            if pos_delta != Vec2::ZERO && !g.locked {
                self.config.gadgets[gi].x = (g.x + pos_delta.x).max(0.0);
                self.config.gadgets[gi].y = (g.y + pos_delta.y).max(0.0);
                self.dragging = true;
                self.mark_dirty();
            }
            if size_delta != Vec2::ZERO && !g.locked {
                self.config.gadgets[gi].width = (g.width + size_delta.x).max(120.0);
                self.config.gadgets[gi].height = (g.height + size_delta.y).max(80.0);
                self.mark_dirty();
            }
            if bar_local != self.config.settings.now_playing_bar {
                self.config.settings.now_playing_bar = bar_local;
                self.mark_dirty();
            }
            if g.kind == GadgetKind::Football {
                if self.football.favorites != self.config.settings.football_favorites {
                    self.config.settings.football_favorites = self.football.favorites.clone();
                    self.mark_dirty();
                }
                if self.football.favorite_leagues != self.config.settings.football_favorite_leagues {
                    self.config.settings.football_favorite_leagues = self.football.favorite_leagues.clone();
                    self.mark_dirty();
                }
            }
            if is_postit {
                let gd = &mut self.config.gadgets[gi];
                if !gd.custom.is_object() {
                    gd.custom = serde_json::json!({});
                }
                let mut pchanged = postit_changed;
                if let Some(text) = postit_text.clone() {
                    if gd.custom.get("text").and_then(|v| v.as_str()) != Some(text.as_str()) {
                        gd.custom["text"] = serde_json::json!(text);
                        pchanged = true;
                    }
                }
                let old_font = g.custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(16.0) as f32;
                if (postit_font - old_font).abs() > 0.01 {
                    gd.custom["font_size"] = serde_json::json!(postit_font);
                    pchanged = true;
                }
                let sizes_json: Vec<serde_json::Value> = postit_sizes
                    .iter()
                    .map(|s| serde_json::json!((*s * 100.0).round() / 100.0))
                    .collect();
                let sizes_val = serde_json::Value::Array(sizes_json);
                if gd.custom.get("char_sizes") != Some(&sizes_val) && !(postit_sizes.is_empty() && gd.custom.get("char_sizes").is_none()) {
                    gd.custom["char_sizes"] = sizes_val;
                    pchanged = true;
                }
                let old_bg = g.custom.get("bg_color").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).unwrap_or("#FFE39C");
                if postit_bg != old_bg {
                    gd.custom["bg_color"] = serde_json::json!(postit_bg.clone());
                    pchanged = true;
                }
                let old_fg = g.custom.get("text_color").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).unwrap_or("#000000");
                if postit_fg != old_fg {
                    gd.custom["text_color"] = serde_json::json!(postit_fg.clone());
                    pchanged = true;
                }
                if pchanged {
                    self.mark_dirty();
                }
                // Ne pas écraser le menu d'un autre Post-it (plusieurs notes sur
                // le bureau) : ne toucher l'état que pour ce gadget.
                if let Some(k) = postit_menu_local {
                    self.postit_menu = Some((gi, k));
                } else if matches!(self.postit_menu, Some((i, _)) if i == gi) {
                    self.postit_menu = None;
                }
            }
            if rename_start {
                self.editing_widget_title = Some((gi, g.title.clone()));
            } else if rename_cancel {
                self.editing_widget_title = None;
            } else if let Some(new_title) = rename_commit {
                let t = new_title.trim().to_string();
                if !t.is_empty() {
                    self.config.gadgets[gi].title = t;
                }
                self.editing_widget_title = None;
                self.mark_dirty();
            } else if editing_this.is_some() {
                self.editing_widget_title = Some((gi, title_buf));
            }
            if delete_clicked {
                delete_gadget = Some(gi);
            }
            if let Some(p) = widget_ctx {
                self.menu_for = None;
                self.ctx_menu_for = None;
                self.item_menu = None;
                self.widget_menu = Some((gi, p));
            }
        }
        if let Some(gi) = delete_gadget {
            if gi < self.config.gadgets.len() {
                self.config.gadgets.remove(gi);
                if self.selected_gadget == Some(gi) {
                    self.selected_gadget = None;
                } else if let Some(s) = self.selected_gadget {
                    if s > gi {
                        self.selected_gadget = Some(s - 1);
                    }
                }
                if let Some((ei, _)) = &self.editing_widget_title {
                    if *ei == gi {
                        self.editing_widget_title = None;
                    } else if *ei > gi {
                        self.editing_widget_title = Some((ei - 1, self.editing_widget_title.as_ref().unwrap().1.clone()));
                    }
                }
                if let Some((mi, mp)) = self.widget_menu {
                    if mi == gi {
                        self.widget_menu = None;
                    } else if mi > gi {
                        self.widget_menu = Some((mi - 1, mp));
                    }
                }
                if let Some((pi, k)) = self.postit_menu {
                    if pi == gi {
                        self.postit_menu = None;
                    } else if pi > gi {
                        self.postit_menu = Some((pi - 1, k));
                    }
                }
                self.mark_dirty();
            }
        }
        // Volume radio persisté dans les réglages.
        if (self.radio.volume - self.config.settings.radio_volume).abs() > 0.001 {
            self.config.settings.radio_volume = self.radio.volume.clamp(0.0, 1.0);
            self.mark_dirty();
        }
        // ---------- Menus contextuels Kali : item et widget ----------
        if let Some(im) = self.item_menu.clone() {
            let path = im.item.launch_path();
            let is_exe = path.to_lowercase().ends_with(".exe");
            let is_existing_file = !path.is_empty() && std::path::Path::new(&path).is_file();
            let is_dir = !path.is_empty() && std::path::Path::new(&path).is_dir();
            let is_shortcut_file = {
                let l = path.to_lowercase();
                l.ends_with(".lnk") || l.ends_with(".url")
            };
            let is_svg_container = self
                .config
                .containers
                .get(im.container)
                .map(|c| c.is_svg_button_container)
                .unwrap_or(false);
            let mut entries = Vec::new();
            if is_svg_container {
                entries.push(menu::Entry::item("editsvg", "Edit SVG Button..."));
                entries.push(menu::Entry::sep());
            }
            if !path.is_empty() {
                entries.push(menu::Entry::item("open", "Open"));
                if is_shortcut_file && is_existing_file {
                    entries.push(menu::Entry::item("loc", "Open file location"));
                }
                if is_existing_file || is_exe {
                    entries.push(menu::Entry::item("admin", "Run as administrator"));
                }
                if is_dir {
                    entries.push(
                        menu::Entry::sub(
                            "New",
                            vec![
                                menu::Entry::item("newinfolder:folder", "Folder").with_icon("folder"),
                                menu::Entry::item("newinfolder:txt", "Text Document (.txt)"),
                                menu::Entry::item("newinfolder:zip", "Compressed Folder (.zip)"),
                            ],
                        )
                        .with_icon("folder"),
                    );
                }
                entries.push(menu::Entry::sep());
                entries.push(menu::Entry::item("copypath", "Copy path"));
                entries.push(menu::Entry::item("copy", "Copy"));
            }
            if shell::clipboard_has_files() {
                entries.push(
                    menu::Entry::item("paste", "Paste")
                        .with_icon("paste")
                        .with_hint("Ctrl+V"),
                );
            }
            if let Some(orig) = im.orig {
                if let Some(c) = self.config.containers.get(im.container) {
                    if c.folder_portal_path.trim().is_empty() && c.shortcuts.len() > 1 {
                        entries.push(menu::Entry::sep());
                        if orig > 0 {
                            entries.push(menu::Entry::item("move_first", "Move to beginning"));
                            entries.push(menu::Entry::item("move_prev", "Move up"));
                        }
                        if orig + 1 < c.shortcuts.len() {
                            entries.push(menu::Entry::item("move_next", "Move down"));
                            entries.push(menu::Entry::item("move_last", "Move to end"));
                        }
                    }
                }
            }
            entries.push(menu::Entry::item("delete", "Delete"));
            if !path.is_empty() {
                entries.push(menu::Entry::sep());
                entries.push(menu::Entry::item("props", "Properties"));
            }
            let (rect, clicked) = menu::show(
                ctx,
                Id::new(("itemmenu", im.container)),
                im.pos,
                &entries,
                218.0,
            );
            self.menu_rect = Some(rect);
            if let Some(id) = clicked {
                self.apply_item_menu(&id, &im, ctx);
                self.item_menu = None;
            }
        }
        if let Some((gi, wpos)) = self.widget_menu {
            if let Some(g) = self.config.gadgets.get(gi).cloned() {
                let hide_header = g.custom.get("hide_header").and_then(|v| v.as_bool()).unwrap_or(false);
                let mut entries = vec![
                    menu::Entry::item("rename", "Rename Widget"),
                    menu::Entry::check("header", "Show Header Bar", !hide_header),
                    menu::Entry::item("lock", if g.locked { "Unlock Widget" } else { "Lock Widget" }),
                ];
                if g.kind == GadgetKind::NowPlaying {
                    entries.push(menu::Entry::check(
                        "pin",
                        "Pin to taskbar",
                        self.config.settings.now_playing_bar,
                    ));
                }
                entries.extend(self.widget_settings_entries(&g.kind, &g.custom));
                entries.push(menu::Entry::sep());
                entries.push(menu::Entry::item("edit", "Edit Properties..."));
                entries.push(menu::Entry::sep());
                entries.push(menu::Entry::item("delete", "Delete Widget"));
                let (rect, clicked) = menu::show(ctx, Id::new(("widgetmenu", gi)), wpos, &entries, 218.0);
                self.menu_rect = Some(rect);
                if let Some(id) = clicked {
                    self.apply_widget_menu(&id, gi);
                    self.widget_menu = None;
                }
            } else {
                self.widget_menu = None;
            }
        }
        // Menu contextuel de la barre Now Playing (affiché dans l'overlay plein écran).

        // Synchroniser les favoris radio vers la config persistée
        {
            let fav_urls: Vec<String> = self.radio.favorites.iter().map(|s| s.url.clone()).collect();
            let cfg_urls: Vec<String> = self.config.settings.radio_favorites.iter().map(|s| s.url.clone()).collect();
            if fav_urls != cfg_urls {
                self.config.settings.radio_favorites = self.radio.favorites.clone();
                self.mark_dirty();
            }
        }
        // Confirmation de suppression d'un raccourci venant du menu shell natif.
        if let Some((ci, si, path)) = self.shell_delete_prompt.clone() {
            let mut choice: Option<bool> = None;
            egui::Window::new(crate::i18n::tr("Delete Shortcut"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(crate::i18n::tr("Delete from container or from desktop?"));
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::tr("Yes")).clicked() {
                            choice = Some(true);
                        }
                        if ui.button(crate::i18n::tr("No")).clicked() {
                            choice = Some(false);
                        }
                    });
                });
            if let Some(yes) = choice {
                if yes {
                    if std::path::Path::new(&path).is_dir() {
                        let _ = std::fs::remove_dir_all(&path);
                    } else {
                        let _ = std::fs::remove_file(&path);
                    }
                }
                if self
                    .config
                    .containers
                    .get(ci)
                    .is_some_and(|c| si < c.shortcuts.len())
                {
                    self.delete_item_ghost(ci, si);
                }
                if let Some(c) = self.config.containers.get_mut(ci) {
                    if si < c.shortcuts.len() {
                        let removed = c.shortcuts.remove(si);
                        self.undo_delete = Some((ci, removed, si));
                        self.selected_item = None;
                        self.mark_dirty();
                    }
                }
                self.shell_delete_prompt = None;
            }
        }
        // Renommage inline d'une icône du bureau.
        if let Some(mut rn) = self.desktop_rename.take() {
            let icon_pos = self
                .desktop_icons
                .iter()
                .find(|i| i.path == rn.path)
                .map(|i| i.pos);
            if let Some(pos) = icon_pos {
                let mut commit: Option<String> = None;
                let mut cancel = false;
                let mut field_rect = Rect::NOTHING;
                let area_pos = Pos2::new((pos.x - 34.0).max(4.0), pos.y + 50.0);
                egui::Area::new(Id::new("desktop_rename"))
                    .fixed_pos(area_pos)
                    .constrain(false)
                    .order(egui::Order::Tooltip)
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(Color32::from_rgb(0x17, 0x1D, 0x24))
                            .stroke(Stroke::new(1.0, Color32::from_rgb(0x00, 0xE5, 0xFF)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::same(4))
                            .show(ui, |ui| {
                                let mut te = ui.add(
                                    egui::TextEdit::singleline(&mut rn.name)
                                        .desired_width(156.0)
                                        .font(FontId::proportional(12.5)),
                                );
                                field_rect = te.rect;
                                if textedit::context_menu(ui, &te, &mut rn.name, false) {
                                    te.mark_changed();
                                }
                                if rn.just_opened {
                                    te.request_focus();
                                }
                                let (enter, esc) = ui.input(|i| {
                                    (
                                        i.key_pressed(egui::Key::Enter),
                                        i.key_pressed(egui::Key::Escape),
                                    )
                                });
                                if esc {
                                    cancel = true;
                                } else if enter || (te.lost_focus() && !rn.just_opened) {
                                    commit = Some(rn.name.clone());
                                }
                            });
                    });
                if field_rect.is_positive() {
                    if let Some(pv) = self.fx.progress("drename", 0.40) {
                        let e = anim::ease_out_cubic(pv);
                        let ring = field_rect.expand(3.0 + 7.0 * e);
                        let gp = ctx.layer_painter(egui::LayerId::new(
                            egui::Order::Tooltip,
                            Id::new("drename_glow"),
                        ));
                        gp.rect_stroke(
                            ring,
                            CornerRadius::same(8),
                            Stroke::new(
                                2.0,
                                Color32::from_rgba_unmultiplied(
                                    125,
                                    211,
                                    252,
                                    ((1.0 - pv) * 220.0) as u8,
                                ),
                            ),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
                if cancel {
                    self.desktop_rename = None;
                } else if let Some(new_name) = commit {
                    self.commit_desktop_rename(&rn.path, &new_name);
                } else {
                    rn.just_opened = false;
                    self.desktop_rename = Some(rn);
                    ctx.request_repaint();
                }
            }
        }
        // Menu contextuel d'une icône du bureau (.NET ShowOverlayIconContextMenu/ShowMultiSelectMenu
        // + compléments style Kali).
        if let Some((mpos, path)) = self.desktop_menu.clone() {
            let p = std::path::Path::new(&path);
            let is_dir = p.is_dir();
            let ext = p
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            let has_ext = p.extension().is_some();
            let is_lnk = ext == "lnk" || ext == "url";
            let targets = self.desktop_menu_targets(&path);
            let multi = targets.len() > 1;
            let can_paste = shell::clipboard_has_files();
            let mut entries: Vec<menu::Entry> = Vec::new();
            if multi {
                entries.push(
                    menu::Entry::item("openall", &crate::i18n::tr_fmt("Open all ({})", &[targets.len().to_string()]))
                        .with_icon("open"),
                );
                entries.push(
                    menu::Entry::item("create_with", "Create container with selection")
                        .with_icon("folder"),
                );
            } else {
                entries.push(
                    menu::Entry::item("open", "Open")
                        .with_icon("open")
                        .with_hint("Enter"),
                );
                entries.push(
                    menu::Entry::item("loc", "Open file location").with_icon("folder"),
                );
                // .NET : Run as administrator dès que le chemin est un fichier existant.
                if p.is_file() || is_lnk {
                    entries.push(
                        menu::Entry::item("admin", "Run as administrator")
                            .with_icon("admin"),
                    );
                }
                if !is_dir {
                    entries.push(
                        menu::Entry::sub(
                            "Open with",
                            vec![menu::Entry::item(
                                "openwith",
                                "Choose another app…",
                            )],
                        )
                        .with_icon("openwith"),
                    );
                } else {
                    entries.push(
                        menu::Entry::sub(
                            "New",
                            vec![
                                menu::Entry::item("newinfolder:folder", "Folder").with_icon("folder"),
                                menu::Entry::item("newinfolder:txt", "Text Document (.txt)"),
                                menu::Entry::item("newinfolder:zip", "Compressed Folder (.zip)"),
                            ],
                        )
                        .with_icon("folder"),
                    );
                }
            }
            entries.push(menu::Entry::sep());
            entries.push(
                menu::Entry::item("cut", "Cut")
                    .with_icon("cut")
                    .with_hint("Ctrl+X"),
            );
            entries.push(
                menu::Entry::item("copy", "Copy")
                    .with_icon("copy")
                    .with_hint("Ctrl+C"),
            );
            if can_paste {
                entries.push(
                    menu::Entry::item("paste", "Paste")
                        .with_icon("paste")
                        .with_hint("Ctrl+V"),
                );
            }
            if !multi {
                entries.push(menu::Entry::sep());
                entries.push(
                    menu::Entry::item("copypath", "Copy path")
                        .with_icon("copypath")
                        .with_hint("Ctrl+Shift+C"),
                );
                entries.push(menu::Entry::item("copyname", "Copy name").with_icon("copyname"));
                if has_ext && !is_dir {
                    entries.push(
                        menu::Entry::item("copynameext", "Copy name without extension")
                            .with_icon("copyname"),
                    );
                }
                entries.push(menu::Entry::sep());
                entries.push(
                    menu::Entry::item("rename", "Rename")
                        .with_icon("rename")
                        .with_hint("F2"),
                );
            }
            entries.push(menu::Entry::sep());
            entries.push(
                menu::Entry::item("delete", "Delete")
                    .with_icon("delete")
                    .with_hint("Del"),
            );
            if !multi {
                entries.push(menu::Entry::sep());
                entries.push(
                    menu::Entry::item("props", "Properties")
                        .with_icon("props")
                        .with_hint("Alt+Enter"),
                );
                entries.push(menu::Entry::sep());
                entries.push(
                    menu::Entry::item("more", "Show more options").with_icon("more"),
                );
            }
            let (rect, clicked) =
                menu::show(ctx, Id::new("desktop_icon_menu"), mpos, &entries, 244.0);
            self.menu_rect = Some(rect);
            if let Some(id) = clicked {
                self.apply_desktop_icon_menu(&id, &path, ctx, mpos);
                self.desktop_menu = None;
                self.menu_outside_since = None;
            }
        }
        // Menu de création après tracé d'un rectangle (clic gauche) ou clic droit,
        // suivi des entrées du menu bureau du .NET (ShowDesktopContextMenu).
        if let Some((mpos, rect)) = self.draw_rect_menu {
            let amb_on = self.config.settings.plugin_enabled(PLUGIN_AMBIENT);
            let toggle_items_label = if self.config.settings.desktop_overlay_hidden {
                "Show Desktop Containers & Shortcuts"
            } else {
                "Hide Desktop Containers & Shortcuts"
            };
            let mut entries: Vec<menu::Entry> = Vec::new();
            if shell::clipboard_has_files() {
                entries.push(
                    menu::Entry::item("paste_desktop", "Paste")
                        .with_icon("paste")
                        .with_hint("Ctrl+V"),
                );
                entries.push(menu::Entry::sep());
            }
            entries.extend([
                menu::Entry::item("palisades", "Palisades"),
                menu::Entry::sep(),
                menu::Entry::item("desk_toggle_items", toggle_items_label),
                menu::Entry::sep(),
            ]);
            // Les entrees des plugins ne sont visibles que plugin actif.
            if amb_on {
                let mut items: Vec<menu::Entry> = crate::window::ambient::SCENES
                    .iter()
                    .map(|(k, l)| {
                        menu::Entry::check(
                            &format!("amb:{}", k),
                            &crate::i18n::tr(l),
                            crate::window::ambient::scene_key(&self.config.settings.ambient_scene) == *k,
                        )
                    })
                    .collect();
                for c in &self.config.settings.ambient_custom_scenes {
                    let id = format!("custom:{}", c.id);
                    let label = if c.name.trim().is_empty() {
                        crate::window::ambient::scene_label(&c.base).to_string()
                    } else {
                        c.name.trim().to_string()
                    };
                    items.push(menu::Entry::check(
                        &format!("amb:{}", id),
                        &label,
                        self.config.settings.ambient_scene == id,
                    ));
                }
                items.push(menu::Entry::sep());
                let toggle_label = if self.config.settings.ambient_scene_enabled {
                    "Disable Ambient Scene"
                } else {
                    "Enable Ambient Scene"
                };
                items.push(menu::Entry::item("amb_toggle", toggle_label));
                entries.push(menu::Entry::sub("Ambient Scene", items).with_icon("open"));
                entries.push(menu::Entry::item("amb_settings", "Ambient Settings..."));
                entries.push(menu::Entry::sep());
            }
            entries.push(menu::Entry::item("std", "Standard Container"));
            entries.push(menu::Entry::item("svg", "SVG Button Container"));
            entries.push(menu::Entry::item("portal", "Folder Portal"));
            entries.push(menu::Entry::item("android", "Android Folder"));
            let widget_items: Vec<menu::Entry> = [
                ("Clock", "w:Clock", "Clock Gadget"),
                ("Sysmon", "w:Sysmon", "System Monitor"),
                ("PostIt", "w:PostIt", "Post-it Note"),
                ("NowPlaying", "w:NowPlaying", "Now Playing"),
                ("Radio", "w:Radio", "Radio"),
                ("Football", "w:Football", "Football"),
            ]
            .into_iter()
            .filter(|(key, _, _)| self.config.settings.plugin_enabled(key))
            .map(|(_, id, label)| menu::Entry::item(id, label))
            .collect();
            if !widget_items.is_empty() {
                entries.push(menu::Entry::sub("Widgets", widget_items));
            }
            entries.push(menu::Entry::sep());
            entries.push(
                menu::Entry::sub(
                    "New",
                    vec![
                        menu::Entry::item("new:folder", "Folder").with_icon("folder"),
                        menu::Entry::item("new:txt", "Text Document (.txt)"),
                        menu::Entry::item("new:zip", "Compressed Folder (.zip)"),
                    ],
                )
                .with_icon("folder"),
            );
            entries.push(menu::Entry::sep());
            entries.push(menu::Entry::item("desk_display", "Display settings").with_icon("open"));
            entries.push(menu::Entry::item("desk_personalize", "Personalize").with_icon("props"));
            entries.push(menu::Entry::item("desk_shell", "Desktop menu").with_icon("more"));
            let (mrect, clicked) = menu::show(ctx, Id::new("draw_create_menu"), mpos, &entries, 218.0);
            self.menu_rect = Some(mrect);
            if let Some(id) = clicked {
                match id.as_str() {
                    "palisades" => {
                        self.dashboard_open = true;
                        self.dashboard_focus = 3;
                    }
                    "desk_toggle_items" => {
                        self.toggle_desktop_items(ctx);
                    }
                    "paste_desktop" => {
                        self.paste_clipboard_to_desktop(sw, sh, Some(mpos));
                    }
                    "new:folder" => self.create_desktop_new("folder", mpos, sw, sh),
                    "amb_settings" => {
                        self.dash_page = DashPage::Ambient;
                        self.dashboard_open = true;
                        self.dashboard_focus = 3;
                    }
                    "amb_toggle" => {
                        let now = !self.config.settings.ambient_scene_enabled;
                        self.config.settings.ambient_scene_enabled = now;
                        if now {
                            self.ambient_screen_open = true;
                        }
                        self.mark_dirty();
                        ctx.request_repaint();
                    }
                    other if other.starts_with("amb:") => {
                        let scene = other.trim_start_matches("amb:").to_string();
                        self.config.settings.ambient_scene = scene;
                        self.config.settings.ambient_scene_enabled = true;
                        self.ambient_screen_open = true;
                        self.mark_dirty();
                        ctx.request_repaint();
                    }
                    "new:txt" => self.create_desktop_new("txt", mpos, sw, sh),
                    "new:zip" => self.create_desktop_new("zip", mpos, sw, sh),
                    "desk_display" => shell::launch("ms-settings:display"),
                    "desk_personalize" => shell::launch("ms-settings:personalization"),
                    "desk_shell" => {
                        let dir = Self::desktop_dirs()
                            .into_iter()
                            .next()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_default();
                        if !dir.is_empty() {
                            self.open_shell_menu(dir, true, false);
                        }
                    }
                    _ => self.create_from_rect(&id, mpos, rect, sw, sh),
                }
                self.draw_rect_menu = None;
                self.menu_outside_since = None;
            }
        }
        self.handle_dropped(ctx, pointer, sw, sh);
        self.draw_paste_toast(ctx, sw, sh);
        menu::draw_closing(ctx);
        self.draw_delete_ghosts(ctx);
        self.frame_stats.record(frame_now, any_anim);
        let frame_end = Instant::now();
        if self.prof_enabled && (any_anim || self.prof_prev_anim) {
            use std::io::Write as _;
            let total = self
                .prof_prev_start
                .map(|t| frame_now.saturating_duration_since(t).as_secs_f64() * 1000.0)
                .unwrap_or(0.0);
            let post = self
                .prof_prev_end
                .map(|t| frame_now.saturating_duration_since(t).as_secs_f64() * 1000.0)
                .unwrap_or(0.0);
            let ui_ms = frame_end.saturating_duration_since(frame_now).as_secs_f64() * 1000.0;
            let eframe_ms = self
                .prof_prev_update_end
                .map(|t| frame_now.saturating_duration_since(t).as_secs_f64() * 1000.0)
                .unwrap_or(0.0);
            let gad_ms = prof_t_gad.elapsed().as_secs_f64() * 1000.0;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(std::env::temp_dir().join("palisades_profile.log"))
            {
                let detail: String = prof_cont_items
                    .iter()
                    .map(|(n, ms)| format!("{}:{:.1}", n, ms))
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = writeln!(
                    f,
                    "[prof] total={:.2}ms upd={:.2}ms eframe={:.2}ms ui={:.2}ms icons={:.2}ms cont={:.2}ms postcont={:.2}ms gad={:.2}ms anim={} cont=[{}]",
                    total,
                    self.prof_prev_upd_ms,
                    eframe_ms,
                    ui_ms,
                    prof_icons_ms,
                    prof_cont_ms,
                    prof_postcont_ms,
                    gad_ms,
                    if any_anim { 1 } else { 0 },
                    detail
                );
            }
        }
        self.prof_prev_start = Some(frame_now);
        self.prof_prev_end = Some(frame_end);
        self.prof_prev_anim = any_anim;
    }}
/// Texte d'un Post-it : cle "text" (Rust) sinon "XamlText" (.NET FlowDocument).
/// Type de gadget correspondant à une clé de widget de l'îlot.
pub(super) fn island_key_kind(key: &str) -> Option<GadgetKind> {
    match key {
        "Clock" => Some(GadgetKind::Clock),
        "System" | "SystemMonitor" | "Sysmon" => Some(GadgetKind::Sysmon),
        "NowPlaying" => Some(GadgetKind::NowPlaying),
        "Radio" => Some(GadgetKind::Radio),
        "Football" => Some(GadgetKind::Football),
        "PostIt" => Some(GadgetKind::PostIt),
        _ => None,
    }
}

/// Canonical key for Settings.island_widget_custom (one entry per widget type,
/// shared by the island widget and its dashboard editor even if the pinned key
/// uses an alias like "System" or "Sysmon").
pub(super) fn island_custom_key(key: &str) -> String {
    match key {
        "Clock" => "clock".to_string(),
        "System" | "SystemMonitor" | "Sysmon" => "systemmonitor".to_string(),
        "NowPlaying" => "nowplaying".to_string(),
        "Radio" => "radio".to_string(),
        "Football" => "football".to_string(),
        "PostIt" => "postit".to_string(),
        _ => key.to_lowercase(),
    }
}

/// Normalise un CustomData (objet JSON, ou chaîne JSON héritée du .NET) en objet.
pub(super) fn normalize_custom_object(v: &serde_json::Value) -> serde_json::Value {
    if v.is_object() {
        return v.clone();
    }
    if let Some(s) = v.as_str() {
        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(s.trim()) {
            if parsed.is_object() {
                return parsed;
            }
        }
    }
    serde_json::json!({})
}

fn postit_plain_text(custom: &serde_json::Value) -> String {
    if let Some(t) = custom.get("text").and_then(|v| v.as_str()) {
        return t.to_string();
    }
    let raw = custom
        .get("XamlText")
        .or_else(|| custom.get("xaml_text"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    xaml_plain_text(raw)}
fn xaml_plain_text(xml: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag = String::new();
    for ch in xml.chars() {
        if ch == '<' {
            in_tag = true;
            tag.clear();
            continue;
        }
        if ch == '>' {
            in_tag = false;
            let t = tag.trim().to_ascii_lowercase();
            if t.starts_with("/paragraph") || t.starts_with("linebreak") {
                if !out.ends_with('\n') {
                    out.push('\n');
                }
            }
            continue;
        }
        if in_tag {
            tag.push(ch);
        } else {
            out.push(ch);
        }
    }
    let out = out
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'");
    out.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")}
/// Grille des icônes du bureau (comme Windows 11) : origine 12 px, cases 84x96.
fn desktop_cell_pos(col: i32, row: i32) -> Pos2 {
    Pos2::new(
        DESKTOP_GRID_ORIGIN + col as f32 * DESKTOP_ICON_W,
        DESKTOP_GRID_ORIGIN + row as f32 * DESKTOP_ICON_H,
    )}
fn desktop_pos_cell(pos: Pos2) -> (i32, i32) {
    (
        ((pos.x - DESKTOP_GRID_ORIGIN) / DESKTOP_ICON_W).round().max(0.0) as i32,
        ((pos.y - DESKTOP_GRID_ORIGIN) / DESKTOP_ICON_H).round().max(0.0) as i32,
    )}
fn desktop_cell_free(
    cell: (i32, i32),
    occupied: &HashSet<(i32, i32)>,
    blocked: &[Rect],
    sw: f32,
    sh: f32,
    cols: i32,
    rows: i32,) -> bool {
    if cell.0 < 0 || cell.1 < 0 || cell.0 >= cols || cell.1 >= rows {
        return false;
    }
    if occupied.contains(&cell) {
        return false;
    }
    let r = Rect::from_min_size(
        desktop_cell_pos(cell.0, cell.1),
        Vec2::new(DESKTOP_ICON_W, DESKTOP_ICON_H),
    );
    if r.right() > sw || r.bottom() > sh {
        return false;
    }
    !blocked.iter().any(|b| b.expand(4.0).intersects(r))}
/// Première case libre en colonne-major (haut → bas puis colonne suivante).
fn first_free_cell(
    occupied: &HashSet<(i32, i32)>,
    blocked: &[Rect],
    sw: f32,
    sh: f32,
    cols: i32,
    rows: i32,) -> Option<(i32, i32)> {
    for col in 0..cols {
        for row in 0..rows {
            let c = (col, row);
            if desktop_cell_free(c, occupied, blocked, sw, sh, cols, rows) {
                return Some(c);
            }
        }
    }
    None}
/// Case libre la plus proche d'une case désirée (rayons croissants).
fn nearest_free_cell(
    desired: (i32, i32),
    occupied: &HashSet<(i32, i32)>,
    blocked: &[Rect],
    sw: f32,
    sh: f32,
    cols: i32,
    rows: i32,) -> (i32, i32) {
    let max_ring = cols.max(rows) + 4;
    for ring in 0..=max_ring {
        let mut best: Option<(i32, i32, i32)> = None;
        for dy in -ring..=ring {
            for dx in -ring..=ring {
                if dx.abs().max(dy.abs()) != ring {
                    continue;
                }
                let c = (desired.0 + dx, desired.1 + dy);
                if desktop_cell_free(c, occupied, blocked, sw, sh, cols, rows) {
                    let d2 = dx * dx + dy * dy;
                    if best.map(|b| d2 < b.0).unwrap_or(true) {
                        best = Some((d2, c.0, c.1));
                    }
                }
            }
        }
        if let Some((_, x, y)) = best {
            return (x, y);
        }
    }
    (desired.0.max(0), desired.1.max(0))}
/// Case d'une icône du bureau déjà connue : elle garde sa position même si un
/// container la recouvre (seuls les autres icônes et les bords d'écran la décalent).
fn known_icon_cell(
    desired: (i32, i32),
    occupied: &HashSet<(i32, i32)>,
    sw: f32,
    sh: f32,
    cols: i32,
    rows: i32,) -> (i32, i32) {
    if desktop_cell_free(desired, occupied, &[], sw, sh, cols, rows) {
        desired
    } else {
        nearest_free_cell(desired, occupied, &[], sw, sh, cols, rows)
    }
}
/// Découpe le nom d'une icône du bureau en 2 lignes max (14 caractères/ligne).
fn desktop_label_lines(name: &str) -> Vec<String> {
    let max = 14usize;
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max {
        return vec![name.to_string()];
    }
    let first: String = chars[..max].iter().collect();
    let rest: String = chars[max..].iter().collect();
    let mut second: String = rest.chars().take(max - 1).collect();
    if rest.chars().count() > max - 1 {
        second.push('…');
    }
    vec![first.trim_end().to_string(), second]}
fn icons_tmp(_ui: &mut egui::Ui) -> &mut IconCache {
    // Placeholder jamais utilisé : les icônes Android passent par draw_item_icon dans un scope dédié.
    // Conservé pour compatibilité de signature dans la tuile (voir draw_item_icon direct).
    unreachable!()}
fn item_idx_in_original(c: &Container, filtered_idx: usize) -> usize {
    let filtered = c.filtered_items();
    if filtered_idx < filtered.len() {
        let ptr = filtered[filtered_idx] as *const Item;
        for (i, it) in c.shortcuts.iter().enumerate() {
            if std::ptr::eq(it, unsafe { &*ptr }) {
                return i;
            }
        }
    }
    filtered_idx}

/// Traduit les raccourcis Ctrl+C/X/V en événements presse-papiers egui, avec
/// le presse-papiers Windows réel (eframe est compilé sans la feature clipboard).
fn translate_clipboard_events(events: &mut Vec<egui::Event>) {
    let mut out = Vec::with_capacity(events.len());
    for ev in events.drain(..) {
        if let egui::Event::Key { key, pressed: true, modifiers, .. } = &ev {
            if modifiers.ctrl && !modifiers.alt {
                match key {
                    egui::Key::C => {
                        out.push(egui::Event::Copy);
                        continue;
                    }
                    egui::Key::X => {
                        out.push(egui::Event::Cut);
                        continue;
                    }
                    egui::Key::V => {
                        if let Some(text) = shell::clipboard_get_text() {
                            let text = text.replace("\r\n", "\n").replace('\r', "\n");
                            if !text.is_empty() {
                                out.push(egui::Event::Paste(text));
                            }
                        }
                        continue;
                    }
                    _ => {}
                }
            }
        }
        out.push(ev);
    }
    *events = out;
}

/// Les viewports immédiats (overlay, dashboard, island, barre Now Playing) ne
/// passent pas par `App::raw_input_hook` / `App::output_hook` d'eframe : on
/// applique la traduction presse-papiers au début et à la fin de chaque passe.
fn clipboard_bridge_begin(ctx: &egui::Context) {
    ctx.input_mut(|i| {
        let mut ev = std::mem::take(&mut i.events);
        translate_clipboard_events(&mut ev);
        i.events = ev;
    });
}
fn clipboard_bridge_end(ctx: &egui::Context) {
    let texts: Vec<String> = ctx.output_mut(|o| {
        o.commands
            .iter()
            .filter_map(|c| match c {
                egui::OutputCommand::CopyText(t) => Some(t.clone()),
                _ => None,
            })
            .collect()
    });
    for t in texts {
        shell::clipboard_set_text(&t);
    }
}
impl eframe::App for PalisadesApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Mise a jour automatique : une fois l'installeur telecharge, on le
        // lance en silencieux ici (logic tourne meme en mode Performance ou
        // fenetre masquee), puis l'installeur ferme l'ancienne instance et
        // relance Palisades en --autostart via son entree [Run] silencieuse.
        if let Some((version, path, deadline)) = self.pending_update_install.clone() {
            let now = Instant::now();
            if now < deadline {
                ctx.request_repaint_after(deadline - now);
            } else {
                self.pending_update_install = None;
                let _ = self.config.save(&self.path);
                self.dirty = false;
                let _ = desktop::show_icons();
                let _ = update::record_attempt(&version, update::now_unix());
                match update::launch_installer(&path) {
                    Ok(()) => {
                        self.quit_requested = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    Err(e) => {
                        self.update_state.apply(update::UpdateEvent::Error(
                            crate::i18n::tr_fmt(
                                "Auto-update failed: {}",
                                &[e.to_string()],
                            ),
                        ));
                        ctx.request_repaint();
                    }
                }
            }
        }
        // Win+D/Win+M intercepté : on force la recréation de la surface GL
        // (Visible false -> true + maximized + resize échelonné) pour retrouver
        // la transparence, comme en ADR-011.
        dwm::install_foreground_hook();
        let minimize_event = dwm::take_minimize_event();
        let foreground_event = dwm::take_foreground_event();
        let shell_zorder_event = dwm::take_shell_zorder_event();
        if minimize_event || foreground_event || shell_zorder_event {
            dwm::stack_overlay_above_desktop();
            dwm::raise_floating_windows();
            // Win+D remonte le bureau apres coup (l'evenement de premier plan
            // arrive parfois pendant la transition) : reaffirmer le placement
            // a ~180 ms, ~440 ms, ~700 ms et ~960 ms sans polling.
            self.overlay_restack_left = 4;
            self.overlay_restack_deadline = Some(Instant::now() + Duration::from_millis(180));
            ctx.request_repaint_after(Duration::from_millis(180));
            ctx.request_repaint();
        }
        if let Some(deadline) = self.overlay_restack_deadline {
            let now = Instant::now();
            if now >= deadline {
                dwm::stack_overlay_above_desktop();
                dwm::raise_floating_windows();
                self.overlay_restack_left = self.overlay_restack_left.saturating_sub(1);
                if self.overlay_restack_left > 0 {
                    self.overlay_restack_deadline = Some(now + Duration::from_millis(260));
                    ctx.request_repaint_after(Duration::from_millis(260));
                } else {
                    self.overlay_restack_deadline = None;
                }
            } else {
                ctx.request_repaint_after(deadline - now);
            }
        }
        if minimize_event && self.restore_phase == 0 && !self.suspended {
            ctx.send_viewport_cmd_to(overlay_id(), egui::ViewportCommand::Visible(false));
            self.restore_phase = 1;
            ctx.request_repaint();
        }
        if self.restore_phase != 0 {
            ctx.request_repaint();
        }
        if self.last_bottom.elapsed() >= Duration::from_millis(HOUSEKEEPING_MS) {
            self.refresh_screen_profile();
            if dwm::is_minimized("Palisades Host") {
                dwm::restore_window("Palisades Host");
            }
            if dwm::is_minimized("Palisades Overlay") {
                dwm::restore_and_bottom("Palisades Overlay");
                ctx.send_viewport_cmd_to(overlay_id(), egui::ViewportCommand::Visible(false));
                self.restore_phase = 1;
            } else {
                dwm::send_to_bottom("Palisades Overlay");
            }
            if self.ambient_overlay_external {
                if dwm::is_minimized("Palisades Ambient Overlay") {
                    dwm::restore_window("Palisades Ambient Overlay");
                }
                if dwm::enforce_ambient_bottom_window(
                    "Palisades Ambient Overlay",
                    "Palisades Overlay",
                ) {
                    self.ambient_deferred_styled = true;
                }
                dwm::install_no_minimize("Palisades Ambient Overlay");
            }
            if dwm::is_minimized("Palisades Island") {
                dwm::restore_window("Palisades Island");
            }
            if dwm::is_minimized("Palisades Now Playing") {
                dwm::restore_window("Palisades Now Playing");
            }
            dwm::raise_floating_windows();
            self.last_bottom = Instant::now();
        }
        if self.restore_phase == 1 {
            ctx.send_viewport_cmd_to(overlay_id(), egui::ViewportCommand::Visible(true));
            self.restore_phase = 2;
        } else if self.restore_phase == 2 {
            let (cx, cy, cw, ch) = dwm::virtual_desktop();
            dwm::set_window_rect("Palisades Overlay", cx, cy, (cw - 1).max(1), (ch - 1).max(1));
            self.restore_phase = 3;
        } else if self.restore_phase == 3 {
            let (cx, cy, cw, ch) = dwm::virtual_desktop();
            dwm::set_window_rect("Palisades Overlay", cx, cy, cw.max(1), (ch - 1).max(1));
            self.restore_phase = 0;
        }
        // Mode Performance : suspend automatiquement quand une app plein écran
        // a le focus, reprend à sa sortie (contrôle toutes les 2 s, comme le .NET).
        // Mode Performance : suspend automatiquement quand une app plein écran
        // reste au premier plan pendant le délai de grâce (5 s par défaut) ;
        // annulé si le focus revient avant, reprise immédiate à la sortie.
        let fs_interval = if self.fullscreen_pending_since.is_some() {
            Duration::from_millis(120)
        } else {
            Duration::from_secs(2)
        };
        if self.last_fullscreen_check.elapsed() >= fs_interval {
            self.last_fullscreen_check = Instant::now();
            let enabled = self.config.settings.pause_when_fullscreen;
            let fullscreen = dwm::foreground_is_fullscreen();
            let delay = Duration::from_secs_f32(
                self.config
                    .settings
                    .pause_fullscreen_delay_secs
                    .round()
                    .clamp(0.0, 300.0),
            );
            let now = Instant::now();
            let (pause_now, pending) = if self.suspended && enabled && fullscreen {
                // Déjà suspendu (auto ou manuel) en plein écran : rien à temporiser.
                (true, None)
            } else {
                fullscreen_grace_decision(
                    enabled,
                    fullscreen,
                    delay,
                    self.fullscreen_pending_since,
                    now,
                )
            };
            self.fullscreen_pending_since = pending;
            if pause_now && enabled && fullscreen {
                if !self.suspended {
                    self.auto_suspended = true;
                    self.set_suspended_mode(true);
                    ctx.request_repaint();
                }
            } else if !(enabled && fullscreen) && self.auto_suspended {
                self.auto_suspended = false;
                if self.suspended {
                    self.set_suspended_mode(false);
                    ctx.request_repaint();
                }
            }
            if let Some(since) = pending {
                // Réveil juste avant l'échéance (et vérification rapprochée pour
                // annuler vite si l'utilisateur refocalise autre chose).
                let rem = delay.saturating_sub(now.saturating_duration_since(since));
                ctx.request_repaint_after(
                    rem.min(Duration::from_millis(120))
                        .max(Duration::from_millis(40)),
                );
            }
        }
        ctx.request_repaint_after(Duration::from_millis(HOUSEKEEPING_MS));
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.update_impl(&ctx, frame);
    }
    /// Fond réellement transparent : la valeur par défaut d'eframe est un gris
    /// opaque à 70 % (12,12,12,180) qui voilait tout le bureau.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
    /// Traduit Ctrl+C/X/V en événements presse-papiers egui avec le vrai
    /// presse-papiers Windows (clipboard_shortcuts=false côté eframe).
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        translate_clipboard_events(&mut raw_input.events);
    }
    /// Recopie les CopyText d'egui dans le presse-papiers Windows.
    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        // Les sorties des viewports immédiats sont fusionnées dans platform_output.
        for cmd in &output.platform_output.commands {
            if let egui::OutputCommand::CopyText(text) = cmd {
                shell::clipboard_set_text(text);
            }
        }
    }
}
/// Enregistre l'entrée « Create Palisades Container » du menu contextuel du bureau
/// (HKCU\Software\Classes\DesktopBackground\Shell\Palisades), comme InstallDesktopContextMenu du .NET.
fn install_desktop_context_menu() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_s = exe.to_string_lossy().to_string();
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(r"Software\Classes\DesktopBackground\Shell\Palisades")
        .map_err(|e| e.to_string())?;
    key.set_value("", &"Create Palisades Container").map_err(|e| e.to_string())?;
    key.set_value("Icon", &format!("{},0", exe_s)).map_err(|e| e.to_string())?;
    key.set_value("Position", &"Bottom").map_err(|e| e.to_string())?;
    let (cmd, _) = key.create_subkey("command").map_err(|e| e.to_string())?;
    cmd.set_value("", &format!("\"{}\" --create-container", exe_s))
        .map_err(|e| e.to_string())?;
    Ok(())}
/// `--create-container` : crée un container à la position du curseur puis quitte
/// (même comportement que App.xaml.cs pour l'entrée du menu contextuel du bureau).
fn create_container_at_cursor() {
    let path = AppConfig::config_path();
    let mut cfg = if path.exists() {
        AppConfig::load(&path).unwrap_or_else(|_| AppConfig::default_config())
    } else {
        AppConfig::default_config()
    };
    let mut c = Container::default();
    c.name = "New Container".to_string();
    c.auto_hide = false;
    let (cx, cy) = shellmenu::cursor_pos();
    c.x = (cx - 150) as f32;
    c.y = (cy - 100) as f32;
    c.width = 300.0;
    c.height = 200.0;
    let t = theme::by_name(&cfg.settings.theme_name);
    c.header_color = t.header.to_string();
    c.body_color = t.body.to_string();
    c.title_color = t.title.to_string();
    c.labels_color = t.labels.to_string();
    cfg.containers.push(c);
    let _ = cfg.save(&path);}
pub fn run() {
    if std::env::args().any(|a| a == "--create-container") {
        create_container_at_cursor();
        return;
    }
    let app = PalisadesApp::new();
    // Hote racine 1x1 : sur AMD/Windows le viewport racine d'eframe glow rend un
    // fond noir opaque meme avec clear_color alpha=0, alors que les viewports
    // enfants (overlay/dashboard/island/barre) sont transparents. Un hote plein
    // ecran masquait donc tout le bureau ; en 1x1 il ne couvre rien et les
    // viewports enfants prennent leur taille reelle via dwm::screen_size().
    let mut options = eframe::NativeOptions {
        viewport: with_logo_icon(egui::ViewportBuilder::default())
            .with_title("Palisades Host")
            .with_decorations(false)
            .with_transparent(true)
            .with_taskbar(false)
            .with_position([0.0, 0.0])
            .with_inner_size([1.0, 1.0]),
        renderer: eframe::Renderer::Glow,
        // Anti-aliasing : egui feutre deja ses formes ; le MSAA 4x plein ecran
        // sur une surface transparente coute ~1 % de GPU supplementaire sans
        // gain visible sur les nuages/pluies (deja a bords alpha).
        multisampling: 0,
        // egui-winit est compilé sans la feature "clipboard" (arboard absent
        // offline) : on traduit nous-mêmes Ctrl+C/X/V via raw_input_hook et le
        // presse-papiers Windows (platform::shell).
        clipboard_shortcuts: false,
        ..Default::default()
    };
    // Sur la fenêtre overlay layered (chemin bitblt AMD, ADR-016), le swap
    // synchronisé bloquait 3-4 vblanks par frame (16-20 fps mesurés). On coupe
    // donc le vsync par défaut ; `PALISADES_VSYNC=1` permet de le réactiver.
    options.glow_options.vsync = std::env::var("PALISADES_VSYNC")
        .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on"))
        .unwrap_or(false);
    let _ = eframe::run_native(
        "Palisades Overlay",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    );
    // Toujours restaurer les icônes du bureau à la sortie (quit, fermeture,
    // erreur de la boucle eframe).
    let _ = desktop::show_icons();}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::container::GadgetInstance;
    use crate::gadgets::nowplaying::MediaState;
    #[test]
    fn fullscreen_pause_respects_grace_delay_and_cancels() {
        let t0 = Instant::now();
        let delay = Duration::from_secs(5);
        let (pause, pending) = fullscreen_grace_decision(true, true, delay, None, t0);
        assert!(!pause);
        assert_eq!(pending, Some(t0));
        let t3 = t0 + Duration::from_secs(3);
        let (pause, pending) = fullscreen_grace_decision(true, true, delay, pending, t3);
        assert!(!pause);
        assert_eq!(pending, Some(t0));
        // Retour non plein écran avant les 5 s : annulé.
        let (pause, pending) = fullscreen_grace_decision(true, false, delay, pending, t3);
        assert!(!pause);
        assert_eq!(pending, None);
        // Nouveau plein écran : le délai repart de zéro.
        let t4 = t0 + Duration::from_secs(4);
        let (pause, pending) = fullscreen_grace_decision(true, true, delay, pending, t4);
        assert!(!pause);
        assert_eq!(pending, Some(t4));
        let t5 = t4 + Duration::from_secs(5);
        let (pause, pending) = fullscreen_grace_decision(true, true, delay, pending, t5);
        assert!(pause);
        assert_eq!(pending, None);
        let (pause, _) = fullscreen_grace_decision(true, true, Duration::ZERO, None, t0);
        assert!(pause);
        let (pause, pending) = fullscreen_grace_decision(false, true, delay, None, t0);
        assert!(!pause);
        assert_eq!(pending, None);
    }

    fn test_ctx() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.set_embed_viewports(true);
        install_system_fonts(&ctx);
        ctx
    }
    /// Exécute un frame egui en mémoire (aucune fenêtre, aucun échange GPU).
    fn test_frame(
        ctx: &egui::Context,
        size: (f32, f32),
        mut f: impl FnMut(&mut egui::Ui),
    ) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(size.0, size.1))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| f(ui));
        // Pas de backend graphique en test : libère les deltas de textures.
        out.textures_delta.clear();
        out
    }
    fn rich_config() -> AppConfig {
        let mut cfg = AppConfig::default_config();
        cfg.discord.enabled = false;
        let item = |name: &str| Item {
            name: name.to_string(),
            ..Default::default()
        };
        cfg.containers[0].shortcuts = vec![item("Alpha"), item("Beta"), item("Gamma")];
        cfg.containers[0].show_counter = true;
        // Transitions hover : opacité idle/active, bordure, teinte du header.
        cfg.containers[0].idle_opacity = 55.0;
        cfg.containers[0].active_opacity = 100.0;
        cfg.containers[0].show_border = true;
        cfg.containers[0].title_hover_effect = true;
        let mut collapsed = Container::default();
        collapsed.name = "Replié".to_string();
        collapsed.x = 540.0;
        collapsed.y = 80.0;
        collapsed.is_expanded = false;
        collapsed.shortcuts = vec![item("Un"), item("Deux")];
        cfg.containers.push(collapsed);
        let mut locked = Container::default();
        locked.name = "Privé".to_string();
        locked.x = 80.0;
        locked.y = 440.0;
        locked.is_password_locked = true;
        locked.password_hash = "deadbeef".to_string();
        cfg.containers.push(locked);
        let mut curtain = Container::default();
        curtain.name = "Rideau".to_string();
        curtain.is_curtain_mode = true;
        curtain.x = 0.0;
        curtain.y = 200.0;
        cfg.containers.push(curtain);
        let mut android = Container::default();
        android.name = "Android".to_string();
        android.is_android_folder = true;
        android.x = 1100.0;
        android.y = 100.0;
        android.width = 120.0;
        android.height = 130.0;
        android.shortcuts = vec![item("App")];
        cfg.containers.push(android);
        for (i, kind) in [
            GadgetKind::Clock,
            GadgetKind::Sysmon,
            GadgetKind::PostIt,
            GadgetKind::NowPlaying,
            GadgetKind::Radio,
            GadgetKind::Football,
        ]
        .into_iter()
        .enumerate()
        {
            let mut g =
                GadgetInstance::new(kind, &format!("G{}", i), 900.0, 80.0 + i as f32 * 90.0);
            g.width = 220.0;
            g.height = 80.0;
            cfg.gadgets.push(g);
        }
        cfg
    }
    #[test]
    fn deleting_shortcut_spawns_recycling_ghost() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "del-ghost".into();
        c.name = "Del".into();
        c.shortcuts.push(Item {
            name: "alpha".into(),
            ..Default::default()
        });
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        let rect = Rect::from_min_size(Pos2::new(40.0, 50.0), Vec2::new(56.0, 80.0));
        app.container_item_rects.insert(0, vec![(0, rect)]);
        app.selected_item = Some((0, 0));
        assert!(app.delete_selected_shortcuts());
        assert_eq!(app.delete_ghosts.len(), 1);
        assert_eq!(app.delete_ghosts[0].rect, rect);
        let _ = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        assert_eq!(app.delete_ghosts.len(), 1, "le fantôme reste actif le temps de l'anim");
    }

    #[test]
    fn overlay_frame_renders_all_kinds_headless() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(rich_config());
        // Même si PALISADES_FRAMESTATS=1 est dans l'environnement, les tests n'écrivent rien.
        assert!(app.frame_stats.record(Instant::now(), true).is_none());
        let _ = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        let out = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        assert!(!out.shapes.is_empty(), "l'overlay doit peindre des formes");
    }
    #[test]
    fn collapse_animation_runs_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers[0].is_expanded = true;
        cfg.containers[0].animation_speed_ms = 60.0;
        cfg.containers[0].collapsed_height = 44.0;
        let mut app = PalisadesApp::for_test(cfg);
        let id = app.config.containers[0].id.clone();
        let _ = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        assert!(!app.container_anims.is_animating(&id));
        // Repli : le tween démarre au frame suivant et le rendu reste valide.
        app.config.containers[0].is_expanded = false;
        let out = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        assert!(!out.shapes.is_empty());
        assert!(app.container_anims.is_animating(&id));
        // Après la durée, l'animation est terminée et retirée.
        std::thread::sleep(Duration::from_millis(80));
        let out = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        assert!(!out.shapes.is_empty());
        assert!(!app.container_anims.is_animating(&id));
    }
    #[test]
    fn island_expand_animates_viewport_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.settings.island_enabled = true;
        cfg.settings.island_expand_duration_ms = 60;
        let mut app = PalisadesApp::for_test(cfg);
        // Repliée : viewport 340×56 centré en haut, rendu pilule.
        let t0 = Instant::now();
        let (size, pos, anim) = app.island.viewport(t0, 60.0, 1920.0);
        assert_eq!((size, pos, anim), ((340.0, 56.0), (790.0, 6.0), false));
        let out = test_frame(&ctx, size, |ui| app.draw_island(ui));
        assert!(out.shapes.len() > 5);
        // Expand : ease-out-cubic (0,875 à mi-durée), viewport 380×300 centré à la fin.
        app.island.expanded = true;
        app.island.pinned = true;
        let (size, _, anim) = app.island.viewport(t0, 60.0, 1920.0);
        assert!(anim);
        assert_eq!(size, (340.0, 56.0));
        let (size, pos, anim) = app.island.viewport(t0 + Duration::from_millis(30), 60.0, 1920.0);
        assert!(anim);
        assert!((app.island.anim_t() - 0.875).abs() < 0.01);
        assert!((size.0 - 375.0).abs() < 0.01 && (size.1 - 269.5).abs() < 0.01);
        assert!((pos.0 - 772.5).abs() < 0.01 && pos.1 == 6.0);
        let out = test_frame(&ctx, size, |ui| app.draw_island(ui));
        assert!(out.shapes.len() > 5);
        assert_eq!(
            app.island.viewport(t0 + Duration::from_millis(60), 60.0, 1920.0),
            ((380.0, 300.0), (770.0, 6.0), false)
        );
        assert_eq!(app.island.anim_t(), 1.0);
        // Chaque progression intermédiaire se peint sans panique avec la taille de
        // viewport correspondante (contenu replié jusqu'à 0,9, puis contenu étendu).
        let t_start = Instant::now();
        for frac in [0.2f32, 0.51, 0.65, 0.8, 0.95, 1.0] {
            let mut mid = PalisadesApp::for_test(AppConfig::default_config());
            mid.island.expanded = true;
            mid.island.pinned = true;
            // ease-out-cubic : valeur = 1 - (1 - u)^3  =>  u = 1 - cbrt(1 - valeur).
            let u = 1.0 - (1.0 - frac).cbrt();
            let at = t_start + Duration::from_secs_f32(0.06 * u);
            let _ = mid.island.viewport(t_start, 60.0, 1920.0);
            let (size, _, anim) = mid.island.viewport(at, 60.0, 1920.0);
            assert!(anim, "t={}", frac);
            assert!((mid.island.anim_t() - frac).abs() < 0.01, "t={}", frac);
            let out = test_frame(&ctx, size, |ui| mid.draw_island(ui));
            assert!(out.shapes.len() > 5, "island à t={}", frac);
        }
        // Chaque widget se peint replié puis étendu sans panique.
        app.media = MediaState {
            title: "Titre".into(),
            artist: "Artiste".into(),
            playing: true,
            position_s: 30.0,
            duration_s: 120.0,
            ..Default::default()
        };
        let mut now = t0 + Duration::from_millis(120);
        for idx in 0..5 {
            app.island.index = idx;
            app.island.expanded = true;
            app.island.pinned = true;
            let _ = app.island.viewport(now, 50.0, 1920.0);
            let (size, _, anim) = app.island.viewport(now + Duration::from_millis(50), 50.0, 1920.0);
            assert_eq!((size, anim), ((380.0, 300.0), false));
            let out = test_frame(&ctx, size, |ui| app.draw_island(ui));
            assert!(out.shapes.len() > 5, "island étendue widget {}", idx);
            now += Duration::from_millis(100);
            app.island.expanded = false;
            app.island.pinned = false;
            let _ = app.island.viewport(now, 50.0, 1920.0);
            let (size, _, anim) = app.island.viewport(now + Duration::from_millis(50), 50.0, 1920.0);
            assert_eq!((size, anim), ((340.0, 56.0), false));
            let out = test_frame(&ctx, size, |ui| app.draw_island(ui));
            assert!(out.shapes.len() > 5, "island repliée widget {}", idx);
            now += Duration::from_millis(100);
        }
    }
    #[test]
    fn android_panel_open_close_animated_headless() {
        let ctx = test_ctx();
        let mut cfg = rich_config();
        let android_id = cfg
            .containers
            .iter()
            .find(|c| c.is_android_folder)
            .unwrap()
            .id
            .clone();
        cfg.containers
            .iter_mut()
            .find(|c| c.id == android_id)
            .unwrap()
            .android_animation_duration_ms = 60.0;
        let mut app = PalisadesApp::for_test(cfg);
        // Ouverture : le tween démarre à 0 et le panneau se peint.
        app.open_android = Some(android_id.clone());
        let out = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        assert!(!out.shapes.is_empty());
        assert!(app.android_anim.is_animating());
        assert_eq!(app.android_anim.value(), 0.0);
        // Après la durée : panneau ouvert, animation terminée.
        std::thread::sleep(Duration::from_millis(80));
        let out = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        assert!(!out.shapes.is_empty());
        assert!(!app.android_anim.is_animating());
        assert!((app.android_anim.value() - 1.0).abs() < 0.001);
        assert_eq!(app.open_android, Some(android_id.clone()));
        // Fermeture : le panneau reste monté pendant le repli…
        app.android_closing = true;
        let out = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        assert!(!out.shapes.is_empty());
        assert!(app.android_anim.is_animating());
        assert!(app.open_android.is_some());
        // … puis il est démonté une fois la fermeture finie.
        std::thread::sleep(Duration::from_millis(80));
        let out = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        assert!(!out.shapes.is_empty());
        assert!(!app.android_anim.is_animating());
        assert_eq!(app.open_android, None);
        assert!(!app.android_closing);
    }
    #[test]
    #[ignore]
    fn real_hook_flows_into_macro_page_recording() {
        let _g = crate::platform::hotkeys::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
            VK_F24,
        };
        let mut cfg = AppConfig::default_config();
        cfg.settings
            .plugins_enabled
            .insert(PLUGIN_MACRO.to_string(), true);
        cfg.macros.push(MacroEntry::default());
        let mut app = PalisadesApp::for_test(cfg);
        app.dash_page = DashPage::Macros;
        app.macro_recording = Some(0);
        hotkeys::begin_record();
        hotkeys::install_keyboard_hook();
        std::thread::sleep(std::time::Duration::from_millis(200));
        let mk = |up: bool| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_F24,
                    wScan: 0,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        unsafe {
            SendInput(&[mk(false), mk(true)], std::mem::size_of::<INPUT>() as i32);
        }
        let ctx = test_ctx();
        for _ in 0..80 {
            let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
            if !app.config.macros[0].hotkey.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(app.config.macros[0].hotkey, "F24");
    }

    #[test]
    fn macro_records_chord_from_dashboard_keys_without_hook() {
        let _g = crate::platform::hotkeys::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.settings
            .plugins_enabled
            .insert(PLUGIN_MACRO.to_string(), true);
        cfg.macros.push(MacroEntry::default());
        let mut app = PalisadesApp::for_test(cfg);
        app.dash_page = DashPage::Macros;
        let mk = |key: egui::Key, pressed: bool, modifiers: egui::Modifiers| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        };
        // Ctrl+K sans aucun evenement du hook clavier global.
        app.macro_recording = Some(0);
        app.macro_record_egui.reset();
        hotkeys::begin_record();
        let ctrl = egui::Modifiers {
            ctrl: true,
            ..Default::default()
        };
        let _ = test_frame_events(&ctx, (1100.0, 720.0), vec![mk(egui::Key::K, true, ctrl)], |ui| {
            app.draw_dashboard(ui)
        });
        let _ = test_frame_events(&ctx, (1100.0, 720.0), vec![mk(egui::Key::K, false, ctrl)], |ui| {
            app.draw_dashboard(ui)
        });
        assert_eq!(app.config.macros[0].hotkey, "Ctrl+K");
        assert_eq!(app.macro_recording, None);
        assert!(!hotkeys::record_active());

        // Touche seule F9 et Annulation par Echap.
        app.macro_recording = Some(0);
        app.macro_record_egui.reset();
        hotkeys::begin_record();
        let none = egui::Modifiers::default();
        let _ = test_frame_events(&ctx, (1100.0, 720.0), vec![mk(egui::Key::F9, true, none)], |ui| {
            app.draw_dashboard(ui)
        });
        let _ = test_frame_events(&ctx, (1100.0, 720.0), vec![mk(egui::Key::F9, false, none)], |ui| {
            app.draw_dashboard(ui)
        });
        assert_eq!(app.config.macros[0].hotkey, "F9");
        app.macro_recording = Some(0);
        app.macro_record_egui.reset();
        hotkeys::begin_record();
        let _ = test_frame_events(&ctx, (1100.0, 720.0), vec![mk(egui::Key::Escape, true, none)], |ui| {
            app.draw_dashboard(ui)
        });
        assert_eq!(app.macro_recording, None);
        assert_eq!(app.config.macros[0].hotkey, "F9");

        // Touche Windows via egui (SuperLeft n'est pas dans modifiers) :
        // Win seul ne termine pas la capture, Win+K donne "Win+K".
        app.macro_recording = Some(0);
        app.macro_record_egui.reset();
        hotkeys::begin_record();
        let _ = test_frame_events(
            &ctx,
            (1100.0, 720.0),
            vec![mk(egui::Key::SuperLeft, true, none)],
            |ui| app.draw_dashboard(ui),
        );
        let _ = test_frame_events(
            &ctx,
            (1100.0, 720.0),
            vec![mk(egui::Key::SuperLeft, false, none)],
            |ui| app.draw_dashboard(ui),
        );
        assert_eq!(app.macro_recording, Some(0), "Win seul continue la capture");
        let _ = test_frame_events(
            &ctx,
            (1100.0, 720.0),
            vec![mk(egui::Key::SuperLeft, true, none)],
            |ui| app.draw_dashboard(ui),
        );
        let _ = test_frame_events(
            &ctx,
            (1100.0, 720.0),
            vec![mk(egui::Key::K, true, none)],
            |ui| app.draw_dashboard(ui),
        );
        let _ = test_frame_events(
            &ctx,
            (1100.0, 720.0),
            vec![mk(egui::Key::K, false, none)],
            |ui| app.draw_dashboard(ui),
        );
        assert_eq!(app.macro_recording, Some(0), "Win encore tenu");
        let _ = test_frame_events(
            &ctx,
            (1100.0, 720.0),
            vec![mk(egui::Key::SuperLeft, false, none)],
            |ui| app.draw_dashboard(ui),
        );
        assert_eq!(app.config.macros[0].hotkey, "Win+K");
        assert_eq!(app.macro_recording, None);
        hotkeys::cancel_record();
    }

    #[test]
    fn renders_chinese_names_with_cjk_font_fallback() {
        let ctx = test_ctx();
        let out = test_frame(&ctx, (360.0, 60.0), |ui| {
            ui.label("小米驹龘8E5一键解锁BL");
        });
        let found = out.shapes.iter().any(|cs| {
            matches!(&cs.shape, egui::Shape::Text(t) if t.galley.text().contains("小米"))
        });
        assert!(found, "texte chinois dessine avec la police de secours CJK");
    }

    #[test]
    fn dashboard_page_categories_menu_scrolls_to_target() {
        let ctx = test_ctx();
        let size = (1100.0, 720.0);
        let mut app = PalisadesApp::for_test(rich_config());
        app.dash_page = DashPage::Defaults;
        let find_in_toc = |out: &egui::FullOutput, text: &str| -> Option<Pos2> {
            out.shapes.iter().find_map(|cs| {
                if let egui::Shape::Text(t) = &cs.shape {
                    let pos = t.pos + t.galley.rect.center().to_vec2();
                    if t.angle.abs() < 0.01 && t.galley.text().trim() == text && pos.x < 470.0 {
                        return Some(pos);
                    }
                }
                None
            })
        };
        let click = |app: &mut PalisadesApp, pos: Pos2| {
            let _ = test_frame_events(&ctx, size, vec![ev_move(pos)], |ui| app.draw_dashboard(ui));
            let _ = test_frame_events(&ctx, size, vec![ev_btn(pos, true)], |ui| app.draw_dashboard(ui));
            let _ = test_frame_events(&ctx, size, vec![ev_btn(pos, false)], |ui| app.draw_dashboard(ui));
        };
        // Menu ferme par defaut, le bouton Categories l'ouvre a gauche.
        let _ = test_frame(&ctx, size, |ui| app.draw_dashboard(ui));
        let out = test_frame(&ctx, size, |ui| app.draw_dashboard(ui));
        assert!(!app.dash_toc_open);
        let cat_btn = out
            .shapes
            .iter()
            .find_map(|cs| {
                if let egui::Shape::Text(t) = &cs.shape {
                    if t.angle.abs() < 0.01 && t.galley.text().trim() == "Categories" {
                        return Some(t.pos + t.galley.rect.center().to_vec2());
                    }
                }
                None
            })
            .expect("bouton Categories dessine");
        click(&mut app, cat_btn);
        assert!(app.dash_toc_open);
        let _ = test_frame(&ctx, size, |ui| app.draw_dashboard(ui));
        let out = test_frame(&ctx, size, |ui| app.draw_dashboard(ui));
        // Clic sur une categorie : deplie + cible la carte dans la page.
        let pos = find_in_toc(&out, "Default Options").expect("categorie dans le menu");
        click(&mut app, pos);
        assert!(app
            .dash_toc_expanded
            .contains(&(DashPage::Defaults, "Default Options".to_string())));
        let (sec, lbl, _) = app
            .dash_highlight_label
            .clone()
            .expect("carte ciblee mise en evidence");
        assert_eq!((sec.as_str(), lbl.as_str()), ("default options", "default options"));
        // Clic sur un reglage dans la categorie depliee : cible le libelle exact.
        let _ = test_frame(&ctx, size, |ui| app.draw_dashboard(ui));
        let out = test_frame(&ctx, size, |ui| app.draw_dashboard(ui));
        let pos = find_in_toc(&out, "Use existing container").expect("reglage dans la categorie");
        click(&mut app, pos);
        let (sec, lbl, _) = app
            .dash_highlight_label
            .clone()
            .expect("reglage cible mis en evidence");
        assert_eq!(
            (sec.as_str(), lbl.as_str()),
            ("default options", "use existing container")
        );
    }

    #[test]
    fn ambient_scene_disabled_keeps_plugin_and_page_visible() {
        let mut app = PalisadesApp::for_test(rich_config());
        app.config
            .settings
            .plugins_enabled
            .insert(PLUGIN_AMBIENT.to_string(), true);
        app.config.settings.ambient_scene_enabled = false;
        assert!(app.page_visible(DashPage::Ambient));
        // Le plugin lui-meme reste actif : seule la scene est coupee.
        assert!(app.config.settings.plugin_enabled(PLUGIN_AMBIENT));
        app.config.settings.ambient_scene_enabled = true;
        assert!(app.page_visible(DashPage::Ambient));
    }

    #[test]
    fn macro_record_button_starts_recording() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.settings
            .plugins_enabled
            .insert(PLUGIN_MACRO.to_string(), true);
        cfg.macros.push(MacroEntry::default());
        let mut app = PalisadesApp::for_test(cfg);
        app.dash_page = DashPage::Macros;
        let size = (1100.0, 720.0);
        let _ = test_frame(&ctx, size, |ui| app.draw_dashboard(ui));
        let out = test_frame(&ctx, size, |ui| app.draw_dashboard(ui));
        let mut found = None;
        for cs in &out.shapes {
            if let egui::Shape::Text(t) = &cs.shape {
                if t.angle.abs() < 0.01 && t.galley.text().trim() == "Record" {
                    found = Some(t.pos + t.galley.rect.center().to_vec2());
                }
            }
        }
        let pos = found.expect("bouton Record dessine");
        let _ = test_frame_events(&ctx, size, vec![ev_move(pos)], |ui| app.draw_dashboard(ui));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(pos, true)], |ui| app.draw_dashboard(ui));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(pos, false)], |ui| app.draw_dashboard(ui));
        assert_eq!(app.macro_recording, Some(0), "le clic sur Record doit demarrer la capture");
        assert!(hotkeys::record_active());
        hotkeys::cancel_record();
    }

    #[test]
    fn plugin_pages_are_hidden_until_plugin_enabled() {
        let mut app = PalisadesApp::for_test(AppConfig::default_config());
        // Par defaut Island, Macro et Ambient sont desactives : pas d'onglet.
        assert!(!app.page_visible(DashPage::Island));
        assert!(!app.page_visible(DashPage::Macros));
        assert!(!app.page_visible(DashPage::Ambient));
        assert!(app.page_visible(DashPage::Dashboard));
        assert!(app.page_visible(DashPage::Plugins));
        app.config
            .settings
            .plugins_enabled
            .insert(PLUGIN_AMBIENT.to_string(), true);
        assert!(app.page_visible(DashPage::Ambient));
        assert!(!app.page_visible(DashPage::Macros));
        app.config
            .settings
            .plugins_enabled
            .insert(PLUGIN_MACRO.to_string(), true);
        assert!(app.page_visible(DashPage::Macros));
        // Si la page courante est masquee, le dashboard redirige vers Plugins.
        let ctx = test_ctx();
        app.dash_page = DashPage::Macros;
        app.config
            .settings
            .plugins_enabled
            .insert(PLUGIN_MACRO.to_string(), false);
        let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        assert_eq!(app.dash_page, DashPage::Plugins);
    }

    #[test]
    fn ambient_overlay_deferred_routing_requires_opaque_fullscreen() {
        let mut s = AppConfig::default_config().settings;
        s.plugins_enabled.insert(PLUGIN_AMBIENT.to_string(), true);
        s.ambient_scene_enabled = true;
        s.ambient_target = "overlay".into();
        s.ambient_transparent_bg = false;
        s.ambient_media_enabled = false;
        assert!(ambient_overlay_uses_deferred(&s, false));
        // Jamais en viewports embarques (backend sans fenetres natives).
        assert!(!ambient_overlay_uses_deferred(&s, true));
        // Fond transparent ou carte media : l'overlay garde la main (clics
        // sur les controles, transparence sur le fond d'ecran Windows).
        s.ambient_transparent_bg = true;
        assert!(!ambient_overlay_uses_deferred(&s, false));
        s.ambient_transparent_bg = false;
        s.ambient_media_enabled = true;
        assert!(!ambient_overlay_uses_deferred(&s, false));
        s.ambient_media_enabled = false;
        s.ambient_target = "screen".into();
        assert!(!ambient_overlay_uses_deferred(&s, false));
        s.ambient_target = "overlay".into();
        s.plugins_enabled.insert(PLUGIN_AMBIENT.to_string(), false);
        assert!(!ambient_overlay_uses_deferred(&s, false));
    }

    #[test]
    fn ambient_scenes_and_styled_nowplaying_render_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.settings
            .plugins_enabled
            .insert(PLUGIN_AMBIENT.to_string(), true);
        let mut app = PalisadesApp::for_test(cfg);
        app.media = MediaState {
            title: "Midnight City".into(),
            artist: "M83".into(),
            album: "Hurry Up".into(),
            app: "Spotify".into(),
            playing: true,
            position_s: 63.0,
            duration_s: 243.0,
            ..Default::default()
        };
        for (scene, _) in crate::window::ambient::SCENES {
            app.config.settings.ambient_scene = scene.to_string();
            let s = app.config.settings.clone();
            let media = app.media.clone();
            let cmd = app.media_cmd.clone();
            let out = test_frame(&ctx, (1280.0, 720.0), |ui| {
                crate::window::ambient::draw_ambient(
                    ui,
                    Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0)),
                    &s,
                    None,
                    &media,
                    None,
                    Some(&cmd),
                    1.0,
                    true,
                );
            });
            assert!(!out.shapes.is_empty(), "scene {} sans formes", scene);
        }
        // Scene personnalisee (base + surcharges de couleurs) et opacite de fondu.
        let mut custom = crate::core::config::CustomAmbientScene::from_settings(
            &app.config.settings,
            "t1",
            "Test",
        );
        custom.base = "rain2".into();
        custom.tint_color = "#FF00AA".into();
        app.config.settings.ambient_custom_scenes.push(custom);
        let eff = crate::window::ambient::apply_scene_ref(&app.config.settings, "custom:t1");
        assert_eq!(eff.ambient_scene, "rain2");
        assert_eq!(eff.ambient_tint_color, "#FF00AA");
        let media = app.media.clone();
        let cmd = app.media_cmd.clone();
        let out = test_frame(&ctx, (1280.0, 720.0), |ui| {
            crate::window::ambient::draw_ambient(
                ui,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0)),
                &eff,
                None,
                &media,
                None,
                Some(&cmd),
                0.5,
                false,
            );
        });
        assert!(!out.shapes.is_empty(), "scene custom sans formes");
        // Barre Now Playing stylee.
        let out = test_frame(&ctx, (760.0, 52.0), |ui| app.draw_nowplaying_bar(ui));
        assert!(!out.shapes.is_empty());
    }

    #[test]
    fn nowplaying_bar_renders_every_style_layout_and_size() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(rich_config());
        app.primary_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(2560.0, 1440.0));
        app.media.title = "A very long title that should truncate cleanly".into();
        app.media.artist = "Artist Name".into();
        app.media.app = "Brave.UserData.Profile1".into();
        app.media.playing = true;
        app.media.position_s = 70.0;
        app.media.duration_s = 240.0;
        for style in nowplaying::STYLES {
            for layout in ["Taskbar", "TaskbarSlim", "Compact"] {
                for (w, h) in [(240.0, 32.0), (580.0, 48.0), (1100.0, 110.0)] {
                    app.config.settings.nowplaying_style = style.to_string();
                    app.config.settings.nowplaying_layout = layout.to_string();
                    app.config.settings.nowplaying_bar_width = w;
                    app.config.settings.nowplaying_bar_height = h;
                    app.config.settings.nowplaying_bar_corner_radius = 24.0;
                    app.config.settings.nowplaying_bar_scale = 1.0;
                    let out = test_frame(&ctx, (w, h), |ui| app.draw_nowplaying_bar(ui));
                    assert!(
                        !out.shapes.is_empty(),
                        "barre {style}/{layout}/{w}x{h} sans formes"
                    );
                }
            }
        }
        // Barre étroite et personnalisée : aucun débordement de texte hors zone.
        app.config.settings.nowplaying_style = "Glass".into();
        app.config.settings.nowplaying_layout = "Taskbar".into();
        app.config.settings.nowplaying_bar_width = 240.0;
        app.config.settings.nowplaying_bar_height = 96.0;
        app.config.settings.nowplaying_bar_scale = 1.35;
        let out = test_frame(&ctx, (240.0, 96.0), |ui| app.draw_nowplaying_bar(ui));
        assert!(!out.shapes.is_empty(), "barre étirée 240x96 sans formes");
    }

    #[test]
    fn dashboard_pages_render_headless() {
        let ctx = test_ctx();
        let pages = [
            DashPage::Dashboard,
            DashPage::Containers,
            DashPage::Defaults,
            DashPage::DeskSettings,
            DashPage::Snapshots,
            DashPage::Themes,
            DashPage::Plugins,
            DashPage::Island,
            DashPage::Macros,
            DashPage::Ambient,
            DashPage::AppSettings,
        ];
        for page in pages {
            let mut app = PalisadesApp::for_test(rich_config());
            app.dash_page = page;
            let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
            let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
            assert!(!out.shapes.is_empty(), "page {:?} sans formes", page);
        }
        // Personnalisation : container puis chaque type de gadget.
        let mut app = PalisadesApp::for_test(rich_config());
        app.selected_container = Some(0);
        let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        assert!(!out.shapes.is_empty());
        for gi in 0..app.config.gadgets.len() {
            let mut app = PalisadesApp::for_test(rich_config());
            app.selected_gadget = Some(gi);
            let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
            assert!(!out.shapes.is_empty(), "gadget {} sans formes", gi);
        }
    }
    #[test]
    fn nowplaying_bar_menu_is_compact_without_duplicate_design_and_edit_targets_widget() {
        let ctx = test_ctx();
        let mut cfg = rich_config();
        cfg.settings.now_playing_bar = true;
        let mut app = PalisadesApp::for_test(cfg);
        let entries = app.np_bar_menu_entries();
        let labels: Vec<&str> = entries
            .iter()
            .filter_map(|e| match e {
                menu::Entry::Item(it) => Some(it.label.as_str()),
                menu::Entry::Separator => None,
            })
            .collect();
        assert_eq!(labels.iter().filter(|l| **l == "Design").count(), 1, "menu: {labels:?}");
        assert!(labels.contains(&"Media Source"));
        assert!(!labels.contains(&"Style"));
        let design = entries.iter().find_map(|e| match e {
            menu::Entry::Item(it) if it.label == "Design" => Some(&it.children),
            _ => None,
        });
        let design = design.expect("sous-menu Design");
        let dlabels: Vec<&str> = design
            .iter()
            .filter_map(|e| match e {
                menu::Entry::Item(it) => Some(it.label.as_str()),
                _ => None,
            })
            .collect();
        assert!(dlabels.contains(&"Layout") && dlabels.contains(&"Style"));
        let (_, h) = menu::popup_size(&ctx, &entries, 230.0);
        assert!(h <= 560.0, "menu barre trop haut ({h} px)");
        // Le menu reste utilisable sur un écran 768 px de haut.
        assert!(h + 40.0 <= 768.0);

        app.island_selected_widget = Some("Clock".to_string());
        app.selected_container = Some(0);
        assert!(app.apply_np_global_menu("np_edit"));
        assert!(app.dashboard_open);
        assert!(app.island_selected_widget.is_none());
        assert!(app.selected_container.is_none());
        assert!(matches!(app.dash_page, DashPage::DeskSettings));
    }

    #[test]
    fn nowplaying_widget_appearance_is_independent_from_taskbar_bar() {
        let s = crate::core::config::Settings::default();
        // Sans surcharge, le widget reprend l'apparence de la barre.
        let empty = serde_json::json!({});
        assert_eq!(
            nowplaying::NpAppearance::resolve(&empty, &s),
            nowplaying::NpAppearance::from_settings(&s)
        );
        // Modifier le widget (menu wnp_*) n'écrit que dans son custom.
        let mut custom = serde_json::json!({});
        let s_before = s.clone();
        assert!(nowplaying::apply_custom_menu_action(&mut custom, "wnp_style:Mica", &s));
        assert!(nowplaying::apply_custom_menu_action(&mut custom, "wnp_show_cover", &s));
        assert!(nowplaying::apply_custom_menu_action(&mut custom, "wnp_accent:#FF0000", &s));
        assert!(!nowplaying::apply_custom_menu_action(&mut custom, "np_style:Glass", &s));
        assert_eq!(s.nowplaying_style, s_before.nowplaying_style);
        assert_eq!(s.nowplaying_show_cover, s_before.nowplaying_show_cover);
        assert_eq!(s.nowplaying_accent_color, s_before.nowplaying_accent_color);
        let w = nowplaying::NpAppearance::resolve(&custom, &s);
        assert_eq!(w.style, "Mica");
        assert_eq!(w.show_cover, !s_before.nowplaying_show_cover);
        assert_eq!(w.accent_color, "#FF0000");
        // La barre de tâches garde l'apparence des réglages globaux.
        let bar = nowplaying::NpAppearance::from_settings(&s);
        assert_eq!(bar.style, s_before.nowplaying_style);
        assert_eq!(bar.show_cover, s_before.nowplaying_show_cover);
        // Les autres clés du custom (fond, rayon, en-tête) sont préservées.
        custom["radius"] = serde_json::json!(22.9);
        assert!(nowplaying::apply_custom_menu_action(&mut custom, "wnp_layout:Classic", &s));
        assert_eq!(custom["radius"], serde_json::json!(22.9));
        assert_eq!(custom["layout"], serde_json::json!("Classic"));
    }

    #[test]
    fn plugin_defaults_disable_island_and_macro_and_macro_page_renders() {
        use crate::core::config::{MacroEntry, Settings, PLUGIN_ISLAND, PLUGIN_MACRO};
        let s = Settings::default();
        assert!(!s.plugin_enabled(PLUGIN_ISLAND), "Dynamic Island plugin desactive par defaut");
        assert!(!s.plugin_enabled(PLUGIN_MACRO), "Macro plugin desactive par defaut");
        assert!(s.plugin_enabled("Clock"), "gadgets actifs par defaut");
        assert!(!s.island_enabled);
        let m = MacroEntry::default();
        assert!(m.enabled && m.action == "app");
        let ctx = test_ctx();
        let mut cfg = rich_config();
        let mut app = PalisadesApp::for_test(cfg.clone());
        app.dash_page = DashPage::Macros;
        let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        assert!(!out.shapes.is_empty(), "page Macros desactivee doit s'afficher");
        cfg.settings.plugins_enabled.insert(PLUGIN_MACRO.to_string(), true);
        let mut m = MacroEntry::default();
        m.name = "Open Notepad".into();
        m.hotkey = "Ctrl+Alt+K".into();
        m.action = "command".into();
        m.target = "echo palisades".into();
        cfg.macros.push(m);
        let mut app = PalisadesApp::for_test(cfg);
        app.dash_page = DashPage::Macros;
        let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        assert!(!out.shapes.is_empty(), "page Macros active doit s'afficher");
        assert_eq!(app.config.macros.len(), 1);
    }
    #[test]
    fn pressing_outside_creation_menu_starts_new_selection_rect_directly_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let start = Pos2::new(80.0, 80.0);
        let end = Pos2::new(260.0, 210.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(start), ev_btn(start, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(end)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(end, false)], |ui| app.overlay_frame(ui.ctx()));
        assert!(app.draw_rect_menu.is_some(), "menu de creation ouvert apres le trace");
        let menu_r = app.menu_rect.expect("rect du menu");
        let p = Pos2::new(1150.0, 620.0);
        assert!(!menu_r.contains(p), "point de test hors du menu");
        let _ = test_frame_events(&ctx, size, vec![ev_move(p)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(p), ev_btn(p, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        assert!(app.draw_rect_menu.is_none(), "le clic gauche hors menu ferme le menu");
        assert!(app.draw_rect.is_some(), "le meme appui demarre directement un nouveau trace");
        let end2 = Pos2::new(1250.0, 690.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(end2)], |ui| app.overlay_frame(ui.ctx()));
        let r = app.draw_rect.expect("rectangle en cours");
        assert!(r.1.x > 1200.0 && r.1.y > 650.0, "le nouveau rectangle suit la souris");
    }
    #[test]
    fn island_options_and_portal_render_headless() {
        let ctx = test_ctx();
        let mut cfg = rich_config();
        cfg.settings.island_enabled = true;
        cfg.settings.island_width = 420.0;
        cfg.settings.island_max_width = 600.0;
        cfg.settings.island_expand_up = true;
        cfg.settings.island_fade_ms = 120;
        cfg.settings.island_corner_radius = 16.0;
        cfg.settings.island_opacity = 80.0;
        cfg.settings.island_spring_stiffness = 320.0;
        cfg.settings.island_spring_bounce = 20;
        let cid = cfg.containers[0].id.clone();
        cfg.settings.island_widgets = vec!["Clock".into(), format!("ContainerPortal:{}", cid)];
        cfg.settings.island_portals.insert(
            cid.to_lowercase(),
            crate::core::config::ContainerPortalSettings {
                style: "Details".into(),
                icon_size: 32.0,
                columns: 0,
                gap: 6.0,
                show_labels: true,
                bg_opacity: 0.5,
            },
        );
        let mut app = PalisadesApp::for_test(cfg);
        app.island.expanded = true;
        app.island.pinned = true;
        app.island.index = 1;
        let _ = test_frame(&ctx, (420.0, 300.0), |ui| app.draw_island(ui));
        let out = test_frame(&ctx, (420.0, 300.0), |ui| app.draw_island(ui));
        assert!(!out.shapes.is_empty());
        app.dash_page = DashPage::Island;
        let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        app.dash_page = DashPage::Dashboard;
        app.island_selected_widget = Some(format!("ContainerPortal:{}", cid));
        let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        assert!(!out.shapes.is_empty());
        let entries = app.island_widget_menu_entries(&format!("ContainerPortal:{}", cid));
        assert!(entries
            .iter()
            .any(|e| matches!(e, menu::Entry::Item(mi) if mi.label == "Portal settings")));
    }

    #[test]
    fn nowplaying_bar_renders_headless() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(rich_config());
        app.media = MediaState {
            title: "Titre".into(),
            artist: "Artiste".into(),
            album: "Album".into(),
            app: "App".into(),
            playing: true,
            position_s: 30.0,
            duration_s: 120.0,
            ..Default::default()
        };
        let out = test_frame(&ctx, (580.0, 60.0), |ui| app.draw_nowplaying_bar(ui));
        assert!(!out.shapes.is_empty());
    }

    fn test_frame_events(
        ctx: &egui::Context,
        size: (f32, f32),
        events: Vec<egui::Event>,
        mut f: impl FnMut(&mut egui::Ui),
    ) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(size.0, size.1))),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| f(ui));
        out.textures_delta.clear();
        out
    }

    fn ev_move(pos: Pos2) -> egui::Event {
        egui::Event::PointerMoved(pos)
    }

    fn ev_btn(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }
    }

    fn click_overlay(ctx: &egui::Context, app: &mut PalisadesApp, size: (f32, f32), pos: Pos2) {
        // Les widgets des Areas egui demandent deux frames de chauffe avant le hit-test.
        let _ = test_frame_events(ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(ctx, size, vec![ev_move(pos), ev_btn(pos, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(ctx, size, vec![ev_btn(pos, false)], |ui| {
            app.overlay_frame(ui.ctx())
        });
    }

    #[test]
    fn container_loupe_chevron_clickable_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.x = 100.0;
            c.y = 100.0;
            c.width = 320.0;
            c.height = 180.0;
            c.is_expanded = true;
            c.auto_hide = false;
            c.is_curtain_mode = false;
            c.show_title = true;
            c.shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let id = app.config.containers[0].id.clone();
        // Header widgets: frame = (x+7, y+7), items : espace 2, menu 34, loupe 30, titre 30...
        let search_pos = Pos2::new(100.0 + 7.0 + 2.0 + 34.0 + 15.0, 100.0 + 7.0 + 15.0);
        click_overlay(&ctx, &mut app, size, search_pos);
        assert!(app.search_open.contains(&id), "clic loupe ouvre la recherche");
        // Frame de stabilisation : le champ prend le focus.
        let _ = test_frame_events(&ctx, size, vec![], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![egui::Event::Text("alpha".into())], |ui| {
            app.overlay_frame(ui.ctx())
        });
        assert_eq!(app.config.containers[0].filter_pattern, "alpha");
        assert!(app.config.containers[0].filter_enabled);
        // Échap ferme et vide le filtre.
        let _ = test_frame_events(
            &ctx,
            size,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
            |ui| app.overlay_frame(ui.ctx()),
        );
        assert!(!app.search_open.contains(&id));
        assert!(app.config.containers[0].filter_pattern.is_empty());
        assert!(!app.config.containers[0].filter_enabled);
        // Chevron : replie + AutoHide, puis 2e clic rouvre et désactive AutoHide.
        let fw: f32 = 320.0 - 14.0;
        // Chevron tout à droite (marge droite 2 px).
        let title_w = (fw - 2.0 - 34.0 - 30.0 - 34.0 - 2.0).max(10.0);
        let chev_pos = Pos2::new(
            100.0 + 7.0 + 2.0 + 34.0 + 30.0 + title_w + 17.0,
            100.0 + 7.0 + 15.0,
        );
        click_overlay(&ctx, &mut app, size, chev_pos);
        assert!(app.config.containers[0].auto_hide, "chevron replie");
        assert!(!app.config.containers[0].is_expanded);
        click_overlay(&ctx, &mut app, size, chev_pos);
        assert!(!app.config.containers[0].auto_hide, "2e clic rouvre");
        assert!(app.config.containers[0].is_expanded);
    }

    #[test]
    fn container_chevron_close_stays_closed_under_pointer_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.x = 100.0;
            c.y = 100.0;
            c.width = 320.0;
            c.height = 180.0;
            c.collapsed_height = 40.0;
            c.is_expanded = true;
            c.auto_hide = false;
            c.is_curtain_mode = false;
            c.show_title = true;
            c.shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let id = app.config.containers[0].id.clone();
        let fw: f32 = 320.0 - 14.0;
        let title_w = (fw - 2.0 - 34.0 - 30.0 - 34.0 - 2.0).max(10.0);
        let chev_pos = Pos2::new(
            100.0 + 7.0 + 2.0 + 34.0 + 30.0 + title_w + 17.0,
            100.0 + 7.0 + 15.0,
        );
        click_overlay(&ctx, &mut app, size, chev_pos);
        assert!(app.config.containers[0].auto_hide, "chevron replie");
        assert!(!app.config.containers[0].is_expanded);
        assert!(app.container_suppressed.contains(&id));
        // Souris maintenue sur le conteneur : il reste replié (l'AutoHide
        // ne doit pas le rouvrir au survol).
        for _ in 0..3 {
            let _ = test_frame_events(&ctx, size, vec![ev_move(chev_pos)], |ui| {
                app.overlay_frame(ui.ctx())
            });
        }
        assert!(
            !app.config.containers[0].is_expanded,
            "ne doit pas se rouvrir tant que la souris reste dessus"
        );
        // Souris sortie puis revenue : le survol rouvre normalement.
        let _ = test_frame_events(&ctx, size, vec![ev_move(Pos2::new(10.0, 10.0))], |ui| {
            app.overlay_frame(ui.ctx())
        });
        assert!(!app.container_suppressed.contains(&id));
        assert!(!app.config.containers[0].is_expanded);
        let _ = test_frame_events(&ctx, size, vec![ev_move(chev_pos)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        assert!(
            app.config.containers[0].is_expanded,
            "survol après sortie rouvre le conteneur"
        );
    }

    #[test]
    fn container_header_title_centered_in_header_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.name = "Centered".into();
            c.x = 100.0;
            c.y = 100.0;
            c.width = 320.0;
            c.height = 180.0;
            c.is_expanded = true;
            c.auto_hide = false;
            c.is_curtain_mode = false;
            c.show_title = true;
            c.title_font_size = 14.0;
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let out = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let mut found = None;
        for cs in &out.shapes {
            if let egui::Shape::Text(t) = &cs.shape {
                if t.angle.abs() < 0.01 && t.galley.text().contains("Centered") {
                    let center = t.pos + t.galley.rect.center().to_vec2();
                    found = Some(center);
                }
            }
        }
        let center = found.expect("titre du header dessiné");
        // Header 34 px : cadre à y+7, centre vertical = y+7+17 = 124 ; centre
        // horizontal = x + width/2 = 260.
        assert!(
            (center.x - 260.0).abs() < 2.0,
            "titre centré horizontalement : x={}",
            center.x
        );
        assert!(
            (center.y - 124.0).abs() < 2.0,
            "titre centré verticalement dans le header : y={}",
            center.y
        );
    }

    #[test]
    fn collapsed_container_same_height_as_header_keeps_rounded_bottom_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.x = 100.0;
            c.y = 100.0;
            c.width = 200.0;
            c.height = 300.0;
            c.collapsed_height = 49.0;
            c.auto_hide = true;
            c.is_expanded = false;
            c.is_curtain_mode = false;
            c.corner_radius = 12.0;
            c.rounded_corners = true;
            c.show_title = true;
            c.show_border = true;
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let out = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let mut rounded_bottom_header = false;
        for cs in &out.shapes {
            if let egui::Shape::Rect(r) = &cs.shape {
                let cr = r.corner_radius;
                if cr.nw == 12
                    && cr.ne == 12
                    && cr.sw == 12
                    && cr.se == 12
                    && (r.rect.height() - 35.0).abs() < 1.5
                    && r.rect.width() > 150.0
                {
                    rounded_bottom_header = true;
                }
            }
        }
        assert!(
            rounded_bottom_header,
            "header replié de la taille du header : les 4 coins doivent être arrondis"
        );
    }

    #[test]
    fn curtain_panel_drags_along_edge_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.x = 100.0;
            c.y = 150.0;
            c.width = 320.0;
            c.height = 200.0;
            c.is_curtain_mode = true;
            c.is_curtain_pinned = true;
            c.curtain_direction = "LeftToRight".into();
            c.is_expanded = true;
            c.auto_hide = false;
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let id = app.config.containers[0].id.clone();
        app.open_curtains.insert(id);
        let (rx, ry, _rw, _rh) = overlay::container_rect(&app.config.containers[0], true, size.0, size.1, size.1);
        let start = Pos2::new(rx + 7.0 + 80.0, ry + 7.0 + 15.0);
        let end = Pos2::new(start.x, start.y + 40.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(start), ev_btn(start, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(end)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(end, false)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        assert!(
            (app.config.containers[0].y - 190.0).abs() < 3.0,
            "curtain déplacé le long de son bord : y={}",
            app.config.containers[0].y
        );
    }

    #[test]
    fn collapsed_container_chevron_clickable_not_stolen_by_resize_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.x = 100.0;
            c.y = 100.0;
            c.width = 200.0;
            c.height = 300.0;
            c.collapsed_height = 40.0;
            c.auto_hide = false;
            c.is_expanded = false;
            c.is_curtain_mode = false;
            c.show_title = true;
            c.show_resize_handle = true;
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        // Chevron tout à droite du header replié : frame right = x+width-7 ;
        // centre = right - 2 - 17. On clique dans la zone où le grip resize
        // chevauchait auparavant le chevron.
        let chev_pos = Pos2::new(
            100.0 + 200.0 - 7.0 - 2.0 - 17.0,
            100.0 + 7.0 + 15.0,
        );
        click_overlay(&ctx, &mut app, size, chev_pos);
        assert!(
            !app.config.containers[0].auto_hide && app.config.containers[0].is_expanded,
            "le clic sur le chevron replié doit rouvrir le conteneur"
        );
    }

    #[test]
    fn bottom_curtain_closed_uses_normal_header_style_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.name = "Bottom".into();
            c.x = 300.0;
            c.y = 0.0;
            c.width = 300.0;
            c.height = 300.0;
            c.collapsed_height = 40.0;
            c.curtain_open_height = 250.0;
            c.is_curtain_mode = true;
            c.is_curtain_pinned = false;
            c.curtain_direction = "BottomToTop".into();
            c.is_expanded = true;
            c.auto_hide = false;
            c.show_title = true;
            c.show_border = false;
            c.body_gradient_enabled = false;
            c.header_gradient_enabled = false;
            c.body_color = "#FF112233".into();
            c.header_color = "#FFAA0000".into();
            c.title_font_size = 14.0;
            c.shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        app.open_curtains.clear();
        // Curseur reel hors de l'onglet : le test ne doit pas dependre de la
        // position de la souris a l'ecran (survol d'un curtain = ouverture).
        dwm::set_test_cursor(Some((-10000.0, -10000.0)));
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let out = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        dwm::set_test_cursor(None);
        let wb = overlay_work_bottom(size.1);
        let (rx, ry, rw, rh) = overlay::container_rect(&app.config.containers[0], false, size.0, size.1, wb);
        assert_eq!(rh, 52.0);
        assert!((ry + rh - wb).abs() < 0.01);
        let mut title_center = None;
        let mut has_arrow_tab = false;
        let mut has_alpha = false;
        let mut header_fill = false;
        let header_col = theme::parse_color("#FFAA0000", 1.0);
        for cs in &out.shapes {
            match &cs.shape {
                egui::Shape::Text(t) => {
                    let txt = t.galley.text();
                    if txt.contains("Bottom") {
                        title_center = Some(t.pos + t.galley.rect.center().to_vec2());
                    }
                    if txt.contains('⌃') {
                        has_arrow_tab = true;
                    }
                    if txt.contains("Alpha") {
                        has_alpha = true;
                    }
                }
                egui::Shape::Rect(r) => {
                    if r.fill == header_col && r.rect.width() > 250.0 {
                        header_fill = true;
                    }
                }
                _ => {}
            }
        }
        let center = title_center.expect("titre du header standard dessiné");
        assert!(
            (center.x - (rx + rw * 0.5)).abs() < 2.0,
            "titre centré horizontalement dans le header du curtain bas : x={}",
            center.x
        );
        assert!(
            (center.y - (ry + 7.0 + 17.0)).abs() < 2.0,
            "titre centré verticalement dans le header 34 px : y={}",
            center.y
        );
        assert!(!has_arrow_tab, "plus d'ancien onglet ⌃ Name");
        assert!(!has_alpha, "contenu masqué quand le curtain bas est fermé");
        assert!(!header_fill, "header transparent fermé comme le .NET (fond du corps)");
    }

    #[test]
    fn bottom_curtain_drags_horizontally_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.name = "Bottom".into();
            c.x = 300.0;
            c.y = 0.0;
            c.width = 300.0;
            c.height = 300.0;
            c.collapsed_height = 40.0;
            c.curtain_open_height = 250.0;
            c.is_curtain_mode = true;
            c.is_curtain_pinned = true;
            c.curtain_direction = "BottomToTop".into();
            c.is_expanded = true;
            c.auto_hide = false;
            c.show_title = true;
            c.shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let wb = overlay_work_bottom(size.1);
        let (rx, ry, _, _) = overlay::container_rect(&app.config.containers[0], true, size.0, size.1, wb);
        let start = Pos2::new(rx + 7.0 + 80.0, ry + 7.0 + 15.0);
        let end = Pos2::new(start.x + 120.0, start.y);
        let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(start), ev_btn(start, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(end)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(end, false)], |ui| app.overlay_frame(ui.ctx()));
        assert_eq!(app.config.containers[0].curtain_direction, "BottomToTop");
        assert!(
            (app.config.containers[0].x - 420.0).abs() < 3.0,
            "curtain bas déplacé horizontalement : x={}",
            app.config.containers[0].x
        );
    }

    #[test]
    fn classic_container_can_be_resized_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.name = "Classic".into();
            c.x = 100.0;
            c.y = 100.0;
            c.width = 400.0;
            c.height = 300.0;
            c.is_curtain_mode = false;
            c.is_expanded = true;
            c.auto_hide = false;
            c.show_title = true;
            c.show_resize_handle = true;
            c.shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let fx = 100.0 + 7.0;
        let fy = 100.0 + 7.0;
        let fw = 400.0 - 14.0;
        let fh = 300.0 - 14.0;
        let start = Pos2::new(fx + fw - 9.0, fy + fh - 9.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(start), ev_btn(start, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        // Petits pas souris (4 px/frame) : l'aimant sur la grille ne doit pas
        // ramener la taille à la valeur précédente à chaque frame.
        for i in 1..=20 {
            let p = Pos2::new(start.x + 4.0 * i as f32, start.y + 3.0 * i as f32);
            let _ = test_frame_events(&ctx, size, vec![ev_move(p)], |ui| app.overlay_frame(ui.ctx()));
        }
        let end = Pos2::new(start.x + 80.0, start.y + 60.0);
        let _ = test_frame_events(&ctx, size, vec![ev_btn(end, false)], |ui| app.overlay_frame(ui.ctx()));
        assert!(
            app.config.containers[0].width >= 460.0 && app.config.containers[0].height >= 350.0,
            "conteneur classique redimensionné : {}x{}",
            app.config.containers[0].width,
            app.config.containers[0].height
        );
        // Bord gauche (bande 6 px) : élargit vers la gauche et déplace X.
        let cx = app.config.containers[0].x;
        let cy = app.config.containers[0].y;
        let cw = app.config.containers[0].width;
        let left_start = Pos2::new(cx + 7.0 + 3.0, cy + 7.0 + 120.0);
        let left_end = Pos2::new(left_start.x - 40.0, left_start.y);
        let _ = test_frame_events(&ctx, size, vec![ev_move(left_start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(left_start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(left_start), ev_btn(left_start, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(left_end)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(left_end, false)], |ui| app.overlay_frame(ui.ctx()));
        assert!(
            app.config.containers[0].width >= cw + 35.0 && app.config.containers[0].x <= cx - 35.0,
            "bord gauche : x={} width={}",
            app.config.containers[0].x,
            app.config.containers[0].width
        );
    }

    #[test]
    fn duplicate_without_shortcuts_clears_items_headless() {
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        cfg.containers[0].shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
        let mut app = PalisadesApp::for_test(cfg);
        let _ = app.apply_container_menu_action(0, ContainerMenuAction::DuplicateWithoutShortcuts);
        assert_eq!(app.config.containers.len(), 2);
        assert!(app.config.containers[1].shortcuts.is_empty());
        let _ = app.apply_container_menu_action(0, ContainerMenuAction::Duplicate);
        assert_eq!(app.config.containers.len(), 3);
        assert_eq!(app.config.containers[2].shortcuts.len(), 1);
    }

    #[test]
    fn container_header_controls_can_be_hidden_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.x = 100.0;
            c.y = 100.0;
            c.width = 400.0;
            c.height = 300.0;
            c.auto_hide = false;
            c.is_expanded = true;
            c.show_title = true;
            c.show_hamburger = false;
            c.show_search = false;
            c.show_collapse_button = false;
            c.shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame_events(&ctx, size, vec![ev_move(Pos2::new(1000.0, 600.0))], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(Pos2::new(1000.0, 600.0))], |ui| app.overlay_frame(ui.ctx()));
        // Zone du hamburger et de la loupe dans le header : rien ne doit s'ouvrir.
        let menu_pos = Pos2::new(100.0 + 7.0 + 2.0 + 17.0, 100.0 + 7.0 + 15.0);
        click_overlay(&ctx, &mut app, size, menu_pos);
        assert!(app.menu_for.is_none(), "hamburger masqué ne doit pas ouvrir le menu");
        assert!(app.search_open.is_empty(), "loupe masquée ne doit pas ouvrir la recherche");
    }

    #[test]
    fn recycle_bin_overlay_icon_controlled_by_defaults_headless() {
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.defaults.show_recycle_bin = false;
        let mut app = PalisadesApp::for_test(cfg);
        app.refresh_desktop_icons(1280.0, 720.0);
        assert!(
            !app.desktop_icons.iter().any(|i| is_recycle_bin_path(&i.path)),
            "corbeille masquée quand l'option est désactivée"
        );
        app.config.defaults.show_recycle_bin = true;
        app.refresh_desktop_icons(1280.0, 720.0);
        let rb = app
            .desktop_icons
            .iter()
            .find(|i| is_recycle_bin_path(&i.path))
            .expect("corbeille affichée quand l'option est activée");
        assert_eq!(rb.item.display_name(), "Recycle Bin");
        // Suppr ne doit jamais tenter de supprimer l'icône virtuelle Corbeille.
        app.delete_desktop_paths(&[RECYCLE_BIN_PATH.to_string()]);
        assert!(app.desktop_icons.iter().any(|i| is_recycle_bin_path(&i.path)));
    }

    #[test]
    fn bottom_curtain_can_be_resized_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.name = "Bottom".into();
            c.x = 300.0;
            c.y = 0.0;
            c.width = 300.0;
            c.height = 300.0;
            c.collapsed_height = 40.0;
            c.curtain_open_height = 250.0;
            c.is_curtain_mode = true;
            c.is_curtain_pinned = true;
            c.curtain_direction = "BottomToTop".into();
            c.is_expanded = true;
            c.auto_hide = false;
            c.show_title = true;
            c.show_resize_handle = true;
            c.shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let wb = overlay_work_bottom(size.1);
        let (rx, ry, rw, rh) = overlay::container_rect(&app.config.containers[0], true, size.0, size.1, wb);
        // Curtain ancré en bas : bande haute 6 px (tirer vers le haut agrandit) et
        // bande droite 6 px (tirer vers la droite élargit), cadre = rect shrink 7.
        let fx = rx + 7.0;
        let fy = ry + 7.0;
        let fwid = rw - 14.0;
        let fh = rh - 14.0;
        let top_start = Pos2::new(fx + fwid - 60.0, fy + 3.0);
        let top_end = Pos2::new(top_start.x, top_start.y - 100.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(top_start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(top_start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(top_start), ev_btn(top_start, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(top_end)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(top_end, false)], |ui| app.overlay_frame(ui.ctx()));
        assert!(
            (app.config.containers[0].curtain_open_height - 350.0).abs() < 3.0,
            "hauteur ouverte agrandie : {}",
            app.config.containers[0].curtain_open_height
        );
        let (rx, ry, rw, rh) = overlay::container_rect(&app.config.containers[0], true, size.0, size.1, wb);
        let fx = rx + 7.0;
        let fy = ry + 7.0;
        let right_start = Pos2::new(fx + (rw - 14.0) - 3.0, fy + 60.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(right_start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(right_start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(right_start), ev_btn(right_start, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        // Mouvements réalistes par petits pas (4 px/frame) : la largeur ne doit
        // pas être ramenée au pas d'icônes à chaque frame.
        for i in 1..=10 {
            let p = Pos2::new(right_start.x + 4.0 * i as f32, right_start.y);
            let _ = test_frame_events(&ctx, size, vec![ev_move(p)], |ui| app.overlay_frame(ui.ctx()));
        }
        let right_end = Pos2::new(right_start.x + 40.0, right_start.y);
        let _ = test_frame_events(&ctx, size, vec![ev_btn(right_end, false)], |ui| app.overlay_frame(ui.ctx()));
        assert!(
            (app.config.containers[0].width - 340.0).abs() < 3.0,
            "largeur agrandie : {}",
            app.config.containers[0].width
        );
    }

    #[test]
    fn side_curtains_can_be_resized_both_axes_headless() {
        let size = (1280.0, 720.0);
        for direction in ["RightToLeft", "LeftToRight"] {
            let ctx = test_ctx();
            let mut cfg = AppConfig::default_config();
            cfg.containers.truncate(1);
            {
                let c = &mut cfg.containers[0];
                c.name = "Side".into();
                c.x = 200.0;
                c.y = 100.0;
                c.width = 300.0;
                c.height = 300.0;
                c.is_curtain_mode = true;
                c.is_curtain_pinned = true;
                c.curtain_direction = direction.into();
                c.curtain_open_width = 300.0;
                c.is_expanded = true;
                c.auto_hide = false;
                c.show_title = true;
                c.show_resize_handle = true;
                c.shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
            }
            let mut app = PalisadesApp::for_test(cfg);
            let (rx, ry, rw, rh) = overlay::container_rect(&app.config.containers[0], true, size.0, size.1, size.1);
            let fx = rx + 7.0;
            let fy = ry + 7.0;
            let fwid = rw - 14.0;
            let fh = rh - 14.0;
            // Bord intérieur : droite pour LeftToRight, gauche pour RightToLeft.
            let inner_x = if direction == "LeftToRight" { fx + fwid - 3.0 } else { fx + 3.0 };
            let dx = if direction == "LeftToRight" { 6.0 } else { -6.0 };
            let start = Pos2::new(inner_x, fy + fh * 0.5);
            let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
            let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
            let _ = test_frame_events(&ctx, size, vec![ev_move(start), ev_btn(start, true)], |ui| {
                app.overlay_frame(ui.ctx())
            });
            for i in 1..=10 {
                let p = Pos2::new(start.x + dx * i as f32, start.y);
                let _ = test_frame_events(&ctx, size, vec![ev_move(p)], |ui| app.overlay_frame(ui.ctx()));
            }
            let end = Pos2::new(start.x + dx * 10.0, start.y);
            let _ = test_frame_events(&ctx, size, vec![ev_btn(end, false)], |ui| app.overlay_frame(ui.ctx()));
            assert!(
                (app.config.containers[0].curtain_open_width - 360.0).abs() < 3.0,
                "{direction} : largeur ouverte agrandie = {}",
                app.config.containers[0].curtain_open_width
            );
            // Bord bas : agrandit la longueur de la bande/header (hauteur).
            let (rx, ry, rw, rh) = overlay::container_rect(&app.config.containers[0], true, size.0, size.1, size.1);
            let fx = rx + 7.0;
            let fy = ry + 7.0;
            let fwid = rw - 14.0;
            let fh = rh - 14.0;
            let b_start = Pos2::new(fx + fwid * 0.5, fy + fh - 3.0);
            let _ = test_frame_events(&ctx, size, vec![ev_move(b_start)], |ui| app.overlay_frame(ui.ctx()));
            let _ = test_frame_events(&ctx, size, vec![ev_move(b_start)], |ui| app.overlay_frame(ui.ctx()));
            let _ = test_frame_events(&ctx, size, vec![ev_move(b_start), ev_btn(b_start, true)], |ui| {
                app.overlay_frame(ui.ctx())
            });
            for i in 1..=10 {
                let p = Pos2::new(b_start.x, b_start.y + 8.0 * i as f32);
                let _ = test_frame_events(&ctx, size, vec![ev_move(p)], |ui| app.overlay_frame(ui.ctx()));
            }
            let b_end = Pos2::new(b_start.x, b_start.y + 80.0);
            let _ = test_frame_events(&ctx, size, vec![ev_btn(b_end, false)], |ui| app.overlay_frame(ui.ctx()));
            assert!(
                (app.config.containers[0].height - 380.0).abs() < 3.0,
                "{direction} : hauteur = {}",
                app.config.containers[0].height
            );
        }
    }

    #[test]
    fn curtain_side_layout_vertical_title_chevron_and_open_click_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.name = "Side".into();
            c.x = 1280.0 - 48.0;
            c.y = 100.0;
            c.width = 48.0;
            c.height = 300.0;
            c.is_curtain_mode = true;
            c.is_curtain_pinned = true;
            c.curtain_direction = "RightToLeft".into();
            c.curtain_open_width = 300.0;
            c.show_title = true;
            c.auto_hide = false;
            c.is_expanded = true;
            c.shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let out = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let mut rotated = false;
        for cs in &out.shapes {
            if let egui::Shape::Text(t) = &cs.shape {
                if (t.angle.abs() - std::f32::consts::FRAC_PI_2).abs() < 0.01
                    && t.galley.text().contains("Side")
                {
                    rotated = true;
                }
            }
        }
        assert!(rotated, "titre curtain latéral tourné à 90°");
        // Chevron tout à droite de la barre de contrôle du contenu.
        let chev_pos = Pos2::new(
            1280.0 - 7.0 - 34.0 - 2.0 - 17.0,
            100.0 + 7.0 + 15.0,
        );
        app.open_curtains.insert(app.config.containers[0].id.clone());
        click_overlay(&ctx, &mut app, size, chev_pos);
        assert!(
            !app.config.containers[0].is_curtain_pinned,
            "clic chevron désépingle le curtain"
        );
        let cid = app.config.containers[0].id.clone();
        assert!(
            !app.open_curtains.contains(&cid) && app.curtain_suppressed.contains(&cid),
            "désépinglé au clic = refermé et bloqué au survol"
        );
        app.curtain_suppressed.remove(&cid);
        // Curtain fermé non épinglé : un clic sur la bande l'ouvre.
        app.config.containers[0].is_curtain_pinned = false;
        app.open_curtains.clear();
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        click_overlay(&ctx, &mut app, size, Pos2::new(1280.0 - 24.0, 150.0));
        assert!(
            app.open_curtains.contains(&app.config.containers[0].id),
            "clic sur la bande ouvre le curtain"
        );
    }

    #[test]
    fn classic_container_double_click_title_renames_directly_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.name = "New Container".into();
            c.x = 100.0;
            c.y = 100.0;
            c.width = 420.0;
            c.height = 300.0;
            c.auto_hide = false;
            c.is_expanded = true;
            c.show_title = true;
            c.shortcuts.clear();
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        // Double-clic au centre du header (titre).
        let pos = Pos2::new(310.0, 117.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        for _ in 0..2 {
            let _ = test_frame_events(&ctx, size, vec![ev_btn(pos, true)], |ui| app.overlay_frame(ui.ctx()));
            let _ = test_frame_events(&ctx, size, vec![ev_btn(pos, false)], |ui| app.overlay_frame(ui.ctx()));
        }
        assert_eq!(
            app.editing_title.as_ref().map(|(i, _)| *i),
            Some(0),
            "double-clic sur le titre ouvre le renommage"
        );
        // Frame de focus + selection : taper remplace directement le nom.
        let _ = test_frame_events(&ctx, size, vec![], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![egui::Event::Text("Violet".into())], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let key = |k: egui::Key| egui::Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        let _ = test_frame_events(&ctx, size, vec![key(egui::Key::Enter)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        assert_eq!(app.config.containers[0].name, "Violet");
        assert!(app.editing_title.is_none(), "Entree valide le renommage");
    }

    #[test]
    fn container_search_keeps_container_open_when_mouse_leaves_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.id = "search-keep".into();
            c.name = "Search".into();
            c.x = 100.0;
            c.y = 100.0;
            c.width = 300.0;
            c.height = 250.0;
            c.is_expanded = true;
            c.auto_hide = true;
            c.auto_hide_delay_ms = 0.0;
            c.show_search = true;
            c.is_android_folder = false;
            c.shortcuts = vec![Item { name: "Alpha".into(), ..Default::default() }];
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        app.search_open.insert("search-keep".into());
        app.search_activity.insert("search-keep".into(), Instant::now());
        app.config.containers[0].filter_pattern = "alp".into();
        app.config.containers[0].filter_enabled = true;
        // Souris loin du conteneur : il doit rester ouvert tant que la recherche est active.
        let out = Pos2::new(1000.0, 600.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(out)], |ui| app.overlay_frame(ui.ctx()));
        assert!(app.config.containers[0].is_expanded, "recherche ouverte garde le conteneur ouvert");
        assert!(app.search_open.contains("search-keep"));
        // Recherche fermee : le conteneur se replie de nouveau.
        app.search_open.remove("search-keep");
        app.search_activity.remove("search-keep");
        let _ = test_frame_events(&ctx, size, vec![ev_move(out)], |ui| app.overlay_frame(ui.ctx()));
        assert!(!app.config.containers[0].is_expanded, "sans recherche il se replie");
    }

    #[test]
    fn relock_reencrypts_shortcuts_and_clears_plaintext() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        let pw = "secret42";
        let enc = {
            let c = &mut cfg.containers[0];
            c.id = "priv".into();
            c.name = "Priv".into();
            c.password_hash = crate::platform::crypto::hash_password(pw);
            c.is_password_locked = true;
            c.shortcuts = vec![Item { name: "SecretApp".into(), ..Default::default() }];
            let json = serde_json::to_string(&c.shortcuts).unwrap();
            let e = crate::platform::crypto::encrypt_string(&json, pw);
            c.encrypted_shortcuts = Some(e.clone());
            c.shortcuts.clear();
            e
        };
        let mut app = PalisadesApp::for_test(cfg);
        app.unlocked.insert("priv".into());
        app.unlocked_at.insert("priv".into(), Instant::now());
        app.unlocked_pw.insert("priv".into(), pw.into());
        app.config.containers[0].shortcuts =
            vec![Item { name: "SecretApp2".into(), ..Default::default() }];
        app.config.containers[0].encrypted_shortcuts = None;
        app.relock_container(0);
        assert!(!app.unlocked.contains("priv"));
        assert!(app.config.containers[0].shortcuts.is_empty());
        let enc_new = app.config.containers[0].encrypted_shortcuts.clone().expect("re-chiffre");
        let plain = crate::platform::crypto::decrypt_string(&enc_new, pw).expect("dechiffrable");
        assert!(plain.contains("SecretApp2"));
        let _ = enc;
        let _ = ctx;
    }

    #[test]
    fn shortcut_theme_violet_colors_shortcuts() {
        let violet = crate::core::theme::shortcut_color("violet").expect("violet");
        assert_eq!((violet.r(), violet.g(), violet.b()), (0xC0, 0x84, 0xFC));
        assert!(crate::core::theme::shortcut_color("").is_none());
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.settings.shortcut_theme = "violet".into();
        cfg.containers[0].shortcuts = vec![Item { name: "App".into(), ..Default::default() }];
        let mut app = PalisadesApp::for_test(cfg);
        let out = test_frame(&ctx, (1280.0, 720.0), |ui| app.overlay_frame(ui.ctx()));
        assert!(!out.shapes.is_empty());
    }

    #[test]
    fn shortcut_theme_custom_color_and_adjustments() {
        use crate::core::theme::{
            adjust_shortcut_color, hsv_to_rgb, parse_color, resolve_shortcut_color, rgb_to_hsv,
        };
        let (h, s, v) = rgb_to_hsv(0x60, 0xA5, 0xFA);
        let (r, g, b) = hsv_to_rgb(h, s, v);
        assert_eq!((r, g, b), (0x60, 0xA5, 0xFA));
        let c = resolve_shortcut_color("custom", "#FF0000", 0.0, 0.0, 0.0).unwrap();
        assert_eq!((c.r(), c.g(), c.b()), (255, 0, 0));
        assert!(resolve_shortcut_color("off", "#FF0000", 0.0, 0.0, 0.0).is_none());
        let c = resolve_shortcut_color("custom", "#FF0000", 120.0, 0.0, 0.0).unwrap();
        assert_eq!((c.r(), c.g(), c.b()), (0, 255, 0));
        let c = resolve_shortcut_color("custom", "#FFFFFF", 0.0, 0.0, -50.0).unwrap();
        assert_eq!((c.r(), c.g(), c.b()), (128, 128, 128));
        let c = adjust_shortcut_color(parse_color("#FF0000", 1.0), 0.0, -100.0, 0.0);
        assert_eq!((c.r(), c.g(), c.b()), (255, 255, 255));
        // Surcharge par conteneur + "off" qui coupe le theme global.
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        cfg.settings.shortcut_theme = "violet".into();
        cfg.settings.shortcut_brightness = 10.0;
        let app = PalisadesApp::for_test(cfg);
        let violet = app.resolve_shortcut_theme(&app.config.containers[0]).unwrap();
        assert!(violet.r() > 0xC0);
        let mut c = app.config.containers[0].clone();
        c.shortcut_theme = "off".into();
        assert!(app.resolve_shortcut_theme(&c).is_none());
        c.shortcut_theme = "custom".into();
        c.shortcut_color = "#00FF00".into();
        let g = app.resolve_shortcut_theme(&c).unwrap();
        assert_eq!((g.r(), g.g(), g.b()), (0, 255, 0));
    }

    #[test]
    fn private_box_locked_hashes_hide_desktop_shortcut() {
        let mut c = Container::default();
        c.is_password_locked = true;
        c.shortcuts = vec![Item {
            name: "Game".into(),
            shortcut_path: "C:\\Users\\volka\\Desktop\\Game.lnk".into(),
            target_path: "C:\\Games\\Game.exe".into(),
            ..Default::default()
        }];
        c.locked_path_hashes = c.current_path_hashes();
        c.shortcuts.clear();
        let hashes = private_locked_path_hashes(&[c.clone()]);
        assert!(hashes.contains(&crypto::hash_path("c:\\users\\volka\\desktop\\game.lnk")));
        assert!(hashes.contains(&crypto::hash_path("C:\\Games\\Game.exe")));
        assert!(!hashes.contains(&crypto::hash_path("C:\\Users\\volka\\Desktop\\Other.lnk")));
        c.locked_path_hashes.clear();
        assert!(private_locked_path_hashes(&[c]).is_empty());
    }

    #[test]
    fn shortcut_drop_on_locked_private_box_keeps_source_intact() {
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut src = Container::default();
        src.id = "drag-src".into();
        src.name = "Source".into();
        src.x = 10.0;
        src.y = 10.0;
        src.width = 300.0;
        src.height = 200.0;
        src.is_expanded = true;
        src.is_visible = true;
        src.shortcuts.push(Item {
            name: "Alpha".into(),
            ..Default::default()
        });
        cfg.containers.push(src);
        let mut locked = Container::default();
        locked.id = "drag-pbx".into();
        locked.name = "Private Box".into();
        locked.x = 500.0;
        locked.y = 10.0;
        locked.width = 300.0;
        locked.height = 200.0;
        locked.is_expanded = true;
        locked.is_visible = true;
        locked.is_password_locked = true;
        locked.password_hash = "hash".into();
        locked.encrypted_shortcuts = Some("enc".into());
        cfg.containers.push(locked);
        let mut app = PalisadesApp::for_test(cfg);
        app.container_content_rects.insert(
            0,
            Rect::from_min_max(Pos2::new(10.0, 40.0), Pos2::new(310.0, 210.0)),
        );
        app.container_item_rects.insert(
            0,
            vec![(0, Rect::from_min_max(Pos2::new(20.0, 50.0), Pos2::new(80.0, 100.0)))],
        );
        app.finish_shortcut_drag(
            &ShortcutDrag {
                source: 0,
                indices: vec![0],
                start: Pos2::new(40.0, 60.0),
                pos: Pos2::new(650.0, 100.0),
                moved: true,
            },
            Pos2::new(650.0, 100.0),
            1280.0,
            720.0,
        );
        assert_eq!(app.config.containers[0].shortcuts.len(), 1);
        assert!(app.config.containers[1].shortcuts.is_empty());
        assert!(app.desktop_icons.iter().all(|ic| ic.item.name != "Alpha"));
    }

    #[test]
    fn private_box_auto_unlock_headless() {
        let ctx = test_ctx();
        let pw = "secret42";
        let size = (1280.0, 720.0);
        let make_cfg = |auto_unlock: bool| {
            let mut cfg = AppConfig::default_config();
            cfg.containers.truncate(1);
            cfg.gadgets.clear();
            cfg.settings.private_box_auto_lock_seconds = 0;
            cfg.settings.private_box_auto_unlock = auto_unlock;
            let items = vec![Item {
                name: "Hidden".into(),
                target_path: "C:\\Windows\\notepad.exe".into(),
                ..Default::default()
            }];
            let json = serde_json::to_string(&items).unwrap();
            let c = &mut cfg.containers[0];
            c.id = "pbx".into();
            c.name = "Private Box".into();
            c.x = 100.0;
            c.y = 100.0;
            c.width = 360.0;
            c.height = 260.0;
            c.is_expanded = true;
            c.auto_hide = false;
            c.is_password_locked = true;
            c.password_hash = crypto::hash_password(pw);
            c.encrypted_shortcuts = Some(crypto::encrypt_string(&json, pw));
            c.shortcuts.clear();
            cfg
        };
        // Auto-unlock actif : taper le bon mot de passe deverrouille sans Entree.
        let mut app = PalisadesApp::for_test(make_cfg(true));
        let _ = test_frame_events(&ctx, size, vec![], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![egui::Event::Text(pw.into())], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![], |ui| app.overlay_frame(ui.ctx()));
        assert!(app.unlocked.contains("pbx"), "auto-unlock sans Entree");
        assert!(app.config.containers[0]
            .shortcuts
            .iter()
            .any(|i| i.name == "Hidden"));
        // Auto-unlock desactive : il faut Entree.
        let mut app = PalisadesApp::for_test(make_cfg(false));
        let _ = test_frame_events(&ctx, size, vec![], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![egui::Event::Text(pw.into())], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![], |ui| app.overlay_frame(ui.ctx()));
        assert!(!app.unlocked.contains("pbx"), "pas d'auto-unlock si desactive");
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        let _ = test_frame_events(&ctx, size, vec![enter], |ui| app.overlay_frame(ui.ctx()));
        assert!(app.unlocked.contains("pbx"), "Entree deverrouille toujours");
    }

    #[test]
    fn side_curtain_double_click_renames_inline_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.name = "Side".into();
            c.x = 0.0;
            c.y = 100.0;
            c.width = 48.0;
            c.height = 300.0;
            c.is_curtain_mode = true;
            c.is_curtain_pinned = true;
            c.curtain_direction = "LeftToRight".into();
            c.curtain_open_width = 300.0;
            c.show_title = true;
            c.auto_hide = false;
            c.is_expanded = true;
            c.shortcuts.clear();
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let pos = Pos2::new(17.0, 160.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        for _ in 0..2 {
            let _ = test_frame_events(&ctx, size, vec![ev_btn(pos, true)], |ui| {
                app.overlay_frame(ui.ctx())
            });
            let _ = test_frame_events(&ctx, size, vec![ev_btn(pos, false)], |ui| {
                app.overlay_frame(ui.ctx())
            });
        }
        assert_eq!(
            app.editing_title.as_ref().map(|(i, _)| *i),
            Some(0),
            "double-clic sur la bande du curtain lateral ouvre le renommage"
        );
        // Frame de stabilisation : le champ flottant prend le focus.
        let _ = test_frame_events(&ctx, size, vec![], |ui| app.overlay_frame(ui.ctx()));
        let key = |k: egui::Key| egui::Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        let mut evs: Vec<egui::Event> = (0..4).map(|_| key(egui::Key::Backspace)).collect();
        evs.push(egui::Event::Text("Renamed".into()));
        let _ = test_frame_events(&ctx, size, evs, |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![key(egui::Key::Enter)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        assert_eq!(app.config.containers[0].name, "Renamed");
        assert!(app.editing_title.is_none(), "le renommage se termine sur Entree");
    }

    #[test]
    fn side_curtain_header_uses_theme_gradient_headless() {
        for dir in ["RightToLeft", "LeftToRight"] {
            let ctx = test_ctx();
            let mut cfg = AppConfig::default_config();
            cfg.containers.truncate(1);
            {
                let c = &mut cfg.containers[0];
                c.name = "Side".into();
                c.x = if dir == "RightToLeft" { 1280.0 - 48.0 } else { 0.0 };
                c.y = 100.0;
                c.width = 48.0;
                c.height = 300.0;
                c.is_curtain_mode = true;
                c.is_curtain_pinned = true;
                c.curtain_direction = dir.into();
                c.curtain_open_width = 300.0;
                c.show_title = true;
                c.auto_hide = false;
                c.is_expanded = true;
                c.body_gradient_enabled = false;
                c.header_gradient_enabled = true;
                c.header_color = "#FF000000".into();
                c.body_color = "#FF000000".into();
                c.gradient_end_color = Some("#FF1A1A2E".into());
                c.gradient_angle = 248.0;
                c.shortcuts.clear();
            }
            let size = (1280.0, 720.0);
            let mut app = PalisadesApp::for_test(cfg);
            let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
            let out = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
            let mut header_mesh = false;
            for cs in &out.shapes {
                if let egui::Shape::Mesh(m) = &cs.shape {
                    let ys: Vec<f32> = m.vertices.iter().map(|v| v.pos.y).collect();
                    let ymin = ys.iter().cloned().fold(f32::INFINITY, f32::min);
                    let ymax = ys.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
                    if ymax - ymin > 100.0 {
                        header_mesh = true;
                    }
                }
            }
            assert!(header_mesh, "header du curtain {} doit utiliser le dégradé du thème", dir);
        }
    }

    #[test]
    fn desktop_double_click_toggle_hides_containers_and_icons_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.gadgets.clear();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.name = "HiddenC".into();
            c.x = 500.0;
            c.y = 300.0;
            c.width = 200.0;
            c.height = 150.0;
            c.is_visible = true;
            c.is_expanded = true;
            c.show_title = true;
            c.auto_hide = false;
            c.shortcuts.clear();
        }
        let mut app = PalisadesApp::for_test(cfg);
        app.desktop_icons.push(DesktopIcon {
            path: "C:\\fake\\FakeIcon.lnk".into(),
            item: Item {
                name: "FakeIcon".into(),
                ..Default::default()
            },
            pos: Pos2::new(100.0, 100.0),
        });
        let run = |app: &mut PalisadesApp, events: Vec<egui::Event>| {
            let _ = test_frame_events(&ctx, size, events, |ui| app.overlay_frame(ui.ctx()));
        };
        let empty = Pos2::new(1050.0, 600.0);
        run(&mut app, vec![ev_move(empty)]);
        run(&mut app, vec![ev_move(empty)]);
        for _ in 0..2 {
            run(&mut app, vec![ev_btn(empty, true)]);
            run(&mut app, vec![ev_btn(empty, false)]);
        }
        assert!(
            app.config.settings.desktop_overlay_hidden,
            "double-clic gauche sur le bureau vide masque conteneurs et raccourcis"
        );
        assert!(app.desktop_icon_at(Pos2::new(110.0, 110.0)).is_none());
        // Laisser expirer le delai de double-clic egui avant le geste suivant.
        for _ in 0..24 {
            run(&mut app, vec![]);
        }
        // Le double-clic sur le meme bouton re-affiche.
        for _ in 0..2 {
            run(&mut app, vec![ev_btn(empty, true)]);
            run(&mut app, vec![ev_btn(empty, false)]);
        }
        assert!(!app.config.settings.desktop_overlay_hidden);
        // Bouton configurable : Mouse 4 (Extra1) masque a son tour.
        app.config.settings.desktop_toggle_button = "Mouse4".into();
        for _ in 0..24 {
            run(&mut app, vec![]);
        }
        let extra = |pressed: bool| egui::Event::PointerButton {
            pos: empty,
            button: egui::PointerButton::Extra1,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        for _ in 0..2 {
            run(&mut app, vec![extra(true)]);
            run(&mut app, vec![extra(false)]);
        }
        assert!(
            app.config.settings.desktop_overlay_hidden,
            "bouton Mouse 4 configurable masque le bureau"
        );
    }

    #[test]
    fn desktop_hide_widgets_hides_gadgets_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets = vec![GadgetInstance::new(GadgetKind::Clock, "Clock", 220.0, 160.0)];
        cfg.settings.desktop_overlay_hidden = true;
        cfg.settings.desktop_hide_widgets = false;
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let with_widgets = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        assert!(
            !with_widgets.shapes.is_empty(),
            "gadget visible quand l'option widgets est desactivee"
        );
        app.config.settings.desktop_hide_widgets = true;
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let hidden = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        assert!(
            hidden.shapes.is_empty(),
            "gadgets masques avec le bureau quand l'option est active ({} formes)",
            hidden.shapes.len()
        );
    }

    #[test]
    fn config_io_dialog_renders_headless() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(rich_config());
        app.dash_page = DashPage::AppSettings;
        let paths = serde_json::to_value(&app.config)
            .map(|v| crate::core::config::config_leaf_paths(&v))
            .unwrap_or_default();
        app.config_io_dialog = Some(ConfigIoDialog {
            kind: ConfigIoKind::Export,
            path: "config_export.json".into(),
            paths,
            excluded: HashSet::new(),
            loaded_path: String::new(),
            msg: String::new(),
        });
        let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        assert!(!out.shapes.is_empty());
        assert!(app.config_io_dialog.is_some(), "dialogue reste ouvert");
    }

    #[test]
    fn external_drop_adds_items_to_container_under_pointer() {
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        let mut a = Container::default();
        a.id = "drop-a".into();
        a.is_visible = true;
        a.is_expanded = true;
        a.x = 40.0;
        a.y = 40.0;
        a.width = 300.0;
        a.height = 260.0;
        let mut b = a.clone();
        b.id = "drop-b".into();
        b.x = 500.0;
        b.y = 80.0;
        cfg.containers.push(a);
        cfg.containers.push(b);
        let mut app = PalisadesApp::for_test(cfg);
        let size = (1280.0, 720.0);
        let wb = overlay_work_bottom(size.1);
        let c = app.config.containers[1].clone();
        let (rx, ry, rw, rh) = crate::window::overlay::container_rect(&c, false, size.0, size.1, wb);
        let target = Pos2::new(rx + rw * 0.5, ry + rh * 0.5);
        let paths = vec![PathBuf::from("C:\\TempGame\\Palisades DnD Test.txt")];
        assert!(app.drop_external_paths(&paths, target, size.0, size.1));
        assert_eq!(app.config.containers[1].shortcuts.len(), 1);
        assert_eq!(app.config.containers[0].shortcuts.len(), 0);
        assert_eq!(
            app.config.containers[1].shortcuts[0].target_path,
            "C:\\TempGame\\Palisades DnD Test.txt"
        );
        // Meme fichier deja present : ignore.
        assert!(!app.drop_external_paths(&paths, target, size.0, size.1));
        assert_eq!(app.config.containers[1].shortcuts.len(), 1);
        // Hors conteneur : premier conteneur visible ; nom .lnk sans extension.
        let folder = vec![PathBuf::from("C:\\TempGame\\Dossier Test")];
        assert!(app.drop_external_paths(
            &folder,
            Pos2::new(1200.0, 650.0),
            size.0,
            size.1
        ));
        assert_eq!(app.config.containers[0].shortcuts.len(), 1);
        assert_eq!(app.config.containers[0].shortcuts[0].name, "Dossier Test");
        // Bureau masque : drop ignore.
        app.config.settings.desktop_overlay_hidden = true;
        assert!(!app.drop_external_paths(
            &[PathBuf::from("C:\\TempGame\\Autre.txt")],
            target,
            size.0,
            size.1
        ));
    }

    #[test]
    fn egui_dropped_file_event_is_consumed_by_handle_dropped() {
        #[derive(Debug)]
        struct TestDropped(PathBuf);
        impl egui::DroppedFile for TestDropped {
            fn path(&self) -> &std::path::Path {
                &self.0
            }
            fn bytes(&self) -> Result<Vec<u8>, String> {
                Ok(Vec::new())
            }
        }
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        let mut c = Container::default();
        c.id = "drop-event".into();
        c.is_visible = true;
        c.is_expanded = true;
        c.x = 20.0;
        c.y = 20.0;
        c.width = 300.0;
        c.height = 240.0;
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        let ctx = test_ctx();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0))),
            dropped_files: vec![std::sync::Arc::new(TestDropped(PathBuf::from(
                "C:\\TempGame\\Depose.txt",
            )))],
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            app.handle_dropped(ui.ctx(), Pos2::new(80.0, 80.0), 1280.0, 720.0);
        });
        out.textures_delta.clear();
        assert_eq!(app.config.containers[0].shortcuts.len(), 1);
        assert_eq!(app.config.containers[0].shortcuts[0].name, "Depose.txt");
    }

    #[test]
    fn external_drop_on_folder_portal_copies_file_into_folder() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir().join(format!(
            "palisades_portal_drop_{}_{}",
            std::process::id(),
            stamp
        ));
        let src_dir = base.join("src");
        let dst_dir = base.join("dst");
        let _ = std::fs::create_dir_all(&src_dir);
        let _ = std::fs::create_dir_all(&dst_dir);
        let src_file = src_dir.join("portal_drop.txt");
        let _ = std::fs::write(&src_file, b"palisades");
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        let mut c = Container::default();
        c.id = "portal-drop".into();
        c.is_visible = true;
        c.is_expanded = true;
        c.x = 100.0;
        c.y = 100.0;
        c.width = 320.0;
        c.height = 260.0;
        c.folder_portal_path = dst_dir.to_string_lossy().to_string();
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        let size = (1280.0, 720.0);
        let wb = overlay_work_bottom(size.1);
        let (rx, ry, rw, rh) = crate::window::overlay::container_rect(
            &app.config.containers[0],
            false,
            size.0,
            size.1,
            wb,
        );
        let target = Pos2::new(rx + rw * 0.5, ry + rh * 0.5);
        assert!(app.drop_external_paths(&[src_file.clone()], target, size.0, size.1));
        assert!(dst_dir.join("portal_drop.txt").exists());
        assert!(app.config.containers[0].shortcuts.is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn widget_close_and_rename_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut g = GadgetInstance::new(GadgetKind::Clock, "Clock", 100.0, 100.0);
        g.width = 260.0;
        g.height = 110.0;
        cfg.gadgets.push(g);
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        // Rendu initial (2 frames pour les textures/polices).
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let out = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        assert!(!out.shapes.is_empty());
        // Bouton ✕ : 20x20, marge droite 6, en haut du header 28 px.
        let close_pos = Pos2::new(100.0 + 260.0 - 6.0 - 10.0, 100.0 + 4.0 + 10.0);
        click_overlay(&ctx, &mut app, size, close_pos);
        assert!(app.config.gadgets.is_empty(), "clic ✕ supprime le widget");
    }

    #[test]
    fn dashboard_right_panel_stays_beside_left_column_headless() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(rich_config());
        app.dash_page = DashPage::Dashboard;
        let _ = test_frame(&ctx, (1400.0, 800.0), |ui| app.draw_dashboard(ui));
        let out = test_frame(&ctx, (1400.0, 800.0), |ui| app.draw_dashboard(ui));
        let mut found = false;
        for cs in &out.shapes {
            if let egui::Shape::Text(t) = &cs.shape {
                if t.galley.text().contains("customize it") {
                    found = true;
                    assert!(
                        t.pos.x > 800.0,
                        "panneau de droite attendu à droite, texte à x={}",
                        t.pos.x
                    );
                    assert!(
                        t.pos.y < 780.0,
                        "panneau de droite visible dans la fenêtre, y={}",
                        t.pos.y
                    );
                }
            }
        }
        assert!(found, "placeholder du panneau de droite rendu");
    }

    #[test]
    fn postit_task_checkbox_toggles_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut g = GadgetInstance::new(GadgetKind::PostIt, "Note", 100.0, 100.0);
        g.width = 320.0;
        g.height = 320.0;
        g.custom = serde_json::json!({
            "text": "Note...\n☐ ",
            "font_size": 16.0,
            "bg_color": "#FFE39C",
            "text_color": "#000000"
        });
        cfg.gadgets.push(g);
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let row_h = ctx.fonts_mut(|f| f.row_height(&egui::FontId::proportional(16.0)));
        // Note à (100,100), header 28, padding texte 10,24, deuxième ligne à +row_h.
        let pos = Pos2::new(100.0 + 10.0 + 7.0, 100.0 + 28.0 + 24.0 + row_h * 1.5);
        click_overlay(&ctx, &mut app, size, pos);
        let txt = app.config.gadgets[0]
            .custom
            .get("text")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        assert!(txt.contains("☑"), "case cochée après clic : {:?}", txt);
        click_overlay(&ctx, &mut app, size, pos);
        let txt = app.config.gadgets[0]
            .custom
            .get("text")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        assert!(txt.contains("☐"), "case décochée après second clic : {:?}", txt);
    }

    #[test]
    fn football_config_parses_legacy_string_and_dates() {
        let legacy = serde_json::json!("{\"Leagues\":[\"eng.1\",\"fifa.world\"],\"Teams\":[{\"Id\":\"86\",\"Name\":\"Real Madrid\",\"Kind\":\"team\"}],\"MaxMatches\":8,\"CardTheme\":\"classic\",\"DateFormat\":\"daynumeric\",\"FinishedHours\":24}");
        let cfg = football_g::config_from_custom(&legacy, "Default", true, 10);
        assert_eq!(cfg.leagues, vec!["eng.1", "fifa.world"]);
        assert_eq!(cfg.max_matches, 8);
        assert_eq!(cfg.date_format, "daynumeric");
        let (teams, leagues) = football_g::teams_from_custom(&legacy);
        assert_eq!(teams, vec!["Real Madrid"]);
        assert!(leagues.is_empty());
        let t = football_api::parse_iso_utc("2026-12-19T17:30Z").unwrap();
        assert_eq!(t, 1797701400);
    }

    fn ev_btn_secondary(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Default::default(),
        }
    }

    fn click_overlay_secondary(
        ctx: &egui::Context,
        app: &mut PalisadesApp,
        size: (f32, f32),
        pos: Pos2,
    ) {
        let _ = test_frame_events(ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(ctx, size, vec![ev_move(pos), ev_btn_secondary(pos, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(ctx, size, vec![ev_btn_secondary(pos, false)], |ui| {
            app.overlay_frame(ui.ctx())
        });
    }

    #[test]
    fn android_tile_click_opens_and_right_click_menu_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "android-test".to_string();
        c.name = "Apps".to_string();
        c.is_android_folder = true;
        c.x = 300.0;
        c.y = 200.0;
        c.width = 96.0;
        c.height = 96.0;
        c.android_animation_duration_ms = 60.0;
        c.shortcuts = (0..4)
            .map(|i| Item {
                name: format!("App{}", i),
                target_path: format!("C:\\nope\\app{}.exe", i),
                ..Default::default()
            })
            .collect();
        cfg.containers.push(c);
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg.clone());
        click_overlay(&ctx, &mut app, size, Pos2::new(348.0, 248.0));
        assert_eq!(app.open_android.as_deref(), Some("android-test"));
        // Clic droit sur la tuile fermée : menu contextuel du container.
        let mut app2 = PalisadesApp::for_test(cfg);
        click_overlay_secondary(&ctx, &mut app2, size, Pos2::new(348.0, 248.0));
        assert_eq!(app2.ctx_menu_for.map(|(i, _)| i), Some(0));
        assert!(app2.open_android.is_none());
    }

    #[test]
    fn clipboard_ctrl_c_x_translated_and_ctrl_v_uses_clipboard_headless() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(rich_config());
        let key = |k: egui::Key, ctrl: bool| egui::Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                ctrl,
                ..Default::default()
            },
        };
        let mut ri = egui::RawInput {
            events: vec![key(egui::Key::C, true), key(egui::Key::X, true), key(egui::Key::A, true)],
            ..Default::default()
        };
        eframe::App::raw_input_hook(&mut app, &ctx, &mut ri);
        assert!(matches!(ri.events[0], egui::Event::Copy));
        assert!(matches!(ri.events[1], egui::Event::Cut));
        // Ctrl+A n'est pas capté (laisse egui gérer).
        assert!(matches!(ri.events[2], egui::Event::Key { key: egui::Key::A, .. }));
        // Viewports immédiats (dashboard/overlay) : même traduction via ctx.input.
        let ctx2 = test_ctx();
        let ri2 = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))),
            events: vec![key(egui::Key::C, true)],
            ..Default::default()
        };
        let mut out = ctx2.run_ui(ri2, |ui| {
            clipboard_bridge_begin(ui.ctx());
            let events = ui.input(|i| i.events.clone());
            assert!(matches!(events[0], egui::Event::Copy));
        });
        out.textures_delta.clear();
        let _ = &app;
    }

    #[test]
    fn hidden_header_widget_and_container_drag_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "hidden".to_string();
        c.name = "Hidden".to_string();
        c.x = 200.0;
        c.y = 150.0;
        c.width = 320.0;
        c.height = 180.0;
        c.show_title = false;
        c.is_expanded = true;
        cfg.containers.push(c);
        let mut g = GadgetInstance::new(GadgetKind::Clock, "Clock", 600.0, 200.0);
        g.width = 220.0;
        g.height = 100.0;
        g.custom = serde_json::json!({ "hide_header": true, "show_seconds": true, "font_size": 30.0 });
        cfg.gadgets.push(g);
        let mut app = PalisadesApp::for_test(cfg);
        let drag = |app: &mut PalisadesApp, start: Pos2, end: Pos2| {
            let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
            let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
            let _ = test_frame_events(&ctx, size, vec![ev_move(start), ev_btn(start, true)], |ui| {
                app.overlay_frame(ui.ctx())
            });
            let _ = test_frame_events(&ctx, size, vec![ev_move(end)], |ui| app.overlay_frame(ui.ctx()));
            let _ = test_frame_events(&ctx, size, vec![ev_move(end)], |ui| app.overlay_frame(ui.ctx()));
            let _ = test_frame_events(&ctx, size, vec![ev_btn(end, false)], |ui| app.overlay_frame(ui.ctx()));
        };
        // Container sans header : drag depuis le corps.
        drag(&mut app, Pos2::new(360.0, 240.0), Pos2::new(420.0, 280.0));
        assert!(app.config.containers[0].x > 200.0, "x container {}", app.config.containers[0].x);
        assert!(app.config.containers[0].y > 150.0, "y container {}", app.config.containers[0].y);
        // Widget sans header : drag depuis le corps.
        let gx = app.config.gadgets[0].x;
        let gy = app.config.gadgets[0].y;
        drag(&mut app, Pos2::new(gx + 80.0, gy + 50.0), Pos2::new(gx + 140.0, gy + 90.0));
        assert!(app.config.gadgets[0].x > gx, "x gadget {}", app.config.gadgets[0].x);
        assert!(app.config.gadgets[0].y > gy, "y gadget {}", app.config.gadgets[0].y);
    }

    #[test]
    fn postit_menu_stays_open_until_choice_or_outside_click_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut g = GadgetInstance::new(GadgetKind::PostIt, "Note", 100.0, 100.0);
        g.width = 320.0;
        g.height = 320.0;
        g.custom = serde_json::json!({
            "text": "hello",
            "font_size": 16.0,
            "bg_color": "#FFE39C",
            "text_color": "#000000"
        });
        cfg.gadgets.push(g);
        let mut app = PalisadesApp::for_test(cfg);
        // Bouton ☰ en haut à droite du Post-it (corps décalé de 28 px sous le header).
        let bg_pos = Pos2::new(100.0 + 320.0 - 18.0, 100.0 + 28.0 + 14.0);
        click_overlay(&ctx, &mut app, size, bg_pos);
        assert_eq!(app.postit_menu, Some((0, 0)), "menu ☰ ouvert");
        // Plusieurs frames sans clic : le menu reste affiché.
        for _ in 0..3 {
            let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
            assert_eq!(app.postit_menu, Some((0, 0)), "menu ☰ doit rester ouvert");
        }
        // Clic ailleurs dans la note : ferme le menu.
        click_overlay(&ctx, &mut app, size, Pos2::new(180.0, 200.0));
        assert_eq!(app.postit_menu, None);
        // Rouvre le menu A puis clique sur la 1re couleur (noir, déjà active) :
        // le clic sur la ligne du popup est pris en compte et referme le menu.
        let a_pos = Pos2::new(100.0 + 320.0 - 50.0, 100.0 + 28.0 + 14.0);
        click_overlay(&ctx, &mut app, size, a_pos);
        assert_eq!(app.postit_menu, Some((0, 1)), "menu A ouvert");
        let w = 168.0f32;
        let left = 420.0 - w - 34.0;
        let row0 = Pos2::new(left + 4.0 + (w - 8.0) * 0.5, 100.0 + 28.0 + 28.0 + 4.0 + 11.0);
        click_overlay(&ctx, &mut app, size, row0);
        assert_eq!(app.postit_menu, None, "choix d'une couleur referme le menu");
    }

    #[test]
    fn postit_menu_survives_multiple_postit_gadgets_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        for i in 0..2 {
            let mut g = GadgetInstance::new(GadgetKind::PostIt, "Note", 100.0 + i as f32 * 400.0, 100.0);
            g.width = 320.0;
            g.height = 320.0;
            g.custom = serde_json::json!({
                "text": "hello",
                "font_size": 16.0,
                "bg_color": "#FFE39C",
                "text_color": "#000000"
            });
            cfg.gadgets.push(g);
        }
        let mut app = PalisadesApp::for_test(cfg);
        // Bouton ☰ du 2e Post-it : le rendu du 1er gadget ne doit pas écraser
        // l'état du menu (plusieurs notes sur le bureau).
        let bg_pos = Pos2::new(500.0 + 320.0 - 18.0, 100.0 + 28.0 + 14.0);
        click_overlay(&ctx, &mut app, size, bg_pos);
        assert_eq!(app.postit_menu, Some((1, 0)), "menu ☰ du 2e Post-it ouvert");
        for _ in 0..3 {
            let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
            assert_eq!(app.postit_menu, Some((1, 0)), "le menu reste ouvert avec 2 Post-it");
        }
    }

    #[test]
    fn container_marquee_selects_and_drag_moves_to_other_container_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mk = |name: &str, x: f32, names: &[&str]| {
            let mut c = Container::default();
            c.id = format!("cont-{}", name);
            c.name = name.to_string();
            c.x = x;
            c.y = 100.0;
            c.width = 320.0;
            c.height = 240.0;
            c.is_expanded = true;
            c.shortcuts = names
                .iter()
                .map(|n| Item { name: (*n).to_string(), ..Default::default() })
                .collect();
            c
        };
        cfg.containers.push(mk("A", 100.0, &["Un", "Deux", "Trois", "Quatre"]));
        cfg.containers.push(mk("B", 650.0, &["Cinq"]));
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let rects = app.container_item_rects.get(&0).cloned().expect("rects conteneur A");
        assert!(rects.len() >= 4, "4 raccourcis dessinés: {}", rects.len());
        let zone = app.container_content_rects.get(&0).copied().expect("zone conteneur A");
        let r0 = rects[0].1;
        let r1 = rects[1].1;
        // Rectangle tracé depuis le bas vide du conteneur vers les 2 premiers items.
        let start = Pos2::new(r0.center().x, zone.bottom() - 10.0);
        let end = Pos2::new(r1.right() - 2.0, r0.top() + 2.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(start), ev_btn(start, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(end)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(end, false)], |ui| app.overlay_frame(ui.ctx()));
        let sel = app.container_selected.get(&0).cloned().unwrap_or_default();
        assert_eq!(sel.len(), 2, "2 raccourcis sélectionnés: {:?}", sel);
        assert!(sel.contains(&0) && sel.contains(&1));

        // Drag d'un item sélectionné vers le conteneur B : les 2 suivent.
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let rects = app.container_item_rects.get(&0).cloned().unwrap_or_default();
        let p0 = rects[0].1.center();
        let target = Pos2::new(780.0, 220.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(p0)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(p0), ev_btn(p0, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(target)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(target, false)], |ui| app.overlay_frame(ui.ctx()));
        assert_eq!(app.config.containers[0].shortcuts.len(), 2, "A garde 2 raccourcis");
        assert_eq!(app.config.containers[1].shortcuts.len(), 3, "B reçoit les 2");
        let names: Vec<String> = app.config.containers[1]
            .shortcuts
            .iter()
            .map(|i| i.name.clone())
            .collect();
        assert!(names.iter().any(|n| n == "Un"));
        assert!(names.iter().any(|n| n == "Deux"));
    }

    #[test]
    fn desktop_drop_targets_folder_portal_recycle_and_virtual_container() {
        let root = std::env::temp_dir().join(format!(
            "palisades_drop_targets_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let src_dir = root.join("src");
        let dst_dir = root.join("dst");
        let dst_dir2 = root.join("dst2");
        let _ = std::fs::create_dir_all(&src_dir);
        let _ = std::fs::create_dir_all(&dst_dir);
        let _ = std::fs::create_dir_all(&dst_dir2);
        let src_file = src_dir.join("note.txt");
        let _ = std::fs::write(&src_file, b"hello");
        let src_s = src_file.to_string_lossy().to_string();
        let dst_s = dst_dir.to_string_lossy().to_string();
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut portal = Container::default();
        portal.id = "portal-drop".to_string();
        portal.name = "Portal".to_string();
        portal.x = 400.0;
        portal.y = 300.0;
        portal.width = 240.0;
        portal.height = 160.0;
        portal.folder_portal_path = dst_s.clone();
        cfg.containers.push(portal);
        let mut android = Container::default();
        android.id = "android-drop".to_string();
        android.name = "Apps".to_string();
        android.is_android_folder = true;
        android.x = 40.0;
        android.y = 500.0;
        android.width = 80.0;
        android.height = 80.0;
        cfg.containers.push(android);
        let mut app = PalisadesApp::for_test(cfg);
        app.desktop_icons = vec![
            DesktopIcon {
                path: src_s.clone(),
                item: Item {
                    name: "note".into(),
                    target_path: src_s.clone(),
                    ..Default::default()
                },
                pos: Pos2::new(20.0, 20.0),
            },
            DesktopIcon {
                path: dst_s.clone(),
                item: Item {
                    name: "dst".into(),
                    target_path: dst_s.clone(),
                    ..Default::default()
                },
                pos: Pos2::new(150.0, 20.0),
            },
            DesktopIcon {
                path: RECYCLE_BIN_PATH.to_string(),
                item: Item {
                    name: "Recycle Bin".into(),
                    target_path: RECYCLE_BIN_PATH.to_string(),
                    ..Default::default()
                },
                pos: Pos2::new(280.0, 20.0),
            },
        ];
        let mut dragging = HashSet::new();
        dragging.insert(src_s.clone());
        let folder_center = Pos2::new(150.0 + DESKTOP_ICON_W * 0.5, 20.0 + DESKTOP_ICON_H * 0.5);
        assert_eq!(
            app.desktop_drop_target_at(folder_center, 1280.0, 720.0, &dragging),
            Some(DropTarget::Folder(dst_s.clone()))
        );
        let rb_center = Pos2::new(280.0 + DESKTOP_ICON_W * 0.5, 20.0 + DESKTOP_ICON_H * 0.5);
        assert_eq!(
            app.desktop_drop_target_at(rb_center, 1280.0, 720.0, &dragging),
            Some(DropTarget::RecycleBin)
        );
        assert_eq!(
            app.desktop_drop_target_at(Pos2::new(500.0, 360.0), 1280.0, 720.0, &dragging),
            Some(DropTarget::Portal(0))
        );
        assert_eq!(
            app.desktop_drop_target_at(Pos2::new(70.0, 530.0), 1280.0, 720.0, &dragging),
            Some(DropTarget::Container(1))
        );
        // Drag vers un dossier du bureau : le fichier est réellement déplacé.
        app.desktop_selected.insert(src_s.clone());
        assert!(app.drop_desktop_paths_on_target(
            &DropTarget::Folder(dst_s.clone()),
            &[src_s.clone()],
            1280.0,
            720.0
        ));
        assert!(dst_dir.join("note.txt").is_file());
        assert!(!src_file.exists());
        assert!(app.desktop_icons.iter().all(|i| i.path != src_s));
        // Drag vers un dossier portail : déplacement réel + cache vidé.
        let doc = src_dir.join("doc.txt");
        let _ = std::fs::write(&doc, b"doc");
        let doc_s = doc.to_string_lossy().to_string();
        app.desktop_icons.push(DesktopIcon {
            path: doc_s.clone(),
            item: Item {
                name: "doc".into(),
                target_path: doc_s.clone(),
                ..Default::default()
            },
            pos: Pos2::new(20.0, 140.0),
        });
        app.desktop_selected.clear();
        app.desktop_selected.insert(doc_s.clone());
        let dst2_s = dst_dir2.to_string_lossy().to_string();
        app.config.containers[0].folder_portal_path = dst2_s;
        assert!(app.drop_desktop_paths_on_target(
            &DropTarget::Portal(0),
            &[doc_s.clone()],
            1280.0,
            720.0
        ));
        assert!(dst_dir2.join("doc.txt").is_file());
        assert!(!doc.exists());
        // Drag vers un dossier Android virtuel : simple raccourci ajouté.
        let fake = "C:\\palisades_fake\\Shortcut.lnk".to_string();
        app.desktop_icons.push(DesktopIcon {
            path: fake.clone(),
            item: Item {
                name: "Shortcut".into(),
                target_path: fake.clone(),
                ..Default::default()
            },
            pos: Pos2::new(20.0, 260.0),
        });
        app.desktop_selected.clear();
        app.desktop_selected.insert(fake.clone());
        assert!(app.drop_desktop_paths_on_target(
            &DropTarget::Container(1),
            &[fake.clone()],
            1280.0,
            720.0
        ));
        assert_eq!(app.config.containers[1].shortcuts.len(), 1);
        assert_eq!(app.config.containers[1].shortcuts[0].display_name(), "Shortcut");
        assert!(app.desktop_icons.iter().all(|i| i.path != fake));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn shortcut_drag_into_folder_and_portal_moves_items() {
        let root = std::env::temp_dir().join(format!(
            "palisades_drag_folder_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let dst_dir = root.join("dst_folder");
        let portal_src = root.join("portal_src");
        let portal_dst = root.join("portal_dst");
        for d in [&dst_dir, &portal_src, &portal_dst] {
            let _ = std::fs::create_dir_all(d);
        }
        let app_exe = root.join("app.exe");
        let readme = root.join("readme.txt");
        let _ = std::fs::write(&app_exe, b"exe");
        let _ = std::fs::write(&readme, b"readme");
        let _ = std::fs::write(portal_src.join("movie.txt"), b"movie");
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c0 = Container::default();
        c0.id = "drag-src".to_string();
        c0.name = "Source".to_string();
        c0.x = 60.0;
        c0.y = 60.0;
        c0.width = 300.0;
        c0.height = 200.0;
        c0.shortcuts = vec![
            Item {
                name: "App".into(),
                target_path: app_exe.to_string_lossy().to_string(),
                ..Default::default()
            },
            Item {
                name: "Readme".into(),
                target_path: readme.to_string_lossy().to_string(),
                ..Default::default()
            },
        ];
        cfg.containers.push(c0);
        let mut c1 = Container::default();
        c1.id = "drag-portal-src".to_string();
        c1.name = "Portal Src".to_string();
        c1.x = 500.0;
        c1.y = 60.0;
        c1.width = 240.0;
        c1.height = 160.0;
        c1.folder_portal_path = portal_src.to_string_lossy().to_string();
        cfg.containers.push(c1);
        let mut c2 = Container::default();
        c2.id = "drag-portal-dst".to_string();
        c2.name = "Portal Dst".to_string();
        c2.x = 820.0;
        c2.y = 400.0;
        c2.width = 260.0;
        c2.height = 180.0;
        c2.folder_portal_path = portal_dst.to_string_lossy().to_string();
        cfg.containers.push(c2);
        let mut app = PalisadesApp::for_test(cfg);
        let dst_s = dst_dir.to_string_lossy().to_string();
        app.desktop_icons.push(DesktopIcon {
            path: dst_s.clone(),
            item: Item {
                name: "dst".into(),
                target_path: dst_s.clone(),
                ..Default::default()
            },
            pos: Pos2::new(60.0, 400.0),
        });
        // Raccourci d'un conteneur classique déposé sur un dossier du bureau.
        let folder_center = Pos2::new(60.0 + DESKTOP_ICON_W * 0.5, 400.0 + DESKTOP_ICON_H * 0.5);
        app.finish_shortcut_drag(
            &ShortcutDrag {
                source: 0,
                indices: vec![0],
                start: Pos2::new(150.0, 100.0),
                pos: folder_center,
                moved: true,
            },
            folder_center,
            1280.0,
            720.0,
        );
        assert_eq!(app.config.containers[0].shortcuts.len(), 1);
        assert_eq!(app.config.containers[0].shortcuts[0].name, "Readme");
        let created: Vec<_> = std::fs::read_dir(&dst_dir)
            .map(|rd| rd.flatten().collect())
            .unwrap_or_default();
        assert_eq!(created.len(), 1, "un raccourci créé dans le dossier");
        assert_eq!(
            created[0].path().extension().and_then(|e| e.to_str()),
            Some("lnk")
        );
        // Dernier raccourci classique déposé dans le dossier portail.
        app.finish_shortcut_drag(
            &ShortcutDrag {
                source: 0,
                indices: vec![0],
                start: Pos2::new(150.0, 100.0),
                pos: Pos2::new(900.0, 450.0),
                moved: true,
            },
            Pos2::new(900.0, 450.0),
            1280.0,
            720.0,
        );
        assert!(app.config.containers[0].shortcuts.is_empty());
        let portal_entries: Vec<_> = std::fs::read_dir(&portal_dst)
            .map(|rd| rd.flatten().collect())
            .unwrap_or_default();
        assert_eq!(portal_entries.len(), 1, "raccourci créé dans le portail");
        // Fichier d'un portail déplacé dans un autre portail.
        app.portal_cache.clear();
        app.finish_shortcut_drag(
            &ShortcutDrag {
                source: 1,
                indices: vec![0],
                start: Pos2::new(560.0, 100.0),
                pos: Pos2::new(900.0, 450.0),
                moved: true,
            },
            Pos2::new(900.0, 450.0),
            1280.0,
            720.0,
        );
        assert!(portal_dst.join("movie.txt").is_file());
        assert!(!portal_src.join("movie.txt").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn shortcut_drag_reorders_and_inserts_between_items() {
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c0 = Container::default();
        c0.id = "drag-reorder-c0".into();
        c0.name = "C0".into();
        c0.x = 10.0;
        c0.y = 10.0;
        c0.width = 400.0;
        c0.height = 200.0;
        c0.is_expanded = true;
        c0.is_visible = true;
        for n in ["A", "B", "C"] {
            c0.shortcuts.push(Item {
                name: n.into(),
                target_path: format!("{}.exe", n),
                ..Default::default()
            });
        }
        cfg.containers.push(c0);
        let mut c1 = Container::default();
        c1.id = "drag-reorder-c1".into();
        c1.name = "C1".into();
        c1.x = 500.0;
        c1.y = 10.0;
        c1.width = 400.0;
        c1.height = 200.0;
        c1.is_expanded = true;
        c1.is_visible = true;
        for n in ["X", "Y"] {
            c1.shortcuts.push(Item {
                name: n.into(),
                target_path: format!("{}.exe", n),
                ..Default::default()
            });
        }
        cfg.containers.push(c1);
        let mut app = PalisadesApp::for_test(cfg);
        let names = |app: &PalisadesApp, ci: usize| -> Vec<String> {
            app.config.containers[ci]
                .shortcuts
                .iter()
                .map(|i| i.name.clone())
                .collect()
        };
        // Simule le rendu : zones de contenu + rectangles des items (grille).
        app.container_content_rects.insert(
            0,
            Rect::from_min_max(Pos2::new(10.0, 40.0), Pos2::new(410.0, 210.0)),
        );
        app.container_content_rects.insert(
            1,
            Rect::from_min_max(Pos2::new(500.0, 40.0), Pos2::new(900.0, 210.0)),
        );
        app.container_item_rects.insert(
            0,
            vec![
                (0, Rect::from_min_max(Pos2::new(20.0, 50.0), Pos2::new(100.0, 130.0))),
                (1, Rect::from_min_max(Pos2::new(110.0, 50.0), Pos2::new(190.0, 130.0))),
                (2, Rect::from_min_max(Pos2::new(200.0, 50.0), Pos2::new(280.0, 130.0))),
            ],
        );
        app.container_item_rects.insert(
            1,
            vec![
                (0, Rect::from_min_max(Pos2::new(510.0, 50.0), Pos2::new(590.0, 130.0))),
                (1, Rect::from_min_max(Pos2::new(600.0, 50.0), Pos2::new(680.0, 130.0))),
            ],
        );
        // A déposé entre B et C dans son propre conteneur -> B A C.
        let pos_between_bc = Pos2::new(195.0, 90.0);
        app.finish_shortcut_drag(
            &ShortcutDrag {
                source: 0,
                indices: vec![0],
                start: Pos2::new(60.0, 90.0),
                pos: pos_between_bc,
                moved: true,
            },
            pos_between_bc,
            1280.0,
            720.0,
        );
        assert_eq!(names(&app, 0), vec!["B", "A", "C"]);
        // B déposé à la fin (après C) -> A C B.
        let pos_end = Pos2::new(330.0, 90.0);
        app.finish_shortcut_drag(
            &ShortcutDrag {
                source: 0,
                indices: vec![0],
                start: Pos2::new(60.0, 90.0),
                pos: pos_end,
                moved: true,
            },
            pos_end,
            1280.0,
            720.0,
        );
        assert_eq!(names(&app, 0), vec!["A", "C", "B"]);
        // A déposé en premier (avant C ? non : avant A lui-même ne change rien ;
        // on déplace C avant A) -> C A B.
        let pos_first = Pos2::new(25.0, 90.0);
        app.finish_shortcut_drag(
            &ShortcutDrag {
                source: 0,
                indices: vec![1],
                start: Pos2::new(60.0, 90.0),
                pos: pos_first,
                moved: true,
            },
            pos_first,
            1280.0,
            720.0,
        );
        assert_eq!(names(&app, 0), vec!["C", "A", "B"]);
        // C déposé dans l'autre conteneur, avant Y -> X C Y ; retiré de C0.
        let pos_other = Pos2::new(604.0, 90.0);
        app.finish_shortcut_drag(
            &ShortcutDrag {
                source: 0,
                indices: vec![0],
                start: Pos2::new(60.0, 90.0),
                pos: pos_other,
                moved: true,
            },
            pos_other,
            1280.0,
            720.0,
        );
        assert_eq!(names(&app, 0), vec!["A", "B"]);
        assert_eq!(names(&app, 1), vec!["X", "C", "Y"]);
    }

    #[test]
    fn football_league_favorite_migration_only_drops_misimported_subscriptions() {
        let mut cfg = AppConfig::default_config();
        cfg.settings.football_favorite_leagues = vec!["eng.1".into(), "esp.1".into()];
        cfg.settings.island_widget_custom.insert(
            "football".into(),
            serde_json::json!({
                "Leagues": ["eng.1", "esp.1"],
                "Teams": [{"Id": "86", "Name": "Real Madrid", "Kind": "team", "LeagueSlug": "esp.1"}]
            }),
        );
        assert!(migrate_football_leagues(&mut cfg));
        assert!(cfg.settings.football_favorite_leagues.is_empty());
        assert!(cfg.settings.football_type_leagues_cleaned);
        // Déjà migré : plus de purge.
        cfg.settings.football_favorite_leagues.push("esp.1".into());
        assert!(!migrate_football_leagues(&mut cfg));
        assert_eq!(cfg.settings.football_favorite_leagues, vec!["esp.1"]);
        // Ligue réellement suivie dans Teams : conservée.
        let mut cfg2 = AppConfig::default_config();
        cfg2.settings.football_favorite_leagues = vec!["eng.1".into()];
        cfg2.settings.island_widget_custom.insert(
            "football".into(),
            serde_json::json!({
                "Leagues": ["eng.1"],
                "Teams": [{"Id": "eng.1", "Name": "Premier League", "Kind": "league", "LeagueSlug": "eng.1"}]
            }),
        );
        assert!(migrate_football_leagues(&mut cfg2));
        assert_eq!(cfg2.settings.football_favorite_leagues, vec!["eng.1"]);
    }

    #[test]
    fn android_folder_portal_items_show_in_panel_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let dir = std::env::temp_dir().join(format!(
            "palisades_portal_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("alpha.txt"), b"a");
        let _ = std::fs::write(dir.join("beta.txt"), b"b");
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "android-portal".to_string();
        c.name = "Portal".to_string();
        c.is_android_folder = true;
        c.x = 300.0;
        c.y = 150.0;
        c.width = 96.0;
        c.height = 96.0;
        c.android_animation_duration_ms = 10.0;
        c.folder_portal_path = dir.to_string_lossy().to_string();
        c.shortcuts = vec![Item { name: "Stored".to_string(), ..Default::default() }];
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        app.open_android = Some("android-portal".to_string());
        app.android_anim = anim::ExpandAnimator::default();
        app.android_anim.update(true, Instant::now(), 0.0);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let rects = app.container_item_rects.get(&0).cloned().unwrap_or_default();
        assert_eq!(rects.len(), 2, "2 fichiers du dossier portal dans le panneau Android");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn android_panel_marquee_selects_shortcuts_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "android-sel".to_string();
        c.name = "Apps".to_string();
        c.is_android_folder = true;
        c.x = 300.0;
        c.y = 150.0;
        c.width = 96.0;
        c.height = 96.0;
        c.android_animation_duration_ms = 10.0;
        c.shortcuts = ["One", "Two", "Three", "Four"]
            .iter()
            .map(|n| Item { name: (*n).to_string(), ..Default::default() })
            .collect();
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        app.open_android = Some("android-sel".to_string());
        app.android_anim = anim::ExpandAnimator::default();
        app.android_anim.update(true, Instant::now(), 0.0);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let zone = app.container_content_rects.get(&0).copied().expect("zone panneau Android");
        let rects = app.container_item_rects.get(&0).cloned().unwrap_or_default();
        assert_eq!(rects.len(), 4, "4 raccourcis dans le panneau Android");
        let start = Pos2::new(zone.left() + 2.0, zone.bottom() - 4.0);
        let end = Pos2::new(zone.right() - 4.0, zone.top() + 4.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(start), ev_btn(start, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(end)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(end, false)], |ui| app.overlay_frame(ui.ctx()));
        let sel = app.container_selected.get(&0).cloned().unwrap_or_default();
        assert_eq!(sel.len(), 4, "les 4 raccourcis Android sélectionnés: {:?}", sel);
    }

    #[test]
    fn classic_shortcut_lines_and_football_negative_gaps_parse() {
        let mut c = Container::default();
        assert_eq!(c.shortcut_max_lines(), 1);
        c.two_line_shortcuts = true;
        assert_eq!(c.shortcut_max_lines(), 2);
        c.shortcut_lines = 3;
        assert_eq!(c.shortcut_max_lines(), 3);
        c.shortcut_lines = 1;
        assert_eq!(c.shortcut_max_lines(), 1);

        let custom = serde_json::json!({
            "RowGap": -12,
            "CardGap": -8,
            "LineGap": -6,
            "VsGap": -4,
            "TeamGap": -3,
            "DateGap": -5
        });
        let cfg = football_g::config_from_custom(&custom, "classic", true, 10);
        assert_eq!(cfg.row_gap, -12.0);
        assert_eq!(cfg.card_gap, -8.0);
        assert_eq!(cfg.line_gap, -6.0);
        assert_eq!(cfg.vs_gap, -4.0);
        assert_eq!(cfg.team_gap, -3.0);
        assert_eq!(cfg.date_gap, -5.0);
    }

    #[test]
    fn new_android_folder_is_96_tile_centered_on_click() {
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut app = PalisadesApp::for_test(cfg);
        app.create_from_rect("android", Pos2::new(200.0, 150.0), None, 1280.0, 720.0);
        let c = app.config.containers.last().expect("container créé");
        assert!(c.is_android_folder);
        assert_eq!(c.width, 96.0);
        assert_eq!(c.height, 96.0);
        assert_eq!((c.x, c.y), (200.0, 150.0));
    }

    #[test]
    fn football_refresh_click_starts_spinner_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut g = GadgetInstance::new(GadgetKind::Football, "Football", 100.0, 100.0);
        g.width = 380.0;
        g.height = 300.0;
        cfg.gadgets.push(g);
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        // Header du widget Football : bouton ⟳ en haut à droite.
        let btn = Pos2::new(100.0 + 380.0 - 10.0 - 13.0, 100.0 + 28.0 + 8.0 + 13.0);
        click_overlay(&ctx, &mut app, size, btn);
        assert!(app.football.loading, "le clic sur ⟳ lance le chargement");
        assert!(app.football.spin_until.is_some(), "rotation minimale programmée");
    }

    #[test]
    fn android_shortcut_and_title_max_lines_resolution() {
        let mut c = Container::default();
        // Défaut : two_line_shortcuts = false -> 1 ligne de raccourci ;
        // android_title_two_line = true -> 2 lignes de titre.
        assert_eq!(c.android_shortcut_max_lines(), 1);
        assert_eq!(c.android_title_max_lines(), 2);
        c.two_line_shortcuts = true;
        assert_eq!(c.android_shortcut_max_lines(), 2);
        c.android_shortcut_lines = 3;
        assert_eq!(c.android_shortcut_max_lines(), 3);
        c.android_shortcut_lines = 99;
        assert_eq!(c.android_shortcut_max_lines(), 3);
        c.android_shortcut_lines = 0;
        c.two_line_shortcuts = false;
        assert_eq!(c.android_shortcut_max_lines(), 1);
        c.android_title_two_line = false;
        assert_eq!(c.android_title_max_lines(), 1);
    }

    #[test]
    fn football_custom_text_fields_parse() {
        let custom = serde_json::json!({
            "TeamNameFormat": "abbr",
            "LogoSize": 42.0,
            "TodayColor": "#FF0000",
            "TodayFontSize": 18.0,
            "TeamColor": "#00FF00",
            "TeamFontSize": 15.0,
            "ScoreColor": "#0000FF",
            "ScoreFontSize": 20.0,
            "DateColor": "#123456",
            "DateFontSize": 11.0,
            "LeagueColor": "#ABCDEF",
            "LeagueFontSize": 10.0,
            "LiveColor": "#FF00AA",
            "RowGap": 14.0,
            "CardGap": 10.0,
            "LineGap": 6.0,
            "VsGap": 12.0,
            "TeamGap": 8.0,
            "DateGap": 9.0
        });
        let cfg = football_g::config_from_custom(&custom, "Default", true, 10);
        assert_eq!(cfg.team_name_format, "abbr");
        assert_eq!(cfg.logo_size, 42.0);
        assert_eq!(cfg.today_color, "#FF0000");
        assert_eq!(cfg.team_color, "#00FF00");
        assert_eq!(cfg.score_color, "#0000FF");
        assert_eq!(cfg.date_color, "#123456");
        assert_eq!(cfg.league_color, "#ABCDEF");
        assert_eq!(cfg.live_color, "#FF00AA");
        assert_eq!(cfg.today_font_size, 18.0);
        assert_eq!(cfg.team_font_size, 15.0);
        assert_eq!(cfg.score_font_size, 20.0);
        assert_eq!(cfg.date_font_size, 11.0);
        assert_eq!(cfg.league_font_size, 10.0);
        assert_eq!(cfg.row_gap, 14.0);
        assert_eq!(cfg.card_gap, 10.0);
        assert_eq!(cfg.line_gap, 6.0);
        assert_eq!(cfg.vs_gap, 12.0);
        assert_eq!(cfg.team_gap, 8.0);
        assert_eq!(cfg.date_gap, 9.0);
        // Format inconnu -> full ; valeurs par défaut sinon.
        let cfg2 = football_g::config_from_custom(&serde_json::json!({ "TeamNameFormat": "nope" }), "Default", true, 10);
        assert_eq!(cfg2.team_name_format, "full");
        assert_eq!(cfg2.logo_size, 0.0);
        assert_eq!(cfg2.team_font_size, 0.0);
        assert!(cfg2.team_color.is_empty());
        assert!(cfg2.live_color.is_empty());
        assert_eq!(cfg2.row_gap, 8.0);
        assert_eq!(cfg2.card_gap, 6.0);
        assert_eq!(cfg2.team_gap, 4.0);
    }

    #[test]
    fn known_desktop_icon_keeps_cell_under_container() {
        let sw = 1280.0;
        let sh = 720.0;
        let cols = (((sw - 24.0) / DESKTOP_ICON_W).floor() as i32).max(1);
        let rows = (((sh - 24.0) / DESKTOP_ICON_H).floor() as i32).max(1);
        let cell = (1, 1);
        let p = desktop_cell_pos(cell.0, cell.1);
        let icon_rect = Rect::from_min_size(p, Vec2::new(DESKTOP_ICON_W, DESKTOP_ICON_H));
        // Un container recouvre la case : une NOUVELLE icône serait bloquée…
        let container = icon_rect.expand(4.0);
        let occupied = HashSet::new();
        assert!(!desktop_cell_free(cell, &occupied, &[container], sw, sh, cols, rows));
        // … mais une icône déjà connue garde sa case.
        assert_eq!(known_icon_cell(cell, &occupied, sw, sh, cols, rows), cell);
        // Deux icônes ne se chevauchent jamais : la 2e est décalée.
        let mut occupied2 = HashSet::new();
        occupied2.insert(cell);
        let other = known_icon_cell(cell, &occupied2, sw, sh, cols, rows);
        assert_ne!(other, cell);
    }

    #[test]
    fn android_tile_stays_under_container_zorder_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut android = Container::default();
        android.id = "android-z".to_string();
        android.name = "Apps".to_string();
        android.is_android_folder = true;
        android.x = 300.0;
        android.y = 200.0;
        android.width = 96.0;
        android.height = 96.0;
        android.android_animation_duration_ms = 60.0;
        android.shortcuts = vec![Item { name: "App".to_string(), ..Default::default() }];
        cfg.containers.push(android);
        let mut normal = Container::default();
        normal.id = "normal-z".to_string();
        normal.name = "Normal".to_string();
        normal.x = 250.0;
        normal.y = 180.0;
        normal.width = 80.0;
        normal.height = 160.0;
        normal.is_expanded = true;
        normal.shortcuts = vec![Item { name: "X".to_string(), ..Default::default() }];
        cfg.containers.push(normal);
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        // Zone de chevauchement : le container (Middle) est au-dessus de la tuile.
        let overlap = ctx.layer_id_at(Pos2::new(320.0, 250.0)).expect("couche au chevauchement");
        assert_eq!(overlap.order, egui::Order::Middle, "couche {:?}", overlap);
        assert_eq!(overlap.id, Id::new(("container", 1)));
        // Zone tuile seule : couche Middle (tuile Android, au-dessus de l'ambiance).
        let tile_only = ctx.layer_id_at(Pos2::new(380.0, 250.0)).expect("couche tuile");
        assert_eq!(tile_only.order, egui::Order::Middle, "couche {:?}", tile_only);
        assert_eq!(tile_only.id, Id::new(("android_tile", 0)));
        // Ouvre le panneau Android (Foreground), puis le referme.
        app.open_android = Some("android-z".to_string());
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        std::thread::sleep(Duration::from_millis(80));
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let panel = ctx.layer_id_at(Pos2::new(348.0, 248.0)).expect("panneau");
        assert_eq!(panel.order, egui::Order::Foreground);
        app.android_closing = true;
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        std::thread::sleep(Duration::from_millis(80));
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        assert_eq!(app.open_android, None);
        // Après fermeture : la tuile reste sous le container.
        let overlap = ctx.layer_id_at(Pos2::new(320.0, 250.0)).expect("couche après fermeture");
        assert_eq!(overlap.order, egui::Order::Middle);
        assert_eq!(overlap.id, Id::new(("container", 1)));
    }

    #[test]
    fn desktop_single_click_launches_on_release_not_drag_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        cfg.settings.desktop_single_click = true;
        let mut app = PalisadesApp::for_test(cfg);
        app.desktop_icons.push(DesktopIcon {
            path: "C:\\nope\\fake.lnk".to_string(),
            item: Item { name: "Fake".to_string(), ..Default::default() },
            pos: Pos2::new(100.0, 100.0),
        });
        let center = Pos2::new(100.0 + DESKTOP_ICON_W * 0.5, 100.0 + 30.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(center)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(center)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(center), ev_btn(center, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        assert_eq!(app.desktop_press_launch.as_deref(), Some("C:\\nope\\fake.lnk"));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(center, false)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        assert!(app.desktop_press_launch.is_none(), "pending consommé au release");
        assert!(app.desktop_last_click.is_some(), "clic simple mémorisé");
        // Drag : pas de lancement, icône déplacée.
        let before = app.desktop_icons[0].pos;
        let end = Pos2::new(center.x + 120.0, center.y + 80.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(center)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(center), ev_btn(center, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(end)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(end)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(end, false)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        assert!(app.desktop_press_launch.is_none());
        assert_ne!(app.desktop_icons[0].pos, before, "drag déplace l'icône");
    }

    #[test]
    fn snapshot_capture_uses_logical_size_and_preview_renders() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(rich_config());
        app.ui_ppp = 2.0;
        app.push_snapshot("Manual", Some("Test".to_string()));
        let snap = app.config.snapshots.last().expect("snapshot créé").clone();
        let (_, _, sw_px, sh_px) = dwm::virtual_desktop();
        assert_eq!(snap.name, "Test");
        assert!((snap.screen_w - sw_px as f32 / 2.0).abs() < 0.01);
        assert!((snap.screen_h - sh_px as f32 / 2.0).abs() < 0.01);
        assert!(!snap.containers.is_empty());
        // Aperçu schématique : containers, tuile Android et curtain.
        app.dash_page = DashPage::Snapshots;
        let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        assert!(!out.shapes.is_empty());
        let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        assert!(!out.shapes.is_empty());
    }

    #[test]
    fn snapshot_desktop_screenshot_is_loaded_for_preview_headless() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(rich_config());
        let img = image::RgbaImage::from_pixel(64, 36, image::Rgba([20, 30, 40, 255]));
        let p = std::env::temp_dir().join(format!(
            "palisades_snap_shot_test_{}.png",
            std::process::id()
        ));
        image::DynamicImage::ImageRgba8(img)
            .save_with_format(&p, image::ImageFormat::Png)
            .unwrap();
        app.push_snapshot("Manual", Some("Shot".to_string()));
        assert!(app.config.snapshots.last().unwrap().screenshot_path.is_none());
        let n = app.config.snapshots.len();
        app.config.snapshots[n - 1].screenshot_path =
            Some(p.to_string_lossy().to_string());
        app.dash_page = DashPage::Snapshots;
        let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        assert!(!out.shapes.is_empty());
        assert!(
            app.dash_logo.keys().any(|k| k.starts_with("snap|")),
            "texture de capture chargée pour l'aperçu"
        );
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn android_folder_details_view_and_filter_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "android-details".to_string();
        c.name = "Apps".to_string();
        c.is_android_folder = true;
        c.x = 300.0;
        c.y = 150.0;
        c.width = 96.0;
        c.height = 96.0;
        c.android_animation_duration_ms = 10.0;
        c.view_mode = "Details".to_string();
        c.shortcuts = ["Alpha", "Beta", "Gamma"]
            .iter()
            .map(|n| Item { name: (*n).to_string(), ..Default::default() })
            .collect();
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        app.open_android = Some("android-details".to_string());
        app.android_anim = anim::ExpandAnimator::default();
        app.android_anim.update(true, Instant::now(), 0.0);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let rects = app.container_item_rects.get(&0).cloned().unwrap_or_default();
        assert_eq!(rects.len(), 3, "3 lignes en mode Details");
        let h = rects[0].1.height();
        assert!((h - 28.0).abs() < 1.5, "hauteur ligne Details: {}", h);
        // Filtre recherche du panneau : ne garde que Beta.
        app.config.containers[0].filter_enabled = true;
        app.config.containers[0].filter_pattern = "Beta".to_string();
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let rects = app.container_item_rects.get(&0).cloned().unwrap_or_default();
        assert_eq!(rects.len(), 1, "filtre panneau Android");
        assert_eq!(rects[0].0, 1, "index d'origine conservé");
        // Hamburger + loupe dans le panneau ouvert.
        let (_, pr) = app.android_panel_rect.expect("rect panneau");
        let menu_pos = Pos2::new(pr.left() + 8.0 + 15.0, pr.top() + 5.0 + 14.0);
        click_overlay(&ctx, &mut app, size, menu_pos);
        assert_eq!(app.menu_for, Some(0), "menu hamburger Android ouvert");
        app.menu_for = None;
        let search_pos = Pos2::new(pr.right() - 38.0 + 15.0, pr.top() + 5.0 + 14.0);
        click_overlay(&ctx, &mut app, size, search_pos);
        assert!(
            app.search_open.contains("android-details"),
            "loupe Android ouvre la recherche"
        );
    }

    #[test]
    fn android_panel_drag_does_not_draw_desktop_marquee_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "android-drag".to_string();
        c.name = "Apps".to_string();
        c.is_android_folder = true;
        c.x = 300.0;
        c.y = 150.0;
        c.width = 96.0;
        c.height = 96.0;
        c.android_animation_duration_ms = 10.0;
        c.shortcuts = ["One", "Two", "Three", "Four"]
            .iter()
            .map(|n| Item { name: (*n).to_string(), ..Default::default() })
            .collect();
        cfg.containers.push(c);
        let mut b = Container::default();
        b.id = "target-b".to_string();
        b.name = "B".to_string();
        b.x = 900.0;
        b.y = 520.0;
        b.width = 300.0;
        b.height = 150.0;
        b.is_expanded = true;
        cfg.containers.push(b);
        let mut app = PalisadesApp::for_test(cfg);
        app.open_android = Some("android-drag".to_string());
        app.android_anim = anim::ExpandAnimator::default();
        app.android_anim.update(true, Instant::now(), 0.0);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let rects = app.container_item_rects.get(&0).cloned().unwrap_or_default();
        assert_eq!(rects.len(), 4);
        let r0 = rects[0].1;
        let r1 = rects[1].1;
        // Marquee depuis le bas vide du panneau vers les 2 premiers items.
        let zone = app.container_content_rects.get(&0).copied().expect("zone panneau");
        let start = Pos2::new(zone.left() + 2.0, zone.bottom() - 4.0);
        let end = Pos2::new(r1.right() - 2.0, r0.top() + 2.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(start)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(start), ev_btn(start, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(end)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_btn(end, false)], |ui| app.overlay_frame(ui.ctx()));
        assert_eq!(app.container_selected.get(&0).map(|s| s.len()), Some(2));
        assert!(app.draw_rect.is_none());
        // Drag des 2 éléments sélectionnés vers le conteneur B.
        let target = Pos2::new(1000.0, 600.0);
        let p0 = app.container_item_rects.get(&0).unwrap()[0].1.center();
        let _ = test_frame_events(&ctx, size, vec![ev_move(p0)], |ui| app.overlay_frame(ui.ctx()));
        let _ = test_frame_events(&ctx, size, vec![ev_move(p0), ev_btn(p0, true)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let _ = test_frame_events(&ctx, size, vec![ev_move(target)], |ui| app.overlay_frame(ui.ctx()));
        assert!(
            app.draw_rect.is_none(),
            "pas de rectangle de bureau dessiné pendant le drag Android"
        );
        let _ = test_frame_events(&ctx, size, vec![ev_btn(target, false)], |ui| app.overlay_frame(ui.ctx()));
        assert_eq!(app.config.containers[0].shortcuts.len(), 2);
        assert_eq!(app.config.containers[1].shortcuts.len(), 2);
    }

    #[test]
    fn delete_key_removes_selected_shortcuts_and_selected_container_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "del-test".to_string();
        c.name = "Del".to_string();
        c.x = 100.0;
        c.y = 100.0;
        c.width = 300.0;
        c.height = 200.0;
        c.is_expanded = true;
        c.shortcuts = ["A", "B", "C"]
            .iter()
            .map(|n| Item { name: (*n).to_string(), ..Default::default() })
            .collect();
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        let mut sel = HashSet::new();
        sel.insert(0usize);
        sel.insert(2usize);
        app.container_selected.insert(0, sel);
        app.selected_item = Some((0, 0));
        let del = egui::Event::Key {
            key: egui::Key::Delete,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        let _ = test_frame_events(&ctx, size, vec![del.clone()], |ui| app.overlay_frame(ui.ctx()));
        assert_eq!(app.config.containers[0].shortcuts.len(), 1, "sélection multi supprimée");
        assert_eq!(app.config.containers[0].shortcuts[0].name, "B");
        // Suppr sur un conteneur sélectionné sur l'overlay.
        app.overlay_sel_container = Some(0);
        app.selected_item = None;
        app.container_selected.clear();
        let _ = test_frame_events(&ctx, size, vec![del], |ui| app.overlay_frame(ui.ctx()));
        assert!(app.config.containers.is_empty(), "conteneur supprimé par Suppr");
        assert_eq!(app.overlay_sel_container, None);
    }

    #[test]
    fn android_auto_close_after_idle_headless() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "android-idle".to_string();
        c.name = "Idle".to_string();
        c.is_android_folder = true;
        c.x = 300.0;
        c.y = 150.0;
        c.width = 96.0;
        c.height = 96.0;
        c.android_animation_duration_ms = 10.0;
        c.auto_hide = true;
        c.auto_hide_delay_ms = 1000.0;
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        app.open_android = Some("android-idle".to_string());
        app.android_anim = anim::ExpandAnimator::default();
        app.android_anim.update(true, Instant::now(), 0.0);
        app.auto_hide_leave
            .insert("android-idle".to_string(), Instant::now() - Duration::from_secs(5));
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        assert!(app.android_closing, "panneau Android fermé après inactivité");
    }

    #[test]
    fn dashboard_current_page_search_filters_cards_headless() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(rich_config());
        app.dash_page = DashPage::Containers;
        app.selected_container = Some(4);
        app.dash_page_search = "panel width".to_string();
        let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        let visible: Vec<String> = ctx
            .data(|d| d.get_temp(Id::new("dash_visible_sections")))
            .unwrap_or_default();
        assert!(visible.iter().any(|s| s == "android folder settings"));
        assert!(!visible.iter().any(|s| s == "behavior"));
        // Mode strict + surbrillance de la carte résultat.
        app.dash_page_search = "panel width".to_string();
        app.dash_page_strict = true;
        let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        let visible: Vec<String> = ctx
            .data(|d| d.get_temp(Id::new("dash_visible_sections")))
            .unwrap_or_default();
        assert_eq!(visible, vec!["android folder settings"]);
        assert!(!app.dash_match_key.is_empty());
        app.dash_page_search.clear();
        app.dash_page_strict = false;
        let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        app.dash_highlight_label = Some((
            "shortcuts".to_string(),
            "shortcuts".to_string(),
            Instant::now(),
        ));
        app.dash_scroll_label = Some(("shortcuts".to_string(), "shortcuts".to_string()));
        let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        assert!(
            app.dash_scroll_label.is_none(),
            "libellé exact du réglage retrouvé et scroll appliqué"
        );
        assert!(app.dash_highlight_label.is_some(), "réglage ciblé mis en surbrillance");
        let gone: Option<Vec<String>> = ctx.data(|d| d.get_temp(Id::new("dash_visible_sections")));
        assert!(gone.is_none(), "filtre retiré quand la recherche est vide");
        // Recherche "idle" avec un conteneur classique sélectionné : la carte
        // Android Folder Settings (conditionnelle) ne doit pas apparaître.
        app.selected_container = Some(0);
        app.dash_page_search = "idle".to_string();
        app.dash_page_strict = true;
        let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        let visible: Vec<String> = ctx
            .data(|d| d.get_temp(Id::new("dash_visible_sections")))
            .unwrap_or_default();
        assert!(visible.iter().any(|s| s == "behavior"));
        assert!(!visible.iter().any(|s| s == "android folder settings"));
        // Avec un Android Folder sélectionné, la carte Android apparaît.
        app.selected_container = Some(4);
        let _ = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
        let visible: Vec<String> = ctx
            .data(|d| d.get_temp(Id::new("dash_visible_sections")))
            .unwrap_or_default();
        assert!(visible.iter().any(|s| s == "android folder settings"));
    }

    #[test]
    fn clipboard_multi_selection_cut_and_paste_and_curtain_drop_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        let item = |name: &str| Item {
            name: name.to_string(),
            target_path: format!("C:\\fake\\{name}.lnk"),
            shortcut_path: format!("C:\\fake\\{name}.lnk"),
            ..Default::default()
        };
        cfg.containers[0].shortcuts = vec![item("A"), item("B"), item("C")];
        cfg.containers[0].x = 400.0;
        cfg.containers[0].y = 80.0;
        cfg.containers[0].width = 320.0;
        cfg.containers[0].height = 240.0;
        let mut curtain = Container::default();
        curtain.id = "curtain-1".to_string();
        curtain.name = "Curtain".to_string();
        curtain.is_curtain_mode = true;
        curtain.curtain_direction = "LeftToRight".to_string();
        curtain.y = 100.0;
        curtain.height = 400.0;
        curtain.curtain_open_width = 280.0;
        cfg.containers.push(curtain);
        let mut app = PalisadesApp::for_test(cfg);
        app.container_selected.insert(0, [0usize, 2].into_iter().collect());
        let _ = test_frame_events(&ctx, (800.0, 600.0), vec![egui::Event::Cut], |ui| {
            app.overlay_frame(ui.ctx());
        });
        assert_eq!(app.clipboard.len(), 2, "Ctrl+X copie la sélection multiple");
        assert_eq!(app.config.containers[0].shortcuts.len(), 1);
        assert_eq!(app.config.containers[0].shortcuts[0].name, "B");
        // Coller sous la souris : le curseur réel est sur le conteneur.
        dwm::set_test_cursor(Some((450.0, 120.0)));
        let _ = test_frame_events(&ctx, (800.0, 600.0), vec![egui::Event::Paste(String::new())], |ui| {
            app.overlay_frame(ui.ctx());
        });
        assert_eq!(app.config.containers[0].shortcuts.len(), 3, "Ctrl+V colle les éléments");
        let toast = app.paste_toast.as_ref().expect("popup de collage affiché après Ctrl+V");
        assert!(toast.text.contains('2'), "popup: {}", toast.text);
        assert!((toast.pos.x - 450.0).abs() < 0.01 && (toast.pos.y - 120.0).abs() < 0.01, "popup sous la souris");
        // Re-coller les mêmes raccourcis dans le même conteneur : noms numérotés.
        let _ = test_frame_events(&ctx, (800.0, 600.0), vec![egui::Event::Paste(String::new())], |ui| {
            app.overlay_frame(ui.ctx());
        });
        dwm::set_test_cursor(None);
        let names: Vec<String> = app.config.containers[0]
            .shortcuts
            .iter()
            .map(|it| it.name.clone())
            .collect();
        assert_eq!(names, vec!["B", "A", "C", "A (1)", "C (1)"], "doublons numérotés");
        // Drag desktop vers un conteneur curtain ouvert.
        app.open_curtains.insert("curtain-1".to_string());
        let dragging: HashSet<String> = HashSet::new();
        let target = app.desktop_drop_target_at(Pos2::new(150.0, 200.0), 1280.0, 720.0, &dragging);
        assert!(
            matches!(target, Some(DropTarget::Container(1))),
            "un conteneur curtain ouvert accepte le drop"
        );
    }

    #[test]
    fn pasted_desktop_icons_are_placed_near_pointer_headless() {
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        cfg.desktop_icon_positions.clear();
        let mut app = PalisadesApp::for_test(cfg);
        app.desktop_icons.clear();
        let new_paths = vec![
            "C:\\fake-desktop\\paste_a.txt".to_string(),
            "C:\\fake-desktop\\paste_b.txt".to_string(),
        ];
        let at = Pos2::new(900.0, 500.0);
        app.place_pasted_desktop_icons(&new_paths, at, 1600.0, 900.0);
        let a = app.config.desktop_icon_positions.get(&new_paths[0]).copied().unwrap();
        let b = app.config.desktop_icon_positions.get(&new_paths[1]).copied().unwrap();
        let desired = desktop_pos_cell(Pos2::new(
            at.x - DESKTOP_ICON_W * 0.5,
            at.y - DESKTOP_ICON_H * 0.5,
        ));
        assert_eq!(desktop_pos_cell(Pos2::new(a[0], a[1])), desired, "icone collée sous la souris");
        assert_ne!((a[0], a[1]), (b[0], b[1]), "les icônes collées ne se chevauchent pas");
    }

    #[test]
    fn search_all_highlight_scrolls_target_into_view_headless() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(AppConfig::default_config());
        app.dash_page = DashPage::AppSettings;
        let key = ("contributors".to_string(), "contributors".to_string());
        ctx.data_mut(|d| d.insert_temp(Id::new("dash_scroll_target"), "Contributors".to_string()));
        app.dash_highlight_label = Some((key.0.clone(), key.1.clone(), Instant::now()));
        app.dash_scroll_label = Some(key);
        let mut target_y = None;
        for _ in 0..6 {
            let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
            for cs in &out.shapes {
                if let egui::Shape::Text(ts) = &cs.shape {
                    if ts.galley.text().trim() == "Contributors" {
                        target_y = Some(ts.pos.y);
                    }
                }
            }
        }
        let y = target_y.expect("libellé Contributors peint");
        assert!(
            y > 0.0 && y < 720.0,
            "le réglage ciblé doit être ramené dans la fenêtre (y={y})"
        );
        assert!(
            app.dash_scroll_label.is_none(),
            "scroll terminé une fois la cible visible"
        );
    }

    #[test]
    fn app_settings_update_and_contributors_render_headless() {
        let ctx = test_ctx();
        let mut app = PalisadesApp::for_test(AppConfig::default_config());
        app.dash_page = DashPage::AppSettings;
        let rel = update::ReleaseInfo {
            version: "0.3.0".to_string(),
            tag: "rust-v0.3.0".to_string(),
            page_url: "https://github.com/Walkoud/Palisades/releases/tag/rust-v0.3.0".to_string(),
            setup_url: Some("https://example.invalid/Palisades_setup.exe".to_string()),
        };
        let events = vec![
            update::UpdateEvent::Checking,
            update::UpdateEvent::Available(rel.clone()),
            update::UpdateEvent::Downloading {
                version: "0.3.0".to_string(),
            },
            update::UpdateEvent::Ready {
                version: "0.3.0".to_string(),
                path: std::env::temp_dir().join("palisades_update_test_setup.exe"),
            },
            update::UpdateEvent::Installing {
                version: "0.3.0".to_string(),
            },
            update::UpdateEvent::UpToDate {
                version: env!("CARGO_PKG_VERSION").to_string(),
            },
            update::UpdateEvent::Error("network".to_string()),
        ];
        for ev in events {
            app.update_state.apply(ev);
            let out = test_frame(&ctx, (1100.0, 900.0), |ui| app.draw_dashboard(ui));
            assert!(!out.shapes.is_empty());
        }
    }

    #[test]
    fn classic_auto_hide_closes_after_idle_headless() {
        let ctx = test_ctx();
        let mut cfg = AppConfig::default_config();
        cfg.containers.truncate(1);
        {
            let c = &mut cfg.containers[0];
            c.id = "classic-idle".to_string();
            c.name = "Idle".to_string();
            c.x = 100.0;
            c.y = 100.0;
            c.width = 300.0;
            c.height = 250.0;
            c.is_expanded = false;
            c.auto_hide = true;
            c.auto_hide_delay_ms = 0.0;
            c.is_android_folder = false;
        }
        let size = (1280.0, 720.0);
        let mut app = PalisadesApp::for_test(cfg);
        // Souris sur le conteneur : il s'ouvre et reste ouvert (aucune fermeture
        // tant que la souris est dessus, même sans mouvement).
        let pos = Pos2::new(200.0, 120.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        assert!(app.config.containers[0].is_expanded, "survol ouvre le conteneur");
        let _ = test_frame_events(&ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        assert!(app.config.containers[0].is_expanded, "reste ouvert tant que la souris est dessus");
        // Délai 0 : dès que la souris quitte la zone, le conteneur se replie.
        let out = Pos2::new(1000.0, 600.0);
        let _ = test_frame_events(&ctx, size, vec![ev_move(out)], |ui| app.overlay_frame(ui.ctx()));
        assert!(!app.config.containers[0].is_expanded, "conteneur classique replié dès que la souris sort (délai 0)");
        // Délai 3000 ms : reste ouvert après la sortie, puis se replie une fois écoulé.
        app.config.containers[0].auto_hide_delay_ms = 3000.0;
        app.container_suppressed.clear();
        let _ = test_frame_events(&ctx, size, vec![ev_move(pos)], |ui| app.overlay_frame(ui.ctx()));
        assert!(app.config.containers[0].is_expanded, "survol rouvre le conteneur");
        let _ = test_frame_events(&ctx, size, vec![ev_move(out)], |ui| app.overlay_frame(ui.ctx()));
        assert!(app.config.containers[0].is_expanded, "reste ouvert après la sortie (délai 3000 ms)");
        app.auto_hide_leave
            .insert("classic-idle".to_string(), Instant::now() - Duration::from_secs(4));
        let _ = test_frame_events(&ctx, size, vec![ev_move(out)], |ui| app.overlay_frame(ui.ctx()));
        assert!(!app.config.containers[0].is_expanded, "se replie après 3000 ms hors zone");
    }
    #[test]
    fn island_widgets_render_real_views_and_edit_without_desktop_gadgets_headless() {
        let ctx = test_ctx();
        let mut cfg = rich_config();
        cfg.gadgets.clear();
        cfg.settings.island_enabled = true;
        cfg.settings.island_width = 420.0;
        cfg.settings.island_max_width = 600.0;
        let dir = std::env::temp_dir().join(format!(
            "palisades_island_portal_test_{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("Demo.txt"), b"x");
        let cid = cfg.containers[0].id.clone();
        cfg.containers[0].folder_portal_path = dir.to_string_lossy().to_string();
        cfg.settings.island_widgets = vec![
            "Clock".into(),
            "SystemMonitor".into(),
            "NowPlaying".into(),
            "Radio".into(),
            "Football".into(),
            "PostIt".into(),
            format!("ContainerPortal:{}", cid),
        ];
        let mut app = PalisadesApp::for_test(cfg);
        app.island.expanded = true;
        app.island.pinned = true;
        for i in 0..app.config.settings.island_widgets.len() {
            app.island.index = i;
            let _ = test_frame(&ctx, (420.0, 420.0), |ui| app.draw_island(ui));
            let out = test_frame(&ctx, (420.0, 420.0), |ui| app.draw_island(ui));
            assert!(!out.shapes.is_empty(), "widget {} doit peindre", i);
        }
        // Portail dossier : items lus dans le dossier (pas "No shortcuts").
        let c = app.config.containers[0].clone();
        let items = app.portal_items_if_any(&c).unwrap_or_default();
        assert!(items.iter().any(|it| it.display_name().starts_with("Demo")));
        // Options sans gadget bureau -> Settings.island_widget_custom.
        app.apply_island_menu("clock_sec", "Clock");
        app.apply_island_menu("clock_color:#FFFFFF", "Clock");
        app.apply_island_menu("postit_bg:#FFCCD5", "PostIt");
        app.apply_island_menu("sys_cpu", "SystemMonitor");
        let clock = app
            .config
            .settings
            .island_widget_custom
            .get("clock")
            .cloned()
            .unwrap_or_default();
        assert_eq!(clock.get("show_seconds").and_then(|v| v.as_bool()), Some(false));
        assert_eq!(clock.get("text_color").and_then(|v| v.as_str()), Some("#FFFFFF"));
        assert_eq!(
            app.config
                .settings
                .island_widget_custom
                .get("postit")
                .and_then(|v| v.get("bg_color"))
                .and_then(|v| v.as_str()),
            Some("#FFCCD5")
        );
        assert_eq!(
            app.config
                .settings
                .island_widget_custom
                .get("systemmonitor")
                .and_then(|v| v.get("show_cpu"))
                .and_then(|v| v.as_bool()),
            Some(false)
        );
        // L'editeur du dashboard fonctionne aussi sans gadget bureau.
        app.dash_page = DashPage::Dashboard;
        for key in [
            "Clock",
            "SystemMonitor",
            "NowPlaying",
            "Radio",
            "Football",
            "PostIt",
        ] {
            app.island_selected_widget = Some(key.to_string());
            let out = test_frame(&ctx, (1100.0, 720.0), |ui| app.draw_dashboard(ui));
            assert!(!out.shapes.is_empty(), "editeur {}", key);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn menu_nested_submenus_stay_open_when_pointer_moves_to_children() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let ctx = test_ctx();
        let entries = vec![
            menu::Entry::item("create", "Create shortcut"),
            menu::Entry::sep(),
            menu::Entry::sub(
                "Display",
                vec![
                    menu::Entry::sub(
                        "Filter",
                        vec![
                            menu::Entry::item("filter:All", "All"),
                            menu::Entry::item("filter:Applications", "Programs"),
                        ],
                    ),
                    menu::Entry::sep(),
                    menu::Entry::sub(
                        "View mode",
                        vec![
                            menu::Entry::item("view:Icons", "Icons"),
                            menu::Entry::item("view:Details", "Details"),
                        ],
                    ),
                ],
            ),
            menu::Entry::sub("Options", vec![menu::Entry::item("opt", "Opt")]),
        ];
        let size = (1280.0, 720.0);
        let pos = Pos2::new(100.0, 100.0);
        let id = Id::new("test_nested_menu");
        let rect_cell = Rc::new(RefCell::new(Rect::NOTHING));
        let run = |events: Vec<egui::Event>, rect_cell: &Rc<RefCell<Rect>>| {
            let rc = rect_cell.clone();
            let _ = test_frame_events(&ctx, size, events, |ui| {
                let (r, _) = menu::show(ui.ctx(), id, pos, &entries, 218.0);
                *rc.borrow_mut() = r;
            });
        };
        // Survol de "Display" (2e item : 6 + 30 + 11 + 15).
        let display = Pos2::new(pos.x + 40.0, pos.y + 62.0);
        run(vec![ev_move(display)], &rect_cell);
        run(vec![ev_move(display)], &rect_cell);
        run(vec![ev_move(display)], &rect_cell);
        let r1 = *rect_cell.borrow();
        // Aller dans le sous-menu Display sur "Filter" (2e item du sous-menu).
        let filter = Pos2::new(r1.right() - 40.0, display.y);
        run(vec![ev_move(filter)], &rect_cell);
        run(vec![ev_move(filter)], &rect_cell);
        run(vec![ev_move(filter)], &rect_cell);
        let r2 = *rect_cell.borrow();
        // Aller dans le sous-menu Filter (3e niveau) sur "Programs".
        let leaf = Pos2::new(r2.right() - 40.0, filter.y + 36.0);
        run(vec![ev_move(leaf)], &rect_cell);
        run(vec![ev_move(leaf)], &rect_cell);
        run(vec![ev_move(leaf)], &rect_cell);
        let r3 = *rect_cell.borrow();
        let state3: (Option<usize>, Rect, u64) = ctx
            .data(|d| d.get_temp::<(Option<usize>, Rect, u64)>(id))
            .unwrap_or((None, Rect::NOTHING, u64::MAX));
        assert!(r3.width() > 400.0, "le rect total doit couvrir les sous-menus : {:?}", r3);
        assert!(state3.0.is_some(), "le menu de base doit rester ouvert dans le 3e niveau: {:?}", state3);
        // Pointeur hors du panneau et des sous-menus : les sous-menus se ferment.
        let outside = Pos2::new(900.0, 650.0);
        run(vec![ev_move(outside)], &rect_cell);
        run(vec![ev_move(outside)], &rect_cell);
        let state4: (Option<usize>, Rect, u64) = ctx
            .data(|d| d.get_temp::<(Option<usize>, Rect, u64)>(id))
            .unwrap_or((None, Rect::NOTHING, u64::MAX));
        assert!(state4.0.is_none(), "sous-menu ferme quand le pointeur quitte le panneau: {:?}", state4);
        // Rouvrir "Display", puis fermer le menu deux frames, puis rouvrir avec
        // le pointeur sur le padding : aucun sous-menu fantome ne doit revenir.
        run(vec![ev_move(display)], &rect_cell);
        run(vec![ev_move(display)], &rect_cell);
        let _ = test_frame(&ctx, size, |_| {});
        let _ = test_frame(&ctx, size, |_| {});
        let pad = Pos2::new(pos.x + 3.0, pos.y + 3.0);
        run(vec![ev_move(pad)], &rect_cell);
        let state5: (Option<usize>, Rect, u64) = ctx
            .data(|d| d.get_temp::<(Option<usize>, Rect, u64)>(id))
            .unwrap_or((None, Rect::NOTHING, u64::MAX));
        assert!(state5.0.is_none(), "pas de sous-menu fantome a la reouverture: {:?}", state5);
    }

    #[test]
    fn overlay_autohide_container_keeps_nested_hamburger_menu_open() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "menu-c".into();
        c.name = "C".into();
        c.x = 100.0;
        c.y = 100.0;
        c.width = 420.0;
        c.height = 320.0;
        c.shortcuts = vec![Item {
            name: "A".into(),
            ..Default::default()
        }];
        c.auto_hide = true;
        c.auto_hide_delay_ms = 100.0;
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        app.menu_for = Some(0);
        let step = |app: &mut PalisadesApp, p: Pos2| {
            for _ in 0..3 {
                let _ = test_frame_events(&ctx, size, vec![ev_move(p)], |ui| {
                    app.overlay_frame(ui.ctx())
                });
            }
        };
        step(&mut app, Pos2::new(150.0, 201.0));
        assert!(
            app.menu_rect.map(|r| r.width() > 230.0).unwrap_or(false),
            "Display submenu ouvert"
        );
        let r1 = app.menu_rect.unwrap();
        step(&mut app, Pos2::new(r1.right() - 30.0, 202.0));
        let r2 = app.menu_rect.unwrap();
        assert!(r2.width() > 420.0, "Filter submenu ouvert: {:?}", r2);
        step(&mut app, Pos2::new(r2.right() - 30.0, 233.0));
        std::thread::sleep(std::time::Duration::from_millis(450));
        let _ = test_frame_events(
            &ctx,
            size,
            vec![ev_move(Pos2::new(r2.right() - 30.0, 233.0))],
            |ui| app.overlay_frame(ui.ctx()),
        );
        assert_eq!(app.menu_for, Some(0), "menu toujours ouvert au 3e niveau");
        assert!(
            app.config.containers[0].is_expanded,
            "le conteneur auto-hide reste ouvert tant que le menu l'est"
        );
        assert!(
            app.menu_rect.map(|r| r.width() > 600.0).unwrap_or(false),
            "rect couvre le 3e niveau: {:?}",
            app.menu_rect
        );
    }

    #[test]
    fn hamburger_menu_keeps_fixed_anchor_and_curtain_stays_open() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "curtain-menu".into();
        c.name = "Curtain".into();
        c.is_curtain_mode = true;
        c.curtain_direction = "BottomToTop".into();
        c.collapsed_height = 52.0;
        c.curtain_open_height = 300.0;
        c.x = 200.0;
        c.y = 300.0;
        c.width = 320.0;
        c.height = 320.0;
        c.is_expanded = true;
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        app.open_curtains.insert("curtain-menu".into());
        app.menu_for = Some(0);
        app.hamburger_menu_pos = Some(Pos2::new(500.0, 400.0));
        let far = Pos2::new(1100.0, 80.0);
        // Deux frames : egui stabilise la taille de l'Area au 2e passage.
        for _ in 0..2 {
            let _ = test_frame_events(&ctx, size, vec![ev_move(far)], |ui| {
                app.overlay_frame(ui.ctx())
            });
        }
        assert!(
            app.open_curtains.contains("curtain-menu"),
            "le curtain reste ouvert tant que son menu est affiché"
        );
        let r1 = app.menu_rect.expect("menu hamburger affiché");
        assert!(
            (r1.left() - 500.0).abs() < 1.0 && (r1.top() - 400.0).abs() < 1.0,
            "menu ancré à sa position d'ouverture: {:?}",
            r1
        );
        // Déplacer/fermer le conteneur ne doit pas faire descendre le menu.
        app.config.containers[0].y += 180.0;
        app.config.containers[0].is_expanded = false;
        let _ = test_frame_events(&ctx, size, vec![ev_move(far)], |ui| {
            app.overlay_frame(ui.ctx())
        });
        let r2 = app.menu_rect.expect("menu toujours affiché");
        assert!(
            (r2.left() - r1.left()).abs() < 0.5 && (r2.top() - r1.top()).abs() < 0.5,
            "le menu ne suit pas le conteneur qui se ferme: {:?} vs {:?}",
            r2,
            r1
        );
        app.clear_overlay_menus_now();
        assert!(app.hamburger_menu_pos.is_none());
    }

    #[test]
    fn details_date_view_shows_modification_date_in_container_and_android_panel() {
        let ctx = test_ctx();
        let size = (1280.0, 720.0);
        let root = std::env::temp_dir().join(format!("palisades_details_date_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::create_dir_all(&root);
        let file_a = root.join("alpha.txt");
        let file_b = root.join("beta.txt");
        let _ = std::fs::write(&file_a, b"a");
        let _ = std::fs::write(&file_b, b"b");
        let mut cfg = AppConfig::default_config();
        cfg.containers.clear();
        cfg.gadgets.clear();
        let mut c = Container::default();
        c.id = "dates".into();
        c.name = "Dates".into();
        c.x = 100.0;
        c.y = 100.0;
        c.width = 420.0;
        c.height = 320.0;
        c.view_mode = "DetailsDate".into();
        c.shortcuts = vec![
            Item {
                name: "Alpha".into(),
                target_path: file_a.to_string_lossy().to_string(),
                ..Default::default()
            },
            Item {
                name: "Beta".into(),
                target_path: file_b.to_string_lossy().to_string(),
                ..Default::default()
            },
        ];
        cfg.containers.push(c);
        let mut app = PalisadesApp::for_test(cfg);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let rects = app.container_item_rects.get(&0).cloned().unwrap_or_default();
        assert_eq!(rects.len(), 2, "2 lignes en mode Details + Date");
        assert!(
            (rects[0].1.height() - 28.0).abs() < 1.5,
            "hauteur ligne Details + Date: {}",
            rects[0].1.height()
        );
        let first = app.config.containers[0].shortcuts[0].clone();
        let label = app.cached_item_date(&first);
        assert_eq!(label.len(), 16, "date YYYY-MM-DD HH:MM: {:?}", label);
        assert!(label.contains('-') && label.contains(':'));
        let link = Item {
            name: "Site".into(),
            is_url: true,
            url_target: "https://example.com".into(),
            ..Default::default()
        };
        assert_eq!(app.cached_item_date(&link), "Link");

        app.config.containers[0].is_android_folder = true;
        app.open_android = Some("dates".into());
        app.android_anim = anim::ExpandAnimator::default();
        app.android_anim.update(true, Instant::now(), 0.0);
        let _ = test_frame(&ctx, size, |ui| app.overlay_frame(ui.ctx()));
        let panel_rects = app.container_item_rects.get(&0).cloned().unwrap_or_default();
        assert_eq!(panel_rects.len(), 2, "2 lignes Details + Date dans le panneau Android");
        let _ = std::fs::remove_dir_all(&root);
    }
}
