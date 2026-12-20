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
        .map(|s| Snapshot {
            name: s.name.clone(),
            created_at: s.created_at.clone(),
            containers: s.containers.iter().map(|c| map_container(c, &defaults)).collect(),
            gadgets: s.gadgets.iter().map(map_gadget).collect(),
            kind: "Manual".to_string(),
            theme_name: String::new(),
            global_opacity: 0.0,
            screen_w: 1920.0,
            screen_h: 1080.0,
        })
        .collect();
    // Notes legacy -> gadget PostIt unique si présent
    let notes_text: Vec<String> = root
        .notes
        .iter()
        .map(|n| match n {
            Value::String(s) => s.clone(),
            Value::Object(o) => o.get("Text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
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
    g.custom = l.custom_data.clone();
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
}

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