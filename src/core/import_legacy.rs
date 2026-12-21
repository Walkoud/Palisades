use crate::core::config::{AppConfig, DiscordSettings, Settings, Snapshot};
use crate::core::container::{Container, GadgetInstance, GadgetKind, Item};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
struct LegacyRoot {
    app_version: String,
    containers: Vec<LegacyContainer>,
    defaults: Option<Box<LegacyContainer>>,
    notes: Vec<Value>,
    plugins: HashMap<String, bool>,
    gadgets: Vec<LegacyGadget>,
    snapshots: Vec<LegacySnapshot>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
struct LegacyContainer {
    identifier: String,
    name: String,
    x: Option<f32>,
    y: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
    opacity: Option<f32>,
    idle_opacity: Option<f32>,
    active_opacity: Option<f32>,
    auto_hide: bool,
    auto_hide_delay_ms: Option<f32>,
    is_locked: bool,
    show_title: bool,
    filter_pattern: String,
    filter_enabled: bool,
    filter_type: String,
    folder_portal_path: Value,
    header_color: Option<String>,
    body_color: Option<String>,
    title_color: Option<String>,
    labels_color: Option<String>,
    gradient_end_color: Value,
    gradient_angle: Option<f32>,
    header_gradient_enabled: bool,
    body_gradient_enabled: bool,
    corner_radius: Option<f32>,
    body_opacity: Option<f32>,
    is_expanded: bool,
    collapsed_height: Option<f32>,
    sort_order: i32,
    is_visible: bool,
    open_on_double_click: bool,
    title_font_family: String,
    title_font_size: Option<f32>,
    title_alignment: String,
    show_border: bool,
    rounded_corners: bool,
    show_counter: bool,
    shortcut_icon_size: Option<f32>,
    header_icon_size: Option<f32>,
    two_line_shortcuts: bool,
    show_shortcut_arrow: bool,
    show_resize_handle: bool,
    show_recycle_bin: bool,
    container_theme_name: String,
    animation_speed_ms: Option<f32>,
    is_curtain_mode: bool,
    curtain_header_mode: String,
    curtain_open_width: Option<f32>,
    curtain_open_height: Option<f32>,
    curtain_shortcut_icon_size: Option<f32>,
    curtain_direction: String,
    is_curtain_pinned: bool,
    is_android_folder_container: bool,
    android_panel_width: Option<f32>,
    android_panel_height: Option<f32>,
    android_icon_size: Option<f32>,
    android_show_label: bool,
    android_panel_background_color: Option<String>,
    android_panel_corner_radius: Option<f32>,
    resolution_positions: HashMap<String, Value>,
    view_mode: String,
    password_hash: Option<String>,
    is_password_locked: bool,
    encrypted_shortcuts: Option<Value>,
    discord_presence_enabled: bool,
    discord_client_id: String,
    shortcuts: Vec<LegacyShortcut>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
struct LegacyShortcut {
    name: Option<String>,
    target_path: Option<String>,
    arguments: Option<String>,
    working_directory: Option<String>,
    is_url: bool,
    url_target: Option<String>,
    icon_path: Option<String>,
    icon_index: i32,
    shortcut_path: Option<String>,
    svg_content: Option<String>,
    hotkey: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
struct LegacyGadget {
    id: String,
    plugin_id: String,
    gadget_type: String,
    title: String,
    x: Option<f32>,
    y: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
    custom_data: Value,
    hide_header: bool,
    opacity: Option<f32>,
    is_locked: bool,
    dock_to_taskbar: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
struct LegacySnapshot {
    name: String,
    created_at: String,
    #[serde(rename = "Type")]
    kind: String,
    containers: Vec<LegacyContainer>,
    gadgets: Vec<LegacyGadget>,
}

fn pick_f32(a: Option<f32>, b: Option<f32>, d: f32) -> f32 {
    a.or(b).unwrap_or(d)
}
fn pick_str(a: &Option<String>, b: &Option<String>, d: &str) -> String {
    a.clone().or_else(|| b.clone()).unwrap_or_else(|| d.to_string())
}
fn value_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}
fn num(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

/// L'ancien .NET stockait CustomData comme une chaine JSON ; la config Rust
/// attend un objet.
fn normalize_custom_data(v: &Value) -> Value {
    match v {
        Value::String(s) => {
            let t = s.trim();
            if t.starts_with('{') || t.starts_with('[') {
                if let Ok(parsed) = serde_json::from_str::<Value>(t) {
                    return parsed;
                }
            }
            Value::Object(serde_json::Map::new())
        }
        Value::Null => Value::Object(serde_json::Map::new()),
        other => other.clone(),
    }
}

fn apply_legacy_notes(cfg: &mut AppConfig, notes: &[Value]) {
    let notes_text: Vec<String> = notes
        .iter()
        .map(|n| match n {
            Value::String(s) => s.clone(),
            Value::Object(o) => o
                .get("Text")
                .or_else(|| o.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            _ => String::new(),
        })
        .filter(|s| !s.is_empty())
        .collect();
    if !notes_text.is_empty()
        && !cfg.gadgets.iter().any(|g| g.kind == GadgetKind::PostIt)
    {
        let mut g = GadgetInstance::new(GadgetKind::PostIt, "Post-it", 700.0, 300.0);
        g.custom = serde_json::json!({ "text": notes_text.join("\n---\n") });
        g.width = 260.0;
        g.height = 180.0;
        cfg.gadgets.push(g);
    }
}

fn legacy_snapshot(s: &LegacySnapshot, defaults: &LegacyContainer) -> Snapshot {
    Snapshot {
        name: s.name.clone(),
        created_at: s.created_at.clone(),
        containers: s.containers.iter().map(|c| map_container(c, defaults)).collect(),
        gadgets: s.gadgets.iter().map(map_gadget).collect(),
        kind: if s.kind.is_empty() { "Manual".to_string() } else { s.kind.clone() },
        theme_name: String::new(),
        global_opacity: 0.0,
        screen_w: 1920.0,
        screen_h: 1080.0,
    }
}

pub fn import_file(path: &Path) -> Result<AppConfig, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let root: LegacyRoot = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let defaults = root.defaults.unwrap_or_default();
    let mut cfg = AppConfig::default();
    cfg.containers = root
        .containers
        .iter()
        .map(|c| map_container(c, &defaults))
        .collect();
    cfg.gadgets = root.gadgets.iter().map(map_gadget).collect();
    cfg.defaults = map_container(&defaults, &defaults);
    cfg.snapshots = root
        .snapshots
        .iter()
        .map(|s| legacy_snapshot(s, &defaults))
        .collect();
    // Notes legacy -> gadget PostIt unique si présent
    apply_legacy_notes(&mut cfg, &root.notes);
    let discord_client = if !defaults.discord_client_id.is_empty() {
        defaults.discord_client_id.clone()
    } else {
        root.containers
            .iter()
            .find(|c| !c.discord_client_id.is_empty())
            .map(|c| c.discord_client_id.clone())
            .unwrap_or_default()
    };
    if !discord_client.is_empty() {
        cfg.discord = DiscordSettings {
            client_id: discord_client,
            enabled: true,
            ..DiscordSettings::default()
        };
    }
    cfg.settings = Settings::default();
    Ok(cfg)
}

fn map_container(l: &LegacyContainer, d: &LegacyContainer) -> Container {
    let mut c = Container::default();
    if !l.identifier.is_empty() {
        c.id = l.identifier.clone();
    }
    c.name = if l.name.is_empty() { d.name.clone() } else { l.name.clone() };
    c.x = pick_f32(l.x, d.x, 100.0);
    c.y = pick_f32(l.y, d.y, 100.0);
    c.width = pick_f32(l.width, d.width, 420.0);
    c.height = pick_f32(l.height, d.height, 320.0);
    c.opacity = pick_f32(l.opacity, d.opacity, 100.0);
    c.idle_opacity = pick_f32(l.idle_opacity, d.idle_opacity, 0.0);
    c.active_opacity = pick_f32(l.active_opacity, d.active_opacity, 0.0);
    c.auto_hide = l.auto_hide || d.auto_hide;
    c.auto_hide_delay_ms = pick_f32(l.auto_hide_delay_ms, d.auto_hide_delay_ms, 0.0);
    c.is_locked = l.is_locked;
    c.show_title = l.show_title || d.show_title;
    c.filter_pattern = if l.filter_pattern.is_empty() { d.filter_pattern.clone() } else { l.filter_pattern.clone() };
    c.filter_enabled = l.filter_enabled || d.filter_enabled;
    c.filter_type = if l.filter_type.is_empty() { d.filter_type.clone() } else { l.filter_type.clone() };
    c.folder_portal_path = value_str(&l.folder_portal_path);
    c.header_color = pick_str(&l.header_color, &d.header_color, "#FF202020");
    c.body_color = pick_str(&l.body_color, &d.body_color, "#FF181818");
    c.title_color = pick_str(&l.title_color, &d.title_color, "#FFFFFFFF");
    c.labels_color = pick_str(&l.labels_color, &d.labels_color, "#FFFFFFFF");
    let grad = value_str(&l.gradient_end_color);
    c.gradient_end_color = if grad.is_empty() || grad == "null" { None } else { Some(grad) };
    c.gradient_angle = pick_f32(l.gradient_angle, d.gradient_angle, 0.0);
    c.header_gradient_enabled = l.header_gradient_enabled || d.header_gradient_enabled;
    c.body_gradient_enabled = l.body_gradient_enabled || d.body_gradient_enabled;
    c.corner_radius = pick_f32(l.corner_radius, d.corner_radius, 12.0);
    c.body_opacity = pick_f32(l.body_opacity, d.body_opacity, 100.0);
    c.is_expanded = l.is_expanded || d.is_expanded;
    c.collapsed_height = pick_f32(l.collapsed_height, d.collapsed_height, 52.0);
    c.sort_order = l.sort_order;
    c.is_visible = true;
    c.open_on_double_click = l.open_on_double_click || d.open_on_double_click;
    c.title_font_family = l.title_font_family.clone();
    c.title_font_size = pick_f32(l.title_font_size, d.title_font_size, 0.0);
    c.title_alignment = l.title_alignment.clone();
    c.show_border = l.show_border || d.show_border;
    c.rounded_corners = l.rounded_corners || d.rounded_corners;
    c.show_counter = l.show_counter || d.show_counter;
    c.shortcut_icon_size = pick_f32(l.shortcut_icon_size, d.shortcut_icon_size, 36.0);
    c.header_icon_size = pick_f32(l.header_icon_size, d.header_icon_size, 9.0);
    c.two_line_shortcuts = l.two_line_shortcuts || d.two_line_shortcuts;
    c.show_shortcut_arrow = l.show_shortcut_arrow || d.show_shortcut_arrow;
    c.show_resize_handle = l.show_resize_handle || d.show_resize_handle;
    c.show_recycle_bin = l.show_recycle_bin || d.show_recycle_bin;
    c.container_theme_name = l.container_theme_name.clone();
    c.animation_speed_ms = pick_f32(l.animation_speed_ms, d.animation_speed_ms, 400.0);
    c.is_curtain_mode = l.is_curtain_mode;
    c.curtain_header_mode = l.curtain_header_mode.clone();
    c.curtain_open_width = pick_f32(l.curtain_open_width, d.curtain_open_width, 300.0);
    c.curtain_open_height = pick_f32(l.curtain_open_height, d.curtain_open_height, 300.0);
    c.curtain_shortcut_icon_size = pick_f32(l.curtain_shortcut_icon_size, d.curtain_shortcut_icon_size, 50.0);
    c.curtain_direction = if l.curtain_direction.is_empty() { d.curtain_direction.clone() } else { l.curtain_direction.clone() };
    c.is_curtain_pinned = l.is_curtain_pinned;
    c.is_android_folder = l.is_android_folder_container;
    c.android_panel_width = pick_f32(l.android_panel_width, d.android_panel_width, 412.0);
    c.android_panel_height = pick_f32(l.android_panel_height, d.android_panel_height, 480.0);
    c.android_icon_size = pick_f32(l.android_icon_size, d.android_icon_size, 42.0);
    c.android_show_label = l.android_show_label;
    c.android_panel_background_color = pick_str(&l.android_panel_background_color, &d.android_panel_background_color, "#F21E3A5F");
    c.android_panel_corner_radius = pick_f32(l.android_panel_corner_radius, d.android_panel_corner_radius, 28.0);
    c.view_mode = l.view_mode.clone();
    for (k, v) in &l.resolution_positions {
        let pos = match v {
            Value::Object(o) => Some([
                o.get("X").map(num).unwrap_or(0.0),
                o.get("Y").map(num).unwrap_or(0.0),
                o.get("Width").map(num).unwrap_or(0.0),
                o.get("Height").map(num).unwrap_or(0.0),
            ]),
            Value::Array(a) => {
                let mut arr = [0.0f32; 4];
                for (i, x) in a.iter().take(4).enumerate() {
                    arr[i] = num(x);
                }
                Some(arr)
            }
            _ => None,
        };
        if let Some(p) = pos {
            c.resolution_positions.insert(k.clone(), p);
        }
    }
    c.password_hash = l.password_hash.clone().unwrap_or_default();
    c.is_password_locked = l.is_password_locked || !c.password_hash.is_empty();
    c.encrypted_shortcuts = l.encrypted_shortcuts.as_ref().and_then(|v| match v { Value::String(s) => Some(s.clone()), Value::Null => None, other => Some(other.to_string()) }).filter(|s| !s.is_empty());
    c.shortcuts = l.shortcuts.iter().map(map_item).collect();
    c
}

fn map_item(l: &LegacyShortcut) -> Item {
    Item {
        name: l.name.clone().unwrap_or_default(),
        target_path: l.target_path.clone().unwrap_or_default(),
        arguments: l.arguments.clone().unwrap_or_default(),
        working_directory: l.working_directory.clone().unwrap_or_default(),
        is_url: l.is_url,
        url_target: l.url_target.clone().unwrap_or_default(),
        icon_path: l.icon_path.clone().unwrap_or_default(),
        icon_index: l.icon_index,
        shortcut_path: l.shortcut_path.clone().unwrap_or_default(),
        svg_content: l.svg_content.clone(),
        hotkey: l.hotkey.clone().unwrap_or_default(),
    }
}

fn map_gadget(l: &LegacyGadget) -> GadgetInstance {
    let kind = kind_from_str(&l.gadget_type, &l.plugin_id);
    let mut g = GadgetInstance::new(
        kind,
        if l.title.is_empty() { "Gadget" } else { &l.title },
        l.x.unwrap_or(200.0),
        l.y.unwrap_or(200.0),
    );
    if !l.id.is_empty() {
        g.id = l.id.clone();
    }
    g.width = l.width.unwrap_or(240.0);
    g.height = l.height.unwrap_or(90.0);
    g.opacity = l.opacity.unwrap_or(100.0);
    g.locked = l.is_locked;
    g.custom = normalize_custom_data(&l.custom_data);
    g
}

fn kind_from_str(gadget_type: &str, plugin_id: &str) -> GadgetKind {
    let s = format!("{} {}", gadget_type, plugin_id).to_lowercase();
    if s.contains("nowplaying") || s.contains("now playing") {
        GadgetKind::NowPlaying
    } else if s.contains("radio") {
        GadgetKind::Radio
    } else if s.contains("football") || s.contains("soccer") {
        GadgetKind::Football
    } else if s.contains("sysmon") || s.contains("system") {
        GadgetKind::Sysmon
    } else if s.contains("postit") || s.contains("post") || s.contains("note") {
        GadgetKind::PostIt
    } else {
        GadgetKind::Clock
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imports_real_legacy_config() {
        let p = PathBuf::from("C:/Users/volka/Desktop/Palisades/Palisades_config_20260923.json");
        if !p.exists() { return; }
        let cfg = import_file(&p).expect("import legacy doit réussir");
        assert!(!cfg.containers.is_empty());
        println!("containers={} gadgets={}", cfg.containers.len(), cfg.gadgets.len());
    }

    #[test]
    fn imports_legacy_island_and_type_defaults_from_temp_files() {
        let dir = std::env::temp_dir().join(format!(
            "palisades_legacy_island_{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let island = dir.join("dynamic_island.json");
        std::fs::write(
            &island,
            r#"{
                "Enabled": true,
                "ThemeName": "AMOLED",
                "PinnedWidgets": ["Football", "Radio", "ContainerPortal:abc"],
                "Placement": "Custom",
                "CustomLeft": 584.0,
                "CustomTop": 839.0,
                "Width": 308.0,
                "MaxWidth": 445.0,
                "CornerRadius": 16.0,
                "BgOpacity": 1.0,
                "PinToTaskbar": true,
                "SelectedIndex": 1,
                "WidgetHeights": {"Football": 254.0, "Radio": 242.0, "ContainerPortal:abc": 243.0}
            }"#,
        )
        .unwrap();
        let defaults = dir.join("gadget_type_defaults.json");
        let radio = serde_json::json!({
            "Favorites": [{"Uuid": "u1", "Name": "Lofi", "Stream": "http://x", "Favicon": "", "Tags": "chill"}],
            "Volume": 0.5,
            "ShowInNowPlaying": true,
            "ShowOnDiscord": false,
            "AccentColor": "#FACC15",
            "CardOpacity": 0.15,
            "ArtworkSource": "itunes"
        })
        .to_string();
        let football = serde_json::json!({
            "Teams": [{"Id": "465", "Name": "France", "Kind": "team", "LeagueSlug": "fifa.world"}],
            "Leagues": ["fifa.world"],
            "RefreshMinutes": 15,
            "DateFormat": "daynumeric"
        })
        .to_string();
        let np = serde_json::json!({
            "Layout": "Taskbar",
            "ShowCover": true,
            "AccentColor": "#FFFF71CE",
            "DarkMode": false
        })
        .to_string();
        let map = serde_json::json!({"Radio": radio, "Football": football, "NowPlaying": np});
        std::fs::write(&defaults, map.to_string()).unwrap();

        let mut cfg = AppConfig::default_config();
        assert!(import_island_file(&mut cfg.settings, &island));
        assert!(import_type_defaults_file(&mut cfg, &defaults));
        assert_eq!(
            cfg.settings.island_widgets,
            vec!["Football", "Radio", "ContainerPortal:abc"]
        );
        assert_eq!(cfg.settings.island_placement, "Custom");
        assert_eq!(cfg.settings.island_widget_heights.get("Football"), Some(&254.0));
        assert_eq!(cfg.settings.radio_accent_color, "#FACC15");
        assert_eq!(cfg.settings.radio_artwork_source, "itunes");
        assert!((cfg.settings.radio_volume - 0.5).abs() < 0.001);
        assert_eq!(cfg.settings.radio_favorites.len(), 1);
        assert_eq!(cfg.settings.radio_favorites[0].url, "http://x");
        assert_eq!(cfg.settings.nowplaying_layout, "Taskbar");
        assert_eq!(cfg.settings.nowplaying_accent_color, "#FFFF71CE");
        assert!(!cfg.settings.football_favorites.is_empty());
        assert!(cfg.settings.football_favorites.iter().any(|t| t.contains("France")));
        assert_eq!(cfg.settings.football_favorite_leagues, vec!["fifa.world"]);
        assert!(cfg.settings.island_widget_custom.contains_key("radio"));
        assert!(cfg.settings.island_widget_custom.contains_key("football"));
        assert!(cfg.settings.island_widget_custom.contains_key("nowplaying"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn imports_live_legacy_local_data() {
        let dir = std::env::temp_dir().join(format!(
            "palisades_legacy_local_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let container = serde_json::json!({
            "Identifier": "c1",
            "Name": "Medias",
            "X": 12.0,
            "Y": 34.0,
            "Width": 200.0,
            "Height": 300.0,
            "FolderPortalPath": "C:\\Users\\test\\Downloads",
            "Shortcuts": [{"Name": "File", "TargetPath": "C:\\x.txt"}]
        });
        std::fs::write(
            dir.join("containers.json"),
            serde_json::json!([container]).to_string(),
        )
        .unwrap();
        std::fs::write(
            dir.join("container_defaults.json"),
            serde_json::json!({"Name": "New Container", "Width": 500.0}).to_string(),
        )
        .unwrap();
        let gadget = serde_json::json!({
            "Id": "g1",
            "PluginId": "com.palisades.plugin.football",
            "GadgetType": "Football",
            "Title": "Football",
            "X": 50.0,
            "Y": 60.0,
            "CustomData": "{\"Teams\":[{\"Name\":\"France\",\"Kind\":\"team\"}],\"Leagues\":[\"fifa.world\"]}"
        });
        std::fs::write(
            dir.join("plugingadgets.json"),
            serde_json::json!([gadget]).to_string(),
        )
        .unwrap();
        let snap = serde_json::json!({
            "Name": "Auto 1",
            "CreatedAt": "2026-12-13T22:07:01+01:00",
            "Type": "Auto",
            "Containers": [container],
            "Gadgets": [gadget]
        });
        std::fs::write(
            dir.join("snapshots.json"),
            serde_json::json!([snap]).to_string(),
        )
        .unwrap();
        std::fs::write(
            dir.join("notes.json"),
            serde_json::json!([{"Text": "note legacy"}]).to_string(),
        )
        .unwrap();
        std::fs::write(
            dir.join("plugins.json"),
            serde_json::json!({
                "com.palisades.plugin.radio": false,
                "com.palisades.plugin.clock": true
            })
            .to_string(),
        )
        .unwrap();

        let cfg = import_legacy_local_dir(&dir).expect("import local legacy");
        assert_eq!(cfg.containers.len(), 1);
        assert_eq!(cfg.containers[0].name, "Medias");
        assert_eq!(cfg.containers[0].folder_portal_path, "C:\\Users\\test\\Downloads");
        assert_eq!(cfg.containers[0].shortcuts.len(), 1);
        assert_eq!(cfg.gadgets.len(), 2);
        assert_eq!(cfg.gadgets[0].kind, GadgetKind::Football);
        assert!(cfg.gadgets[0].custom.get("Teams").is_some());
        assert_eq!(cfg.snapshots.len(), 1);
        assert_eq!(cfg.snapshots[0].kind, "Auto");
        assert_eq!(cfg.snapshots[0].containers.len(), 1);
        assert!(cfg.gadgets.iter().any(|g| g.kind == GadgetKind::PostIt));
        assert_eq!(cfg.settings.plugins_enabled.get("Radio"), Some(&false));
        assert_eq!(cfg.settings.plugins_enabled.get("Clock"), Some(&true));
        let _ = std::fs::remove_dir_all(&dir);
    }}

pub fn find_legacy_config() -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(p) = exe.parent() {
            dirs.push(p.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd);
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let mut a = PathBuf::from(&profile);
        a.push("Desktop/Palisades");
        dirs.push(a);
        let mut b = PathBuf::from(&profile);
        b.push("Desktop");
        dirs.push(b);
    }
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for dir in dirs {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("Palisades_config_") && name.ends_with(".json") {
                    let path = entry.path();
                    let mtime = entry.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
                    found.push((mtime, path));
                }
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().next().map(|(_, p)| p)
}

pub fn parse_shortcuts_json(text: &str) -> Vec<Item> {
    let Ok(v) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    let Some(arr) = v.as_array() else { return Vec::new() };
    arr.iter().filter_map(|o| {
        let gs = |snake: &str, pascal: &str| -> String {
            match o.get(snake).or_else(|| o.get(pascal)) {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Null) | None => String::new(),
                Some(other) => other.to_string(),
            }
        };
        let gb = |snake: &str, pascal: &str| -> bool {
            o.get(snake).or_else(|| o.get(pascal)).and_then(|x| x.as_bool()).unwrap_or(false)
        };
        let gi = |snake: &str, pascal: &str| -> i32 {
            o.get(snake).or_else(|| o.get(pascal)).and_then(|x| x.as_i64()).unwrap_or(0) as i32
        };
        let svg = gs("svg_content", "SvgContent");
        Some(Item {
            name: gs("name", "Name"),
            target_path: gs("target_path", "TargetPath"),
            arguments: gs("arguments", "Arguments"),
            working_directory: gs("working_directory", "WorkingDirectory"),
            is_url: gb("is_url", "IsUrl"),
            url_target: gs("url_target", "UrlTarget"),
            icon_path: gs("icon_path", "IconPath"),
            icon_index: gi("icon_index", "IconIndex"),
            shortcut_path: gs("shortcut_path", "ShortcutPath"),
            svg_content: if svg.is_empty() { None } else { Some(svg) },
            hotkey: gs("hotkey", "HotKey"),
        })
    }).collect()
}

/// Migration unique des fichiers de l'ancien .NET :
/// `%LOCALAPPDATA%\Palisades\dynamic_island.json` (réglages Dynamic Island,
/// widgets épinglés dont portails de conteneurs/dossiers, hauteurs, placement)
/// et `gadget_type_defaults.json` (réglages Radio / Football / NowPlaying
/// mémorisés par type, utilisés par l'îlot).
pub fn import_legacy_island_config(config: &mut AppConfig) -> bool {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return false;
    };
    let dir = PathBuf::from(local).join("Palisades");
    let island = dir.join("dynamic_island.json");
    let defaults = dir.join("gadget_type_defaults.json");
    let mut changed = false;
    if island.exists() {
        changed |= import_island_file(&mut config.settings, &island);
    }
    if defaults.exists() {
        changed |= import_type_defaults_file(config, &defaults);
    }
    changed
}

/// Importe les donnees vivantes de l'ancien .NET installe
/// (`%LOCALAPPDATA%\Palisades`) quand la config Rust n'existe pas encore :
/// containers, gadgets, snapshots, defaults, notes et etat des plugins.
pub fn import_legacy_local_config() -> Option<AppConfig> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    import_legacy_local_dir(&PathBuf::from(local).join("Palisades"))
}

pub fn import_legacy_local_dir(dir: &Path) -> Option<AppConfig> {
    let containers_text = std::fs::read_to_string(dir.join("containers.json")).ok()?;
    let containers: Vec<LegacyContainer> = serde_json::from_str(&containers_text).ok()?;
    if containers.is_empty() {
        return None;
    }
    let defaults: LegacyContainer = std::fs::read_to_string(dir.join("container_defaults.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let mut cfg = AppConfig::default();
    cfg.containers = containers.iter().map(|c| map_container(c, &defaults)).collect();
    cfg.defaults = map_container(&defaults, &defaults);
    if let Ok(text) = std::fs::read_to_string(dir.join("plugingadgets.json")) {
        if let Ok(gadgets) = serde_json::from_str::<Vec<LegacyGadget>>(&text) {
            cfg.gadgets = gadgets.iter().map(map_gadget).collect();
        }
    }
    if let Ok(text) = std::fs::read_to_string(dir.join("snapshots.json")) {
        if let Ok(snaps) = serde_json::from_str::<Vec<LegacySnapshot>>(&text) {
            cfg.snapshots = snaps.iter().map(|s| legacy_snapshot(s, &defaults)).collect();
        }
    }
    if let Ok(text) = std::fs::read_to_string(dir.join("notes.json")) {
        if let Ok(notes) = serde_json::from_str::<Vec<Value>>(&text) {
            apply_legacy_notes(&mut cfg, &notes);
        }
    }
    if let Ok(text) = std::fs::read_to_string(dir.join("plugins.json")) {
        if let Ok(map) = serde_json::from_str::<HashMap<String, bool>>(&text) {
            for (id, enabled) in map {
                let l = id.to_lowercase();
                let key = if l.ends_with("nowplaying") {
                    Some("NowPlaying")
                } else if l.ends_with("football") {
                    Some("Football")
                } else if l.ends_with("postit") {
                    Some("PostIt")
                } else if l.ends_with("sysmon") {
                    Some("Sysmon")
                } else if l.ends_with("radio") {
                    Some("Radio")
                } else if l.ends_with("clock") {
                    Some("Clock")
                } else {
                    None
                };
                if let Some(k) = key {
                    cfg.settings.plugins_enabled.insert(k.to_string(), enabled);
                }
            }
        }
    }
    Some(cfg)
}

fn import_island_file(settings: &mut Settings, path: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    let mut changed = false;
    let gb = |k: &str| v.get(k).and_then(|x| x.as_bool());
    let gf = |k: &str| v.get(k).and_then(|x| x.as_f64()).map(|x| x as f32);
    let gs = |k: &str| v.get(k).and_then(|x| x.as_str()).map(|s| s.to_string());
    if let Some(b) = gb("Enabled") {
        settings.island_enabled = b;
        changed = true;
    }
    if let Some(s) = gs("ThemeName") {
        if !s.is_empty() {
            settings.island_theme = s;
            changed = true;
        }
    }
    if let Some(arr) = v.get("PinnedWidgets").and_then(|x| x.as_array()) {
        let mut list: Vec<String> = Vec::new();
        for x in arr {
            if let Some(s) = x.as_str() {
                let s = if s.eq_ignore_ascii_case("System") {
                    "SystemMonitor".to_string()
                } else {
                    s.to_string()
                };
                if !s.is_empty() && !list.iter().any(|p| p.eq_ignore_ascii_case(&s)) {
                    list.push(s);
                }
            }
        }
        if !list.is_empty() {
            settings.island_widgets = list;
            changed = true;
        }
    }
    if let Some(b) = gb("ExpandOnHover") {
        settings.island_expand_on_hover = b;
        changed = true;
    }
    if let Some(b) = gb("ExpandUp") {
        settings.island_expand_up = b;
        changed = true;
    }
    if let Some(b) = gb("PinToTaskbar") {
        settings.island_pin_taskbar = b;
        changed = true;
    }
    if let Some(b) = gb("BarHideFullscreen") {
        settings.island_bar_hide_fullscreen = b;
        changed = true;
    }
    if let Some(s) = gs("Placement") {
        const PLACEMENTS: [&str; 7] = [
            "TopCenter",
            "TopLeft",
            "TopRight",
            "BottomCenter",
            "BottomLeft",
            "BottomRight",
            "Custom",
        ];
        if PLACEMENTS.iter().any(|p| p.eq_ignore_ascii_case(&s)) {
            settings.island_placement = PLACEMENTS
                .iter()
                .find(|p| p.eq_ignore_ascii_case(&s))
                .unwrap()
                .to_string();
            changed = true;
        }
    }
    if let Some(x) = gf("CustomLeft") {
        settings.island_custom_left = x.max(0.0);
        changed = true;
    }
    if let Some(x) = gf("CustomTop") {
        settings.island_custom_top = x.max(0.0);
        changed = true;
    }
    if let Some(x) = gf("Width") {
        if x > 0.0 {
            settings.island_width = x;
            changed = true;
        }
    }
    if let Some(x) = gf("MaxWidth") {
        if x > 0.0 {
            settings.island_max_width = x;
            changed = true;
        }
    }
    if let Some(x) = gf("CornerRadius") {
        settings.island_corner_radius = x;
        changed = true;
    }
    if let Some(x) = gf("BgOpacity") {
        settings.island_opacity = (x * 100.0).clamp(20.0, 100.0);
        changed = true;
    }
    if let Some(x) = gf("BarLeft") {
        if x.is_finite() {
            settings.island_bar_left = Some(x);
            changed = true;
        }
    }
    if let Some(x) = gf("BarTop") {
        if x.is_finite() {
            settings.island_bar_top = Some(x);
            changed = true;
        }
    }
    if let Some(x) = gf("HoverOpenDelayMs") {
        settings.island_open_delay_ms = x.max(0.0) as u64;
        changed = true;
    }
    if let Some(x) = gf("HoverCloseDelayMs") {
        settings.island_close_delay_ms = x.max(0.0) as u64;
        changed = true;
    }
    if let Some(x) = gf("ExpandDurationMs") {
        settings.island_expand_duration_ms = x.max(0.0) as u64;
        changed = true;
    }
    if let Some(x) = gf("ExpandFadeMs") {
        settings.island_fade_ms = x.max(0.0) as u64;
        changed = true;
    }
    if let Some(obj) = v.get("WidgetHeights").and_then(|x| x.as_object()) {
        let mut heights: HashMap<String, f32> = HashMap::new();
        for (k, val) in obj {
            if let Some(h) = val.as_f64() {
                heights.insert(k.clone(), (h as f32).clamp(120.0, 700.0));
            }
        }
        if !heights.is_empty() {
            settings.island_widget_heights = heights;
            changed = true;
        }
    }
    if let Some(idx) = v.get("SelectedIndex").and_then(|x| x.as_i64()) {
        let n = settings.island_widgets.len();
        settings.island_selected_index = if n == 0 {
            0
        } else {
            (idx.max(0) as usize).min(n - 1)
        };
        changed = true;
    }
    changed
}

fn import_type_defaults_file(config: &mut AppConfig, path: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    let Some(map) = v.as_object() else {
        return false;
    };
    let mut changed = false;
    for (ty, raw) in map {
        let data = match raw {
            Value::String(s) => s.clone(),
            Value::Null => continue,
            other => other.to_string(),
        };
        let Ok(custom) = serde_json::from_str::<Value>(&data) else {
            continue;
        };
        if !custom.is_object() {
            continue;
        }
        let key = ty.to_lowercase();
        config
            .settings
            .island_widget_custom
            .insert(key.clone(), custom.clone());
        changed = true;
        match key.as_str() {
            "radio" => {
                let s = &custom;
                if let Some(arr) = s.get("Favorites").and_then(|x| x.as_array()) {
                    let mut favs: Vec<crate::gadgets::radio::Station> = Vec::new();
                    for f in arr {
                        let gs = |k: &str| {
                            f.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
                        };
                        let name = gs("Name");
                        let url = gs("Stream");
                        if name.is_empty() && url.is_empty() {
                            continue;
                        }
                        let uuid = gs("Uuid");
                        if !uuid.is_empty() && favs.iter().any(|x| x.uuid == uuid) {
                            continue;
                        }
                        favs.push(crate::gadgets::radio::Station {
                            uuid,
                            name,
                            url,
                            tags: gs("Tags"),
                            favicon: gs("Favicon"),
                            ..Default::default()
                        });
                    }
                    if !favs.is_empty() {
                        config.settings.radio_favorites = favs;
                    }
                }
                if let Some(x) = s.get("Volume").and_then(|x| x.as_f64()) {
                    if x > 0.0 {
                        config.settings.radio_volume = (x as f32).clamp(0.0, 1.0);
                    }
                }
                if let Some(b) = s.get("ShowInNowPlaying").and_then(|x| x.as_bool()) {
                    config.settings.radio_show_in_nowplaying = b;
                }
                if let Some(b) = s.get("ShowOnDiscord").and_then(|x| x.as_bool()) {
                    config.settings.radio_show_on_discord = b;
                }
                if let Some(c) = s.get("AccentColor").and_then(|x| x.as_str()) {
                    if !c.trim().is_empty() {
                        config.settings.radio_accent_color = c.to_string();
                    }
                }
                if let Some(a) = s.get("ArtworkSource").and_then(|x| x.as_str()) {
                    config.settings.radio_artwork_source = if a.eq_ignore_ascii_case("itunes") {
                        "itunes".to_string()
                    } else {
                        "favicon".to_string()
                    };
                }
                // Le gadget Radio du bureau lit card_opacity dans son CustomData.
                for g in &mut config.gadgets {
                    if g.kind == GadgetKind::Radio {
                        if !g.custom.is_object() {
                            g.custom = serde_json::json!({});
                        }
                        if let (Some(o), Some(v)) = (
                            g.custom.as_object_mut(),
                            s.get("CardOpacity").and_then(|x| x.as_f64()),
                        ) {
                            o.entry("card_opacity".to_string())
                                .or_insert(serde_json::json!(v));
                        }
                    }
                }
            }
            "nowplaying" => {
                let s = &custom;
                if let Some(l) = s.get("Layout").and_then(|x| x.as_str()) {
                    let l = match l.to_lowercase().as_str() {
                        "compact" => "Compact",
                        "fluent" => "Fluent",
                        "taskbar" => "Taskbar",
                        "taskbarslim" => "TaskbarSlim",
                        _ => "Classic",
                    };
                    config.settings.nowplaying_layout = l.to_string();
                }
                if let Some(b) = s.get("ShowSeekBar").and_then(|x| x.as_bool()) {
                    config.settings.nowplaying_show_seek_bar = b;
                }
                if let Some(b) = s.get("ShowControls").and_then(|x| x.as_bool()) {
                    config.settings.nowplaying_show_controls = b;
                }
                if let Some(b) = s.get("ShowAppLabel").and_then(|x| x.as_bool()) {
                    config.settings.nowplaying_show_app_label = b;
                }
                if let Some(b) = s.get("ShowCover").and_then(|x| x.as_bool()) {
                    config.settings.nowplaying_show_cover = b;
                }
                if let Some(b) = s.get("DarkMode").and_then(|x| x.as_bool()) {
                    config.settings.nowplaying_dark_mode = b;
                }
                if let Some(c) = s.get("AccentColor").and_then(|x| x.as_str()) {
                    if !c.trim().is_empty() {
                        config.settings.nowplaying_accent_color = c.to_string();
                    }
                }
                if let Some(c) = s.get("ButtonsColor").and_then(|x| x.as_str()) {
                    if !c.trim().is_empty() {
                        config.settings.nowplaying_buttons_color = c.to_string();
                    }
                }
                if let Some(c) = s.get("TextColor").and_then(|x| x.as_str()) {
                    if !c.trim().is_empty() {
                        config.settings.nowplaying_text_color = c.to_string();
                    }
                }
                if let Some(src) = s.get("ForcedSourceAppId").and_then(|x| x.as_str()) {
                    if !src.trim().is_empty() {
                        config.settings.nowplaying_pinned_source = src.to_string();
                    }
                }
            }
            "football" => {
                let (teams, _) =
                    crate::gadgets::football::teams_from_custom(&custom);
                if !teams.is_empty() {
                    config.settings.football_favorites = teams;
                }
                if let Some(arr) = custom
                    .get("Leagues")
                    .or_else(|| custom.get("leagues"))
                    .and_then(|x| x.as_array())
                {
                    let mut leagues: Vec<String> = Vec::new();
                    for x in arr {
                        if let Some(s) = x.as_str() {
                            let s = s.trim().to_lowercase();
                            if !s.is_empty() && !leagues.contains(&s) {
                                leagues.push(s);
                            }
                        }
                    }
                    if !leagues.is_empty() {
                        config.settings.football_favorite_leagues = leagues;
                    }
                }
            }
            _ => {}
        }
    }
    changed
}