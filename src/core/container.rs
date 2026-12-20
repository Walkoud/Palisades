use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub fn new_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{:x}-{}", nanos, std::process::id())
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Item {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub target_path: String,
    #[serde(default)]
    pub arguments: String,
    #[serde(default)]
    pub working_directory: String,
    #[serde(default)]
    pub is_url: bool,
    #[serde(default)]
    pub url_target: String,
    #[serde(default)]
    pub icon_path: String,
    #[serde(default)]
    pub icon_index: i32,
    #[serde(default)]
    pub shortcut_path: String,
    #[serde(default)]
    pub svg_content: Option<String>,
    #[serde(default)]
    pub hotkey: String,
}

impl Item {
    pub fn display_name(&self) -> String {
        if !self.name.is_empty() {
            self.name.clone()
        } else if self.is_url {
            self.url_target.clone()
        } else {
            self.target_path.clone()
        }
    }
    pub fn launch_path(&self) -> String {
        if self.is_url {
            self.url_target.clone()
        } else if !self.shortcut_path.is_empty() {
            self.shortcut_path.clone()
        } else {
            self.target_path.clone()
        }
    }
    pub fn icon_source(&self) -> String {
        if !self.icon_path.is_empty() {
            self.icon_path.clone()
        } else {
            self.launch_path()
        }
    }
    pub fn category(&self) -> &'static str {
        if self.is_url {
            return "Links";
        }
        let p = self.launch_path().to_lowercase();
        let ext = p.rsplit('.').next().unwrap_or("");
        match ext {
            "exe" | "msi" | "bat" | "cmd" | "com" | "scr" | "lnk" | "url" | "ps1" | "appref-ms" | "vbs" | "js" | "wsf" | "jar" | "pyw" => "Applications",
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "svg" | "tiff" | "tif" | "raw" | "psd" | "ai" | "eps" | "heic" | "avif" => "Images",
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "mpg" | "mpeg" | "3gp" | "ogv" | "mts" => "Videos",
            "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "wma" | "opus" | "alac" | "aiff" | "mid" | "midi" => "Music",
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "zst" | "iso" | "cab" | "tgz" => "Archives",
            "doc" | "docx" | "pdf" | "txt" | "md" | "rtf" | "odt" | "xls" | "xlsx" | "csv" | "ppt" | "pptx" | "epub" => "Documents",
            _ => {
                if std::path::Path::new(&p).is_dir() {
                    "Folders"
                } else {
                    "Other"
                }
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Container {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default = "d100")]
    pub x: f32,
    #[serde(default = "d100")]
    pub y: f32,
    #[serde(default = "d420")]
    pub width: f32,
    #[serde(default = "d320")]
    pub height: f32,
    #[serde(default)]
    pub resolution_positions: HashMap<String, [f32; 4]>,
    #[serde(default = "d100")]
    pub opacity: f32,
    #[serde(default)]
    pub idle_opacity: f32,
    #[serde(default)]
    pub active_opacity: f32,
    #[serde(default)]
    pub auto_hide: bool,
    #[serde(default)]
    pub auto_hide_delay_ms: f32,
    #[serde(default)]
    pub is_locked: bool,
    #[serde(default = "dtrue")]
    pub show_title: bool,
    #[serde(default)]
    pub filter_pattern: String,
    #[serde(default)]
    pub filter_enabled: bool,
    #[serde(default = "dall")]
    pub filter_type: String,
    #[serde(default)]
    pub folder_portal_path: String,
    #[serde(default = "d_header")]
    pub header_color: String,
    #[serde(default = "d_body")]
    pub body_color: String,
    #[serde(default = "d_white")]
    pub title_color: String,
    #[serde(default = "d_white")]
    pub labels_color: String,
    #[serde(default)]
    pub gradient_end_color: Option<String>,
    #[serde(default)]
    pub gradient_angle: f32,
    #[serde(default = "dtrue")]
    pub header_gradient_enabled: bool,
    #[serde(default = "dtrue")]
    pub body_gradient_enabled: bool,
    #[serde(default = "d12")]
    pub corner_radius: f32,
    #[serde(default = "d100")]
    pub body_opacity: f32,
    #[serde(default = "dtrue")]
    pub is_expanded: bool,
    #[serde(default = "d52")]
    pub collapsed_height: f32,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "dtrue")]
    pub is_visible: bool,
    #[serde(default = "dtrue")]
    pub open_on_double_click: bool,
    #[serde(default)]
    pub show_border: bool,
    #[serde(default = "d_border")]
    pub border_color: String,
    #[serde(default)]
    pub rounded_corners: bool,
    #[serde(default)]
    pub show_counter: bool,
    #[serde(default = "d36")]
    pub shortcut_icon_size: f32,
    #[serde(default = "d9")]
    pub header_icon_size: f32,
    #[serde(default)]
    pub two_line_shortcuts: bool,
    /// Nombre max de lignes des noms de raccourcis dans les conteneurs
    /// classiques (0 = auto depuis two_line_shortcuts, sinon 1..3).
    #[serde(default)]
    pub shortcut_lines: u32,
    #[serde(default)]
    pub show_shortcut_arrow: bool,
    #[serde(default = "dtrue")]
    pub show_resize_handle: bool,
    /// Header controls visibility (hamburger / search / collapse chevron).
    #[serde(default = "dtrue")]
    pub show_hamburger: bool,
    #[serde(default = "dtrue")]
    pub show_search: bool,
    #[serde(default = "dtrue")]
    pub show_collapse_button: bool,
    #[serde(default = "dtrue")]
    pub show_recycle_bin: bool,
    #[serde(default)]
    pub view_mode: String,
    #[serde(default)]
    pub container_theme_name: String,
    /// Matériau du conteneur : "" = matériau global, sinon Solid/Acrylic/Liquid Glass.
    #[serde(default)]
    pub material: String,
    #[serde(default = "d400")]
    pub animation_speed_ms: f32,
    #[serde(default)]
    pub is_curtain_mode: bool,
    #[serde(default)]
    pub curtain_header_mode: String,
    #[serde(default = "d300")]
    pub curtain_open_width: f32,
    #[serde(default = "d300")]
    pub curtain_open_height: f32,
    #[serde(default = "d50")]
    pub curtain_shortcut_icon_size: f32,
    #[serde(default = "d_ltr")]
    pub curtain_direction: String,
    #[serde(default)]
    pub is_curtain_pinned: bool,
    #[serde(default)]
    pub is_android_folder: bool,
    #[serde(default = "d_android_w")]
    pub android_panel_width: f32,
    #[serde(default = "d_android_h")]
    pub android_panel_height: f32,
    #[serde(default = "d42")]
    pub android_icon_size: f32,
    #[serde(default = "dtrue")]
    pub is_auto_sort_enabled: bool,
    #[serde(default)]
    pub auto_sort_target_identifier: String,
    #[serde(default)]
    pub auto_sort_categories: Vec<String>,
    #[serde(default = "dtrue")]
    pub android_show_label: bool,
    #[serde(default)]
    pub android_open_at_click: bool,
    #[serde(default)]
    pub android_icon_gap: f32,
    #[serde(default = "dtrue")]
    pub android_show_header: bool,
    #[serde(default = "d16")]
    pub android_header_font_size: f32,
    #[serde(default)]
    pub android_label_gap: f32,
    #[serde(default)]
    pub android_panel_gradient_enabled: bool,
    #[serde(default)]
    pub android_panel_gradient_angle: f32,
    #[serde(default)]
    pub android_tile_show_border: bool,
    #[serde(default = "d16")]
    pub android_tile_corner_radius: f32,
    #[serde(default = "d250")]
    pub android_animation_duration_ms: f32,
    #[serde(default = "d_bgstyle")]
    pub android_backdrop_style: String,
    #[serde(default = "d_backdrop_color")]
    pub android_backdrop_color: String,
    #[serde(default = "d_dim")]
    pub android_backdrop_dim: f32,
    #[serde(default = "d_android_bg")]
    pub android_panel_background_color: String,
    #[serde(default = "d28")]
    pub android_panel_corner_radius: f32,
    #[serde(default = "d100")]
    pub android_closed_opacity: f32,
    #[serde(default = "d100")]
    pub android_open_opacity: f32,
    #[serde(default)]
    pub android_panel_gradient_end_color: Option<String>,
    #[serde(default = "d95")]
    pub android_panel_background_opacity: f32,
    #[serde(default)]
    pub android_panel_show_border: bool,
    #[serde(default = "dtrue")]
    pub android_title_two_line: bool,
    /// Nombre max de lignes des noms de raccourcis dans le panneau Android
    /// (0 = auto depuis two_line_shortcuts).
    #[serde(default)]
    pub android_shortcut_lines: u32,
    #[serde(default = "d_android_anim")]
    pub android_open_animation: String,
    #[serde(default = "d_panel_mode")]
    pub android_backdrop_mode: String,
    #[serde(default)]
    pub title_font_family: String,
    #[serde(default)]
    pub title_font_size: f32,
    #[serde(default)]
    pub title_alignment: String,
    #[serde(default)]
    pub use_shell_context_menu: bool,
    #[serde(default)]
    pub only_shell_context_menu: bool,
    #[serde(default)]
    pub is_svg_button_container: bool,
    #[serde(default)]
    pub is_password_locked: bool,
    #[serde(default)]
    pub password_hash: String,
    #[serde(default)]
    pub encrypted_shortcuts: Option<String>,
    #[serde(default = "dtrue")]
    pub title_hover_effect: bool,
    #[serde(default)]
    pub shortcuts: Vec<Item>,
}

