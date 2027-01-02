#[derive(Clone, Debug)]
pub struct Theme {
    pub name: &'static str,
    pub header: &'static str,
    pub body: &'static str,
    pub title: &'static str,
    pub labels: &'static str,
    pub border: &'static str,
}

pub fn presets() -> Vec<Theme> {
    vec![
        Theme { name: "Dark", header: "#C8000000", body: "#78000000", title: "#FFFFFFFF", labels: "#FFFFFFFF", border: "#25FFFFFF" },
        Theme { name: "Light", header: "#C8FFFFFF", body: "#B0FFFFFF", title: "#FF000000", labels: "#FF000000", border: "#25000000" },
        Theme { name: "Frost", header: "#C81E3A5F", body: "#781E3A5F", title: "#FFFFFFFF", labels: "#FFCCCCCC", border: "#25FFFFFF" },
        Theme { name: "Glass", header: "#40FFFFFF", body: "#20FFFFFF", title: "#FFFFFFFF", labels: "#FFCCCCCC", border: "#45FFFFFF" },
        Theme { name: "Midnight", header: "#C8151525", body: "#78151525", title: "#FFFFFFFF", labels: "#FFAAAACC", border: "#25FFFFFF" },
        Theme { name: "Amber", header: "#C85F3A1E", body: "#783A1E0A", title: "#FFFFFFFF", labels: "#FFDDCCAA", border: "#25FFFFFF" },
        Theme { name: "Forest", header: "#C81E4A3A", body: "#781E4A3A", title: "#FFFFFFFF", labels: "#FFAACCAA", border: "#25FFFFFF" },
        Theme { name: "Plum", header: "#C83A1E5F", body: "#783A1E5F", title: "#FFFFFFFF", labels: "#FFCCAADD", border: "#25FFFFFF" },

    ]
}

pub fn by_name(name: &str) -> Theme {
    presets()
        .into_iter()
        .find(|t| t.name == name)
        .unwrap_or_else(|| presets().into_iter().next().unwrap())
}

/// Theme de couleur des raccourcis (libelle, teinte d'icone, accent de
/// selection). `key` vide = couleurs par defaut du conteneur ("off" pour un
/// conteneur = desactive le theme global, "custom" = couleur personnalisee).
#[derive(Clone, Copy, Debug)]
pub struct ShortcutTheme {
    pub key: &'static str,
    pub name: &'static str,
    pub color: &'static str,
}

pub const CUSTOM_SHORTCUT_COLOR: &str = "#C084FC";

pub fn shortcut_themes() -> Vec<ShortcutTheme> {
    vec![
        ShortcutTheme { key: "", name: "Default", color: "" },
        ShortcutTheme { key: "violet", name: "Violet", color: "#C084FC" },
        ShortcutTheme { key: "blue", name: "Blue", color: "#60A5FA" },
        ShortcutTheme { key: "cyan", name: "Cyan", color: "#67E8F9" },
        ShortcutTheme { key: "green", name: "Green", color: "#4ADE80" },
        ShortcutTheme { key: "amber", name: "Amber", color: "#FBBF24" },
        ShortcutTheme { key: "pink", name: "Pink", color: "#F472B6" },
        ShortcutTheme { key: "red", name: "Red", color: "#F87171" },
        ShortcutTheme { key: "mono", name: "Monochrome", color: "#E5E7EB" },
        ShortcutTheme { key: "custom", name: "Custom", color: CUSTOM_SHORTCUT_COLOR },
    ]
}

/// Couleur de base (sans ajustements) du theme de raccourci.
pub fn shortcut_base_color(key: &str, custom_color: &str) -> Option<egui::Color32> {
    let k = key.trim().to_ascii_lowercase();
    if k.is_empty() || k == "off" {
        return None;
    }
    if k == "custom" || k.starts_with('#') {
        let hex = if k == "custom" {
            if custom_color.trim().is_empty() {
                CUSTOM_SHORTCUT_COLOR
            } else {
                custom_color.trim()
            }
        } else {
            key.trim()
        };
        return Some(parse_color(hex, 1.0));
    }
    shortcut_themes()
        .into_iter()
        .find(|t| t.key == k && !t.key.is_empty())
        .map(|t| parse_color(t.color, 1.0))
}

