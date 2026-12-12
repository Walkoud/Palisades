// Boucle principale : fenetre overlay fullscreen transparente + rendu egui.
// Passthrough souris dynamique (ViewportCommand::MousePassthrough) hors zones interactives.

use crate::core::config::AppConfig;
use crate::core::container::{Container, GadgetInstance, GadgetKind, Item};
use crate::core::{import_legacy, theme};
use crate::gadgets::{clock, discord as discord_ui, football as football_g, nowplaying, postit, radio as radio_g, sysmon};
use crate::icons::cache::IconCache;
use crate::net::{football_api, radio_browser};
use crate::platform::{discord as discord_pf, dwm, shell, smtc};
use crate::window::{island::IslandState, overlay, tray};
use egui::{Pos2, Rect, Sense, Vec2};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
enum ContainerMenuAction {
    ToggleLock,
    ToggleCurtain,
    ToggleAndroid,
    Delete,
    Hide,
}

#[derive(Clone, Copy, PartialEq)]
enum IslandAction {
    Next,
    Prev,
    ToggleExpanded,
    Switch(usize),
}

struct PalisadesApp {
    config: AppConfig,
    path: PathBuf,
    dirty: bool,
    icons: IconCache,
    dashboard_open: bool,
    started: bool,
    tray: Option<tray::Tray>,
    media: nowplaying::MediaState,
    media_rx: Receiver<nowplaying::MediaState>,
    media_cmd: Sender<nowplaying::MediaCmd>,
    discord_tx: Sender<discord_pf::DiscordUpdate>,
    last_discord_key: String,
    radio: radio_g::RadioState,
    radio_rx: Receiver<radio_browser::RadioEvent>,
    radio_cmd: Sender<radio_browser::RadioCmd>,
    football: football_g::FootballState,
    foot_rx: Receiver<Result<Vec<football_g::MatchInfo>, String>>,
    foot_cmd: Sender<football_api::FootballCmd>,
    sysmon: sysmon::SysmonState,
    last_sysmon_update: Instant,
    island: IslandState,
    island_last_switch: Instant,
    open_curtains: HashSet<String>,
    open_android: Option<String>,
    new_name: String,
    new_path: String,
    snap_name: String,
    passthrough: bool,
    dragging: bool,
    last_bottom: Instant,
}

