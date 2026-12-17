use super::*;
use egui::{Color32, CornerRadius, Frame, Pos2, Rect, Sense, Stroke, Ui, Vec2};

const GUI_BG: Color32 = Color32::from_rgb(0x11, 0x16, 0x1B);
const GUI_CARD: Color32 = Color32::from_rgb(0x15, 0x1B, 0x22);
const GUI_BORDER: Color32 = Color32::from_rgb(0x22, 0x2A, 0x35);
const ACCENT: Color32 = Color32::from_rgb(0x7D, 0xD3, 0xFC);
const GUI_TEXT: Color32 = Color32::from_rgb(0xE2, 0xF1, 0xFF);
const MUTED: Color32 = Color32::from_rgb(0x8A, 0x9C, 0xAE);

/// Style global de la fenêtre dashboard, calqué sur Ressources/ArcticShelterTheme.xaml :
/// coins carrés (CornerRadius=0 partout), boutons transparents à bordure 1 px,
/// survol = fond accent + texte sombre, champs #0B0F13.
fn arctic_style(ui: &mut Ui) {
    let s = ui.style_mut();
    s.visuals.dark_mode = true;
    s.visuals.override_text_color = Some(GUI_TEXT);
    s.visuals.panel_fill = GUI_BG;
    s.visuals.window_fill = GUI_CARD;
    s.visuals.faint_bg_color = Color32::from_rgb(0x0B, 0x0F, 0x13);
    s.visuals.extreme_bg_color = Color32::from_rgb(0x0B, 0x0F, 0x13);
    s.visuals.window_stroke = Stroke::new(1.0, GUI_BORDER);
    s.visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 60);
    s.visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    s.visuals.widgets.noninteractive.bg_fill = GUI_CARD;
    s.visuals.widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, GUI_BORDER);
    s.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, GUI_TEXT);
    s.visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    s.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, GUI_BORDER);
    s.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, GUI_TEXT);
    s.visuals.widgets.hovered.bg_fill = ACCENT;
    s.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 40);
    s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    s.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, GUI_BG);
    s.visuals.widgets.active.bg_fill = ACCENT;
    s.visuals.widgets.active.weak_bg_fill = ACCENT;
    s.visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    s.visuals.widgets.active.fg_stroke = Stroke::new(1.0, GUI_BG);
    s.visuals.widgets.open.bg_fill = GUI_CARD;
    s.visuals.widgets.open.weak_bg_fill = GUI_CARD;
    s.visuals.widgets.open.bg_stroke = Stroke::new(1.0, ACCENT);
    s.visuals.window_corner_radius = CornerRadius::same(0);
    s.visuals.menu_corner_radius = CornerRadius::same(0);
    s.visuals.window_shadow = egui::epaint::Shadow::NONE;
    s.visuals.popup_shadow = egui::epaint::Shadow::NONE;
    s.spacing.item_spacing = Vec2::new(8.0, 6.0);
    s.spacing.button_padding = Vec2::new(10.0, 4.0);
}

fn sidebar_button(ui: &mut Ui, label: &str, active: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(204.0, 44.0), Sense::click());
    let painter = ui.painter();
    let bg = if active {
        Color32::from_rgba_unmultiplied(15, 125, 252, 60)
    } else if resp.hovered() {
        Color32::from_rgba_unmultiplied(8, 125, 252, 32)
    } else {
        Color32::TRANSPARENT
    };
    painter.rect_filled(rect, CornerRadius::same(0), bg);
    if active {
        painter.rect_filled(
            Rect::from_min_size(rect.left_top(), Vec2::new(4.0, 44.0)),
            CornerRadius::same(0),
            ACCENT,
        );
    }
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(rect.left() + 30.0, rect.center().y), Vec2::new(10.0, 10.0)),
        CornerRadius::same(2),
        if active { ACCENT } else { MUTED },
    );
    painter.text(
        Pos2::new(rect.left() + 56.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(13.0),
        if active { ACCENT } else { MUTED },
    );
    resp.clicked()
}

fn hex_field(ui: &mut Ui, label: &str, value: &mut String) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).size(11.0).color(MUTED));
        let (rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(3), theme::parse_color(value, 1.0));
        changed |= ui.add(egui::TextEdit::singleline(value).desired_width(110.0)).changed();
    });
    changed
}

fn custom_str(g: &GadgetInstance, key: &str) -> String {
    g.custom.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string()
}

fn custom_set(g: &mut GadgetInstance, key: &str, val: serde_json::Value) {
    if !g.custom.is_object() {
        g.custom = serde_json::json!({});
    }
    g.custom[key] = val;
}