/// Conversion RGB (0..255) vers HSV (h 0..360, s 0..1, v 0..1).
pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (rf, gf, bf) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    let h = if d <= 1e-6 {
        0.0
    } else if max == rf {
        60.0 * (((gf - bf) / d) % 6.0)
    } else if max == gf {
        60.0 * ((bf - rf) / d + 2.0)
    } else {
        60.0 * ((rf - gf) / d + 4.0)
    };
    let h = if h < 0.0 { h + 360.0 } else { h };
    let s = if max <= 1e-6 { 0.0 } else { d / max };
    (h, s, max)
}

/// Conversion HSV (h 0..360, s 0..1, v 0..1) vers RGB (0..255).
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

/// Applique teinte (decalage en degres), saturation et luminosite (offsets en
/// points de pourcentage) a une couleur.
pub fn adjust_shortcut_color(c: egui::Color32, hue: f32, saturation: f32, brightness: f32) -> egui::Color32 {
    if hue.abs() < 0.01 && saturation.abs() < 0.01 && brightness.abs() < 0.01 {
        return c;
    }
    let (h, s, v) = rgb_to_hsv(c.r(), c.g(), c.b());
    let h = (h + hue).rem_euclid(360.0);
    let s = (s + saturation / 100.0).clamp(0.0, 1.0);
    let v = (v + brightness / 100.0).clamp(0.0, 1.0);
    let (r, g, b) = hsv_to_rgb(h, s, v);
    egui::Color32::from_rgba_unmultiplied(r, g, b, c.a())
}

/// Couleur complete resolue (base + teinte/luminosite/saturation).
pub fn resolve_shortcut_color(
    key: &str,
    custom_color: &str,
    hue: f32,
    saturation: f32,
    brightness: f32,
) -> Option<egui::Color32> {
    let base = shortcut_base_color(key, custom_color)?;
    Some(adjust_shortcut_color(base, hue, saturation, brightness))
}

/// Couleur RGB du theme de raccourci, `None` si vide/inconnu (defaut).
pub fn shortcut_color(key: &str) -> Option<egui::Color32> {
    resolve_shortcut_color(key, "", 0.0, 0.0, 0.0)
}

#[derive(Clone, Debug)]
pub struct IslandTheme {
    pub name: &'static str,
    pub bg: &'static str,
    pub border: &'static str,
    pub fg: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
}

pub fn island_presets() -> Vec<IslandTheme> {
    vec![
        IslandTheme { name: "AMOLED", bg: "#000000", border: "#262626", fg: "#FFFFFF", muted: "#A0A0A0", accent: "#FFFFFF" },
        IslandTheme { name: "Catppuccin", bg: "#1E1E2E", border: "#45475A", fg: "#CDD6F4", muted: "#A6ADC8", accent: "#89B4FA" },
        IslandTheme { name: "Nord", bg: "#2E3440", border: "#4C566A", fg: "#ECEFF4", muted: "#D8DEE9", accent: "#88C0D0" },
        IslandTheme { name: "Gruvbox", bg: "#282828", border: "#504945", fg: "#EBDBB2", muted: "#A89984", accent: "#FABD2F" },
        IslandTheme { name: "TokyoNight", bg: "#1A1B26", border: "#414868", fg: "#C0CAF5", muted: "#9AA5CE", accent: "#7AA2F7" },
        IslandTheme { name: "Cyberpunk", bg: "#0D0221", border: "#FF2A6D", fg: "#FFFFFF", muted: "#D1F7FF", accent: "#05FFA1" },
        IslandTheme { name: "Dracula", bg: "#282A36", border: "#44475A", fg: "#F8F8F2", muted: "#6272A4", accent: "#BD93F9" },
        IslandTheme { name: "Solarized", bg: "#002B36", border: "#073642", fg: "#839496", muted: "#586E75", accent: "#268BD2" },
        IslandTheme { name: "Everforest", bg: "#2D353B", border: "#475258", fg: "#D3C6AA", muted: "#9DA9A0", accent: "#A7C080" },
        IslandTheme { name: "RosePine", bg: "#191724", border: "#26233A", fg: "#E0DEF4", muted: "#908CAA", accent: "#EB6F92" },
    ]
}