fn d100() -> f32 { 100.0 }
fn d420() -> f32 { 420.0 }
fn d320() -> f32 { 320.0 }
fn dtrue() -> bool { true }
fn dall() -> String { "All".to_string() }
fn d_header() -> String { "#FF202020".to_string() }
fn d_body() -> String { "#FF181818".to_string() }
fn d_white() -> String { "#FFFFFFFF".to_string() }
fn d_border() -> String { "#25FFFFFF".to_string() }
fn d12() -> f32 { 12.0 }
fn d52() -> f32 { 52.0 }
fn d36() -> f32 { 36.0 }
fn d9() -> f32 { 9.0 }
fn d400() -> f32 { 400.0 }
fn d300() -> f32 { 300.0 }
fn d50() -> f32 { 50.0 }
fn d_ltr() -> String { "LeftToRight".to_string() }
fn d_android_w() -> f32 { 412.0 }
fn d_android_h() -> f32 { 480.0 }
fn d42() -> f32 { 42.0 }
fn d_android_bg() -> String { "#F21E3A5F".to_string() }
fn d28() -> f32 { 28.0 }
fn d95() -> f32 { 95.0 }
fn d_android_anim() -> String { "Scale".to_string() }
fn d_panel_mode() -> String { "Panel".to_string() }
fn d16() -> f32 { 16.0 }
fn d250() -> f32 { 250.0 }
fn d_bgstyle() -> String { "Color".to_string() }
fn d_backdrop_color() -> String { "#CC000000".to_string() }
fn d_dim() -> f32 { 0.55 }