impl PalisadesApp {
    pub(super) fn draw_dashboard(&mut self, ui: &mut Ui) {
        if ui.ctx().input(|i| i.viewport().close_requested()) {
            self.dashboard_open = false;
        }

        arctic_style(ui);

        // Fond opaque : la fenêtre est déclarée transparente au niveau OS (pour
        // ne plus afficher de chrome Windows), donc on peint nous-mêmes le fond
        // et la bordure 1 px du XAML Arctic Shelter.
        ui.painter().rect_filled(ui.max_rect(), CornerRadius::same(0), GUI_BG);
        self.dashboard_titlebar(ui);

        let remove_c = std::cell::Cell::new(None::<usize>);
        let remove_g = std::cell::Cell::new(None::<usize>);
        let remove_s = std::cell::Cell::new(None::<usize>);

        egui::Panel::left("dash_nav")
            .exact_size(220.0)
            .frame(Frame::new().fill(GUI_CARD))
            .show(ui, |ui| {
                ui.set_min_width(220.0);
                ui.add_space(10.0);
                // Logo : l'original utilise un SVG dans un Viewbox 54x54, sans tuile
                // arrondie. Marque carrée 1 px accent, coins droits comme le thème.
                egui::Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0, ACCENT))
                    .corner_radius(CornerRadius::same(0))
                    .show(ui, |ui| {
                        ui.set_min_size(Vec2::new(54.0, 54.0));
                        ui.vertical_centered(|ui| {
                            ui.add_space(10.0);
                            ui.label(egui::RichText::new("P").size(30.0).strong().color(ACCENT));
                        });
                    });
                ui.add_space(8.0);
                ui.label(egui::RichText::new("P A L I S A D E S").size(17.0).strong().color(GUI_TEXT));
                ui.label(egui::RichText::new("Desktop Customization Suite").size(10.0).color(Color32::from_rgb(0x52, 0x64, 0x75)));
                ui.add_space(18.0);
                let pages: [(DashPage, &str); 8] = [
                    (DashPage::Dashboard, "Dashboard"),
                    (DashPage::Containers, "Containers"),
                    (DashPage::Defaults, "Defaults"),
                    (DashPage::DeskSettings, "Desk Settings"),
                    (DashPage::Snapshots, "Snapshots"),
                    (DashPage::Themes, "Themes Manager"),
                    (DashPage::Plugins, "Plugins Manager"),
                    (DashPage::Island, "Dynamic Island"),
                ];
                for (page, label) in pages {
                    if sidebar_button(ui, label, self.dash_page == page) {
                        self.dash_page = page;
                    }
                }
                let remaining = ui.available_height() - 170.0;
                if remaining > 0.0 {
                    ui.add_space(remaining);
                }
                ui.label(
                    egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .size(10.0)
                        .color(MUTED),
                );
                if sidebar_button(ui, "Reboot", false) {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe).spawn();
                    }
                    self.quit_requested = true;
                }
                if sidebar_button(ui, "App Settings", self.dash_page == DashPage::AppSettings) {
                    self.dash_page = DashPage::AppSettings;
                }
                ui.add_space(10.0);
            });

        let has_selection = self.selected_container.map(|i| i < self.config.containers.len()).unwrap_or(false)
            || self.selected_gadget.map(|i| i < self.config.gadgets.len()).unwrap_or(false);
        if has_selection {
            egui::Panel::right("dash_custom")
                .exact_size(300.0)
                .frame(Frame::new().fill(GUI_CARD).stroke(Stroke::new(1.0, GUI_BORDER)))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().id_salt("dash_custom_scroll").show(ui, |ui| {
                        self.draw_customization(ui);
                    });
                });
        }

        egui::CentralPanel::default()
            .frame(Frame::new().fill(GUI_BG))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("dash_main").show(ui, |ui| {
                    match self.dash_page {
                        DashPage::Dashboard => self.page_dashboard(ui, &remove_c, &remove_g),
                        DashPage::Containers => self.page_containers(ui, &remove_c),
                        DashPage::Defaults => self.page_defaults(ui),
                        DashPage::DeskSettings => self.page_desk(ui),
                        DashPage::Snapshots => self.page_snapshots(ui, &remove_s),
                        DashPage::Themes => self.page_themes(ui),
                        DashPage::Plugins => self.page_plugins(ui, &remove_g),
                        DashPage::Island => self.page_island(ui),
                        DashPage::AppSettings => self.page_app(ui),
                    }
                });
            });

        if let Some(i) = remove_c.get() {
            if i < self.config.containers.len() {
                self.config.containers.remove(i);
                if self.selected_container == Some(i) {
                    self.selected_container = None;
                }
                self.mark_dirty();
            }
        }
        if let Some(i) = remove_g.get() {
            if i < self.config.gadgets.len() {
                self.config.gadgets.remove(i);
                if self.selected_gadget == Some(i) {
                    self.selected_gadget = None;
                }
                self.mark_dirty();
            }
        }
        if let Some(i) = remove_s.get() {
            if i < self.config.snapshots.len() {
                self.config.snapshots.remove(i);
                self.mark_dirty();
            }
        }
        // Bordure de fenêtre (BorderThickness=1, GuiBorderBrush)
        let full = ui.max_rect();
        ui.ctx()
            .layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("dash_border")))
            .rect_stroke(
                full,
                CornerRadius::same(0),
                Stroke::new(1.0, GUI_BORDER),
                egui::StrokeKind::Inside,
            );
        ui.ctx().request_repaint_after(Duration::from_secs(1));
    }

    /// Barre de titre 48 px maison (le XAML n'a pas de chrome Windows :
    /// logo + "Palisades Suite" à gauche, — et ✕ de 46x34 à droite, draggable).
    fn dashboard_titlebar(&mut self, ui: &mut Ui) {
        let mut minimize = false;
        let mut close = false;
        egui::Panel::top("dash_title")
            .exact_size(48.0)
            .frame(Frame::new().fill(GUI_CARD))
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(16.0);
                    let (mark, _) = ui.allocate_exact_size(Vec2::new(16.0, 16.0), Sense::hover());
                    ui.painter().rect_stroke(
                        mark,
                        CornerRadius::same(2),
                        Stroke::new(1.0, ACCENT),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        mark.center(),
                        egui::Align2::CENTER_CENTER,
                        "P",
                        egui::FontId::proportional(11.0),
                        ACCENT,
                    );
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Palisades Suite").size(12.0).strong().color(GUI_TEXT));

                    let drag_w = (ui.available_width() - 96.0).max(10.0);
                    let (_, dresp) = ui.allocate_exact_size(Vec2::new(drag_w, 34.0), Sense::click_and_drag());
                    if dresp.drag_started() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if dresp.double_clicked() {
                        let maxed = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed));
                    }
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new("—").size(14.0).color(GUI_TEXT))
                                .frame(false)
                                .min_size(Vec2::new(46.0, 34.0)),
                        )
                        .on_hover_text("Réduire")
                        .clicked()
                    {
                        minimize = true;
                    }
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new("✕").size(13.0).color(GUI_TEXT))
                                .frame(false)
                                .min_size(Vec2::new(46.0, 34.0)),
                        )
                        .on_hover_text("Fermer")
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
        if minimize {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        if close {
            self.dashboard_open = false;
        }
    }

    fn theme_combo(&mut self, ui: &mut Ui) {
        let current = if self.config.settings.theme_name.is_empty() {
            "Dark".to_string()
        } else {
            self.config.settings.theme_name.clone()
        };
        let mut changed = false;
        egui::ComboBox::from_label("")
            .selected_text(current)
            .show_ui(ui, |ui| {
                for t in theme::presets() {
                    changed |= ui
                        .selectable_value(&mut self.config.settings.theme_name, t.name.to_string(), t.name)
                        .changed();
                }
            });
        if changed {
            self.mark_dirty();
        }
    }

    fn page_dashboard(&mut self, ui: &mut Ui, remove_c: &std::cell::Cell<Option<usize>>, remove_g: &std::cell::Cell<Option<usize>>) {
        ui.label(egui::RichText::new("Dashboard").size(28.0).strong().color(GUI_TEXT));
        ui.horizontal(|ui| {
            self.theme_combo(ui);
            if ui.add(egui::Button::new(egui::RichText::new("New +").color(Color32::WHITE)).fill(ACCENT)).clicked() {
                let mut c = self.config.defaults.clone();
                c.id = crate::core::container::new_id();
                let n = self.config.containers.len() as f32;
                c.x = 60.0 + (n * 36.0) % 600.0;
                c.y = 60.0 + (n * 44.0) % 500.0;
                if c.name.is_empty() {
                    c.name = "New Container".to_string();
                }
                self.config.containers.push(c);
                self.selected_container = Some(self.config.containers.len() - 1);
                self.selected_gadget = None;
                self.mark_dirty();
            }
        });
        ui.add_space(8.0);
        ui.label(egui::RichText::new("Active Shortcut Containers").size(15.0).color(ACCENT));
        ui.add_space(6.0);
        let icons = &mut self.icons;
        ui.horizontal_wrapped(|ui| {
            for i in 0..self.config.containers.len() {
                let c = self.config.containers[i].clone();
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(262.0, 150.0), Sense::click());
                if resp.clicked() {
                    self.selected_container = Some(i);
                    self.selected_gadget = None;
                }
                let painter = ui.painter().clone();
                painter.rect_filled(rect, CornerRadius::same(10), theme::parse_color(&c.body_color, c.body_alpha().max(0.9)));
                if c.show_title {
                    painter.rect_filled(
                        Rect::from_min_size(rect.left_top(), Vec2::new(262.0, 30.0)),
                        CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 },
                        theme::parse_color(&c.header_color, 0.95),
                    );
                }
                ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink(10.0)), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(truncate_name(&c.name, 22)).strong().color(theme::parse_color(&c.title_color, 1.0)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                remove_c.set(Some(i));
                            }
                            ui.label(egui::RichText::new(c.shortcuts.len().to_string()).small().color(MUTED));
                        });
                    });
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        for item in c.shortcuts.iter().take(6) {
                            ui.vertical(|ui| {
                                ui.set_width(44.0);
                                let _ = draw_item_icon(ui, item, icons, 34.0);
                                ui.label(egui::RichText::new(truncate_name(&item.display_name(), 8)).size(9.0).color(theme::parse_color(&c.labels_color, 1.0)));
                            });
                        }
                        if c.shortcuts.len() > 6 {
                            ui.label(format!("+{}", c.shortcuts.len() - 6));
                        }
                    });
                });
            }
        });
        ui.add_space(14.0);
        ui.label(egui::RichText::new("Active Desktop Widgets").size(15.0).color(ACCENT));
        ui.add_space(6.0);
        for gi in 0..self.config.gadgets.len() {
            let g = self.config.gadgets[gi].clone();
            egui::Frame::new()
                .fill(GUI_CARD)
                .corner_radius(CornerRadius::same(8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("{:?}", g.kind)).strong().color(ACCENT));
                        ui.label(&g.title);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Supprimer").clicked() {
                                remove_g.set(Some(gi));
                            }
                            if ui.small_button("Sélectionner").clicked() {
                                self.selected_gadget = Some(gi);
                                self.selected_container = None;
                            }
                        });
                    });
                });
        }
    }

    fn page_containers(&mut self, ui: &mut Ui, remove_c: &std::cell::Cell<Option<usize>>) {
        ui.label(egui::RichText::new("Containers").size(28.0).strong().color(GUI_TEXT));
        ui.horizontal(|ui| {
            ui.label("Chemin raccourci/dossier:");
            ui.add(egui::TextEdit::singleline(&mut self.new_path).desired_width(320.0).hint_text("C:\\...\\app.exe ou dossier"));
        });
        ui.add_space(8.0);
        for i in 0..self.config.containers.len() {
            let count = self.config.containers[i].shortcuts.len();
            let visible = self.config.containers[i].is_visible;
            egui::Frame::new()
                .fill(GUI_CARD)
                .corner_radius(CornerRadius::same(8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut nm = self.config.containers[i].name.clone();
                        if ui.add(egui::TextEdit::singleline(&mut nm).desired_width(150.0)).changed() {
                            self.config.containers[i].name = nm;
                            self.mark_dirty();
                        }
                        ui.label(format!("{} items", count));
                        if ui.button("Propriétés").clicked() {
                            self.selected_container = Some(i);
                            self.selected_gadget = None;
                        }
                        if ui.button("+ Raccourci").clicked() {
                            let p = self.new_path.trim().to_string();
                            if !p.is_empty() {
                                let path = std::path::Path::new(&p);
                                if path.is_dir() {
                                    for item in read_folder_items(&p) {
                                        self.config.containers[i].shortcuts.push(item);
                                    }
                                } else {
                                    self.config.containers[i].shortcuts.push(Item {
                                        name: path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| p.clone()),
                                        target_path: p.clone(),
                                        ..Default::default()
                                    });
                                }
                                self.mark_dirty();
                            }
                        }
                        if ui.button(if visible { "Masquer" } else { "Montrer" }).clicked() {
                            self.config.containers[i].is_visible = !visible;
                            self.mark_dirty();
                        }
                        if ui.button("Supprimer").clicked() {
                            remove_c.set(Some(i));
                        }
                    });
                });
        }
    }

    fn page_defaults(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new("Defaults").size(28.0).strong().color(GUI_TEXT));
        ui.label("Template utilisé pour les nouveaux containers (bouton New +).");
        ui.add_space(8.0);
        let mut changed = false;
        {
            let d = &mut self.config.defaults;
            changed |= ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(220.0)).changed();
            changed |= hex_field(ui, "Header", &mut d.header_color);
            changed |= hex_field(ui, "Body", &mut d.body_color);
            changed |= hex_field(ui, "Title", &mut d.title_color);
            changed |= hex_field(ui, "Labels", &mut d.labels_color);
            changed |= ui.add(egui::Slider::new(&mut d.opacity, 0.0..=100.0).text("Opacity")).changed();
            changed |= ui.add(egui::Slider::new(&mut d.body_opacity, 0.0..=100.0).text("Body opacity")).changed();
            changed |= ui.add(egui::Slider::new(&mut d.corner_radius, 0.0..=32.0).text("Corner radius")).changed();
            changed |= ui.add(egui::Slider::new(&mut d.shortcut_icon_size, 20.0..=72.0).text("Icon size")).changed();
            changed |= ui.checkbox(&mut d.show_title, "Show title").changed();
            changed |= ui.checkbox(&mut d.rounded_corners, "Rounded corners").changed();
            changed |= ui.checkbox(&mut d.show_border, "Show border").changed();
            changed |= ui.checkbox(&mut d.show_counter, "Show counter").changed();
            changed |= ui.checkbox(&mut d.two_line_shortcuts, "Two-line labels").changed();
            changed |= ui.checkbox(&mut d.show_shortcut_arrow, "Shortcut arrow").changed();
            changed |= ui.checkbox(&mut d.show_resize_handle, "Resize handle").changed();
        }
        if changed {
            self.mark_dirty();
        }
    }

    fn page_desk(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new("Desk Settings").size(28.0).strong().color(GUI_TEXT));
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Thème");
            self.theme_combo(ui);
        });
        changed |= ui
            .add(egui::Slider::new(&mut self.config.settings.global_opacity, 0.0..=100.0).text("Global opacity"))
            .changed();
        changed |= ui.checkbox(&mut self.config.settings.island_enabled, "Dynamic Island").changed();
        changed |= ui.checkbox(&mut self.config.settings.now_playing_bar, "Barre Now Playing (taskbar)").changed();
        ui.horizontal(|ui| {
            ui.label("Ligue football (slug ESPN):");
            changed |= ui
                .add(egui::TextEdit::singleline(&mut self.config.settings.football_league).desired_width(90.0))
                .changed();
        });
        ui.label("Les réglages Island détaillés sont dans la page Dynamic Island.");
        if changed {
            self.mark_dirty();
        }
    }

    fn page_snapshots(&mut self, ui: &mut Ui, remove_s: &std::cell::Cell<Option<usize>>) {
        ui.label(egui::RichText::new("Snapshots").size(28.0).strong().color(GUI_TEXT));
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.snap_name).hint_text("Nom du snapshot"));
            if ui.button("Sauvegarder le layout").clicked() {
                let (y, mo, d, h, mi, s, _) = clock::now_parts();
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
                    remove_s.set(Some(i));
                }
            });
        }
    }

    fn page_themes(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new("Themes Manager").size(28.0).strong().color(GUI_TEXT));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for t in theme::presets() {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(240.0, 118.0), Sense::hover());
                let painter = ui.painter().clone();
                painter.rect_filled(rect, CornerRadius::same(10), theme::parse_color(t.body, 1.0));
                painter.rect_filled(
                    Rect::from_min_size(rect.left_top(), Vec2::new(240.0, 28.0)),
                    CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 },
                    theme::parse_color(t.header, 1.0),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink(10.0)), |ui| {
                    ui.label(egui::RichText::new(t.name).strong().color(theme::parse_color(t.title, 1.0)));
                    ui.label(egui::RichText::new("Palisades").color(theme::parse_color(t.labels, 1.0)));
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if ui.button("Appliquer").clicked() {
                            self.config.settings.theme_name = t.name.to_string();
                            self.mark_dirty();
                        }
                        if ui.button("Tous les containers").clicked() {
                            for c in self.config.containers.iter_mut() {
                                c.header_color = t.header.to_string();
                                c.body_color = t.body.to_string();
                                c.title_color = t.title.to_string();
                                c.labels_color = t.labels.to_string();
                            }
                            self.config.settings.theme_name = t.name.to_string();
                            self.mark_dirty();
                        }
                    });
                });
            }
        });
    }

    fn page_plugins(&mut self, ui: &mut Ui, remove_g: &std::cell::Cell<Option<usize>>) {
        ui.label(egui::RichText::new("Plugins Manager").size(28.0).strong().color(GUI_TEXT));
        let kinds: [(GadgetKind, &str, &str); 6] = [
            (GadgetKind::Clock, "Clock", "Horloge digitale sur le bureau"),
            (GadgetKind::Sysmon, "System Monitor", "CPU / RAM système"),
            (GadgetKind::PostIt, "Post-it", "Note autocollante"),
            (GadgetKind::NowPlaying, "Now Playing", "Média en cours (SMTC) + Discord"),
            (GadgetKind::Radio, "Radio", "Radio Browser, 40k+ stations"),
            (GadgetKind::Football, "Football", "Scores ESPN en direct"),
        ];
        for (kind, name, desc) in kinds {
            let key = format!("{:?}", kind);
            let mut enabled = *self.config.settings.plugins_enabled.get(&key).unwrap_or(&true);
            ui.horizontal(|ui| {
                if ui.checkbox(&mut enabled, "").changed() {
                    self.config.settings.plugins_enabled.insert(key.clone(), enabled);
                    self.mark_dirty();
                }
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(name).strong().color(GUI_TEXT));
                    ui.small(desc);
                });
                let add = ui.add_enabled(enabled, egui::Button::new(format!("+ Widget {}", name)));
                if add.clicked() {
                    let n = self.config.gadgets.len() as f32;
                    let mut g = GadgetInstance::new(kind, name, 120.0 + (n * 30.0) % 700.0, 140.0 + (n * 40.0) % 500.0);
                    match kind {
                        GadgetKind::PostIt => {
                            g.custom = serde_json::json!({ "text": "Note...", "font_size": 16.0 });
                            g.width = 260.0;
                            g.height = 190.0;
                        }
                        GadgetKind::Radio | GadgetKind::Football => {
                            g.width = 380.0;
                            g.height = 300.0;
                        }
                        GadgetKind::Clock => {
                            g.custom = serde_json::json!({ "show_seconds": true, "font_size": 36.0 });
                            g.width = 270.0;
                            g.height = 100.0;
                        }
                        _ => {}
                    }
                    self.config.gadgets.push(g);
                    self.mark_dirty();
                }
            });
        }
        ui.add_space(10.0);
        ui.label("Widgets actifs");
        for gi in 0..self.config.gadgets.len() {
            ui.horizontal(|ui| {
                ui.label(format!("{:?} — {}", self.config.gadgets[gi].kind, self.config.gadgets[gi].title));
                if ui.button("Sélectionner").clicked() {
                    self.selected_gadget = Some(gi);
                    self.selected_container = None;
                }
                if ui.button("Supprimer").clicked() {
                    remove_g.set(Some(gi));
                }
            });
        }
    }

    fn page_island(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new("Dynamic Island").size(28.0).strong().color(GUI_TEXT));
        let mut changed = false;
        changed |= ui.checkbox(&mut self.config.settings.island_enabled, "Activer la Dynamic Island").changed();
        let current = self.config.settings.island_theme.clone();
        egui::ComboBox::from_label("Thème").selected_text(current).show_ui(ui, |ui| {
            for t in theme::island_presets() {
                changed |= ui
                    .selectable_value(&mut self.config.settings.island_theme, t.name.to_string(), t.name)
                    .changed();
            }
        });
        changed |= ui.add(egui::Slider::new(&mut self.config.settings.island_open_delay_ms, 0..=1500).text("Hover open delay (ms)")).changed();
        changed |= ui.add(egui::Slider::new(&mut self.config.settings.island_close_delay_ms, 0..=3000).text("Hover close delay (ms)")).changed();
        changed |= ui.add(egui::Slider::new(&mut self.config.settings.island_expand_duration_ms, 50..=1500).text("Expand duration (ms)")).changed();
        ui.label("Position: haut au centre de l'écran principal (fixe en V1).");
        ui.label("Survol prolongé = expand ; molette = changer de widget ; bouton v = épingler ouvert.");
        if changed {
            self.mark_dirty();
        }
    }

    fn page_app(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new("App Settings").size(28.0).strong().color(GUI_TEXT));
        ui.label("Discord");
        if crate::gadgets::discord::draw(ui, &mut self.config.discord) {
            self.mark_dirty();
        }
        let mut autostart = self.config.settings.autostart;
        if ui.checkbox(&mut autostart, "Démarrer avec Windows (--autostart)").changed() {
            self.config.settings.autostart = autostart;
            let _ = shell::set_autostart(autostart);
            self.mark_dirty();
        }
        ui.label(format!("Version: v{}", env!("CARGO_PKG_VERSION")));
        ui.label(format!("Config: {}", self.path.display()));
        if ui.button("Importer Palisades_config_*.json").clicked() {
            if let Some(p) = import_legacy::find_legacy_config() {
                if let Ok(cfg) = import_legacy::import_file(&p) {
                    self.config = cfg;
                    self.mark_dirty();
                }
            }
        }
        ui.separator();
        ui.label(format!("CPU système: {:.0} %", self.sysmon.cpu_percent));
        ui.label(format!("RAM système: {:.1} / {:.1} Go ({:.0} %)", self.sysmon.mem_used_gb, self.sysmon.mem_total_gb, self.sysmon.mem_percent));
        ui.label(format!("Palisades: {:.1} Mo", self.sysmon.app_mem_mb));
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Reboot").clicked() {
                if let Ok(exe) = std::env::current_exe() {
                    let _ = std::process::Command::new(exe).spawn();
                }
                self.quit_requested = true;
            }
            if ui.button("Quitter Palisades").clicked() {
                self.quit_requested = true;
            }
        });
    }

    fn draw_customization(&mut self, ui: &mut Ui) {
        if let Some(i) = self.selected_container {
            if i >= self.config.containers.len() {
                self.selected_container = None;
                return;
            }
            ui.label(egui::RichText::new("Container Customization").size(16.0).strong().color(ACCENT));
            ui.add_space(8.0);
            let mut changed = false;
            {
                let c = &mut self.config.containers[i];
                changed |= ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(240.0)).changed();
                changed |= hex_field(ui, "Header", &mut c.header_color);
                changed |= hex_field(ui, "Body", &mut c.body_color);
                changed |= hex_field(ui, "Title", &mut c.title_color);
                changed |= hex_field(ui, "Labels", &mut c.labels_color);
                match &mut c.gradient_end_color {
                    Some(s) => {
                        changed |= hex_field(ui, "Gradient end", s);
                        if ui.button("Retirer le dégradé").clicked() {
                            c.gradient_end_color = None;
                            changed = true;
                        }
                    }
                    None => {
                        if ui.button("Activer le dégradé").clicked() {
                            c.gradient_end_color = Some("#FF2A6B8A".to_string());
                            changed = true;
                        }
                    }
                }
                changed |= ui.add(egui::Slider::new(&mut c.opacity, 0.0..=100.0).text("Opacity")).changed();
                changed |= ui.add(egui::Slider::new(&mut c.body_opacity, 0.0..=100.0).text("Body opacity")).changed();
                changed |= ui.add(egui::Slider::new(&mut c.idle_opacity, 0.0..=100.0).text("Idle opacity")).changed();
                changed |= ui.add(egui::Slider::new(&mut c.active_opacity, 0.0..=100.0).text("Active opacity")).changed();
                changed |= ui.add(egui::Slider::new(&mut c.corner_radius, 0.0..=32.0).text("Corner radius")).changed();
                changed |= ui.add(egui::Slider::new(&mut c.shortcut_icon_size, 20.0..=72.0).text("Icon size")).changed();
                changed |= ui.add(egui::Slider::new(&mut c.title_font_size, 0.0..=20.0).text("Title font size")).changed();
                changed |= ui.checkbox(&mut c.show_title, "Show title").changed();
                changed |= ui.checkbox(&mut c.rounded_corners, "Rounded corners").changed();
                changed |= ui.checkbox(&mut c.show_border, "Show border").changed();
                changed |= ui.checkbox(&mut c.show_counter, "Show counter").changed();
                changed |= ui.checkbox(&mut c.two_line_shortcuts, "Two-line labels").changed();
                changed |= ui.checkbox(&mut c.show_shortcut_arrow, "Shortcut arrow").changed();
                changed |= ui.checkbox(&mut c.show_resize_handle, "Resize handle").changed();
                changed |= ui.checkbox(&mut c.show_recycle_bin, "Recycle bin entry").changed();
                changed |= ui.checkbox(&mut c.title_hover_effect, "Title hover highlight").changed();
                changed |= ui.checkbox(&mut c.is_locked, "Locked (déplacement)").changed();
                changed |= ui.checkbox(&mut c.auto_hide, "AutoHide").changed();
                changed |= ui.checkbox(&mut c.is_curtain_mode, "Curtain mode").changed();
                changed |= ui.checkbox(&mut c.is_curtain_pinned, "Curtain épinglé").changed();
                changed |= ui.checkbox(&mut c.is_android_folder, "Android Folder").changed();
                egui::ComboBox::from_label("Curtain direction")
                    .selected_text(c.curtain_direction.clone())
                    .show_ui(ui, |ui| {
                        for d in ["LeftToRight", "RightToLeft", "TopToBottom", "BottomToTop"] {
                            changed |= ui.selectable_value(&mut c.curtain_direction, d.to_string(), d).changed();
                        }
                    });
                egui::ComboBox::from_label("View mode")
                    .selected_text(if c.view_mode.is_empty() { "Icons".to_string() } else { c.view_mode.clone() })
                    .show_ui(ui, |ui| {
                        for v in ["Icons", "Details"] {
                            changed |= ui.selectable_value(&mut c.view_mode, v.to_string(), v).changed();
                        }
                    });
                egui::ComboBox::from_label("Filter type")
                    .selected_text(c.filter_type.clone())
                    .show_ui(ui, |ui| {
                        for f in ["All", "Applications", "Documents", "Folders", "Images", "Music", "Archives", "Links"] {
                            changed |= ui.selectable_value(&mut c.filter_type, f.to_string(), f).changed();
                        }
                    });
                changed |= ui.add(egui::TextEdit::singleline(&mut c.filter_pattern).desired_width(240.0).hint_text("Filter pattern")).changed();
                changed |= ui.add(egui::TextEdit::singleline(&mut c.folder_portal_path).desired_width(240.0).hint_text("Folder portal path")).changed();
                changed |= ui.add(egui::TextEdit::singleline(&mut c.title_font_family).desired_width(240.0).hint_text("Title font family")).changed();
            }
            ui.separator();
            ui.label("Mot de passe (Private Box)");
            if self.config.containers[i].password_hash.is_empty() {
                ui.add(egui::TextEdit::singleline(&mut self.lock_new_pw).password(true).desired_width(200.0).hint_text("Nouveau mot de passe"));
                ui.add(egui::TextEdit::singleline(&mut self.lock_confirm_pw).password(true).desired_width(200.0).hint_text("Confirmer"));
                if ui.button("Définir le mot de passe").clicked() {
                    if !self.lock_new_pw.is_empty() && self.lock_new_pw == self.lock_confirm_pw {
                        let c = &mut self.config.containers[i];
                        c.password_hash = crypto::hash_password(&self.lock_new_pw);
                        c.is_password_locked = true;
                        let json = serde_json::to_string(&c.shortcuts).unwrap_or_default();
                        let pw = self.lock_new_pw.clone();
                        c.encrypted_shortcuts = Some(crypto::encrypt_string(&json, &pw));
                        c.shortcuts.clear();
                        self.lock_new_pw.clear();
                        self.lock_confirm_pw.clear();
                        self.unlocked.remove(&c.id.clone());
                        self.mark_dirty();
                    }
                }
            } else {
                ui.label("Mot de passe actif (les raccourcis sont chiffrés).");
                if ui.button("Retirer le mot de passe").clicked() {
                    let c = &mut self.config.containers[i];
                    c.password_hash.clear();
                    c.is_password_locked = false;
                    c.encrypted_shortcuts = None;
                    self.mark_dirty();
                }
            }
            if changed {
                self.mark_dirty();
            }
            return;
        }
        if let Some(gi) = self.selected_gadget {
            if gi >= self.config.gadgets.len() {
                self.selected_gadget = None;
                return;
            }
            ui.label(egui::RichText::new("Widget Customization").size(16.0).strong().color(ACCENT));
            ui.add_space(8.0);
            let mut changed = false;
            {
                let g = &mut self.config.gadgets[gi];
                changed |= ui.add(egui::TextEdit::singleline(&mut g.title).desired_width(240.0)).changed();
                let mut hide = g.custom.get("hide_header").and_then(|v| v.as_bool()).unwrap_or(false);
                if ui.checkbox(&mut hide, "Hide Header Bar").changed() {
                    custom_set(g, "hide_header", serde_json::json!(hide));
                    changed = true;
                }
                changed |= ui.add(egui::Slider::new(&mut g.opacity, 0.0..=100.0).text("Bg Opacity")).changed();
                let mut bg = custom_str(g, "bg_color");
                if hex_field(ui, "Background", &mut bg) {
                    custom_set(g, "bg_color", serde_json::json!(bg));
                    changed = true;
                }
                let mut bc = custom_str(g, "border_color");
                if hex_field(ui, "Border", &mut bc) {
                    custom_set(g, "border_color", serde_json::json!(bc));
                    changed = true;
                }
                let mut bw = g.custom.get("border_width").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                if ui.add(egui::Slider::new(&mut bw, 0.0..=4.0).text("Border Width")).changed() {
                    custom_set(g, "border_width", serde_json::json!(bw));
                    changed = true;
                }
                let mut rad = g.custom.get("radius").and_then(|v| v.as_f64()).unwrap_or(10.0) as f32;
                if ui.add(egui::Slider::new(&mut rad, 0.0..=32.0).text("Corner Radius")).changed() {
                    custom_set(g, "radius", serde_json::json!(rad));
                    changed = true;
                }
                let mut tc = custom_str(g, "title_color");
                if hex_field(ui, "Title Text", &mut tc) {
                    custom_set(g, "title_color", serde_json::json!(tc));
                    changed = true;
                }
                if g.kind == GadgetKind::Clock {
                    let mut ss = g.custom.get("show_seconds").and_then(|v| v.as_bool()).unwrap_or(true);
                    if ui.checkbox(&mut ss, "Show Seconds").changed() {
                        custom_set(g, "show_seconds", serde_json::json!(ss));
                        changed = true;
                    }
                    let mut tc2 = custom_str(g, "text_color");
                    if hex_field(ui, "Clock Text Color", &mut tc2) {
                        custom_set(g, "text_color", serde_json::json!(tc2));
                        changed = true;
                    }
                    let mut fs = g.custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(36.0) as f32;
                    if ui.add(egui::Slider::new(&mut fs, 14.0..=64.0).text("Font Size")).changed() {
                        custom_set(g, "font_size", serde_json::json!(fs));
                        changed = true;
                    }
                }
                if g.kind == GadgetKind::PostIt {
                    let mut fs = g.custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(16.0) as f32;
                    if ui.add(egui::Slider::new(&mut fs, 10.0..=28.0).text("Font Size")).changed() {
                        custom_set(g, "font_size", serde_json::json!(fs));
                        changed = true;
                    }
                }
            }
            if changed {
                self.mark_dirty();
            }
            return;
        }
        ui.label("Sélectionnez un container ou un widget.");
    }

    pub(super) fn draw_island(&mut self, ui: &mut Ui) {
        let th = theme::island_by_name(&self.config.settings.island_theme);
        let bg = theme::parse_color(th.bg, 0.96);
        let border = theme::parse_color(th.border, 1.0);
        let fg = theme::parse_color(th.fg, 1.0);
        let muted = theme::parse_color(th.muted, 1.0);
        let accent = theme::parse_color(th.accent, 1.0);
        let expanded = self.island.expanded;
        let idx = self.island.current(5);
        let labels = ["Horloge", "Système", "Now Playing", "Radio", "Football"];
        egui::CentralPanel::default()
            .frame(Frame::new().fill(Color32::TRANSPARENT))
            .show(ui, |ui| {
                Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(1.0, border))
                    .corner_radius(CornerRadius::same(if expanded { 18 } else { 28 }))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        if expanded {
                            ui.horizontal(|ui| {
                                for (i, label) in labels.iter().enumerate() {
                                    let sel = i == idx;
                                    let btn = egui::Button::new(egui::RichText::new(*label).color(if sel { accent } else { muted }))
                                        .fill(if sel { Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 45) } else { Color32::TRANSPARENT });
                                    if ui.add(btn).clicked() {
                                        self.island.index = i;
                                    }
                                }
                            });
                            ui.separator();
                            match idx {
                                0 => clock::draw(ui, true, 30.0, accent),
                                1 => self.sysmon.draw(ui),
                                2 => {
                                    let mc = self.media_cmd.clone();
                                    let thumb = self.media_tex.clone();
                                    let mut bar = self.config.settings.now_playing_bar;
                                    let media_clone = self.media.clone();
                                    nowplaying::draw(ui, &media_clone, &mc, thumb.as_ref(), &mut bar);
                                    if bar != self.config.settings.now_playing_bar {
                                        self.config.settings.now_playing_bar = bar;
                                        self.mark_dirty();
                                    }
                                }
                                3 => {
                                    ui.label(egui::RichText::new("Radio").color(fg).strong());
                                    ui.label(egui::RichText::new(&self.radio.now_playing).color(fg));
                                    ui.small(&self.radio.status);
                                }
                                _ => {
                                    ui.label(egui::RichText::new("Football").color(fg).strong());
                                    match self.football.matches.first() {
                                        Some(m) => { ui.label(egui::RichText::new(format!("{} {}-{} {}", m.home, m.home_score, m.away_score, m.away)).color(fg)); }
                                        None => { ui.label(egui::RichText::new(&self.football.status).color(muted)); }
                                    }
                                }
                            }
                            ui.label(egui::RichText::new("Molette: changer de widget • v: épingler").small().color(muted));
                        } else {
                            ui.horizontal(|ui| {
                                if ui.small_button("<").clicked() {
                                    self.island.prev(5);
                                }
                                match idx {
                                    0 => clock::draw(ui, true, 20.0, accent),
                                    1 => { ui.label(egui::RichText::new(format!("CPU {:.0}%  RAM {:.0}%", self.sysmon.cpu_percent, self.sysmon.mem_percent)).color(fg)); }
                                    2 => {
                                        if self.media.is_empty() {
                                            ui.label(egui::RichText::new("Aucun média").color(muted));
                                        } else {
                                            ui.label(egui::RichText::new(format!("{} — {}", self.media.title, self.media.artist)).color(fg));
                                            let mc = self.media_cmd.clone();
                                            let lbl = if self.media.playing { "II" } else { ">" };
                                            if ui.small_button(lbl).clicked() {
                                                let _ = mc.send(nowplaying::MediaCmd::Toggle);
                                            }
                                        }
                                    }
                                    3 => { ui.label(egui::RichText::new(if self.radio.now_playing.is_empty() { self.radio.status.clone() } else { self.radio.now_playing.clone() }).color(fg)); }
                                    _ => match self.football.matches.first() {
                                        Some(m) => { ui.label(egui::RichText::new(format!("{} {}-{} {}", m.home, m.home_score, m.away_score, m.away)).color(fg)); }
                                        None => { ui.label(egui::RichText::new("Football").color(muted)); }
                                    },
                                }
                                if ui.small_button(">").clicked() {
                                    self.island.next(5);
                                }
                                if ui.small_button("v").clicked() {
                                    self.island.expanded = true;
                                    self.island.pinned = true;
                                }
                            });
                        }
                    });
            });
        let scroll = ui.ctx().input(|i| {
            let mut y = 0.0f32;
            for e in &i.events {
                if let egui::Event::MouseWheel { delta, .. } = e {
                    y = delta.y;
                }
            }
            y
        });
        if self.island_last_switch.elapsed() >= Duration::from_millis(250) {
            if scroll > 1.0 {
                self.island.prev(5);
                self.island_last_switch = Instant::now();
            } else if scroll < -1.0 {
                self.island.next(5);
                self.island_last_switch = Instant::now();
            }
        }
        let hovered = ui.ctx().input(|i| i.pointer.hover_pos().is_some());
        let now = Instant::now();
        if hovered {
            self.island_leave_since = None;
            if self.island_hover_since.is_none() {
                self.island_hover_since = Some(now);
            }
            if !self.island.expanded {
                if let Some(since) = self.island_hover_since {
                    if since.elapsed() >= Duration::from_millis(self.config.settings.island_open_delay_ms) {
                        self.island.expanded = true;
                    }
                }
            }
        } else {
            self.island_hover_since = None;
            if self.island.expanded && !self.island.pinned {
                if self.island_leave_since.is_none() {
                    self.island_leave_since = Some(now);
                } else if let Some(ls) = self.island_leave_since {
                    if ls.elapsed() >= Duration::from_millis(self.config.settings.island_close_delay_ms) {
                        self.island.expanded = false;
                    }
                }
            }
        }
        let repaint = if idx == 0 {
            1000
        } else if self.media.playing {
            500
        } else {
            2000
        };
        ui.ctx().request_repaint_after(Duration::from_millis(repaint));
    }

    pub(super) fn draw_nowplaying_bar(&mut self, ui: &mut Ui) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(Color32::TRANSPARENT))
            .show(ui, |ui| {
                Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(16, 20, 24, 242))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(42, 51, 64)))
                    .corner_radius(CornerRadius::same(26))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            match &self.media_tex {
                                Some(t) => {
                                    let img = egui::Image::from_texture(egui::load::SizedTexture::from_handle(t))
                                        .fit_to_exact_size(Vec2::new(34.0, 34.0));
                                    ui.add(img);
                                }
                                None => {
                                    ui.label(egui::RichText::new(self.media.title.chars().next().unwrap_or('?').to_string()).size(18.0).strong().color(Color32::WHITE));
                                }
                            }
                            ui.vertical(|ui| {
                                if self.media.is_empty() {
                                    ui.label(egui::RichText::new("Aucun média").color(Color32::from_rgb(180, 195, 210)));
                                } else {
                                    ui.label(egui::RichText::new(truncate_name(&self.media.title, 30)).strong().color(Color32::WHITE));
                                    ui.label(egui::RichText::new(truncate_name(&self.media.artist, 30)).small().color(Color32::from_rgb(160, 175, 190)));
                                }
                            });
                            if !self.media.is_empty() {
                                let mc = self.media_cmd.clone();
                                if ui.small_button("<<").clicked() {
                                    let _ = mc.send(nowplaying::MediaCmd::Previous);
                                }
                                let lbl = if self.media.playing { "II" } else { ">" };
                                if ui.small_button(lbl).clicked() {
                                    let _ = mc.send(nowplaying::MediaCmd::Toggle);
                                }
                                if ui.small_button(">>").clicked() {
                                    let _ = mc.send(nowplaying::MediaCmd::Next);
                                }
                            }
                            if ui.small_button("X").clicked() {
                                self.config.settings.now_playing_bar = false;
                                self.mark_dirty();
                            }
                        });
                    });
            });
        ui.ctx().request_repaint_after(Duration::from_millis(if self.media.playing { 500 } else { 1000 }));
    }
}