pub fn island_by_name(name: &str) -> IslandTheme {
    island_presets()
        .into_iter()
        .find(|t| t.name == name)
        .unwrap_or_else(|| island_presets().into_iter().next().unwrap())
}

pub fn parse_color(hex: &str, opacity: f32) -> egui::Color32 {
    let s = hex.trim().trim_start_matches('#');
    let parse = |a: usize, b: usize| -> u8 {
        s.get(a..b).and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(255)
    };
    let (a, r, g, bl) = if s.len() == 8 {
        (parse(0, 2), parse(2, 4), parse(4, 6), parse(6, 8))
    } else if s.len() == 6 {
        (255, parse(0, 2), parse(2, 4), parse(4, 6))
    } else {
        (255, 24, 24, 24)
    };
    let alpha = ((a as f32) * opacity.clamp(0.0, 1.0)) as u8;
    egui::Color32::from_rgba_unmultiplied(r, g, bl, alpha)
}

pub fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    egui::Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// Thème XAML personnalisé (format des fichiers Themes/*.xaml du .NET).
#[derive(Clone, Debug)]
pub struct XamlTheme {
    pub name: String,
    pub header: String,
    pub body: String,
    pub title: String,
    pub labels: String,
    pub border: String,
    pub corner: f32,
    /// Couleur de fin du dégradé (None = pas de dégradé).
    pub gradient_end: Option<String>,
    pub gradient_angle: f32,
    pub header_gradient: bool,
    pub body_gradient: bool,
}

fn xaml_value_after<'a>(line: &'a str, needle: &str) -> Option<&'a str> {
    let i = line.find(needle)?;
    let rest = &line[i + needle.len()..];
    let q = rest.find('"')?;
    let rest2 = &rest[q + 1..];
    let e = rest2.find('"')?;
    Some(&rest2[..e])
}

fn parse_xaml_theme(text: &str, stem: &str) -> Option<XamlTheme> {
    let mut t = XamlTheme {
        name: stem.to_string(),
        header: String::new(),
        body: String::new(),
        title: String::new(),
        labels: String::new(),
        border: "#25FFFFFF".to_string(),
        corner: 12.0,
        gradient_end: None,
        gradient_angle: 0.0,
        header_gradient: false,
        body_gradient: false,
    };
    fn xaml_inner_text(line: &str) -> Option<&str> {
        let a = line.find('>')?;
        let b = line.rfind('<')?;
        if b > a + 1 {
            Some(line[a + 1..b].trim())
        } else {
            None
        }
    }
    let mut found = false;
    for line in text.lines() {
        if line.contains("x:Key=\"ThemeName\"") {
            if let (Some(a), Some(b)) = (line.find('>'), line.rfind('<')) {
                if b > a + 1 {
                    let nm = line[a + 1..b].trim();
                    if !nm.is_empty() {
                        t.name = nm.to_string();
                    }
                }
            }
        }
        if line.contains("x:Key=\"ContainerHeaderBrush\"") {
            if let Some(c) = xaml_value_after(line, "Color=") {
                t.header = c.to_string();
                found = true;
            }
        } else if line.contains("x:Key=\"ContainerBackgroundBrush\"") {
            if let Some(c) = xaml_value_after(line, "Color=") {
                t.body = c.to_string();
                found = true;
            }
        } else if line.contains("x:Key=\"ContainerTitleForeground\"") {
            if let Some(c) = xaml_value_after(line, "Color=") {
                t.title = c.to_string();
            }
        } else if line.contains("x:Key=\"ContainerLabelsForeground\"") {
            if let Some(c) = xaml_value_after(line, "Color=") {
                t.labels = c.to_string();
            }
        } else if line.contains("x:Key=\"ContainerBorderBrush\"") {
            if let Some(c) = xaml_value_after(line, "Color=") {
                t.border = c.to_string();
            }
        } else if line.contains("x:Key=\"ContainerCornerRadius\"") {
            if let (Some(a), Some(b)) = (line.find('>'), line.rfind('<')) {
                if b > a + 1 {
                    if let Ok(v) = line[a + 1..b].trim().parse::<f32>() {
                        t.corner = v;
                    }
                }
            }
        } else if line.contains("x:Key=\"ContainerGradientEndBrush\"") {
            if let Some(c) = xaml_value_after(line, "Color=") {
                t.gradient_end = Some(c.to_string());
            }
        } else if line.contains("x:Key=\"ContainerGradientAngle\"") {
            if let Some(v) = xaml_inner_text(line).and_then(|s| s.parse::<f32>().ok()) {
                t.gradient_angle = v;
            }
        } else if line.contains("x:Key=\"ContainerHeaderGradientEnabled\"") {
            if let Some(v) = xaml_inner_text(line) {
                t.header_gradient = v.eq_ignore_ascii_case("true") || v == "1";
            }
        } else if line.contains("x:Key=\"ContainerBodyGradientEnabled\"") {
            if let Some(v) = xaml_inner_text(line) {
                t.body_gradient = v.eq_ignore_ascii_case("true") || v == "1";
            }
        }
    }
    if !found {
        return None;
    }
    if t.header.is_empty() {
        t.header = "#FF1F2731".to_string();
    }
    if t.body.is_empty() {
        t.body = "#DF121212".to_string();
    }
    if t.title.is_empty() {
        t.title = "#FFFFFFFF".to_string();
    }
    if t.labels.is_empty() {
        t.labels = "#FFE2F1FF".to_string();
    }
    Some(t)
}

