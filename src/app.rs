mod dashboard;
mod menu;

use crate::core::config::AppConfig;
use crate::core::container::{Container, GadgetInstance, GadgetKind, Item};
use crate::core::{autosort, import_legacy, theme};
use crate::gadgets::{clock, football as football_g, nowplaying, postit, radio as radio_g, sysmon};
use crate::icons::cache::{texture_from_bytes, IconCache};
use crate::net::{football_api, radio_browser};
use crate::platform::{crypto, desktop, discord as discord_pf, dwm, shell, shellmenu, smtc};
use crate::window::{island::IslandState, overlay, tray};
use egui::{Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, Vec2};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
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
    AppSettings,
}

#[derive(Clone, Copy, PartialEq)]
enum ItemAction {
    Launch,
    Admin,
    Folder,
    Remove,
    Select,
    Context,
}

#[derive(Clone)]
struct ItemMenuState {
    container: usize,
    orig: Option<usize>,
    item: Item,
    pos: Pos2,
}

#[derive(Clone, Copy, PartialEq)]
enum ContainerMenuAction {
    ToggleLock,
    ToggleAutoHide,
    ToggleCurtain,
    EditProperties,
    Duplicate,
    Delete,
}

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
    Delete,
}

fn overlay_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_overlay_vp"))
}
fn dashboard_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_dashboard"))
}
fn island_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_island"))
}
fn bar_id() -> egui::ViewportId {
    egui::ViewportId(Id::new("palisades_np_bar"))
}

struct PalisadesApp {
    config: AppConfig,
    path: PathBuf,
    dirty: bool,
    icons: IconCache,
    dashboard_open: bool,
    started: bool,
    overlay_styled: bool,
    /// Signature écran courante ("WxH+L+T"), clé des profils resolution_positions.
    screen_sig: String,
    fonts_ready: bool,
    embedded: bool,
    last_bottom: Instant,
    tray: Option<tray::Tray>,
    media: nowplaying::MediaState,
    media_rx: Receiver<nowplaying::MediaState>,
    media_cmd: Sender<nowplaying::MediaCmd>,
    media_tex: Option<egui::TextureHandle>,
    media_thumb_key: u64,
    discord_tx: Sender<discord_pf::DiscordUpdate>,
    last_discord_key: String,
    radio: radio_g::RadioState,
    radio_rx: Receiver<radio_browser::RadioEvent>,
    radio_cmd: Sender<radio_browser::RadioCmd>,
    football: football_g::FootballState,
    foot_rx: Receiver<Result<Vec<football_g::MatchInfo>, String>>,
    foot_cmd: Sender<football_api::FootballCmd>,
    crest_cache: HashMap<String, egui::TextureHandle>,
    sysmon: sysmon::SysmonState,
    last_sysmon_update: Instant,
    island: IslandState,
    island_last_switch: Instant,
    island_hover_since: Option<Instant>,
    island_leave_since: Option<Instant>,
    open_curtains: HashSet<String>,
    open_android: Option<String>,
    new_name: String,
    new_path: String,
    snap_name: String,
    passthrough: bool,
    dragging: bool,
    dash_page: DashPage,
    selected_container: Option<usize>,
    selected_gadget: Option<usize>,
    search_open: HashSet<String>,
    editing_title: Option<(usize, String)>,
    lock_inputs: HashMap<String, String>,
    lock_failed: Option<String>,
    unlocked: HashSet<String>,
    selected_item: Option<(usize, usize)>,
    clipboard: Vec<Item>,
    undo_delete: Option<(usize, Item, usize)>,
    menu_for: Option<usize>,
    ctx_menu_for: Option<(usize, Pos2)>,
    item_menu: Option<ItemMenuState>,
    widget_menu: Option<(usize, Pos2)>,
    new_menu: Option<Pos2>,
    snap_rename: Option<(usize, String)>,
    svg_edit_index: Option<usize>,
    shell_menu_tx: Sender<shellmenu::ShellMenuOutcome>,
    shell_menu_rx: Receiver<shellmenu::ShellMenuOutcome>,
    shell_delete_prompt: Option<(usize, usize, String)>,
    autosort_rx: Receiver<String>,
    suspended: bool,
    dash_container_list: bool,
    menu_rect: Option<Rect>,
    portal_cache: HashMap<String, (Instant, Vec<Item>)>,
    quit_requested: bool,
    restore_phase: u8,
    lock_new_pw: String,
    lock_confirm_pw: String,
}

fn hash_bytes(b: &[u8]) -> u64 {
    let mut h: u64 = b.len() as u64 ^ 0x9E3779B97F4A7C15;
    for &x in b.iter().take(64).chain(b.iter().rev().take(64)) {
        h = (h ^ x as u64).wrapping_mul(0x100000001B3);
    }
    h
}

fn truncate_name(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() > max {
        let mut out: String = chars.iter().take(max).collect();
        out.push('…');
        out
    } else {
        s.to_string()
    }
}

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
    }
}

/// Nom court lisible d'un AUMID d'application media (ex. "Spotify.exe").
fn short_app_name(aumid: &str) -> String {
    aumid.rsplit(['\\', '/', '!', '_'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(aumid)
        .trim_end_matches(".exe")
        .to_string()
}

fn is_lnk(item: &Item) -> bool {
    !item.shortcut_path.is_empty() || item.launch_path().to_lowercase().ends_with(".lnk")
}

/// Charge Segoe UI depuis Windows. Sans ça egui utilise sa police par défaut
/// et le rendu ne ressemble pas au WPF d'origine (qui est en Segoe UI).
fn install_system_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let faces = [
        ("segoe_ui", "C:\\Windows\\Fonts\\segoeui.ttf"),
        ("segoe_ui_semibold", "C:\\Windows\\Fonts\\seguisb.ttf"),
    ];
    let mut loaded: Vec<String> = Vec::new();
    for (name, path) in faces {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
            loaded.push(name.to_owned());
        }
    }
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        for (i, name) in loaded.iter().rev().enumerate() {
            family.insert(i.min(family.len()), name.clone());
        }
    }
    ctx.set_fonts(fonts);
}

fn draw_item_icon(
    ui: &mut egui::Ui,
    item: &Item,
    icons: &mut IconCache,
    icon_size: f32,
) -> egui::Response {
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
    }
}

/// Dégradé linéaire façon LinearGradientBrush WPF (angle en degrés) sur un
/// rectangle arrondi. Maillage en éventail depuis le centre : coins exacts,
/// aucune bande visible (contraste avec les bandes de rects de l'ancienne version).
fn gradient_rounded_rect(
    painter: &egui::Painter,
    rect: Rect,
    cr: CornerRadius,
    start: Color32,
    end: Color32,
    angle_deg: f32,
) {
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
    painter.add(egui::Shape::mesh(mesh));
}

