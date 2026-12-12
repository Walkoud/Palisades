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
        Theme { name: "Default", header: "#FF202020", body: "#FF181818", title: "#FFFFFFFF", labels: "#FFFFFFFF", border: "#40FFFFFF" },
        Theme { name: "Arctic", header: "#FFE8F1F8", body: "#D9F4F8FB", title: "#FF10222E", labels: "#FF10222E", border: "#30000000" },
        Theme { name: "Midnight", header: "#FF0B1026", body: "#CC101736", title: "#FFD9E4FF", labels: "#FFD9E4FF", border: "#40FFFFFF" },
        Theme { name: "Forest", header: "#FF14331F", body: "#CC1B432A", title: "#FFDFF5E3", labels: "#FFDFF5E3", border: "#40FFFFFF" },
        Theme { name: "Sunset", header: "#FF4A2110", body: "#CC5C2A14", title: "#FFFFE8D9", labels: "#FFFFE8D9", border: "#40FFFFFF" },
        Theme { name: "Mono", header: "#FF111111", body: "#CC222222", title: "#FFEEEEEE", labels: "#FFEEEEEE", border: "#60FFFFFF" },
        Theme { name: "Candy", header: "#FFFF5C8A", body: "#D9FF7AA5", title: "#FFFFFFFF", labels: "#FFFFFFFF", border: "#40FFFFFF" },
        Theme { name: "Stealth", header: "#FF000000", body: "#80000000", title: "#FFAAAAAA", labels: "#FFAAAAAA", border: "#30FFFFFF" },
    ]
}

pub fn by_name(name: &str) -> Theme {
    presets()
        .into_iter()
        .find(|t| t.name == name)
        .unwrap_or_else(|| presets().into_iter().next().unwrap())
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