impl Default for Container {
    fn default() -> Self {
        Container {
            id: new_id(),
            name: "New Container".to_string(),
            x: 100.0, y: 100.0, width: 420.0, height: 320.0,
            resolution_positions: HashMap::new(),
            opacity: 100.0, idle_opacity: 0.0, active_opacity: 0.0,
            auto_hide: false, auto_hide_delay_ms: 0.0, is_locked: false,
            show_title: true, filter_pattern: String::new(), filter_enabled: false,
            filter_type: "All".to_string(), folder_portal_path: String::new(),
            header_color: d_header(), body_color: d_body(), title_color: d_white(),
            labels_color: d_white(), gradient_end_color: None, gradient_angle: 0.0,
            header_gradient_enabled: true, body_gradient_enabled: true,
            corner_radius: 12.0, body_opacity: 100.0, is_expanded: true,
            collapsed_height: 52.0, sort_order: 0, is_visible: true,
            open_on_double_click: true, show_border: false, border_color: d_border(), rounded_corners: true,
            show_counter: false, shortcut_icon_size: 36.0, header_icon_size: 9.0,
            two_line_shortcuts: false, shortcut_lines: 0, show_shortcut_arrow: true,
            show_resize_handle: true, show_hamburger: true, show_search: true,
            show_collapse_button: true, show_recycle_bin: true,
            view_mode: "Icons".to_string(), container_theme_name: String::new(), material: String::new(),
            animation_speed_ms: 400.0, is_curtain_mode: false,
            curtain_header_mode: String::new(), curtain_open_width: 300.0,
            curtain_open_height: 300.0, curtain_shortcut_icon_size: 50.0,
            curtain_direction: d_ltr(), is_curtain_pinned: false,
            is_auto_sort_enabled: true, auto_sort_target_identifier: String::new(),
            auto_sort_categories: Vec::new(),
            is_android_folder: false, android_panel_width: 412.0,
            android_panel_height: 480.0, android_icon_size: 42.0,
            android_show_label: true,
            android_open_at_click: true, android_icon_gap: 8.0, android_show_header: true,
            android_header_font_size: 18.0, android_label_gap: 4.0,
            android_panel_gradient_enabled: false, android_panel_gradient_angle: 0.0,
            android_tile_show_border: false, android_tile_corner_radius: 12.0,
            android_animation_duration_ms: 320.0, android_backdrop_style: "Color".to_string(),
            android_backdrop_color: "#CC000000".to_string(), android_backdrop_dim: 0.70,
            android_panel_background_color: d_android_bg(),
            android_panel_corner_radius: 28.0,
            android_closed_opacity: 100.0,
            android_open_opacity: 100.0,
            android_panel_gradient_end_color: None,
            android_panel_background_opacity: 95.0,
            android_panel_show_border: false,
            android_title_two_line: true,
            android_shortcut_lines: 0,
            android_open_animation: d_android_anim(),
            android_backdrop_mode: d_panel_mode(),
            title_font_family: String::new(),
            title_font_size: 0.0, title_alignment: String::new(),
            use_shell_context_menu: false,
            only_shell_context_menu: false,
            is_svg_button_container: false,
            is_password_locked: false, password_hash: String::new(),
            encrypted_shortcuts: None, title_hover_effect: true,
            shortcuts: Vec::new(),
        }
    }
}

