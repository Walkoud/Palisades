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