impl PalisadesApp {
    fn new() -> Self {
        let path = AppConfig::config_path();
        let config = if path.exists() {
            AppConfig::load(&path).unwrap_or_else(|_| AppConfig::default_config())
        } else if let Some(legacy) = import_legacy::find_legacy_config() {
            import_legacy::import_file(&legacy).unwrap_or_else(|_| AppConfig::default_config())
        } else {
            AppConfig::default_config()
        };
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
        PalisadesApp {
            config,
            path,
            dirty: false,
            icons: IconCache::default(),
            dashboard_open: !autostart,
            started: false,
            tray: tray::init(),
            media: nowplaying::MediaState::default(),
            media_rx,
            media_cmd,
            discord_tx,
            last_discord_key: String::new(),
            radio: radio_g::RadioState::default(),
            radio_rx,
            radio_cmd,
            football,
            foot_rx,
            foot_cmd,
            sysmon: sysmon::SysmonState::default(),
            last_sysmon_update: Instant::now() - Duration::from_secs(2),
            island: IslandState::default(),
            island_last_switch: Instant::now(),
            open_curtains: HashSet::new(),
            open_android: None,
            new_name: String::new(),
            new_path: String::new(),
            snap_name: String::new(),
            passthrough: true,
            dragging: false,
            last_bottom: Instant::now() - Duration::from_secs(2),
        }
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    fn poll_channels(&mut self) {
        while let Ok(st) = self.media_rx.try_recv() {
            self.media = st;
        }
        while let Ok(ev) = self.radio_rx.try_recv() {
            self.radio.apply_event(ev);
        }
        while let Ok(res) = self.foot_rx.try_recv() {
            match res {
                Ok(list) => {
                    let n = list.len();
                    self.football.matches = list;
                    self.football.status = format!("{} matchs (ESPN)", n);
                }
                Err(e) => {
                    self.football.status = format!("Erreur: {}", e);
                }
            }
        }
        if tray::poll_clicked() {
            self.dashboard_open = !self.dashboard_open;
            if self.dashboard_open {
                dwm::raise_to_top("Palisades Overlay");
            }
        }
        // Discord presence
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

fn category_color(cat: &str) -> egui::Color32 {
    match cat {
        "Applications" => egui::Color32::from_rgb(59, 130, 246),
        "Images" => egui::Color32::from_rgb(168, 85, 247),
        "Music" => egui::Color32::from_rgb(34, 197, 94),
        "Archives" => egui::Color32::from_rgb(245, 158, 11),
        "Documents" => egui::Color32::from_rgb(239, 68, 68),
        "Links" => egui::Color32::from_rgb(20, 184, 166),
        "Folders" => egui::Color32::from_rgb(234, 179, 8),
        _ => egui::Color32::from_rgb(107, 114, 128),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ItemAction {
    Launch,
    Admin,
    Folder,
    Remove,
}

fn draw_item(
    ui: &mut egui::Ui,
    item: &Item,
    icons: &mut IconCache,
    icon_size: f32,
    open_on_double_click: bool,
    label_color: egui::Color32,
) -> Option<ItemAction> {
    let mut action = None;
    ui.vertical(|ui| {
        ui.set_width(icon_size + 12.0);
        let source = item.icon_source();
        let tex = icons.get(ui.ctx(), &source);
        let resp = match tex {
            Some(t) => {
                let size = icon_size.clamp(16.0, 96.0);
                let img = egui::Image::from_texture(t).fit_to_exact_size(egui::vec2(size, size)).sense(Sense::click());
                ui.add(img)
            }
            None => {
                let initials: String = item
                    .display_name()
                    .chars()
                    .take(2)
                    .collect::<String>()
                    .to_uppercase();
                let label = if initials.is_empty() { "?".to_string() } else { initials };
                ui.add(
                    egui::Button::new(egui::RichText::new(label).color(egui::Color32::WHITE))
                        .fill(category_color(item.category()))
                        .min_size(egui::vec2(icon_size.clamp(16.0, 96.0), icon_size.clamp(16.0, 96.0))),
                )
            }
        };
        if resp.double_clicked() || (resp.clicked() && !open_on_double_click) {
            action = Some(ItemAction::Launch);
        }
        resp.clone().context_menu(|ui| {
            if ui.button("Ouvrir").clicked() {
                action = Some(ItemAction::Launch);
                
            }
            if ui.button("Exécuter en admin").clicked() {
                action = Some(ItemAction::Admin);
                
            }
            if ui.button("Dossier contenant").clicked() {
                action = Some(ItemAction::Folder);
                
            }
            if ui.button("Retirer du container").clicked() {
                action = Some(ItemAction::Remove);
                
            }
        });
        ui.label(
            egui::RichText::new(truncate_name(&item.display_name(), 14))
                .small()
                .color(label_color),
        );
    });
    action
}

impl PalisadesApp {
    fn update_impl(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_channels();
        self.handle_dropped(ctx);
        if ctx.input(|i| i.key_pressed(egui::Key::F9)) {
            self.dashboard_open = !self.dashboard_open;
            if self.dashboard_open {
                dwm::raise_to_top("Palisades Overlay");
            }
        }

        let screen = ctx.content_rect();
        let (sw, sh) = (screen.width(), screen.height());
        let ppp = ctx.pixels_per_point().max(0.01);
        let (cur_x, cur_y) = dwm::cursor_pos();
        let pointer = Pos2::new(cur_x / ppp, cur_y / ppp);

        // Curtain open/close selon survol
        let ids: Vec<String> = self.config.containers.iter().filter(|c| c.is_curtain_mode && !c.is_curtain_pinned).map(|c| c.id.clone()).collect();
        for id in ids {
            let c = self.config.containers.iter().find(|c| c.id == id).unwrap().clone();
            let tab = overlay::container_rect(&c, false, sw, sh);
            let open_rect = overlay::container_rect(&c, true, sw, sh);
            if overlay::point_in_rect(pointer.x, pointer.y, tab) || overlay::point_in_rect(pointer.x, pointer.y, open_rect) && self.open_curtains.contains(&id) {
                if overlay::point_in_rect(pointer.x, pointer.y, tab) {
                    self.open_curtains.insert(id.clone());
                }
            } else if !overlay::point_in_rect(pointer.x, pointer.y, open_rect) {
                self.open_curtains.remove(&id);
            }
        }

        // Passthrough souris
        let gadget_hit = self.config.gadgets.iter().any(|g| {
            pointer.x >= g.x && pointer.x <= g.x + g.width && pointer.y >= g.y && pointer.y <= g.y + g.height.max(80.0)
        });
        let container_hit = overlay::any_hit(pointer.x, pointer.y, &self.config.containers, &self.open_curtains, sw, sh);
        let (island_w, island_h) = if self.island.expanded { (380.0f32, 300.0f32) } else { (320.0f32, 54.0f32) };
        let island_x0 = ((sw - island_w) / 2.0).max(0.0);
        let island_hit = self.config.settings.island_enabled && pointer.x >= island_x0 && pointer.x <= island_x0 + island_w && pointer.y >= 6.0 && pointer.y <= 6.0 + island_h;
        let interactive = self.dashboard_open || self.dragging || gadget_hit || container_hit || island_hit;
        let want_passthrough = !interactive;
        if want_passthrough != self.passthrough {
            self.passthrough = want_passthrough;
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(want_passthrough));
        }

        self.dragging = false;
        let th = theme::by_name(&self.config.settings.theme_name);

        // ---------- Containers ----------
        let n_containers = self.config.containers.len();
        for idx in 0..n_containers {
            let c = self.config.containers[idx].clone();
            if !c.is_visible {
                continue;
            }
            let curtain_open = self.open_curtains.contains(&c.id);
            let (rx, ry, rw, rh) = overlay::container_rect(&c, curtain_open, sw, sh);

            // Onglet curtain fermé
            if c.is_curtain_mode && !c.is_curtain_pinned && !curtain_open {
                let mut clicked_open = false;
                egui::Area::new(egui::Id::new(("curtain_tab", idx)))
                    .fixed_pos(Pos2::new(rx, ry))
                    .order(egui::Order::Background)
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(theme::parse_color(&c.header_color, c.body_alpha()))
                            .corner_radius(egui::CornerRadius::same(c.corner_radius.min(255.0) as u8))
                            .show(ui, |ui| {
                                ui.set_min_size(egui::vec2(rw, rh));
                                ui.label(egui::RichText::new(truncate_name(&c.name, 10)).color(theme::parse_color(&c.title_color, 1.0)));
                                if ui.button(">").clicked() {
                                    clicked_open = true;
                                }
                            });
                    });
                if clicked_open {
                    self.open_curtains.insert(c.id.clone());
                }
                continue;
            }

            // Tuile Android fermée
            if c.is_android_folder && self.open_android.as_deref() != Some(c.id.as_str()) {
                let mut clicked_open = false;
                egui::Area::new(egui::Id::new(("android_tile", idx)))
                    .fixed_pos(Pos2::new(rx, ry))
                    .order(egui::Order::Background)
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(theme::parse_color(&c.android_panel_background_color, c.body_alpha()))
                            .corner_radius(egui::CornerRadius::same(c.android_panel_corner_radius.min(255.0) as u8))
                            .show(ui, |ui| {
                                ui.set_min_size(egui::vec2(rw.max(96.0), rh.max(96.0)));
                                ui.vertical_centered(|ui| {
                                    ui.add_space(10.0);
                                    if ui.button(truncate_name(&c.name, 18)).clicked() {
                                        clicked_open = true;
                                    }
                                    ui.label(egui::RichText::new(format!("{} éléments", c.shortcuts.len())).small());
                                });
                            });
                    });
                if clicked_open {
                    self.open_android = Some(c.id.clone());
                }
                continue;
            }

            // Container normal / curtain ouvert / android ouvert détail
            let mut pos_delta = Vec2::ZERO;
            let mut size_delta = Vec2::ZERO;
            let mut item_action: Option<(ItemAction, usize)> = None;
            let mut menu_action: Option<ContainerMenuAction> = None;
            let items: Vec<Item> = c.filtered_items().into_iter().cloned().collect();
            let label_color = theme::parse_color(&c.labels_color, 1.0);
            let title_color = theme::parse_color(&c.title_color, 1.0);
            let icons = &mut self.icons;
            let area_resp = egui::Area::new(egui::Id::new(("container", idx)))
                .fixed_pos(Pos2::new(rx, ry))
                .order(egui::Order::Background)
                .show(ctx, |ui| {
                    let full = Rect::from_min_size(Pos2::new(rx, ry), egui::vec2(rw, rh));
                    let drag_resp = ui.interact(full, egui::Id::new(("cdrag", idx)), Sense::drag());
                    if drag_resp.dragged() {
                        pos_delta += drag_resp.drag_delta();
                    }
                    egui::Frame::new()
                        .fill(theme::parse_color(&c.body_color, c.body_alpha()))
                        .corner_radius(egui::CornerRadius::same(c.corner_radius.min(255.0) as u8))
                        .stroke(if c.show_border {
                            egui::Stroke::new(1.0, theme::parse_color(th.border, 1.0))
                        } else {
                            egui::Stroke::new(0.0, egui::Color32::TRANSPARENT)
                        })
                        .show(ui, |ui| {
                            ui.set_min_size(egui::vec2(rw, rh));
                            if c.show_title {
                                ui.horizontal(|ui| {
                                    let t = ui.label(egui::RichText::new(truncate_name(&c.name, 28)).strong().color(title_color));
                                    t.clone().context_menu(|ui| {
                                        if ui.button("Verrouiller/Déverrouiller").clicked() {
                                            menu_action = Some(ContainerMenuAction::ToggleLock);
                                            
                                        }
                                        if ui.button("Mode curtain").clicked() {
                                            menu_action = Some(ContainerMenuAction::ToggleCurtain);
                                            
                                        }
                                        if ui.button("Android Folder").clicked() {
                                            menu_action = Some(ContainerMenuAction::ToggleAndroid);
                                            
                                        }
                                        if ui.button("Masquer").clicked() {
                                            menu_action = Some(ContainerMenuAction::Hide);
                                            
                                        }
                                        if ui.button("Supprimer le container").clicked() {
                                            menu_action = Some(ContainerMenuAction::Delete);
                                            
                                        }
                                    });
                                    if c.show_counter {
                                        ui.label(egui::RichText::new(format!("({})", items.len())).small().color(title_color));
                                    }
                                    if c.is_locked {
                                        ui.small("verrouillé");
                                    }
                                });
                                ui.separator();
                            }
                            egui::ScrollArea::vertical()
                                .id_salt(("cscroll", idx))
                                .max_height((rh - 44.0).max(60.0))
                                .max_width(rw - 8.0)
                                .show(ui, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        for (item_idx, item) in items.iter().enumerate() {
                                            if let Some(act) = draw_item(ui, item, icons, c.shortcut_icon_size.max(20.0), c.open_on_double_click, label_color) {
                                                item_action = Some((act, item_idx_in_original(&c, item_idx)));
                                            }
                                        }
                                    });
                                });
                            if c.show_resize_handle {
                                let corner = Rect::from_min_size(
                                    Pos2::new(rx + rw - 18.0, ry + rh - 18.0),
                                    egui::vec2(18.0, 18.0),
                                );
                                let r = ui.interact(corner, egui::Id::new(("resize", idx)), Sense::drag());
                                if r.dragged() {
                                    size_delta += r.drag_delta();
                                }
                                ui.add(egui::Button::new("v").small());
                            }
                        });
                });
            let _ = area_resp;
            if pos_delta != Vec2::ZERO && !c.is_locked && !c.is_curtain_mode {
                self.config.containers[idx].x = (self.config.containers[idx].x + pos_delta.x).clamp(-200.0, sw);
                self.config.containers[idx].y = (self.config.containers[idx].y + pos_delta.y).clamp(-100.0, sh);
                self.dragging = true;
                self.mark_dirty();
            }
            if size_delta != Vec2::ZERO && !c.is_locked {
                self.config.containers[idx].width = (self.config.containers[idx].width + size_delta.x).clamp(160.0, sw);
                self.config.containers[idx].height = (self.config.containers[idx].height + size_delta.y).clamp(120.0, sh);
                self.dragging = true;
                self.mark_dirty();
            }
            if let Some((act, orig_idx)) = item_action {
                if orig_idx < self.config.containers[idx].shortcuts.len() {
                    let item = self.config.containers[idx].shortcuts[orig_idx].clone();
                    match act {
                        ItemAction::Launch => shell::launch(&item.launch_path()),
                        ItemAction::Admin => shell::launch_admin(&item.launch_path()),
                        ItemAction::Folder => shell::open_containing_folder(&item.launch_path()),
                        ItemAction::Remove => {
                            self.config.containers[idx].shortcuts.remove(orig_idx);
                            self.mark_dirty();
                        }
                    }
                }
            }
            if let Some(ma) = menu_action {
                match ma {
                    ContainerMenuAction::ToggleLock => {
                        self.config.containers[idx].is_locked = !self.config.containers[idx].is_locked;
                    }
                    ContainerMenuAction::ToggleCurtain => {
                        self.config.containers[idx].is_curtain_mode = !self.config.containers[idx].is_curtain_mode;
                    }
                    ContainerMenuAction::ToggleAndroid => {
                        self.config.containers[idx].is_android_folder = !self.config.containers[idx].is_android_folder;
                    }
                    ContainerMenuAction::Hide => {
                        self.config.containers[idx].is_visible = false;
                    }
                    ContainerMenuAction::Delete => {
                        self.config.containers.remove(idx);
                        self.mark_dirty();
                        break;
                    }
                }
                self.mark_dirty();
            }
        }

        // Panneau Android ouvert
        if let Some(android_id) = self.open_android.clone() {
            if let Some(pos) = self.config.containers.iter().position(|c| c.id == android_id) {
                let c = self.config.containers[pos].clone();
                let mut open = true;
                let panel_w = c.android_panel_width.clamp(200.0, sw);
                let panel_h = c.android_panel_height.clamp(160.0, sh);
                let mut launch_android: Option<Item> = None;
                let mut close_android = false;
                let items: Vec<Item> = c.shortcuts.clone();
                let icons = &mut self.icons;
                egui::Window::new(&c.name)
                    .open(&mut open)
                    .fixed_pos(Pos2::new(c.x.clamp(0.0, (sw - panel_w).max(0.0)), c.y.clamp(0.0, (sh - panel_h).max(0.0))))
                    .default_width(panel_w)
                    .show(ctx, |ui| {
                        ui.set_min_size(egui::vec2(panel_w, panel_h));
                        egui::ScrollArea::vertical().max_height(panel_h - 40.0).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for item in items.iter() {
                                    if let Some(ItemAction::Launch) = draw_item(ui, item, icons, c.android_icon_size.max(24.0), false, egui::Color32::WHITE) {
                                        launch_android = Some(item.clone());
                                    }
                                }
                            });
                        });
                        if ui.button("Fermer").clicked() {
                            close_android = true;
                        }
                    });
                if !open || close_android {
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
            let mut postit_text: Option<String> = g.custom.get("text").and_then(|v| v.as_str()).map(|s| s.to_string());
            let media_clone = self.media.clone();
            let media_cmd = self.media_cmd.clone();
            let radio_cmd = self.radio_cmd.clone();
            let foot_cmd = self.foot_cmd.clone();
            let sysmon_ref = &self.sysmon;
            let radio_ref = &mut self.radio;
            let foot_ref = &mut self.football;
            egui::Area::new(egui::Id::new(("gadget", gi)))
                .fixed_pos(Pos2::new(g.x, g.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    let rect = Rect::from_min_size(Pos2::new(g.x, g.y), egui::vec2(g.width, g.height.max(70.0)));
                    let drag_resp = ui.interact(rect, egui::Id::new(("gdrag", gi)), Sense::drag());
                    if drag_resp.dragged() {
                        pos_delta += drag_resp.drag_delta();
                    }
                    egui::Frame::new()
                        .fill(theme::parse_color(th.body, (g.opacity.clamp(0.0, 100.0) / 100.0) * 0.92))
                        .corner_radius(egui::CornerRadius::same(10))
                        .show(ui, |ui| {
                            ui.set_min_width(g.width);
                            ui.set_max_width((g.width - 4.0).max(80.0));
                            if !g.title.is_empty() {
                                ui.label(egui::RichText::new(&g.title).strong().small());
                            }
                            match g.kind {
                                GadgetKind::Clock => clock::draw(ui),
                                GadgetKind::Sysmon => sysmon_ref.draw(ui),
                                GadgetKind::PostIt => {
                                    if let Some(text) = postit_text.as_mut() {
                                        postit::draw(ui, text);
                                    }
                                }
                                GadgetKind::NowPlaying => nowplaying::draw(ui, &media_clone, &media_cmd),
                                GadgetKind::Radio => radio_ref.draw(ui, &radio_cmd),
                                GadgetKind::Football => foot_ref.draw(ui, &foot_cmd),
                            }
                        });
                });
            if pos_delta != Vec2::ZERO && !g.locked {
                self.config.gadgets[gi].x += pos_delta.x;
                self.config.gadgets[gi].y += pos_delta.y;
                self.dragging = true;
                self.mark_dirty();
            }
            if g.kind == GadgetKind::PostIt {
                if let Some(text) = postit_text {
                    let old = self.config.gadgets[gi].custom.get("text").and_then(|v| v.as_str()).unwrap_or("");
                    if text != old {
                        self.config.gadgets[gi].custom = serde_json::json!({ "text": text });
                        self.mark_dirty();
                    }
                }
            }
        }

        // ---------- Dashboard ----------
        if self.dashboard_open {
            let mut open = true;
            let mut quit = false;
            let mut remove_container: Option<usize> = None;
            let mut remove_gadget: Option<usize> = None;
            let mut remove_snap: Option<usize> = None;
            egui::Window::new("Palisades — Dashboard")
                .open(&mut open)
                .default_size(egui::vec2(540.0, 560.0))
                .show(ctx, |ui| {
                    ui.label("Glissez des fichiers sur un container. F9 ou clic tray: afficher/masquer ce panneau.");
                    ui.label("Clic droit sur un titre de container: menu (verrouiller, curtain, android, masquer, supprimer).");
                    ui.separator();
                    ui.heading("Nouveau container");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.new_name).hint_text("Nom"));
                        ui.add(egui::TextEdit::singleline(&mut self.new_path).hint_text("Chemin dossier/fichier (vide = container vierge)"));
                    });
                    if ui.button("Ajouter le container").clicked() {
                        let mut c = Container::default();
                        if !self.new_name.is_empty() {
                            c.name = self.new_name.clone();
                        }
                        let n = self.config.containers.len() as f32;
                        c.x = 60.0 + (n * 36.0) % 600.0;
                        c.y = 60.0 + (n * 44.0) % 500.0;
                        let t = theme::by_name(&self.config.settings.theme_name);
                        c.header_color = t.header.to_string();
                        c.body_color = t.body.to_string();
                        c.title_color = t.title.to_string();
                        c.labels_color = t.labels.to_string();
                        let p = self.new_path.trim().to_string();
                        if !p.is_empty() {
                            let path = std::path::Path::new(&p);
                            if path.is_dir() {
                                c.folder_portal_path = p.clone();
                                if let Ok(rd) = std::fs::read_dir(path) {
                                    for entry in rd.flatten().take(200) {
                                        let ep = entry.path();
                                        c.shortcuts.push(Item {
                                            name: entry.file_name().to_string_lossy().to_string(),
                                            target_path: ep.to_string_lossy().to_string(),
                                            ..Default::default()
                                        });
                                    }
                                }
                            } else {
                                c.shortcuts.push(Item {
                                    name: path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| p.clone()),
                                    target_path: p.clone(),
                                    ..Default::default()
                                });
                            }
                        }
                        self.config.containers.push(c);
                        self.new_name.clear();
                        self.new_path.clear();
                        self.mark_dirty();
                    }
                    ui.separator();
                    ui.heading("Import ancienne config (.NET)");
                    if ui.button("Importer Palisades_config_*.json").clicked() {
                        match import_legacy::find_legacy_config() {
                            Some(p) => match import_legacy::import_file(&p) {
                                Ok(cfg) => {
                                    self.config = cfg;
                                    self.mark_dirty();
                                }
                                Err(e) => println!("Import échoué: {}", e),
                            },
                            None => println!("Aucune config legacy trouvée (Desktop/Palisades, dossier courant, exe)."),
                        }
                    }
                    ui.separator();
                    ui.heading("Containers");
                    for i in 0..self.config.containers.len() {
                        ui.horizontal(|ui| {
                            let mut nm = self.config.containers[i].name.clone();
                            if ui.add(egui::TextEdit::singleline(&mut nm).desired_width(150.0)).changed() {
                                self.config.containers[i].name = nm;
                                self.mark_dirty();
                            }
                            ui.label(format!("{} items", self.config.containers[i].shortcuts.len()));
                            if ui.button(if self.config.containers[i].is_visible { "Masquer" } else { "Montrer" }).clicked() {
                                self.config.containers[i].is_visible = !self.config.containers[i].is_visible;
                                self.mark_dirty();
                            }
                            if ui.button("Supprimer").clicked() {
                                remove_container = Some(i);
                            }
                        });
                    }
                    ui.separator();
                    ui.heading("Gadgets");
                    ui.horizontal_wrapped(|ui| {
                        let kinds = [
                            (GadgetKind::Clock, "Horloge"),
                            (GadgetKind::Sysmon, "Système"),
                            (GadgetKind::PostIt, "Post-it"),
                            (GadgetKind::NowPlaying, "Now Playing"),
                            (GadgetKind::Radio, "Radio"),
                            (GadgetKind::Football, "Football"),
                        ];
                        for (kind, label) in kinds {
                            if ui.button(format!("+ {}", label)).clicked() {
                                let n = self.config.gadgets.len() as f32;
                                let mut g = GadgetInstance::new(kind, label, 120.0 + (n * 30.0) % 700.0, 140.0 + (n * 40.0) % 500.0);
                                if kind == GadgetKind::PostIt {
                                    g.custom = serde_json::json!({ "text": "Note..." });
                                    g.width = 260.0;
                                    g.height = 180.0;
                                }
                                if kind == GadgetKind::Radio || kind == GadgetKind::Football {
                                    g.width = 380.0;
                                    g.height = 300.0;
                                }
                                self.config.gadgets.push(g);
                                self.mark_dirty();
                            }
                        }
                    });
                    for i in 0..self.config.gadgets.len() {
                        ui.horizontal(|ui| {
                            ui.label(format!("{:?} — {}", self.config.gadgets[i].kind, self.config.gadgets[i].title));
                            if ui.button("Supprimer").clicked() {
                                remove_gadget = Some(i);
                            }
                        });
                    }
                    ui.separator();
                    ui.heading("Snapshots");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.snap_name).hint_text("Nom du snapshot"));
                        if ui.button("Sauvegarder le layout").clicked() {
                            let (y, mo, d, h, mi, s) = clock::now_parts();
                            let stamp = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, mo, d, h, mi, s);
                            let name = if self.snap_name.is_empty() { stamp.clone() } else { self.snap_name.clone() };
                            self.config.snapshots.push(crate::core::config::Snapshot {
                                name,
                                created_at: stamp,
                                containers: self.config.containers.clone(),
                                gadgets: self.config.gadgets.clone(),
                            });
                            self.snap_name.clear();
                            self.mark_dirty();
                        }
                    });
                    for i in 0..self.config.snapshots.len() {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({})", self.config.snapshots[i].name, self.config.snapshots[i].created_at));
                            if ui.button("Restaurer").clicked() {
                                let snap = self.config.snapshots[i].clone();
                                self.config.containers = snap.containers;
                                self.config.gadgets = snap.gadgets;
                                self.mark_dirty();
                            }
                            if ui.button("X").clicked() {
                                remove_snap = Some(i);
                            }
                        });
                    }
                    ui.separator();
                    ui.heading("Réglages");
                    egui::ComboBox::from_label("Thème gadgets/nouveaux containers")
                        .selected_text(self.config.settings.theme_name.clone())
                        .show_ui(ui, |ui| {
                            for t in theme::presets() {
                                ui.selectable_value(&mut self.config.settings.theme_name, t.name.to_string(), t.name);
                            }
                        });
                    if ui.checkbox(&mut self.config.settings.island_enabled, "Dynamic Island").changed() {
                        self.mark_dirty();
                    }
                    if ui.checkbox(&mut self.config.settings.autostart, "Démarrer avec Windows (--autostart)").changed() {
                        let _ = shell::set_autostart(self.config.settings.autostart);
                        self.mark_dirty();
                    }
                    if ui.checkbox(&mut self.config.discord.enabled, "Discord Rich Presence (Now Playing)").changed() {
                        self.mark_dirty();
                    }
                    ui.horizontal(|ui| {
                        ui.label("Ligue football (slug ESPN):");
                        ui.add(egui::TextEdit::singleline(&mut self.config.settings.football_league).desired_width(90.0));
                    });
                    ui.separator();
                    ui.heading("Discord");
                    if discord_ui::draw(ui, &mut self.config.discord) {
                        self.mark_dirty();
                    }
                    ui.separator();
                    if ui.button("Quitter Palisades").clicked() {
                        quit = true;
                    }
                });
            self.dashboard_open = open;
            if let Some(i) = remove_container {
                if i < self.config.containers.len() {
                    self.config.containers.remove(i);
                    self.mark_dirty();
                }
            }
            if let Some(i) = remove_gadget {
                if i < self.config.gadgets.len() {
                    self.config.gadgets.remove(i);
                    self.mark_dirty();
                }
            }
            if let Some(i) = remove_snap {
                if i < self.config.snapshots.len() {
                    self.config.snapshots.remove(i);
                    self.mark_dirty();
                }
            }
            if quit {
                let _ = self.config.save(&self.path);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        }

        // ---------- Dynamic Island ----------
        if self.config.settings.island_enabled {
            let count = 5usize;
            let idx = self.island.current(count);
            let (iw, ih) = if self.island.expanded { (380.0f32, 300.0f32) } else { (320.0f32, 54.0f32) };
            let media_clone = self.media.clone();
            let media_cmd = self.media_cmd.clone();
            let radio_status = self.radio.status.clone();
            let radio_now = self.radio.now_playing.clone();
            let foot_status = self.football.status.clone();
            let foot_first = self.football.matches.first().cloned();
            let sysmon_ref = &self.sysmon;
            let mut action: Option<IslandAction> = None;
            let island_x = ((sw - iw) / 2.0).max(0.0);
            let expanded_copy = self.island.expanded;
            let scroll = ctx.input(|i| { let mut y = 0.0f32; for e in &i.events { if let egui::Event::MouseWheel { delta, .. } = e { y = delta.y; } } y });
            let pointer_over_island = pointer.x >= island_x && pointer.x <= island_x + iw && pointer.y >= 6.0 && pointer.y <= 6.0 + ih;
            if pointer_over_island && scroll > 1.0 {
                action = Some(IslandAction::Prev);
            } else if pointer_over_island && scroll < -1.0 {
                action = Some(IslandAction::Next);
            }
            egui::Area::new(egui::Id::new("island_pill"))
                .fixed_pos(Pos2::new(island_x, 6.0))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(16, 16, 20, 235))
                                .corner_radius(egui::CornerRadius::same((ih / 2.0).min(255.0) as u8))
                                .inner_margin(egui::Margin::same(10))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if ui.small_button("<").clicked() {
                                            action = Some(IslandAction::Prev);
                                        }
                                        match idx {
                                            0 => clock::draw(ui),
                                            1 => sysmon_ref.draw(ui),
                                            2 => nowplaying::draw(ui, &media_clone, &media_cmd),
                                            3 => {
                                                ui.label("Radio");
                                                ui.label(&radio_now);
                                                ui.small(&radio_status);
                                            }
                                            _ => {
                                                ui.label("Football");
                                                match &foot_first {
                                                    Some(m) => ui.label(format!("{} {}-{} {}", m.home, m.home_score, m.away_score, m.away)),
                                                    None => ui.label(&foot_status),
                                                };
                                            }
                                        }
                                        if ui.small_button(">").clicked() {
                                            action = Some(IslandAction::Next);
                                        }
                                        let toggle_label = if expanded_copy { "^" } else { "v" };
                                        if ui.small_button(toggle_label).clicked() {
                                            action = Some(IslandAction::ToggleExpanded);
                                        }
                                    });
                                });
                });
            if let Some(act) = action {
                if self.island_last_switch.elapsed() >= Duration::from_millis(250) {
                    match act {
                        IslandAction::Next => self.island.next(count),
                        IslandAction::Prev => self.island.prev(count),
                        IslandAction::ToggleExpanded => self.island.expanded = !self.island.expanded,
                        IslandAction::Switch(i) => self.island.index = i,
                    }
                    self.island_last_switch = Instant::now();
                }
            }
        }

        if !self.started {
            self.started = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Title("Palisades Overlay".to_string()));
        }
        if self.passthrough && !self.dashboard_open && self.last_bottom.elapsed() >= Duration::from_secs(2) {
            dwm::send_to_bottom("Palisades Overlay");
            self.last_bottom = Instant::now();
        }

        if self.dirty {
            let _ = self.config.save(&self.path);
            self.dirty = false;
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
}

impl eframe::App for PalisadesApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.update_impl(&ctx, frame);
    }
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

pub fn run() {
    let app = PalisadesApp::new();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Palisades Overlay")
            .with_decorations(false)
            .with_transparent(true)
            .with_maximized(true)
            .with_inner_size([1920.0, 1080.0]),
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