impl Container {
    /// Lignes max des raccourcis Android : 1..=3, 0 = auto (2 si two_line sinon 1).
    pub fn android_shortcut_max_lines(&self) -> usize {
        if self.android_shortcut_lines > 0 {
            self.android_shortcut_lines.clamp(1, 3) as usize
        } else if self.two_line_shortcuts {
            2
        } else {
            1
        }
    }
    /// Lignes max des raccourcis des conteneurs classiques : 1..=3,
    /// 0 = auto (2 si two_line sinon 1).
    pub fn shortcut_max_lines(&self) -> usize {
        if self.shortcut_lines > 0 {
            self.shortcut_lines.clamp(1, 3) as usize
        } else if self.two_line_shortcuts {
            2
        } else {
            1
        }
    }
    /// Lignes max du titre Android : 2 si two_line sinon 1 (comme le .NET).
    pub fn android_title_max_lines(&self) -> usize {
        if self.android_title_two_line {
            2
        } else {
            1
        }
    }
}

/// Bascule les positions des containers d'une signature écran vers une autre.
/// Équivalent de ContainerManager.SavePositionsForScreen + RestorePositionsForScreen
/// du .NET : la position courante est mémorisée sous l'ancienne signature, puis
/// restaurée depuis la nouvelle si un profil existe (sinon la position reste telle quelle).
pub fn switch_screen_profile(containers: &mut [Container], old_sig: &str, new_sig: &str) {
    if old_sig == new_sig {
        return;
    }
    for c in containers.iter_mut() {
        if !old_sig.is_empty() {
            c.resolution_positions
                .insert(old_sig.to_string(), [c.x, c.y, c.width, c.height]);
        }
        if let Some(p) = c.resolution_positions.get(new_sig).copied() {
            c.x = p[0];
            c.y = p[1];
            c.width = p[2];
            c.height = p[3];
        }
    }
}