/// Dossier utilisateur des thèmes XAML (`%APPDATA%\Palisades\Themes`).
pub fn themes_dir() -> std::path::PathBuf {
    let dir = std::env::var("APPDATA")
        .map(|a| std::path::PathBuf::from(a).join("Palisades").join("Themes"))
        .unwrap_or_else(|_| std::path::PathBuf::from("Themes"));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Crée un fichier `.xaml` de thème à partir des couleurs d'un container
/// (dégradé inclus pour que le thème rende comme le conteneur source).
pub fn create_xaml_theme(name: &str, header: &str, body: &str, title: &str, labels: &str, corner: f32) -> Result<std::path::PathBuf, String> {
    create_xaml_theme_with_gradient(name, header, body, title, labels, corner, None, 0.0, false, false)
}

pub fn create_xaml_theme_with_gradient(
    name: &str,
    header: &str,
    body: &str,
    title: &str,
    labels: &str,
    corner: f32,
    gradient_end: Option<&str>,
    gradient_angle: f32,
    header_gradient: bool,
    body_gradient: bool,
) -> Result<std::path::PathBuf, String> {
    let clean: String = name
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let clean = if clean.is_empty() { "CustomTheme".to_string() } else { clean };
    let dir = themes_dir();
    let mut path = dir.join(format!("{}.xaml", clean));
    if path.exists() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        path = dir.join(format!("{}_{}.xaml", clean, stamp));
    }
    let mut extra = String::new();
    if let Some(end) = gradient_end.filter(|s| !s.trim().is_empty()) {
        extra.push_str(&format!(
            "  <SolidColorBrush x:Key=\"ContainerGradientEndBrush\" Color=\"{}\"/>\n  <sys:Double x:Key=\"ContainerGradientAngle\">{}</sys:Double>\n",
            end.trim(),
            gradient_angle
        ));
    }
    extra.push_str(&format!(
        "  <sys:Boolean x:Key=\"ContainerHeaderGradientEnabled\">{}</sys:Boolean>\n  <sys:Boolean x:Key=\"ContainerBodyGradientEnabled\">{}</sys:Boolean>\n",
        header_gradient, body_gradient
    ));
    let xml = format!(
        "<ResourceDictionary xmlns=\"http://schemas.microsoft.com/winfx/2006/xaml/presentation\" xmlns:x=\"http://schemas.microsoft.com/winfx/2006/xaml\" xmlns:sys=\"clr-namespace:System;assembly=mscorlib\">\n  <sys:String x:Key=\"ThemeName\">{}</sys:String>\n  <SolidColorBrush x:Key=\"ContainerHeaderBrush\" Color=\"{}\"/>\n  <SolidColorBrush x:Key=\"ContainerBackgroundBrush\" Color=\"{}\"/>\n  <SolidColorBrush x:Key=\"ContainerTitleForeground\" Color=\"{}\"/>\n  <SolidColorBrush x:Key=\"ContainerLabelsForeground\" Color=\"{}\"/>\n  <SolidColorBrush x:Key=\"ContainerBorderBrush\" Color=\"#25FFFFFF\"/>\n  <sys:Double x:Key=\"ContainerCornerRadius\">{}</sys:Double>\n{}</ResourceDictionary>\n",
        name.trim(),
        header,
        body,
        title,
        labels,
        corner,
        extra
    );
    std::fs::write(&path, xml).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Supprime un thème XAML personnalisé (par son nom affiché) du dossier utilisateur.
pub fn delete_custom_theme(name: &str) -> Result<(), String> {
    let dir = themes_dir();
    let rd = std::fs::read_dir(&dir).map_err(|e| e.to_string())?;
    for entry in rd.flatten() {
        let p = entry.path();
        let is_xaml = p.extension().map(|e| e.eq_ignore_ascii_case("xaml")).unwrap_or(false);
        if !is_xaml {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&p) {
            let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            if let Some(t) = parse_xaml_theme(&text, &stem) {
                if t.name == name {
                    std::fs::remove_file(&p).map_err(|e| e.to_string())?;
                    return Ok(());
                }
            }
        }
    }
    Err("Theme file not found".to_string())
}

/// Charge les thèmes XAML de %APPDATA%\Palisades\Themes et <exe>\Themes.
pub fn custom_themes() -> Vec<XamlTheme> {
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        dirs.push(std::path::PathBuf::from(appdata).join("Palisades").join("Themes"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.join("Themes"));
        }
    }
    let mut out: Vec<XamlTheme> = Vec::new();
    for dir in dirs {
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                let is_xaml = p
                    .extension()
                    .map(|e| e.eq_ignore_ascii_case("xaml"))
                    .unwrap_or(false);
                if !is_xaml {
                    continue;
                }
                let stem = p
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                if let Ok(text) = std::fs::read_to_string(&p) {
                    if let Some(t) = parse_xaml_theme(&text, &stem) {
                        if !out.iter().any(|x| x.name == t.name) {
                            out.push(t);
                        }
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gradient_fields_from_xaml_theme() {
        let xml = r##"<ResourceDictionary>
  <sys:String x:Key="ThemeName">Normal Blue</sys:String>
  <SolidColorBrush x:Key="ContainerHeaderBrush" Color="#FF000000"/>
  <SolidColorBrush x:Key="ContainerBackgroundBrush" Color="#FF000000"/>
  <SolidColorBrush x:Key="ContainerTitleForeground" Color="#FFFFFFFF"/>
  <SolidColorBrush x:Key="ContainerLabelsForeground" Color="#FFFFFFFF"/>
  <SolidColorBrush x:Key="ContainerGradientEndBrush" Color="#FF1A1A2E"/>
  <sys:Double x:Key="ContainerGradientAngle">248</sys:Double>
  <sys:Boolean x:Key="ContainerHeaderGradientEnabled">true</sys:Boolean>
  <sys:Boolean x:Key="ContainerBodyGradientEnabled">True</sys:Boolean>
  <sys:Double x:Key="ContainerCornerRadius">12</sys:Double>
</ResourceDictionary>"##;
        let t = parse_xaml_theme(xml, "normal_bleu").expect("theme");
        assert_eq!(t.name, "Normal Blue");
        assert_eq!(t.gradient_end.as_deref(), Some("#FF1A1A2E"));
        assert!((t.gradient_angle - 248.0).abs() < 0.001);
        assert!(t.header_gradient);
        assert!(t.body_gradient);
    }

    #[test]
    fn old_xaml_without_gradient_defaults_to_no_gradient() {
        let xml = r##"<ResourceDictionary>
  <SolidColorBrush x:Key="ContainerHeaderBrush" Color="#FF000000"/>
  <SolidColorBrush x:Key="ContainerBackgroundBrush" Color="#FF000000"/>
</ResourceDictionary>"##;
        let t = parse_xaml_theme(xml, "old").expect("theme");
        assert!(t.gradient_end.is_none());
        assert!(!t.header_gradient);
        assert!(!t.body_gradient);
    }
}