/// Cellule de raccourci : géométrie reprise de ContainerControl.xaml
/// (Border Margin=4 Padding=4,2 / CornerRadius=6 / hover #25FFFFFF,
/// icône Grid Margin=4,2,4,4, libellé Segoe UI 10 px limité à la largeur de l'icône).
fn draw_item_cell(
    ui: &mut egui::Ui,
    item: &Item,
    icons: &mut IconCache,
    icon_size: f32,
    two_line: bool,
    open_on_double_click: bool,
    label_color: Color32,
    selected: bool,
    show_arrow: bool,
) -> Option<ItemAction> {
    let mut action = None;
    let icon_sz = icon_size.clamp(14.0, 96.0);
    let label_h = if two_line { 30.0 } else { 16.0 };
    // Border Margin=4 (x2) + Padding 4,2 (x2) + Grid Margin 4,2,4,4 + label 16/30 + 2
    let cell_w = icon_sz + 16.0;
    let cell_h = 8.0 + 2.0 + 4.0 + icon_sz + 4.0 + label_h + 2.0;
    let (outer, resp) = ui.allocate_exact_size(egui::vec2(cell_w, cell_h), Sense::click());
    let inner = outer.shrink(4.0);
    let painter = ui.painter().clone();
    if selected {
        painter.rect_filled(inner, CornerRadius::same(6), Color32::from_rgba_unmultiplied(125, 211, 252, 70));
    } else if resp.hovered() {
        painter.rect_filled(inner, CornerRadius::same(6), Color32::from_rgba_unmultiplied(255, 255, 255, 0x25));
    }

    let icon_rect = Rect::from_min_size(
        Pos2::new(inner.left() + 4.0, inner.top() + 2.0 + 4.0 - 2.0),
        egui::vec2(icon_sz, icon_sz),
    );
    if let Some(t) = icons.get(ui.ctx(), &item.icon_source()) {
        painter.image(
            t.id,
            icon_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        let initials: String = item.display_name().chars().take(2).collect::<String>().to_uppercase();
        painter.rect_filled(icon_rect, CornerRadius::same(6), category_color(item.category()));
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
    // Libellé centré, largeur = icône (TextTrimming=CharacterEllipsis en 1 ligne)
    let label_rect = Rect::from_min_size(
        Pos2::new(inner.left() + 4.0, icon_rect.bottom() + 4.0),
        egui::vec2(icon_sz, label_h),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(label_rect), |ui| {
        ui.vertical_centered(|ui| {
            let text = egui::RichText::new(item.display_name()).size(10.0).color(label_color);
            if two_line {
                ui.add(egui::Label::new(text).wrap());
            } else {
                ui.add(egui::Label::new(text).truncate());
            }
        });
    });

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
    action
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
    out
}

impl PalisadesApp {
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
        let config = if path.exists() {
            AppConfig::load(&path).unwrap_or_else(|_| AppConfig::default_config())
        } else if let Some(legacy) = import_legacy::find_legacy_config() {
            import_legacy::import_file(&legacy).unwrap_or_else(|_| AppConfig::default_config())
        } else {
            AppConfig::default_config()
        };
        let (shell_menu_tx, shell_menu_rx) = channel::<shellmenu::ShellMenuOutcome>();
        let (autosort_tx, autosort_rx) = channel::<String>();
        autosort::spawn_watcher(autosort_tx);
        let (media_cmd, media_cmd_rx) = channel::<nowplaying::MediaCmd>();
        let (media_ev_tx, media_rx) = channel::<nowplaying::MediaState>();
        smtc::spawn_worker(media_cmd_rx, media_ev_tx);
        let (discord_tx, discord_rx) = channel::<discord_pf::DiscordUpdate>();
        discord_pf::spawn_worker(discord_rx);
        let (radio_cmd, radio_cmd_rx) = channel::<radio_browser::RadioCmd>();
        let (radio_ev_tx, radio_rx) = channel::<radio_browser::RadioEvent>();
        radio_browser::spawn_worker(radio_cmd_rx, radio_ev_tx);
        let (foot_cmd, foot_cmd_rx) = channel::<football_api::FootballCmd>();
        let (foot_ev_tx, foot_rx) = channel::<Result<Vec<football_g::MatchInfo>, String>>();
        football_api::spawn_worker(foot_cmd_rx, foot_ev_tx);
        let autostart = std::env::args().any(|a| a == "--autostart");
        let mut football = football_g::FootballState::default();
        if !config.settings.football_league.is_empty() {
            football.league = config.settings.football_league.clone();
        }
        football.favorites = config.settings.football_favorites.clone();
        let mut radio = radio_g::RadioState::default();
        radio.favorites = config.settings.radio_favorites.clone();
        let mut unlocked = HashSet::new();
        for c in &config.containers {
            if !c.is_password_locked {
                unlocked.insert(c.id.clone());
            }
        }
        PalisadesApp {
            config,
            path,
            dirty: false,
            icons: IconCache::default(),
            dashboard_open: !autostart,
            started: false,
            overlay_styled: false,
            screen_sig: dwm::screen_signature(),
            fonts_ready: false,
            embedded: false,
            last_bottom: Instant::now() - Duration::from_secs(2),
            tray: tray::init(),
            media: nowplaying::MediaState::default(),
            media_rx,
            media_cmd,
            media_tex: None,
            media_thumb_key: 0,
            discord_tx,
            last_discord_key: String::new(),
            radio,
            radio_rx,
            radio_cmd,
            football,
            foot_rx,
            foot_cmd,
            crest_cache: HashMap::new(),
            sysmon: sysmon::SysmonState::default(),
            last_sysmon_update: Instant::now() - Duration::from_secs(2),
            island: IslandState::default(),
            island_last_switch: Instant::now(),
            island_hover_since: None,
            island_leave_since: None,
            open_curtains: HashSet::new(),
            open_android: None,
            new_name: String::new(),
            new_path: String::new(),
            snap_name: String::new(),
            passthrough: true,
            dragging: false,
            dash_page: DashPage::Dashboard,
            selected_container: None,
            selected_gadget: None,
            search_open: HashSet::new(),
            editing_title: None,
            lock_inputs: HashMap::new(),
            lock_failed: None,
            unlocked,
            selected_item: None,
            clipboard: Vec::new(),
            undo_delete: None,
            menu_for: None,
            ctx_menu_for: None,
            item_menu: None,
            widget_menu: None,
            new_menu: None,
            snap_rename: None,
            svg_edit_index: None,
            shell_menu_tx: shell_menu_tx.clone(),
            shell_menu_rx,
            shell_delete_prompt: None,
            autosort_rx,
            suspended: false,
            dash_container_list: false,
            menu_rect: None,
            portal_cache: HashMap::new(),
            quit_requested: false,
            restore_phase: 0,
            lock_new_pw: String::new(),
            lock_confirm_pw: String::new(),
        }
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    fn apply_item_menu(&mut self, id: &str, im: &ItemMenuState, ctx: &egui::Context) {
        let item = &im.item;
        match id {
            "open" => shell::launch(&item.launch_path()),
            "loc" => shell::open_containing_folder(&item.launch_path()),
            "admin" => shell::launch_admin(&item.launch_path()),
            "copypath" => {
                ctx.copy_text(item.launch_path());
            }
            "copy" => {
                self.clipboard = vec![item.clone()];
            }
            "delete" => {
                if let Some(orig) = im.orig {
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
            "props" => shell::show_properties(&item.launch_path()),
            "editsvg" => {
                self.selected_container = Some(im.container);
                self.selected_gadget = None;
                self.svg_edit_index = im.orig;
                self.dash_page = DashPage::Containers;
                self.dashboard_open = true;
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
            "rename" | "edit" => {
                self.selected_gadget = Some(gi);
                self.selected_container = None;
                self.dash_page = DashPage::Dashboard;
                self.dashboard_open = true;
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
                let league = self.config.settings.football_league.clone();
                self.football.status = "Loading...".to_string();
                let _ = self.foot_cmd.send(football_api::FootballCmd::Refresh { league });
            }
            "fb_fav" => {
                self.football.show_favorites = true;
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
                    let target = if src.is_empty() { None } else { Some(src.to_string()) };
                    let _ = self.media_cmd.send(nowplaying::MediaCmd::PinSource(target));
                } else if other == "sys_cpu" || other == "sys_mem" {
                    let g = &mut self.config.gadgets[gi];
                    let key = if other == "sys_cpu" { "show_cpu" } else { "show_mem" };
                    let cur = g.custom.get(key).and_then(|v| v.as_bool()).unwrap_or(true);
                    set_custom(g, key, serde_json::json!(!cur));
                    self.mark_dirty();
                }
            }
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

    /// Profils par résolution/écran (comme le .NET sur DisplaySettingsChanged) :
    /// si la signature change, sauve les positions sous l'ancienne et restaure
    /// celles de la nouvelle, puis redimensionne l'overlay à la nouvelle taille.
    fn refresh_screen_profile(&mut self) {
        let sig = dwm::screen_signature();
        if sig == self.screen_sig {
            return;
        }
        let old = std::mem::replace(&mut self.screen_sig, sig.clone());
        crate::core::container::switch_screen_profile(&mut self.config.containers, &old, &sig);
        if !dwm::is_minimized("Palisades Overlay") {
            let (sw, sh) = dwm::screen_size();
            dwm::resize_window("Palisades Overlay", sw, sh);
        }
        self.mark_dirty();
    }

    fn poll_channels(&mut self, ctx: &egui::Context) {
        while let Ok(st) = self.media_rx.try_recv() {
            match &st.thumbnail {
                Some(bytes) => {
                    let k = hash_bytes(bytes);
                    if k != self.media_thumb_key && !bytes.is_empty() {
                        if let Ok(img) = image::load_from_memory(bytes) {
                            let img = img.to_rgba8();
                            let (w, h) = (img.width() as usize, img.height() as usize);
                            let color = egui::ColorImage::from_rgba_unmultiplied([w, h], img.as_raw());
                            self.media_tex = Some(ctx.load_texture("np-thumb", color, egui::TextureOptions::default()));
                            self.media_thumb_key = k;
                        }
                    }
                }
                None => {
                    if self.media.title != st.title {
                        self.media_tex = None;
                        self.media_thumb_key = 0;
                    }
                }
            }
            self.media = st;
        }
        while let Ok(ev) = self.radio_rx.try_recv() {
            self.radio.apply_event(ev);
        }
        while let Ok(p) = self.autosort_rx.try_recv() {
            if autosort::sort_new_file(&mut self.config, &p).is_some() {
                self.mark_dirty();
            }
        }
        while let Ok(res) = self.foot_rx.try_recv() {
            match res {
                Ok(list) => {
                    let n = list.len();
                    self.football.matches = list;
                    self.football.status = format!("{} matches (ESPN)", n);
                }
                Err(e) => {
                    self.football.status = format!("Error: {}", e);
                }
            }
        }
        if let Some(action) = self.tray.as_ref().and_then(|t| t.poll()) {
            let (sw, sh) = dwm::screen_size();
            match action {
                tray::TrayAction::Dashboard => self.dashboard_open = !self.dashboard_open,
                tray::TrayAction::Quit => self.quit_requested = true,
                tray::TrayAction::ToggleSuspend => {
                    self.suspended = !self.suspended;
                    if self.suspended {
                        self.dashboard_open = false;
                        let _ = desktop::show_icons();
                    }
                    if let Some(t) = self.tray.as_ref() {
                        t.set_suspended(self.suspended);
                    }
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
                        let _ = std::process::Command::new(exe).args(args).spawn();
                    }
                    self.quit_requested = true;
                }
            }
            let _ = (sw, sh);
        }
        let d = &self.config.discord;
        if d.enabled {
            let show = self.media.playing
                || d.show_when_idle
                || (d.show_when_paused && !self.media.title.is_empty())
                || self.media.title.is_empty();
            let key = format!(
                "{}|{}|{}|{}",
                self.media.title, self.media.artist, self.media.playing, d.private_mode
            );
            if show && key != self.last_discord_key {
                self.last_discord_key = key;
                let _ = self.discord_tx.send(discord_pf::DiscordUpdate {
                    client_id: d.client_id.clone(),
                    title: self.media.title.clone(),
                    artist: self.media.artist.clone(),
                    app: self.media.app.clone(),
                    playing: self.media.playing,
                    private: d.private_mode,
                });
            }
        }
        if self.last_sysmon_update.elapsed() >= Duration::from_secs(1) {
            self.sysmon.update();
            self.last_sysmon_update = Instant::now();
        }
    }

    fn handle_dropped(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx
            .input(|i| i.raw.dropped_files.iter().filter_map(|f| { let p = f.path(); if p.as_os_str().is_empty() { None } else { Some(p.to_path_buf()) } }).collect());
        if dropped.is_empty() {
            return;
        }
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let target_idx = (0..self.config.containers.len()).find(|&i| {
            let c = &self.config.containers[i];
            match pointer {
                Some(p) => p.x >= c.x && p.x <= c.x + c.width && p.y >= c.y && p.y <= c.y + c.height,
                None => true,
            }
        });
        let idx = match target_idx.or(Some(0)) {
            Some(i) if i < self.config.containers.len() => i,
            _ => {
                self.config.containers.push(Container::default());
                self.config.containers.len() - 1
            }
        };
        for p in dropped {
            let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            self.config.containers[idx].shortcuts.push(Item {
                name,
                target_path: p.to_string_lossy().to_string(),
                ..Default::default()
            });
        }
        self.mark_dirty();
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context, sw: f32, sh: f32) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let (del, ctrl, z, c, x, v) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Delete),
                i.modifiers.ctrl,
                i.key_pressed(egui::Key::Z),
                i.key_pressed(egui::Key::C),
                i.key_pressed(egui::Key::X),
                i.key_pressed(egui::Key::V),
            )
        });
        if del {
            if let Some((ci, ii)) = self.selected_item {
                if ci < self.config.containers.len() && ii < self.config.containers[ci].shortcuts.len() {
                    let item = self.config.containers[ci].shortcuts.remove(ii);
                    self.undo_delete = Some((ci, item, ii));
                    self.selected_item = None;
                    self.mark_dirty();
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
        if ctrl && (c || x) {
            if let Some((ci, ii)) = self.selected_item {
                if ci < self.config.containers.len() && ii < self.config.containers[ci].shortcuts.len() {
                    let item = self.config.containers[ci].shortcuts[ii].clone();
                    self.clipboard = vec![item];
                    if x {
                        let removed = self.config.containers[ci].shortcuts.remove(ii);
                        self.undo_delete = Some((ci, removed, ii));
                        self.selected_item = None;
                        self.mark_dirty();
                    }
                }
            }
        }
        if ctrl && v && !self.clipboard.is_empty() {
            let (cx, cy) = dwm::cursor_pos();
            let ppp = ctx.pixels_per_point().max(0.01);
            let (px, py) = (cx / ppp, cy / ppp);
            let _ = (sw, sh);
            let target = (0..self.config.containers.len()).find(|&i| {
                let c = &self.config.containers[i];
                c.is_visible && px >= c.x && px <= c.x + c.width && py >= c.y && py <= c.y + c.height
            })
            .or_else(|| self.selected_item.map(|(ci, _)| ci))
            .or(Some(0));
            if let Some(t) = target {
                if t < self.config.containers.len() {
                    let items = self.clipboard.clone();
                    self.config.containers[t].shortcuts.extend(items);
                    self.mark_dirty();
                }
            }
        }
    }

    fn update_impl(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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
        self.handle_dropped(ctx);
        if self.suspended {
            // Retour anticipe : les viewports enfants ne sont pas appeles ce frame
            // et eframe ferme leurs fenetres (overlay, island, barre, dashboard).
            self.overlay_styled = false;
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
        let (sw_px, sh_px) = dwm::screen_size();
        let sw = sw_px as f32 / ppp;
        let sh = sh_px as f32 / ppp;
        let (ov_w, ov_h) = (sw, sh);
        let app = &mut *self;
        ctx.show_viewport_immediate(
            overlay_id(),
            egui::ViewportBuilder::default()
                .with_title("Palisades Overlay")
                .with_decorations(false)
                .with_transparent(true)
                .with_taskbar(false)
                // Force winit a poser WS_EX_LAYERED des la creation, avant la
                // surface OpenGL : sur AMD (triple buffering/HDR), le driver
                // presente sinon via DXGI et ignore l'alpha (fond noir opaque).
                .with_mouse_passthrough(true)
                .with_position([0.0, 0.0])
                .with_inner_size([ov_w, ov_h]),
            move |ctx2, _class| {
                app.overlay_frame(ctx2);
            },
        );
        // ---------- Fenêtres enfants : dashboard, island, barre Now Playing ----------
        if self.dashboard_open {
            let app = &mut *self;
            ctx.show_viewport_immediate(
                dashboard_id(),
                egui::ViewportBuilder::default()
                    .with_title("Palisades Dashboard")
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_inner_size([1100.0, 720.0])
                    .with_min_inner_size([900.0, 550.0])
                    .with_position([70.0, 30.0]),
                move |ctx2, _class| {
                    app.draw_dashboard(ctx2);
                },
            );
        }
        if self.config.settings.island_enabled {
            let (iw, ih) = if self.island.expanded { (380.0f32, 300.0f32) } else { (340.0f32, 56.0f32) };
            let app = &mut *self;
            ctx.show_viewport_immediate(
                island_id(),
                egui::ViewportBuilder::default()
                    .with_title("Palisades Island")
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_taskbar(false)
                    .with_always_on_top()
                    .with_inner_size([iw, ih])
                    .with_position([((sw - iw) / 2.0).max(0.0), 6.0]),
                move |ctx2, _class| {
                    app.draw_island(ctx2);
                },
            );
        }
        // Barre Now Playing épinglée au-dessus de la taskbar, masquée quand une
        // app plein écran (jeu, vidéo) a le focus.
        if self.config.settings.now_playing_bar && !dwm::foreground_is_fullscreen() {
            let app = &mut *self;
            ctx.show_viewport_immediate(
                bar_id(),
                egui::ViewportBuilder::default()
                    .with_title("Palisades Now Playing")
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_taskbar(false)
                    .with_always_on_top()
                    .with_inner_size([580.0, 52.0])
                    .with_position([((sw - 580.0) / 2.0).max(0.0), (sh - 104.0).max(0.0)]),
                move |ctx2, _class| {
                    app.draw_nowplaying_bar(ctx2);
                },
            );
        }

        if !self.started {
            self.started = true;
            if let Some(t) = self.tray.as_ref() {
                t.set_presence_disabled(!self.config.discord.enabled);
            }
            dwm::enforce_desktop_window("Palisades Overlay");
            dwm::enforce_tool_window("Palisades Host");
            dwm::enforce_tool_window("Palisades Island");
            dwm::enforce_tool_window("Palisades Now Playing");
            dwm::install_win_d_hook();
            dwm::set_mouse_passthrough(self.passthrough);
        }
        if self.last_bottom.elapsed() >= Duration::from_millis(500) {
            // winit réapplique ses propres styles à chaque changement d'état :
            // on réaffirme le "vrai overlay de bureau" à chaque tick.
            dwm::enforce_desktop_window("Palisades Overlay");
            dwm::enforce_tool_window("Palisades Host");
            dwm::park_host("Palisades Host");
            dwm::enforce_tool_window("Palisades Island");
            dwm::enforce_tool_window("Palisades Now Playing");
            // Les viewports enfants naissent apres le premier frame : on (re)installe
            // le sous-classement (idempotent) a chaque tick, y compris apres recreation.
            dwm::install_no_minimize("Palisades Host");
            dwm::install_no_minimize("Palisades Overlay");
            dwm::install_no_minimize("Palisades Island");
            dwm::install_no_minimize("Palisades Now Playing");
            if dwm::is_minimized("Palisades Overlay") {
                dwm::restore_and_bottom("Palisades Overlay");
            } else {
                if !dwm::foreground_is_ours() {
                    dwm::send_to_bottom("Palisades Overlay");
                }
            }
            self.last_bottom = Instant::now();
        }

        if self.dirty {
            let _ = self.config.save(&self.path);
            self.dirty = false;
        }
        if self.quit_requested {
            let _ = self.config.save(&self.path);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        let mut repaint_ms = 1000u64;
        if self.passthrough {
            repaint_ms = repaint_ms.min(100);
        }
        if self.config.gadgets.iter().any(|g| g.kind == GadgetKind::Clock || g.kind == GadgetKind::Sysmon) {
            repaint_ms = repaint_ms.min(250);
        }
        if self.media.playing {
            repaint_ms = repaint_ms.min(500);
        }
        ctx.request_repaint_after(Duration::from_millis(repaint_ms));
    }

    fn overlay_frame(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let (sw, sh) = (screen.width(), screen.height());
        self.handle_keyboard(ctx, sw, sh);
        let ppp = ctx.pixels_per_point().max(0.01);
        let (cur_x, cur_y) = dwm::cursor_pos();
        let pointer = Pos2::new(cur_x / ppp, cur_y / ppp);

        let any_menu_open = self.menu_for.is_some()
            || self.ctx_menu_for.is_some()
            || self.item_menu.is_some()
            || self.widget_menu.is_some();
        if any_menu_open && ctx.input(|i| i.pointer.any_click()) {
            if let (Some(p), Some(r)) = (ctx.input(|i| i.pointer.interact_pos()), self.menu_rect) {
                if !r.contains(p) {
                    self.menu_for = None;
                    self.ctx_menu_for = None;
                    self.item_menu = None;
                    self.widget_menu = None;
                }
            }
        }

        let curtain_ids: Vec<String> = self.config.containers.iter().filter(|c| c.is_curtain_mode && !c.is_curtain_pinned).map(|c| c.id.clone()).collect();
        for id in curtain_ids {
            let c = self.config.containers.iter().find(|c| c.id == id).unwrap().clone();
            let tab = overlay::container_rect(&c, false, sw, sh);
            let open_rect = overlay::container_rect(&c, true, sw, sh);
            if overlay::point_in_rect(pointer.x, pointer.y, tab) {
                self.open_curtains.insert(id.clone());
            } else if !overlay::point_in_rect(pointer.x, pointer.y, open_rect) {
                self.open_curtains.remove(&id);
            }
        }

        let gadget_hit = self.config.gadgets.iter().any(|g| {
            pointer.x >= g.x && pointer.x <= g.x + g.width && pointer.y >= g.y && pointer.y <= g.y + g.height.max(80.0)
        });
        let container_hit = overlay::any_hit(pointer.x, pointer.y, &self.config.containers, &self.open_curtains, sw, sh);
        let interactive = self.dragging || gadget_hit || container_hit || any_menu_open;
        let want_passthrough = !interactive;
        if want_passthrough != self.passthrough {
            self.passthrough = want_passthrough;
            // Clic-traversant via WM_NCHITTEST (HTTRANSPARENT) sur l'overlay :
            // WS_EX_LAYERED reste pose (necessaire a la transparence OpenGL,
            // voir ADR-016) et on ne passe pas par MousePassthrough qui pose
            // aussi WS_EX_TRANSPARENT sur toute la fenetre.
            dwm::set_mouse_passthrough(want_passthrough);
        }

        self.dragging = false;
        let th = theme::by_name(&self.config.settings.theme_name);
        let global_alpha = (self.config.settings.global_opacity.clamp(0.0, 100.0) / 100.0) as f32;

        // ---------- Containers ----------
        let n_containers = self.config.containers.len();
        for idx in 0..n_containers {
            let c = self.config.containers[idx].clone();
            if !c.is_visible {
                continue;
            }
            let curtain_open = self.open_curtains.contains(&c.id);
            let closed_rect = overlay::container_rect(&c, false, sw, sh);
            let open_rect = overlay::container_rect(&c, true, sw, sh);
            let anim_t = if c.is_curtain_mode && !c.is_curtain_pinned {
                ctx.animate_bool_with_time(Id::new(("curtain_anim", idx)), curtain_open, (c.animation_speed_ms.max(50.0) / 1000.0) as f32)
            } else {
                1.0
            };
            let (rx, ry, rw, rh) = if c.is_curtain_mode {
                (
                    closed_rect.0 + (open_rect.0 - closed_rect.0) * anim_t,
                    closed_rect.1 + (open_rect.1 - closed_rect.1) * anim_t,
                    closed_rect.2 + (open_rect.2 - closed_rect.2) * anim_t,
                    closed_rect.3 + (open_rect.3 - closed_rect.3) * anim_t,
                )
            } else {
                (c.x, c.y, c.width, if c.is_expanded { c.height } else { c.collapsed_height.max(36.0) })
            };
            let full_rect = Rect::from_min_size(Pos2::new(rx, ry), Vec2::new(rw, rh));
            // WPF : ContainerControl = Grid Margin="7" -> la coque visible est en
            // retrait de 7 px dans les bounds du contrôle. On reproduit la même géométrie.
            let frame = full_rect.shrink(7.0);
            let (fx, fy, fw, fh) = (frame.left(), frame.top(), frame.width(), frame.height());
            let hovered = frame.contains(pointer);

            let state_alpha = if hovered && c.active_opacity > 0.0 {
                c.active_opacity / 100.0
            } else if c.idle_opacity > 0.0 {
                c.idle_opacity / 100.0
            } else {
                1.0
            };
            let alpha = (c.body_alpha() * global_alpha * state_alpha).clamp(0.0, 1.0);
            let radius = if c.rounded_corners { c.corner_radius.clamp(0.0, 32.0) } else { 0.0 };
            let radius_u8 = radius.min(255.0) as u8;
            let body_c = theme::parse_color(&c.body_color, alpha);
            let header_c = theme::parse_color(&c.header_color, alpha);
            let title_c = theme::parse_color(&c.title_color, alpha.max(0.45));
            let labels_c = theme::parse_color(&c.labels_color, alpha.max(0.45));
            let gradient_end = c.gradient_end_color.as_ref().map(|g| theme::parse_color(g, alpha));

            // Onglet curtain fermé
            if c.is_curtain_mode && !c.is_curtain_pinned && anim_t < 0.05 && !curtain_open {
                let mut clicked_open = false;
                egui::Area::new(Id::new(("curtain_tab", idx)))
                    .fixed_pos(Pos2::new(rx, ry))
                    .order(egui::Order::Background)
                    .show(ctx, |ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(rw, rh), Sense::hover());
                        let painter = ui.painter().clone();
                        painter.rect_filled(rect, CornerRadius::same(10), header_c);
                        let center_x = rect.center().x;
                        let dir_lower = c.curtain_direction.to_lowercase();
                        let (arrow, horizontal) = if dir_lower.contains("right") {
                            ("‹", false)
                        } else if dir_lower.contains("top") {
                            ("⌄", true)
                        } else if dir_lower.contains("bottom") {
                            ("⌃", true)
                        } else {
                            ("›", false)
                        };
                        if horizontal {
                            painter.text(rect.center(), Align2::CENTER_CENTER, format!("{} {}", arrow, truncate_name(&c.name, 14)), FontId::proportional(13.0), title_c);
                        } else {
                            painter.text(Pos2::new(center_x, rect.top() + 14.0), Align2::CENTER_CENTER, arrow, FontId::proportional(20.0), title_c);
                            for (i, ch) in c.name.chars().take(12).enumerate() {
                                painter.text(
                                    Pos2::new(center_x, rect.top() + 34.0 + i as f32 * 16.0),
                                    Align2::CENTER_CENTER,
                                    ch.to_string(),
                                    FontId::proportional(12.0),
                                    title_c,
                                );
                            }
                        }
                        let resp = ui.interact(rect, Id::new(("curtain_click", idx)), Sense::click());
                        if resp.clicked() {
                            clicked_open = true;
                        }
                    });
                if clicked_open {
                    self.open_curtains.insert(c.id.clone());
                }
                continue;
            }

            // Tuile Android fermée
            if c.is_android_folder && self.open_android.as_deref() != Some(c.id.as_str()) {
                let tile_w = rw.max(84.0);
                let tile_h = rh.max(104.0);
                let mut clicked_open = false;
                let icons = &mut self.icons;
                egui::Area::new(Id::new(("android_tile", idx)))
                    .fixed_pos(Pos2::new(rx, ry))
                    .order(egui::Order::Background)
                    .show(ctx, |ui| {
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(tile_w, tile_h), Sense::click());
                        if resp.clicked() {
                            clicked_open = true;
                        }
                        let painter = ui.painter().clone();
                        let bg = theme::parse_color(&c.android_panel_background_color, alpha.max(0.55));
                        painter.rect_filled(rect, CornerRadius::same(c.android_panel_corner_radius.min(255.0) as u8), bg);
                        let center = rect.center();
                        let src_item = if !c.folder_portal_path.is_empty() {
                            Item { name: c.name.clone(), target_path: c.folder_portal_path.clone(), ..Default::default() }
                        } else {
                            c.shortcuts.first().cloned().unwrap_or_default()
                        };
                        ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink(6.0)), |ui| {
                            ui.vertical_centered(|ui| {
                                ui.add_space(10.0);
                                let _ = draw_item_icon(ui, &src_item, icons, 52.0);
                                ui.add_space(4.0);
                                ui.label(egui::RichText::new(truncate_name(&c.name, 14)).small().color(labels_c));
                            });
                        });
                        let _ = center;
                    });
                if clicked_open {
                    self.open_android = Some(c.id.clone());
                }
                continue;
            }

            // Items affichés (portail dossier vivant si aucun raccourci)
            let portal_mode = !c.folder_portal_path.is_empty() && c.shortcuts.is_empty();
            let display_items: Vec<Item> = if portal_mode {
                let key = c.folder_portal_path.clone();
                let needs = match self.portal_cache.get(&key) {
                    Some((t, _)) => t.elapsed() >= Duration::from_secs(10),
                    None => true,
                };
                if needs {
                    let items = read_folder_items(&key);
                    self.portal_cache.insert(key.clone(), (Instant::now(), items));
                }
                self.portal_cache.get(&key).map(|(_, v)| v.clone()).unwrap_or_default()
            } else {
                c.filtered_items().into_iter().cloned().collect()
            };

            let mut pos_delta = Vec2::ZERO;
            let mut size_delta = Vec2::ZERO;
            let mut item_action: Option<(ItemAction, usize)> = None;
            let mut menu_action: Option<ContainerMenuAction> = None;
            let mut hm_action: Option<HamburgerAction> = None;
            let mut search_toggle = false;
            let mut hamburger_clicked = false;
            let mut collapse_toggle = false;
            let mut edit_start = false;
            let mut edit_commit: Option<String> = None;
            let mut search_change: Option<String> = None;
            let mut unlock_attempt: Option<String> = None;
            let mut ctx_menu_open: Option<Pos2> = None;
            let is_locked_screen = c.is_password_locked && !self.unlocked.contains(&c.id);
            let lock_pw_initial = self.lock_inputs.get(&c.id).cloned().unwrap_or_default();
            let mut lock_pw = lock_pw_initial.clone();
            let editing_this = self.editing_title.as_ref().map(|(i, _)| *i == idx).unwrap_or(false);
            let mut edit_buf = self.editing_title.as_ref().and_then(|(i, s)| if *i == idx { Some(s.clone()) } else { None }).unwrap_or_else(|| c.name.clone());
            let icons = &mut self.icons;
            egui::Area::new(Id::new(("container", idx)))
                .fixed_pos(Pos2::new(rx, ry))
                .order(egui::Order::Background)
                .show(ctx, |ui| {
                    let drag_resp = ui.interact(full_rect, Id::new(("cdrag", idx)), Sense::drag());
                    if drag_resp.dragged() {
                        pos_delta += drag_resp.drag_delta();
                    }
                    if drag_resp.clicked_by(egui::PointerButton::Secondary) {
                        if let Some(p) = drag_resp.interact_pointer_pos() {
                            ctx_menu_open = Some(p);
                        }
                    }
                    let painter = ui.painter().clone();
                    // Fond : dégradé linéaire (angle du modèle) ou aplat, coins arrondis exacts.
                    match (c.body_gradient_enabled, gradient_end) {
                        (true, Some(end_c)) => {
                            gradient_rounded_rect(&painter, frame, CornerRadius::same(radius_u8), body_c, end_c, c.gradient_angle)
                        }
                        _ => {
                            painter.rect_filled(frame, CornerRadius::same(radius_u8), body_c);
                        }
                    }
                    if c.show_title {
                        let header_rect = Rect::from_min_size(Pos2::new(fx, fy), Vec2::new(fw, 34.0));
                        let top_rounding = CornerRadius { nw: radius_u8, ne: radius_u8, sw: 0, se: 0 };
                        match (c.header_gradient_enabled, gradient_end) {
                            (true, Some(end_c)) => {
                                gradient_rounded_rect(&painter, header_rect, top_rounding, header_c, end_c, c.gradient_angle)
                            }
                            _ => {
                                painter.rect_filled(header_rect, top_rounding, header_c);
                            }
                        }
                        // Header survolé : WPF bascule la barre de titre en #FF303030.
                        if c.title_hover_effect && header_rect.contains(pointer) {
                            painter.rect_filled(header_rect, top_rounding, Color32::from_rgba_unmultiplied(0x30, 0x30, 0x30, (255.0 * alpha.min(1.0)) as u8));
                        }
                    }
                    if c.show_border {
                        let bc = if hovered {
                            Color32::from_rgba_unmultiplied(255, 255, 255, (69.0 * alpha) as u8)
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, (37.0 * alpha) as u8)
                        };
                        painter.rect(frame, CornerRadius::same(radius_u8), Color32::TRANSPARENT, Stroke::new(1.0, bc), egui::StrokeKind::Inside);
                    }

                    egui::Frame::new()
                        .fill(Color32::TRANSPARENT)
                        .corner_radius(CornerRadius::same(radius_u8))
                        .inner_margin(egui::Margin::same(7))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(fw, fh));
                            if c.show_title {
                                // XAML : les boutons du header (hamburger/recherche/lock/chevron)
                                // sont invisibles (opacity 0, non cliquables) tant que le
                                // container n'est pas survolé, sauf en AutoHide/Curtain.
                                let header_controls = hovered || c.auto_hide || c.is_curtain_mode;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                                    ui.add_space(2.0);
                                    let icon_len = c.header_icon_size.max(6.0).clamp(8.0, 20.0);
                                    let (menu_rect, menu_resp) = ui.allocate_exact_size(Vec2::new(34.0, 30.0), Sense::click());
                                    if header_controls {
                                        let p = ui.painter();
                                        let cx = menu_rect.center().x;
                                        for dy in [-4.5f32, 0.0, 4.5] {
                                            let y = menu_rect.center().y + dy * (icon_len / 9.0);
                                            p.line_segment(
                                                [Pos2::new(cx - icon_len / 2.0, y), Pos2::new(cx + icon_len / 2.0, y)],
                                                Stroke::new(1.4, title_c),
                                            );
                                        }
                                    }
                                    if header_controls && menu_resp.clicked() {
                                        hamburger_clicked = true;
                                        // marqueur: ouvre le menu hamburger via menu_for (appliqué après Area)
                                    }
                                    let (search_rect, search_resp) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::click());
                                    if header_controls {
                                        let p = ui.painter();
                                        let ctr = Pos2::new(search_rect.center().x - 2.0, search_rect.center().y - 2.0);
                                        let r = (icon_len * 0.32).max(3.0);
                                        p.circle_stroke(ctr, r, Stroke::new(1.4, title_c));
                                        p.line_segment(
                                            [Pos2::new(ctr.x + r * 0.7, ctr.y + r * 0.7), Pos2::new(ctr.x + r + 2.0, ctr.y + r + 2.0)],
                                            Stroke::new(1.4, title_c),
                                        );
                                    }
                                    if header_controls && search_resp.clicked() {
                                        search_toggle = true;
                                    }
                                    let title_w = (fw - 134.0).max(50.0);
                                    let (title_rect, title_resp) = ui.allocate_exact_size(Vec2::new(title_w, 30.0), Sense::click());
                                    if editing_this {
                                        let out = ui.put(title_rect, egui::TextEdit::singleline(&mut edit_buf).desired_width(title_w));
                                        if out.lost_focus() {
                                            edit_commit = Some(edit_buf.clone());
                                        }
                                    } else {
                                        let align_center = Pos2::new(title_rect.center().x, title_rect.center().y);
                                        // WPF : FontSize = TitleFontSize tel quel (14.7 chez l'utilisateur).
                                        let font_size = if c.title_font_size > 1.0 { c.title_font_size } else { 14.0 };
                                        let display_title = if c.show_counter {
                                            format!("{} ({})", truncate_name(&c.name, 26), display_items.len())
                                        } else {
                                            truncate_name(&c.name, 30)
                                        };
                                        ui.painter().text(align_center, Align2::CENTER_CENTER, display_title, FontId::new(font_size.clamp(9.0, 20.0), egui::FontFamily::Proportional), title_c);
                                    }
                                    if title_resp.double_clicked() {
                                        edit_start = true;
                                    }
                                    if title_resp.clicked_by(egui::PointerButton::Secondary) {
                                        if let Some(p) = title_resp.interact_pointer_pos() {
                                            ctx_menu_open = Some(p);
                                        }
                                    }
                                    if c.is_password_locked {
                                        let (lock_rect, _) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::hover());
                                        if header_controls {
                                            let p = ui.painter();
                                            let cx = lock_rect.center().x;
                                            let cy = lock_rect.center().y;
                                            p.circle_stroke(Pos2::new(cx, cy - 3.0), 4.0, Stroke::new(1.3, title_c));
                                            p.rect_filled(Rect::from_min_size(Pos2::new(cx - 5.0, cy - 1.0), Vec2::new(10.0, 8.0)), CornerRadius::same(2), title_c);
                                        }
                                    }
                                    let (chev_rect, chev_resp) = ui.allocate_exact_size(Vec2::new(34.0, 30.0), Sense::click());
                                    if header_controls {
                                        let p = ui.painter();
                                        let cx = chev_rect.center().x;
                                        let cy = chev_rect.center().y;
                                        let (dy1, dy2) = if c.is_expanded { (-2.0, 2.5) } else { (2.0, -2.5) };
                                        p.line_segment([Pos2::new(cx - 5.0, cy + dy1), Pos2::new(cx, cy + dy2)], Stroke::new(1.5, title_c));
                                        p.line_segment([Pos2::new(cx, cy + dy2), Pos2::new(cx + 5.0, cy + dy1)], Stroke::new(1.5, title_c));
                                    }
                                    if header_controls && chev_resp.clicked() {
                                        collapse_toggle = true;
                                    }
                                    ui.add_space(2.0);
                                });
                            }
                            if self.search_open.contains(&c.id) {
                                ui.horizontal(|ui| {
                                    ui.add_space(30.0);
                                    let mut q = c.filter_pattern.clone();
                                    let resp = ui.add(egui::TextEdit::singleline(&mut q).desired_width((rw - 90.0).max(80.0)));
                                    if resp.changed() {
                                        search_change = Some(q);
                                    }
                                });
                            }
                            ui.add_space(4.0);
                            if is_locked_screen {
                                ui.vertical_centered(|ui| {
                                    ui.add_space((rh * 0.28).max(8.0));
                                    ui.label(egui::RichText::new("This container is locked").color(labels_c));
                                    ui.add_space(8.0);
                                    ui.add(egui::TextEdit::singleline(&mut lock_pw).password(true).desired_width(180.0));
                                    ui.add_space(6.0);
                                    if ui.add(egui::Button::new(egui::RichText::new("Unlock").color(Color32::WHITE)).fill(Color32::from_rgb(46, 125, 50))).clicked() {
                                        unlock_attempt = Some(lock_pw.clone());
                                    }
                                    if self.lock_failed.as_deref() == Some(c.id.as_str()) {
                                        ui.label(egui::RichText::new("Incorrect password.").color(Color32::from_rgb(248, 113, 113)));
                                    }
                                });
                            } else if c.is_expanded {
                                let icon_sz = (if c.is_curtain_mode { c.curtain_shortcut_icon_size } else { c.shortcut_icon_size }).clamp(20.0, 72.0);
                                let avail_h = (fh - 48.0).max(60.0);
                                if c.view_mode == "Details" {
                                    egui::ScrollArea::vertical()
                                        .id_salt(("cdetails", idx))
                                        .max_height(avail_h)
                                        .max_width(rw - 8.0)
                                        .show(ui, |ui| {
                                            for (di, item) in display_items.iter().enumerate() {
                                                ui.horizontal(|ui| {
                                                    let resp = draw_item_icon(ui, item, icons, 24.0);
                                                    if resp.double_clicked() || (resp.clicked() && !c.open_on_double_click) {
                                                        item_action = Some((ItemAction::Launch, di));
                                                    } else if resp.clicked() {
                                                        item_action = Some((ItemAction::Select, di));
                                                    }
                                                    if resp.secondary_clicked() { item_action = Some((ItemAction::Context, di)); }
                                                    ui.label(egui::RichText::new(truncate_name(&item.display_name(), 40)).color(labels_c));
                                                });
                                            }
                                        });
                                } else {
                                    egui::ScrollArea::vertical()
                                        .id_salt(("cscroll", idx))
                                        .max_height(avail_h)
                                        .max_width(rw - 8.0)
                                        .show(ui, |ui| {
                                            let cell_w = icon_sz + 16.0;
                                            let cols = (((fw - 8.0) / cell_w) as i32).max(1) as usize;
                                            let mut offset = 0usize;
                                            for row in display_items.chunks(cols) {
                                                ui.horizontal(|ui| {
                                                    for (off, item) in row.iter().enumerate() {
                                                        let di = offset + off;
                                                        let orig = if portal_mode { di } else { item_idx_in_original(&c, di) };
                                                        let act = draw_item_cell(
                                                            ui, item, icons, icon_sz,
                                                            c.two_line_shortcuts, c.open_on_double_click,
                                                            labels_c, self.selected_item == Some((idx, orig)),
                                                            c.show_shortcut_arrow,
                                                        );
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
                            if c.show_resize_handle && !c.is_locked {
                                let corner = Rect::from_min_size(Pos2::new(fx + fw - 18.0, fy + fh - 18.0), Vec2::new(18.0, 18.0));
                                let p = ui.painter().clone();
                                p.line_segment([Pos2::new(corner.right() - 3.0, corner.bottom() - 10.0), Pos2::new(corner.right() - 10.0, corner.bottom() - 3.0)], Stroke::new(1.5, labels_c));
                                p.line_segment([Pos2::new(corner.right() - 3.0, corner.bottom() - 16.0), Pos2::new(corner.right() - 16.0, corner.bottom() - 3.0)], Stroke::new(1.5, labels_c));
                                let r = ui.interact(corner, Id::new(("resize", idx)), Sense::drag());
                                if r.dragged() {
                                    size_delta += r.drag_delta();
                                }
                            }
                        });
                });
            if lock_pw != lock_pw_initial {
                self.lock_inputs.insert(c.id.clone(), lock_pw);
            }
            // Menu hamburger ouvert via bouton menu : hm_action RenameTitle est un marqueur, on ouvre le menu
            let open_hamburger = hamburger_clicked;
            if open_hamburger {
                self.menu_for = Some(idx);
            }
            if pos_delta != Vec2::ZERO && !c.is_locked && !c.is_curtain_mode {
                self.config.containers[idx].x = (self.config.containers[idx].x + pos_delta.x).clamp(-200.0, sw);
                self.config.containers[idx].y = (self.config.containers[idx].y + pos_delta.y).clamp(-100.0, sh);
                self.dragging = true;
                self.sync_screen_profile(idx);
                self.mark_dirty();
            }
            if size_delta != Vec2::ZERO && !c.is_locked {
                self.config.containers[idx].width = (self.config.containers[idx].width + size_delta.x).clamp(160.0, sw);
                self.config.containers[idx].height = (self.config.containers[idx].height + size_delta.y).clamp(120.0, sh);
                self.dragging = true;
                self.sync_screen_profile(idx);
                self.mark_dirty();
            }
            if search_toggle {
                if self.search_open.contains(&c.id) {
                    self.search_open.remove(&c.id);
                } else {
                    self.search_open.insert(c.id.clone());
                }
            }
            if let Some(q) = search_change {
                self.config.containers[idx].filter_pattern = q.clone();
                self.config.containers[idx].filter_enabled = !q.is_empty();
                self.mark_dirty();
            }
            if collapse_toggle {
                self.config.containers[idx].is_expanded = !self.config.containers[idx].is_expanded;
                self.mark_dirty();
            }
            if edit_start {
                self.editing_title = Some((idx, c.name.clone()));
            }
            if let Some(new_name) = edit_commit {
                self.config.containers[idx].name = new_name;
                self.editing_title = None;
                self.mark_dirty();
            }
            if let Some(pw) = unlock_attempt {
                if crypto::verify_password(&pw, &c.password_hash) {
                    self.unlocked.insert(c.id.clone());
                    self.lock_failed = None;
                    if let Some(enc) = c.encrypted_shortcuts.clone() {
                        if let Some(pt) = crypto::decrypt_string(&enc, &pw) {
                            let items = import_legacy::parse_shortcuts_json(&pt);
                            if !items.is_empty() {
                                self.config.containers[idx].shortcuts = items;
                            }
                            self.config.containers[idx].encrypted_shortcuts = None;
                        }
                    }
                    self.mark_dirty();
                } else {
                    self.lock_failed = Some(c.id.clone());
                }
            }
            if let Some((act, di)) = item_action {
                if di < display_items.len() {
                    let item = display_items[di].clone();
                    match act {
                        ItemAction::Launch => shell::launch(&item.launch_path()),
                        ItemAction::Admin => shell::launch_admin(&item.launch_path()),
                        ItemAction::Folder => shell::open_containing_folder(&item.launch_path()),
                        ItemAction::Select => {
                            let orig = if portal_mode { di } else { item_idx_in_original(&c, di) };
                            self.selected_item = Some((idx, orig));
                        }
                        ItemAction::Remove => {
                            if !portal_mode {
                                let orig = item_idx_in_original(&c, di);
                                if orig < self.config.containers[idx].shortcuts.len() {
                                    let removed = self.config.containers[idx].shortcuts.remove(orig);
                                    self.undo_delete = Some((idx, removed, orig));
                                    self.selected_item = None;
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
                let entries = vec![
                    menu::Entry::item("lock", "Lock"),
                    menu::Entry::item("autohide", "Auto-Hide"),
                    menu::Entry::check("curtain", "Curtain Mode", c.is_curtain_mode),
                    menu::Entry::sep(),
                    menu::Entry::item("edit", "Edit Properties"),
                    menu::Entry::item("duplicate", "Duplicate"),
                    menu::Entry::item("delete", "Delete Container"),
                ];
                let (rect, clicked) = menu::show(ctx, Id::new(("ctxmenu", idx)), mpos, &entries, 218.0);
                self.menu_rect = Some(rect);
                if let Some(id) = clicked {
                    menu_action = Some(match id.as_str() {
                        "lock" => ContainerMenuAction::ToggleLock,
                        "autohide" => ContainerMenuAction::ToggleAutoHide,
                        "curtain" => ContainerMenuAction::ToggleCurtain,
                        "edit" => ContainerMenuAction::EditProperties,
                        "duplicate" => ContainerMenuAction::Duplicate,
                        _ => ContainerMenuAction::Delete,
                    });
                    self.ctx_menu_for = None;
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
                            menu::Entry::check("view:Icons", "Icons", c.view_mode != "Details"),
                            menu::Entry::check("view:Details", "Details", c.view_mode == "Details"),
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
                let (rect, clicked) = menu::show(
                    ctx,
                    Id::new(("hamburgermenu", idx)),
                    Pos2::new(fx + 8.0, fy + 38.0),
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
                }
            }
            if let Some(ma) = menu_action {
                match ma {
                    ContainerMenuAction::ToggleLock => { self.config.containers[idx].is_locked = !self.config.containers[idx].is_locked; }
                    ContainerMenuAction::ToggleAutoHide => { self.config.containers[idx].auto_hide = !self.config.containers[idx].auto_hide; }
                    ContainerMenuAction::ToggleCurtain => { self.config.containers[idx].is_curtain_mode = !self.config.containers[idx].is_curtain_mode; }
                    ContainerMenuAction::EditProperties => {
                        self.selected_container = Some(idx);
                        self.selected_gadget = None;
                        self.dash_page = DashPage::Containers;
                        self.dashboard_open = true;
                    }
                    ContainerMenuAction::Duplicate => {
                        let mut dup = self.config.containers[idx].clone();
                        dup.id = crate::core::container::new_id();
                        dup.x += 30.0;
                        dup.y += 30.0;
                        self.config.containers.push(dup);
                        self.mark_dirty();
                        break;
                    }
                    ContainerMenuAction::Delete => {
                        self.config.containers.remove(idx);
                        self.mark_dirty();
                        break;
                    }
                }
                self.mark_dirty();
            }
            if let Some(act) = hm_action {
                if act != HamburgerAction::RenameTitle {
                    match act {
                        HamburgerAction::CreateShortcut => {
                            self.selected_container = Some(idx);
                            self.selected_gadget = None;
                            self.dash_page = DashPage::Containers;
                            self.dashboard_open = true;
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
                        }
                        HamburgerAction::SetAsDefault => {
                            self.config.defaults = self.config.containers[idx].clone();
                        }
                        HamburgerAction::Delete => {
                            self.config.containers.remove(idx);
                            self.mark_dirty();
                            break;
                        }
                    }
                    self.mark_dirty();
                } else {
                    self.editing_title = Some((idx, self.config.containers[idx].name.clone()));
                }
            }
        }

        // Panneau Android ouvert
        if let Some(android_id) = self.open_android.clone() {
            if let Some(pos) = self.config.containers.iter().position(|c| c.id == android_id) {
                let c = self.config.containers[pos].clone();
                let panel_w = c.android_panel_width.clamp(200.0, sw);
                let panel_h = c.android_panel_height.clamp(160.0, sh);
                // Backdrop : couleur + opacité configurées, fade selon la durée d'animation.
                let anim = ctx.animate_bool_with_time(
                    Id::new("android_backdrop_anim"),
                    true,
                    (c.android_animation_duration_ms.max(50.0) / 1000.0) as f32,
                );
                let mut backdrop = theme::parse_color(&c.android_backdrop_color, 1.0);
                let dim = (c.android_backdrop_dim.clamp(0.0, 1.0) * anim).clamp(0.0, 1.0);
                backdrop = Color32::from_rgba_unmultiplied(
                    backdrop.r(),
                    backdrop.g(),
                    backdrop.b(),
                    (backdrop.a() as f32 * dim) as u8,
                );
                let painter = ctx.layer_painter(egui::LayerId::background());
                painter.rect_filled(ctx.content_rect(), CornerRadius::same(0), backdrop);
                // Clic sur le backdrop hors panneau = fermer.
                let px = c.x.clamp(0.0, (sw - panel_w).max(0.0));
                let py = c.y.clamp(0.0, (sh - panel_h).max(0.0));
                let panel_rect = Rect::from_min_size(Pos2::new(px, py), Vec2::new(panel_w, panel_h));
                let mut launch_android: Option<Item> = None;
                let mut close_android = false;
                let icons = &mut self.icons;
                let items: Vec<Item> = c.shortcuts.clone();
                let resp = egui::Area::new(Id::new("android_panel"))
                    .fixed_pos(Pos2::new(px, py))
                    .order(egui::Order::Foreground)
                    .show(ctx, |ui| {
                        let p = ui.painter().clone();
                        let rad = c.android_panel_corner_radius.clamp(0.0, 64.0) as u8;
                        let bgc = theme::parse_color(&c.android_panel_background_color, 1.0);
                        if c.android_panel_gradient_enabled {
                            let endc = if bgc.r() as u32 + bgc.g() as u32 + bgc.b() as u32 > 380 {
                                Color32::from_rgba_unmultiplied((bgc.r() as f32 * 0.55) as u8, (bgc.g() as f32 * 0.55) as u8, (bgc.b() as f32 * 0.55) as u8, bgc.a())
                            } else {
                                Color32::from_rgba_unmultiplied((bgc.r() as u32 + 40).min(255) as u8, (bgc.g() as u32 + 40).min(255) as u8, (bgc.b() as u32 + 40).min(255) as u8, bgc.a())
                            };
                            gradient_rounded_rect(&p, panel_rect, CornerRadius::same(rad), bgc, endc, c.android_panel_gradient_angle);
                        } else {
                            p.rect_filled(panel_rect, CornerRadius::same(rad), bgc);
                        }
                        let mut header_h = 0.0f32;
                        if c.android_show_header {
                            header_h = (c.android_header_font_size + 20.0).clamp(28.0, 56.0);
                            p.text(
                                Pos2::new(px + 16.0, py + header_h * 0.5),
                                Align2::LEFT_CENTER,
                                truncate_name(&c.name, 26),
                                FontId::proportional(c.android_header_font_size.clamp(12.0, 32.0)),
                                theme::parse_color(&c.title_color, 1.0),
                            );
                            let xr = Rect::from_min_size(Pos2::new(px + panel_w - 40.0, py + (header_h - 28.0) * 0.5), Vec2::new(28.0, 28.0));
                            let xresp = ui.interact(xr, Id::new("android_close"), Sense::click());
                            p.text(xr.center(), Align2::CENTER_CENTER, "✕", FontId::proportional(14.0), Color32::from_rgba_unmultiplied(255, 255, 255, 190));
                            if xresp.clicked() {
                                close_android = true;
                            }
                        }
                        let grid = Rect::from_min_size(
                            Pos2::new(px + 16.0, py + header_h + 10.0),
                            Vec2::new((panel_w - 32.0).max(40.0), (panel_h - header_h - 20.0).max(40.0)),
                        );
                        ui.scope_builder(egui::UiBuilder::new().max_rect(grid), |ui| {
                            egui::ScrollArea::vertical().id_salt("android_panel_scroll").show(ui, |ui| {
                                let icon_sz = c.android_icon_size.clamp(24.0, 120.0);
                                let gap = c.android_icon_gap.clamp(0.0, 40.0);
                                let cell_w = icon_sz + 16.0;
                                let cols = (((panel_w - 32.0 + gap) / (cell_w + gap)) as i32).max(1) as usize;
                                let label_gap = if c.android_show_label { 14.0 + c.android_label_gap.clamp(-10.0, 40.0) } else { 0.0 };
                                let cell_h = icon_sz + 4.0 + label_gap;
                                for row in items.chunks(cols) {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                                        for item in row {
                                            let (cell_rect, resp) = ui.allocate_exact_size(Vec2::new(cell_w, cell_h), Sense::click());
                                            let cp = ui.painter().clone();
                                            let tile = Rect::from_min_size(
                                                Pos2::new(cell_rect.center().x - icon_sz * 0.5, cell_rect.top()),
                                                Vec2::new(icon_sz, icon_sz),
                                            );
                                            if resp.hovered() {
                                                cp.rect_filled(tile.expand(2.0), CornerRadius::same((c.android_tile_corner_radius.clamp(0.0, 40.0) + 2.0) as u8), Color32::from_rgba_unmultiplied(255, 255, 255, 0x1F));
                                            }
                                            if c.android_tile_show_border {
                                                cp.rect_stroke(tile, CornerRadius::same(c.android_tile_corner_radius.clamp(0.0, 40.0) as u8), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x40)), egui::StrokeKind::Inside);
                                            }
                                            if let Some(t) = icons.get(ui.ctx(), &item.icon_source()) {
                                                cp.image(
                                                    t.id,
                                                    tile.shrink(icon_sz * 0.1),
                                                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                                    Color32::WHITE,
                                                );
                                            }
                                            if c.android_show_label {
                                                cp.text(
                                                    Pos2::new(cell_rect.center().x, tile.bottom() + 4.0 + c.android_label_gap.clamp(-10.0, 40.0) * 0.5 + 5.0),
                                                    Align2::CENTER_CENTER,
                                                    truncate_name(&item.display_name(), 12),
                                                    FontId::proportional(11.0),
                                                    theme::parse_color(&c.labels_color, 1.0),
                                                );
                                            }
                                            if resp.clicked() {
                                                launch_android = Some(item.clone());
                                            }
                                        }
                                    });
                                }
                            });
                        });
                    });
                let _ = resp;
                // Fermeture si clic hors du panneau.
                if let Some(pp) = ctx.input(|i| i.pointer.interact_pos()) {
                    if ctx.input(|i| i.pointer.any_click()) && !panel_rect.contains(pp) {
                        close_android = true;
                    }
                }
                if close_android {
                    self.open_android = None;
                }
                if let Some(item) = launch_android {
                    shell::launch(&item.launch_path());
                }
            } else {
                self.open_android = None;
            }
        }

        // ---------- Gadgets ----------
        let n_gadgets = self.config.gadgets.len();
        for gi in 0..n_gadgets {
            let g = self.config.gadgets[gi].clone();
            let mut pos_delta = Vec2::ZERO;
            let mut widget_ctx: Option<Pos2> = None;
            let mut postit_text = g.custom.get("text").and_then(|v| v.as_str()).map(|s| s.to_string());
            let mut postit_font = g.custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(16.0) as f32;
            let mg = |k: &str| g.custom.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let (ml, mt, mr, mb) = (
                mg("margin_left").clamp(0.0, 60.0),
                mg("margin_top").clamp(0.0, 60.0),
                mg("margin_right").clamp(0.0, 60.0),
                mg("margin_bottom").clamp(0.0, 60.0),
            );
            let (pl, pt, pr, pb) = (
                mg("padding_left").clamp(0.0, 60.0),
                mg("padding_top").clamp(0.0, 60.0),
                mg("padding_right").clamp(0.0, 60.0),
                mg("padding_bottom").clamp(0.0, 60.0),
            );
            let media_clone = self.media.clone();
            let media_cmd = self.media_cmd.clone();
            let thumb_clone = self.media_tex.clone();
            let radio_cmd = self.radio_cmd.clone();
            let foot_cmd = self.foot_cmd.clone();
            let sysmon_ref = &self.sysmon;
            let radio_ref = &mut self.radio;
            let foot_ref = &mut self.football;
            let crest_ref = &mut self.crest_cache;
            let mut bar_local = self.config.settings.now_playing_bar;
            let is_postit = g.kind == GadgetKind::PostIt;
            let g_alpha = (g.opacity.clamp(0.0, 100.0) / 100.0) * global_alpha;
            let bg_fill = if is_postit {
                let hex = g.custom.get("bg_color").and_then(|v| v.as_str()).unwrap_or("#F2E394");
                theme::parse_color(hex, g_alpha.max(0.85))
            } else if let Some(hex) = g.custom.get("bg_color").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
                theme::parse_color(hex, g_alpha)
            } else {
                theme::parse_color(th.body, g_alpha * 0.95)
            };
            let border_w = g.custom.get("border_width").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
            let border_c = g.custom.get("border_color").and_then(|v| v.as_str()).map(|h| theme::parse_color(h, g_alpha.max(0.4))).unwrap_or_else(|| theme::parse_color(th.border, g_alpha));
            let radius_g = g.custom.get("radius").and_then(|v| v.as_f64()).unwrap_or(10.0) as f32;
            let hide_header = g.custom.get("hide_header").and_then(|v| v.as_bool()).unwrap_or(false);
            let title_color_g = g.custom.get("title_color").and_then(|v| v.as_str()).map(|h| theme::parse_color(h, 1.0)).unwrap_or_else(|| theme::parse_color(th.title, 1.0));
            egui::Area::new(Id::new(("gadget", gi)))
                .fixed_pos(Pos2::new(g.x + ml, g.y + mt))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    let rect = Rect::from_min_size(
                        Pos2::new(g.x + ml, g.y + mt),
                        Vec2::new((g.width - ml - mr).max(60.0), (g.height.max(70.0) - mt - mb).max(50.0)),
                    );
                    let drag_resp = ui.interact(rect, Id::new(("gdrag", gi)), Sense::drag());
                    if drag_resp.dragged() {
                        pos_delta += drag_resp.drag_delta();
                    }
                    if drag_resp.clicked_by(egui::PointerButton::Secondary) {
                        widget_ctx = drag_resp.interact_pointer_pos();
                    }
                    egui::Frame::new()
                        .fill(bg_fill)
                        .corner_radius(CornerRadius::same(radius_g.min(255.0) as u8))
                        .stroke(Stroke::new(border_w.max(0.0), border_c))
                        .inner_margin(egui::Margin {
                            left: pl as i8,
                            right: pr as i8,
                            top: pt as i8,
                            bottom: pb as i8,
                        })
                        .show(ui, |ui| {
                            ui.set_min_width(g.width);
                            ui.set_max_width((g.width - 4.0).max(80.0));
                            if !hide_header && !g.title.is_empty() && !is_postit {
                                let tcolor = if is_postit { title_color_g } else { theme::parse_color(th.title, 0.85) };
                                ui.label(egui::RichText::new(&g.title).strong().small().color(tcolor));
                            }
                            match g.kind {
                                GadgetKind::Clock => {
                                    let show_s = g.custom.get("show_seconds").and_then(|v| v.as_bool()).unwrap_or(true);
                                    let is24 = g.custom.get("is_24hour").and_then(|v| v.as_bool()).unwrap_or(true);
                                    let fsize = g.custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(36.0) as f32;
                                    let tcol = g.custom.get("text_color").and_then(|v| v.as_str()).map(|h| theme::parse_color(h, 1.0)).unwrap_or_else(|| Color32::from_rgb(110, 198, 255));
                                    clock::draw(ui, show_s, is24, fsize, tcol);
                                }
                                GadgetKind::Sysmon => {
                                    let show_cpu = g.custom.get("show_cpu").and_then(|v| v.as_bool()).unwrap_or(true);
                                    let show_mem = g.custom.get("show_mem").and_then(|v| v.as_bool()).unwrap_or(true);
                                    sysmon_ref.draw(ui, show_cpu, show_mem);
                                }
                                GadgetKind::PostIt => {
                                    if let Some(text) = postit_text.as_mut() {
                                        postit::draw(ui, text, &mut postit_font);
                                    }
                                }
                                GadgetKind::NowPlaying => nowplaying::draw(ui, &media_clone, &media_cmd, thumb_clone.as_ref(), &mut bar_local),
                                GadgetKind::Radio => radio_ref.draw(ui, &radio_cmd),
                                GadgetKind::Football => foot_ref.draw(ui, &foot_cmd, crest_ref),
                            }
                        });
                });
            if pos_delta != Vec2::ZERO && !g.locked {
                self.config.gadgets[gi].x += pos_delta.x;
                self.config.gadgets[gi].y += pos_delta.y;
                self.dragging = true;
                self.mark_dirty();
            }
            if bar_local != self.config.settings.now_playing_bar {
                self.config.settings.now_playing_bar = bar_local;
                self.mark_dirty();
            }
            if g.kind == GadgetKind::Football
                && self.football.favorites != self.config.settings.football_favorites
            {
                self.config.settings.football_favorites = self.football.favorites.clone();
                self.mark_dirty();
            }
            if g.kind == GadgetKind::PostIt {
                if let Some(text) = postit_text.clone() {
                    let old_text = self.config.gadgets[gi].custom.get("text").and_then(|v| v.as_str()).unwrap_or("");
                    let old_font = self.config.gadgets[gi].custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(16.0) as f32;
                    if text != old_text || (postit_font - old_font).abs() > 0.01 {
                        self.config.gadgets[gi].custom = serde_json::json!({ "text": text, "font_size": postit_font });
                        self.mark_dirty();
                    }
                }
            }
            if let Some(p) = widget_ctx {
                self.menu_for = None;
                self.ctx_menu_for = None;
                self.item_menu = None;
                self.widget_menu = Some((gi, p));
            }
        }
        // ---------- Menus contextuels Kali : item et widget ----------
        if let Some(im) = self.item_menu.clone() {
            let path = im.item.launch_path();
            let is_exe = path.to_lowercase().ends_with(".exe");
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
            entries.push(menu::Entry::item("open", "Open"));
            entries.push(menu::Entry::item("loc", "Open file location"));
            if is_exe {
                entries.push(menu::Entry::item("admin", "Run as administrator"));
            }
            entries.push(menu::Entry::sep());
            entries.push(menu::Entry::item("copypath", "Copy path"));
            entries.push(menu::Entry::item("copy", "Copy"));
            entries.push(menu::Entry::item("delete", "Delete"));
            entries.push(menu::Entry::sep());
            entries.push(menu::Entry::item("props", "Properties"));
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
                match g.kind {
                    GadgetKind::NowPlaying => {
                        entries.push(menu::Entry::check(
                            "pin",
                            "Pin to taskbar",
                            self.config.settings.now_playing_bar,
                        ));
                        entries.push(menu::Entry::sep());
                        let mut src_items = vec![menu::Entry::check("np_src:", "Auto", self.media.pinned.is_empty())];
                        for s in self.media.sources.clone() {
                            let id = format!("np_src:{}", s);
                            let label = short_app_name(&s);
                            let checked = self.media.pinned == s;
                            src_items.push(menu::Entry::check(&id, &label, checked));
                        }
                        entries.push(menu::Entry::sub("Source", src_items));
                    }
                    GadgetKind::Clock => {
                        let show_sec = g.custom.get("show_seconds").and_then(|v| v.as_bool()).unwrap_or(true);
                        let is24 = g.custom.get("is_24hour").and_then(|v| v.as_bool()).unwrap_or(true);
                        let col = g
                            .custom
                            .get("text_color")
                            .and_then(|v| v.as_str())
                            .unwrap_or("#7DD3FC")
                            .to_uppercase();
                        let fsz = g.custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(36.0);
                        entries.push(menu::Entry::sep());
                        entries.push(menu::Entry::sub(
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
                        let cpu = g.custom.get("show_cpu").and_then(|v| v.as_bool()).unwrap_or(true);
                        let mem = g.custom.get("show_mem").and_then(|v| v.as_bool()).unwrap_or(true);
                        entries.push(menu::Entry::sep());
                        entries.push(menu::Entry::sub(
                            "System Monitor Settings...",
                            vec![
                                menu::Entry::check("sys_cpu", "Show CPU Utilization", cpu),
                                menu::Entry::check("sys_mem", "Show Memory Utilization", mem),
                            ],
                        ));
                    }
                    GadgetKind::Football => {
                        entries.push(menu::Entry::sep());
                        entries.push(menu::Entry::item("fb_refresh", "Refresh now"));
                        entries.push(menu::Entry::item("fb_fav", "Favorites…"));
                    }
                    _ => {}
                }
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
            egui::Window::new("Delete Shortcut")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Delete from container or from desktop?");
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Yes").clicked() {
                            choice = Some(true);
                        }
                        if ui.button("No").clicked() {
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

    }
}

fn icons_tmp(_ui: &mut egui::Ui) -> &mut IconCache {
    // Placeholder jamais utilisé : les icônes Android passent par draw_item_icon dans un scope dédié.
    // Conservé pour compatibilité de signature dans la tuile (voir draw_item_icon direct).
    unreachable!()
}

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
    filtered_idx
}

impl eframe::App for PalisadesApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Win+D intercepte par le hook clavier : on minimise/restaure nous-memes.
        if dwm::take_toggle_desktop() {
            dwm::toggle_show_desktop();
            ctx.request_repaint();
        }
        // Win+D/Win+M intercepté : on force la recréation de la surface GL
        // (Visible false -> true + maximized + resize échelonné) pour retrouver
        // la transparence, comme en ADR-011.
        if dwm::take_minimize_event() && self.restore_phase == 0 && !self.suspended {
            ctx.send_viewport_cmd_to(overlay_id(), egui::ViewportCommand::Visible(false));
            self.restore_phase = 1;
            ctx.request_repaint();
        }
        if self.restore_phase != 0 {
            ctx.request_repaint();
        }
        if self.last_bottom.elapsed() >= Duration::from_millis(500) {
            self.refresh_screen_profile();
            if dwm::is_minimized("Palisades Host") {
                dwm::restore_window("Palisades Host");
            }
            if dwm::is_minimized("Palisades Overlay") {
                dwm::restore_and_bottom("Palisades Overlay");
                ctx.send_viewport_cmd_to(overlay_id(), egui::ViewportCommand::Visible(false));
                self.restore_phase = 1;
            } else if !dwm::foreground_is_ours() {
                dwm::send_to_bottom("Palisades Overlay");
            }
            if dwm::is_minimized("Palisades Island") {
                dwm::restore_window("Palisades Island");
            }
            if dwm::is_minimized("Palisades Now Playing") {
                dwm::restore_window("Palisades Now Playing");
            }
            self.last_bottom = Instant::now();
        }
        if self.restore_phase == 1 {
            ctx.send_viewport_cmd_to(overlay_id(), egui::ViewportCommand::Visible(true));
            self.restore_phase = 2;
        } else if self.restore_phase == 2 {
            let (cx, cy) = dwm::screen_size();
            dwm::resize_window("Palisades Overlay", cx - 1, cy);
            self.restore_phase = 3;
        } else if self.restore_phase == 3 {
            let (cx, cy) = dwm::screen_size();
            dwm::resize_window("Palisades Overlay", cx, cy);
            self.restore_phase = 0;
        }
        ctx.request_repaint_after(Duration::from_millis(500));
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
    Ok(())
}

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
    let _ = cfg.save(&path);
}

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
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Palisades Host")
            .with_decorations(false)
            .with_transparent(true)
            .with_taskbar(false)
            .with_position([0.0, 0.0])
            .with_inner_size([1.0, 1.0]),
        renderer: eframe::Renderer::Glow,
        multisampling: 0,
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Palisades Overlay",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    );
}