impl Container {
    pub fn filtered_items(&self) -> Vec<&Item> {
        self.shortcuts
            .iter()
            .filter(|it| {
                if self.filter_enabled && !self.filter_pattern.is_empty() {
                    let p = self.filter_pattern.to_lowercase();
                    if !it.display_name().to_lowercase().contains(&p)
                        && !it.launch_path().to_lowercase().contains(&p)
                    {
                        return false;
                    }
                }
                if !self.filter_type.is_empty() && self.filter_type != "All" {
                    if it.category() != self.filter_type {
                        return false;
                    }
                }
                true
            })
            .collect()
    }
    pub fn body_alpha(&self) -> f32 {
        (self.body_opacity.clamp(0.0, 100.0) / 100.0) * (self.opacity.clamp(0.0, 100.0) / 100.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GadgetKind {
    Clock,
    Sysmon,
    PostIt,
    NowPlaying,
    Radio,
    Football,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GadgetInstance {
    pub id: String,
    pub kind: GadgetKind,
    #[serde(default)]
    pub title: String,
    #[serde(default = "d100")]
    pub x: f32,
    #[serde(default = "d100")]
    pub y: f32,
    #[serde(default = "d420")]
    pub width: f32,
    #[serde(default = "d320")]
    pub height: f32,
    #[serde(default)]
    pub custom: serde_json::Value,
    #[serde(default = "d100")]
    pub opacity: f32,
    #[serde(default)]
    pub locked: bool,
}

impl GadgetInstance {
    pub fn new(kind: GadgetKind, title: &str, x: f32, y: f32) -> Self {
        GadgetInstance {
            id: new_id(), kind, title: title.to_string(), x, y,
            width: 240.0, height: 90.0, custom: serde_json::Value::Null,
            opacity: 100.0, locked: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_screen_profile_saves_and_restores() {
        let mut a = Container::default();
        a.x = 200.0; a.y = 150.0; a.width = 400.0; a.height = 300.0;
        a.resolution_positions
            .insert("1920x1080+0+0".into(), [50.0, 60.0, 320.0, 280.0]);
        let mut b = Container::default();
        b.x = 10.0; b.y = 20.0;
        let mut list = vec![a, b];

        // 2560x1440 -> 1920x1080 : a restauré, b inchangé, ancienne position sauvée
        switch_screen_profile(&mut list, "2560x1440+0+0", "1920x1080+0+0");
        assert_eq!([list[0].x, list[0].y, list[0].width, list[0].height], [50.0, 60.0, 320.0, 280.0]);
        assert_eq!([list[1].x, list[1].y], [10.0, 20.0]);
        assert_eq!(list[0].resolution_positions["2560x1440+0+0"], [200.0, 150.0, 400.0, 300.0]);
        assert_eq!(list[1].resolution_positions["2560x1440+0+0"], [10.0, 20.0, 420.0, 320.0]);

        // retour à 2560x1440 : positions d'origine restaurées
        list[0].x = 51.0; // déplacement pendant la session 1080p
        switch_screen_profile(&mut list, "1920x1080+0+0", "2560x1440+0+0");
        assert_eq!([list[0].x, list[0].y, list[0].width, list[0].height], [200.0, 150.0, 400.0, 300.0]);
        assert_eq!(list[0].resolution_positions["1920x1080+0+0"], [51.0, 60.0, 320.0, 280.0]);
    }

    #[test]
    fn switch_screen_profile_noop_on_same_signature() {
        let mut a = Container::default();
        a.x = 77.0;
        a.resolution_positions.insert("2560x1440+0+0".into(), [1.0, 2.0, 3.0, 4.0]);
        let mut list = vec![a];
        switch_screen_profile(&mut list, "2560x1440+0+0", "2560x1440+0+0");
        assert_eq!(list[0].x, 77.0);
        assert_eq!(list[0].resolution_positions["2560x1440+0+0"], [1.0, 2.0, 3.0, 4.0]);
    }
}