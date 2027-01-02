use super::*;
use egui::{Color32, CornerRadius, Frame, Pos2, Rect, Sense, Stroke, Ui, Vec2};

const GUI_BG: Color32 = Color32::from_rgb(0x0E, 0x13, 0x19);
const SIDEBAR_BG: Color32 = Color32::from_rgb(0x0D, 0x13, 0x1A);
const GUI_CARD: Color32 = Color32::from_rgb(0x15, 0x1C, 0x25);
const GUI_BORDER: Color32 = Color32::from_rgb(0x24, 0x32, 0x44);
const ACCENT: Color32 = Color32::from_rgb(0x7D, 0xD3, 0xFC);
const GUI_TEXT: Color32 = Color32::from_rgb(0xE6, 0xF2, 0xFF);
const MUTED: Color32 = Color32::from_rgb(0x93, 0xA6, 0xB8);
const SMALL: Color32 = Color32::from_rgb(0x64, 0x79, 0x8E);

/// Entrées de la barre de recherche du dashboard : (page, section/carte,
/// libellé du réglage, mots-clés supplémentaires).
const DASH_SEARCH_INDEX: &[(DashPage, &str, &str, &str)] = &[
    // --- Containers ---
    (DashPage::Containers, "Container Properties", "Select Container", "container selection"),
    (DashPage::Containers, "Container Properties", "Copy settings from", "copy container settings apply keep shortcuts"),
    (DashPage::Containers, "Container Properties", "Name", "title rename"),
    (DashPage::Containers, "Container Properties", "Header Background", "header color"),
    (DashPage::Containers, "Container Properties", "Body Background", "body color"),
    (DashPage::Containers, "Container Properties", "Gradient angle", "gradient"),
    (DashPage::Containers, "Container Properties", "Opacity", "transparency"),
    (DashPage::Containers, "Container Properties", "Body Opacity", "transparency"),
    (DashPage::Containers, "Container Properties", "Corner radius", "rounding"),
    (DashPage::Containers, "Container Properties", "Show Title", "title"),
    (DashPage::Containers, "Container Properties", "Title Font Size", "font"),
    (DashPage::Containers, "Container Properties", "Icon size (header)", "header icon"),
    (DashPage::Containers, "Container Properties", "Highlight on hover", "hover"),
    (DashPage::Containers, "Container Properties", "Show resize handle", "handle"),
    (DashPage::Containers, "Shortcuts", "Shortcuts", "add remove shortcut grid"),
    (DashPage::Containers, "Configure SVG Buttons", "Edit Button Properties", "svg button"),
    (DashPage::Containers, "Android Folder Settings", "Open the panel where you clicked", "android panel position"),
    (DashPage::Containers, "Android Folder Settings", "Panel width", "android size"),
    (DashPage::Containers, "Android Folder Settings", "Panel height", "android size"),
    (DashPage::Containers, "Android Folder Settings", "View mode", "android icons details list line by line"),
    (DashPage::Containers, "Android Folder Settings", "Auto-close panel when idle", "android idle time close timeout auto-close"),
    (DashPage::Containers, "Android Folder Settings", "Idle close delay (ms, 0 = instant)", "android idle time close timeout delay"),
    (DashPage::Containers, "Android Folder Settings", "Icon size", "android grid icon"),
    (DashPage::Containers, "Android Folder Settings", "Icon spacing", "android gap"),
    (DashPage::Containers, "Android Folder Settings", "Shortcut names max lines", "android lines wrap ellipsis"),
    (DashPage::Containers, "Android Folder Settings", "Show panel title", "android header"),
    (DashPage::Containers, "Android Folder Settings", "Title size", "android font"),
    (DashPage::Containers, "Android Folder Settings", "Two-line title", "android title lines"),
    (DashPage::Containers, "Android Folder Settings", "Show name under the tile", "android label"),
    (DashPage::Containers, "Android Folder Settings", "Gap below the tile", "android label gap"),
    (DashPage::Containers, "Android Folder Appearance", "Theme", "android theme preset colors"),
    (DashPage::Containers, "Android Folder Appearance", "Panel background color", "android color"),
    (DashPage::Containers, "Android Folder Appearance", "Gradient background", "android gradient"),
    (DashPage::Containers, "Android Folder Appearance", "Gradient angle", "android gradient"),
    (DashPage::Containers, "Android Folder Appearance", "Panel background opacity", "android opacity"),
    (DashPage::Containers, "Android Folder Appearance", "Open panel opacity", "android opacity"),
    (DashPage::Containers, "Android Folder Appearance", "Closed tile opacity", "android opacity"),
    (DashPage::Containers, "Android Folder Appearance", "Panel corner radius", "android round"),
    (DashPage::Containers, "Android Folder Appearance", "Panel border", "android border"),
    (DashPage::Containers, "Android Folder Appearance", "Tile corner radius", "android tile"),
    (DashPage::Containers, "Android Folder Appearance", "Tile border", "android tile"),
    (DashPage::Containers, "Android Folder Appearance", "Animation duration", "android speed"),
    (DashPage::Containers, "Android Folder Appearance", "Backdrop dimming", "android backdrop"),
    (DashPage::Containers, "Behavior", "Auto-close when idle", "autohide idle time close inactive"),
    (DashPage::Containers, "Behavior", "Idle close delay (ms, 0 = instant)", "autohide idle time close delay"),
    (DashPage::Containers, "Behavior", "Curtain Mode", "curtain"),
    (DashPage::Containers, "Behavior", "Curtain pinned", "curtain pin"),
    (DashPage::Containers, "Behavior", "Curtain direction", "curtain side"),
    (DashPage::Containers, "Behavior", "Curtain title", "curtain header"),
    (DashPage::Containers, "Behavior", "Open Width", "curtain width"),
    (DashPage::Containers, "Behavior", "Icon Size", "curtain icon"),
    (DashPage::Containers, "Behavior", "Lock position", "lock"),
    (DashPage::Containers, "Behavior", "Collapsed height", "collapsed"),
    (DashPage::Containers, "Behavior", "Single-click to open", "single click double"),
    (DashPage::Containers, "Behavior", "Visible", "show hide"),
    (DashPage::Containers, "Behavior", "Android Folder", "android"),
    (DashPage::Containers, "Behavior", "Use shell context menu", "context menu right click"),
    (DashPage::Containers, "Containers", "Show shortcut arrow", "arrow"),
    (DashPage::Containers, "Containers", "View mode", "icons details"),
    (DashPage::Containers, "Containers", "Icon size", "shortcut icon"),
    (DashPage::Containers, "Containers", "Animation speed", "collapse expand speed"),
    (DashPage::Containers, "Containers", "Shortcut names max lines", "classic lines wrap ellipsis two-line"),
    (DashPage::Containers, "Containers", "Show item counter", "counter count"),
    (DashPage::Containers, "Containers", "Auto-Sort Categories", "autosort categories"),
    (DashPage::Containers, "Containers", "Import matching", "autosort import"),
    (DashPage::Containers, "Containers", "Sort all", "autosort sort"),
    (DashPage::Containers, "Colors", "Header Background", "header color"),
    (DashPage::Containers, "Colors", "Theme", "container theme preset colors"),
    (DashPage::Containers, "Colors", "Body Background", "body color"),
    (DashPage::Containers, "Colors", "Title Color", "color"),
    (DashPage::Containers, "Colors", "Labels Color", "labels color"),
    (DashPage::Containers, "Colors", "Gradient", "gradient"),
    (DashPage::Containers, "Colors", "Header gradient", "gradient"),
    (DashPage::Containers, "Colors", "Body gradient", "gradient"),
    (DashPage::Containers, "Colors", "Opacity", "transparency"),
    (DashPage::Containers, "Colors", "Body Opacity", "transparency"),
    (DashPage::Containers, "Colors", "Opacity Inactive", "idle opacity"),
    (DashPage::Containers, "Colors", "Opacity Active", "hover opacity"),
    (DashPage::Containers, "Colors", "Corner radius", "rounding"),
    (DashPage::Containers, "Colors", "Rounded Corners", "rounding"),
    (DashPage::Containers, "Colors", "Show Border", "border"),
    (DashPage::Containers, "Colors", "Border Color", "border"),
    (DashPage::Containers, "Colors", "Show Title", "title"),
    (DashPage::Containers, "Colors", "Title Font Size", "font"),
    (DashPage::Containers, "Colors", "Icon size (header)", "header icon"),
    (DashPage::Containers, "Colors", "Highlight on hover", "hover"),
    (DashPage::Containers, "Colors", "Show resize handle", "handle"),
    (DashPage::Containers, "Application Settings", "Enable filter", "filter"),
    (DashPage::Containers, "Application Settings", "SVG Button Container", "svg"),
    (DashPage::Containers, "Application Settings", "Type (filter)", "filter type"),
    (DashPage::Containers, "Application Settings", "Pattern (filter)", "filter pattern"),
    (DashPage::Containers, "Application Settings", "Title Font Family", "font"),
    (DashPage::Containers, "Folder Portal", "Path", "folder portal directory sync"),
    (DashPage::Containers, "Private Box", "Set Password", "private box password lock"),
    (DashPage::Containers, "Backup & Administration", "Backup & Administration", "export import backup restore"),
    // --- Defaults ---
    (DashPage::Defaults, "Default Options", "Default Options", "defaults"),
    (DashPage::Defaults, "Default Options", "Default type", "android svg folder portal container type"),
    (DashPage::Defaults, "Default Options", "Use existing container", "template copy existing container defaults"),
    (DashPage::Defaults, "Preview", "Preview", "appearance preview defaults"),
    (DashPage::Defaults, "Colors", "Opacity (inactive)", "idle"),
    (DashPage::Defaults, "Colors", "Opacity (active)", "hover"),
    (DashPage::Defaults, "Colors", "Opacity", "transparency"),
    (DashPage::Defaults, "Colors", "Body Opacity", "transparency"),
    (DashPage::Defaults, "Colors", "Icon size", "icon"),
    (DashPage::Defaults, "Colors", "Anim. speed", "animation"),
    (DashPage::Defaults, "Colors", "Corner radius", "rounding"),
    (DashPage::Defaults, "Header", "Show title", "title"),
    (DashPage::Defaults, "Header", "Title font size", "font"),
    (DashPage::Defaults, "Header", "Title alignment", "align"),
    (DashPage::Defaults, "Header", "Icon size", "header icon"),
    (DashPage::Defaults, "Header", "Highlight on hover", "hover"),
    (DashPage::Defaults, "Behavior", "Auto-close when idle", "autohide idle time close"),
    (DashPage::Defaults, "Behavior", "Idle close delay (ms)", "autohide idle time close delay"),
    (DashPage::Defaults, "Behavior", "Collapsed height", "collapsed"),
    (DashPage::Defaults, "Behavior", "Lock", "lock position"),
    (DashPage::Defaults, "Behavior", "Open with single click", "single click double"),
    (DashPage::Defaults, "Behavior", "Shortcut names max lines", "lines wrap ellipsis two-line"),
    (DashPage::Defaults, "Behavior", "Rounded Corners", "rounding"),
    (DashPage::Defaults, "Behavior", "Show Border", "border"),
    (DashPage::Defaults, "Behavior", "Border Color", "border"),
    (DashPage::Defaults, "Behavior", "Show Item Counter", "counter"),
    (DashPage::Defaults, "Behavior", "Show shortcut arrow", "arrow"),
    (DashPage::Defaults, "Behavior", "Show resize handle", "handle"),
    (DashPage::Defaults, "Behavior", "Show Recycle Bin", "recycle bin"),
    (DashPage::Defaults, "Behavior", "Only native shell menu on right-click", "shell context menu"),
    (DashPage::Defaults, "Behavior", "Use shell context menu", "shell context menu"),
    (DashPage::Defaults, "Behavior", "Auto-sort new desktop shortcuts", "autosort"),
    (DashPage::Defaults, "Default Colors", "Theme", "theme preset colors"),
    (DashPage::Defaults, "Default Colors", "Header Background", "color"),
    (DashPage::Defaults, "Default Colors", "Body Background", "color"),
    (DashPage::Defaults, "Default Colors", "Gradient", "gradient"),
    (DashPage::Defaults, "Default Colors", "Header gradient", "gradient"),
    (DashPage::Defaults, "Default Colors", "Body gradient", "gradient"),
    // --- Desk Settings ---
    (DashPage::DeskSettings, "Global Theme", "Global opacity", "transparency theme"),
    (DashPage::DeskSettings, "Widgets", "Show Dynamic Island on desktop", "island"),
    (DashPage::DeskSettings, "Widgets", "Pin Now Playing bar to taskbar", "now playing bar taskbar"),
    (DashPage::DeskSettings, "Now Playing", "Now Playing", "media bar cover seek controls"),
    (DashPage::DeskSettings, "Snap / Grid", "Snap to screen edges and other containers", "snap grid magnet"),
    (DashPage::DeskSettings, "Desktop", "Show resize handle", "handle"),
    (DashPage::DeskSettings, "Desktop", "Open desktop icons with a single click", "single click overlay"),
    (DashPage::DeskSettings, "Desktop", "Single-click: containers", "single click shortcuts android"),
    (DashPage::DeskSettings, "Football", "Show crests", "football logos"),
    (DashPage::DeskSettings, "Football", "Auto-refresh", "football refresh minutes"),
    (DashPage::Dashboard, "Dynamic Island Widgets", "Dynamic Island Widgets", "island widgets clock radio football post-it portal"),
    (DashPage::Snapshots, "Snapshots", "Snapshots", "save restore snapshot layout"),
    // --- Themes ---
    (DashPage::Themes, "Themes Manager", "Themes Manager", "theme xaml create apply"),
    (DashPage::Themes, "Themes Manager", "Check all", "theme containers selection check all"),
    (DashPage::Themes, "Themes Manager", "Uncheck all", "theme containers selection uncheck all"),
    (DashPage::Themes, "Themes Manager", "Apply to Checked Containers", "theme apply checked containers"),
    // --- Plugins ---
    (DashPage::Plugins, "Plugins Manager", "Plugins Manager", "plugins widgets gadgets"),
    (DashPage::Plugins, "Football Settings", "Show Crests", "football logos"),
    (DashPage::Plugins, "Football Settings", "Logo size", "football crest size"),
    (DashPage::Plugins, "Football Settings", "Finished hours", "football past"),
    (DashPage::Plugins, "Football Settings", "Finished Header", "football past header"),
    (DashPage::Plugins, "Football Settings", "Finished Dates", "football past dates"),
    (DashPage::Plugins, "Football Settings", "Card Theme", "football classic dark"),
    (DashPage::Plugins, "Football Settings", "Card Size", "football scale"),
    (DashPage::Plugins, "Football Settings", "Team name format", "football names full abbr compact"),
    (DashPage::Plugins, "Football Settings", "Text colors", "football colors live finished"),
    (DashPage::Plugins, "Football Settings", "Spacing / Gaps (px)", "football row card line vs team date gap"),
    (DashPage::Plugins, "Football Settings", "Row gap (classic)", "football spacing"),
    (DashPage::Plugins, "Football Settings", "Card gap (dark)", "football spacing"),
    (DashPage::Plugins, "Football Settings", "Line gap (date to teams)", "football spacing"),
    (DashPage::Plugins, "Football Settings", "VS / score gap", "football spacing"),
    (DashPage::Plugins, "Football Settings", "Crest to team name gap", "football spacing"),
    (DashPage::Plugins, "Football Settings", "Gap after date band", "football spacing"),
    (DashPage::Plugins, "Football Settings", "Show Live on Discord", "football discord"),
    (DashPage::Plugins, "Football Settings", "Bg Opacity", "football widget opacity"),
    (DashPage::Plugins, "Football Settings", "Border Width", "football widget border"),
    (DashPage::Plugins, "Football Settings", "Corner Radius", "football widget corner"),
    (DashPage::Plugins, "Football Settings", "Width", "football widget size"),
    (DashPage::Plugins, "Football Settings", "Height", "football widget size"),
    (DashPage::Plugins, "Football Settings", "Position X", "football widget position"),
    (DashPage::Plugins, "Football Settings", "Position Y", "football widget position"),
    (DashPage::Plugins, "Basic Settings", "Hide Header Bar", "widget header"),
    (DashPage::Plugins, "Basic Settings", "Lock widget", "widget lock drag"),
    (DashPage::Plugins, "Basic Settings", "Pin to taskbar", "widget pin"),
    (DashPage::Plugins, "Basic Settings", "Show Seconds", "clock"),
    (DashPage::Plugins, "Basic Settings", "24-Hour Format", "clock"),
    (DashPage::Plugins, "Basic Settings", "Show CPU stats", "sysmon"),
    (DashPage::Plugins, "Basic Settings", "Show Memory stats", "sysmon"),
    (DashPage::Plugins, "Palisades", "Palisades", "container widget properties"),
    // --- Macros (plugin Macro) ---
    (DashPage::Macros, "Macros", "Macros", "macro record hotkey key sequence open app shortcut command launch"),
    (DashPage::Macros, "Macros", "Add Macro", "macro new add record hotkey"),
    (DashPage::Macros, "Macro", "Trigger", "macro hotkey key record"),
    (DashPage::Macros, "Macro", "Action", "macro open app shortcut folder url command run"),
    (DashPage::Macros, "Macro", "Target", "macro path command url target"),
    (DashPage::Macros, "Macro", "Shell", "macro command cmd powershell shell"),
    // --- Ambient Scene (plugin Ambient) ---
    (DashPage::Ambient, "Ambient Scene", "Scene", "ambient scene rain thunderstorm fog aurora snow starfield embers wallpaper background"),
    (DashPage::Ambient, "Ambient Scene", "Target", "ambient overlay screen monitor display"),
    (DashPage::Ambient, "Ambient Scene", "Backdrop color", "ambient backdrop color background"),
    (DashPage::Ambient, "Ambient Scene", "Backdrop opacity", "ambient opacity"),
    (DashPage::Ambient, "Ambient Scene", "Intensity", "ambient intensity"),
    (DashPage::Ambient, "Ambient Scene", "Speed", "ambient speed animation"),
    (DashPage::Ambient, "Ambient Scene", "Wind", "ambient wind direction"),
    (DashPage::Ambient, "Ambient Scene", "Tint color", "ambient tint color"),
    (DashPage::Ambient, "Ambient Scene", "Vignette", "ambient vignette dark edges"),
    (DashPage::Ambient, "Ambient Texts", "Ambient Texts", "ambient text texts font size color position shadow uppercase"),
    (DashPage::Ambient, "Ambient Media", "Show now playing", "ambient media music now playing"),
    (DashPage::Ambient, "Ambient Media", "Opacity", "ambient media opacity"),
    // --- Dynamic Island ---
    (DashPage::Island, "Dynamic Island", "Show Dynamic Island on desktop", "island"),
    (DashPage::Island, "Dynamic Island", "Pin in front of the taskbar", "island pin taskbar bar"),
    (DashPage::Island, "Dynamic Island", "Hide island in fullscreen", "island fullscreen hide performance"),
    (DashPage::Island, "Dynamic Island", "Expand upwards", "island direction up"),
    (DashPage::Island, "Dynamic Island", "Expand on mouse hover", "island hover expand"),
    (DashPage::Island, "Dynamic Island", "Theme", "island theme color"),
    (DashPage::Island, "Dynamic Island", "Position", "island placement position"),
    (DashPage::Island, "Dynamic Island", "Length", "island width size"),
    (DashPage::Island, "Dynamic Island", "Max width", "island max width size"),
    (DashPage::Island, "Dynamic Island", "Roundness", "island corner radius rounding"),
    (DashPage::Island, "Dynamic Island", "Opacity", "island transparency"),
    (DashPage::Island, "Dynamic Island", "Spring stiffness", "island animation spring stiffness"),
    (DashPage::Island, "Dynamic Island", "Spring bounce", "island animation spring bounce"),
    (DashPage::Island, "Animations", "Hover open", "island animation ms"),
    (DashPage::Island, "Animations", "Hover close", "island animation ms"),
    (DashPage::Island, "Animations", "Expand", "island animation ms"),
    (DashPage::Island, "Animations", "Fade", "island animation fade ms"),
    (DashPage::Island, "Widgets in the island", "Widgets in the island", "island widgets clock radio football post-it portal add"),
    (DashPage::Island, "Widgets in the island", "Height", "island height expanded"),
    (DashPage::Island, "Widgets in the island", "Add", "island add widget container portal"),
    (DashPage::Island, "Widgets in the island", "Edit", "island edit widget customize"),
    // --- App Settings ---
    (DashPage::AppSettings, "Application Settings", "Start with Windows", "autostart startup"),
    (DashPage::AppSettings, "Application Settings", "Language", "english french"),
    (DashPage::AppSettings, "Desktop Auto-Sort", "Auto-sort new desktop shortcuts", "autosort"),
    (DashPage::AppSettings, "Discord Rich Presence", "Show what I listen to on Discord", "discord presence"),
    (DashPage::AppSettings, "Discord Rich Presence", "Private mode", "discord hide titles covers"),
    (DashPage::AppSettings, "Discord Rich Presence", "Show when nothing is playing", "discord idle"),
    (DashPage::AppSettings, "Discord Rich Presence", "Show when paused", "discord paused"),
    (DashPage::AppSettings, "Discord Rich Presence", "Show elapsed timer", "discord elapsed"),
    (DashPage::AppSettings, "Discord Rich Presence", "Show source app", "discord app"),
    (DashPage::AppSettings, "Discord Rich Presence", "Show buttons on presence", "discord buttons"),
    (DashPage::AppSettings, "Snapshots & Auto-backup", "Auto snapshot on resolution change", "snapshot backup"),
    (DashPage::AppSettings, "Backup & Administration", "Backup & Administration", "export import backup restore reset database"),
    (DashPage::AppSettings, "Updates", "Updates", "version update"),
    (DashPage::AppSettings, "Performance", "Disable all animations", "animations motion performance slow"),
    (DashPage::AppSettings, "Performance", "Pause Palisades when a fullscreen app is focused", "fullscreen game pause performance"),
    (DashPage::AppSettings, "Performance", "Delay before pausing (seconds)", "fullscreen delay pause seconds"),
    (DashPage::AppSettings, "Palisades", "Palisades", "version about"),
    (DashPage::AppSettings, "Contributors", "Contributors", "github coffee buy me a coffee walkoud xstoudi contributors"),
];

/// Un onglet de plugin n'est visible que si son plugin est actif.
fn page_visible_with(page: DashPage, island: bool, mac: bool, amb: bool) -> bool {
    match page {
        DashPage::Island => island,
        DashPage::Macros => mac,
        DashPage::Ambient => amb,
        _ => true,
    }
}

fn dash_page_title(page: DashPage) -> &'static str {
    match page {
        DashPage::Dashboard => "Dashboard",
        DashPage::Containers => "Containers",
        DashPage::Defaults => "Defaults",
        DashPage::DeskSettings => "Desk Settings",
        DashPage::Snapshots => "Snapshots",
        DashPage::Themes => "Themes Manager",
        DashPage::Plugins => "Plugins Manager",
        DashPage::Island => "Dynamic Island",
        DashPage::Macros => "Macros",
        DashPage::Ambient => "Ambient Scene",
        DashPage::AppSettings => "App Settings",
    }
}

/// Catégories (cartes) affichées par page, dans l'ordre de la page. Le menu
/// gauche repliable de chaque page les liste ; les sous-entrées (réglages)
/// viennent de `DASH_SEARCH_INDEX`.
const DASH_TOC_CARDS: [(DashPage, &str); 46] = [
    (DashPage::Containers, "Container Properties"),
    (DashPage::Containers, "Shortcuts"),
    (DashPage::Containers, "Configure SVG Buttons"),
    (DashPage::Containers, "Android Folder Settings"),
    (DashPage::Containers, "Android Folder Appearance"),
    (DashPage::Containers, "Behavior"),
    (DashPage::Containers, "Containers"),
    (DashPage::Containers, "Colors"),
    (DashPage::Containers, "Application Settings"),
    (DashPage::Containers, "Folder Portal"),
    (DashPage::Containers, "Private Box"),
    (DashPage::Containers, "Backup & Administration"),
    (DashPage::Defaults, "Default Options"),
    (DashPage::Defaults, "Preview"),
    (DashPage::Defaults, "Colors"),
    (DashPage::Defaults, "Header"),
    (DashPage::Defaults, "Behavior"),
    (DashPage::Defaults, "Default Colors"),
    (DashPage::DeskSettings, "Global Theme"),
    (DashPage::DeskSettings, "Widgets"),
    (DashPage::DeskSettings, "Now Playing"),
    (DashPage::DeskSettings, "Snap / Grid"),
    (DashPage::DeskSettings, "Desktop"),
    (DashPage::DeskSettings, "Football"),
    (DashPage::Snapshots, "Snapshots"),
    (DashPage::Themes, "Themes Manager"),
    (DashPage::Plugins, "Plugins Manager"),
    (DashPage::Island, "Dynamic Island"),
    (DashPage::Island, "Animations"),
    (DashPage::Island, "Widgets in the island"),
    (DashPage::Macros, "Macro Feedback"),
    (DashPage::Macros, "Macros"),
    (DashPage::Ambient, "Ambient Scene"),
    (DashPage::Ambient, "Custom Scenes"),
    (DashPage::Ambient, "Ambient Schedule"),
    (DashPage::Ambient, "Ambient Media"),
    (DashPage::Ambient, "Ambient Texts"),
    (DashPage::AppSettings, "Application Settings"),
    (DashPage::AppSettings, "Desktop Auto-Sort"),
    (DashPage::AppSettings, "Discord Rich Presence"),
    (DashPage::AppSettings, "Snapshots & Auto-backup"),
    (DashPage::AppSettings, "Backup & Administration"),
    (DashPage::AppSettings, "Performance"),
    (DashPage::AppSettings, "Updates"),
    (DashPage::AppSettings, "Palisades"),
    (DashPage::AppSettings, "Contributors"),
];

/// Catégories d'une page avec leurs réglages (libellés indexés), en retirant
/// les cartes conditionnelles absentes pour le conteneur sélectionné.
fn dash_toc_sections(
    page: DashPage,
    allow_android: bool,
    allow_svg: bool,
) -> Vec<(&'static str, Vec<&'static str>)> {
    let mut out: Vec<(&'static str, Vec<&'static str>)> = Vec::new();
    for (p, title) in DASH_TOC_CARDS {
        if p != page {
            continue;
        }
        let tl = title.to_lowercase();
        if tl.contains("android folder") && !allow_android {
            continue;
        }
        if tl.contains("configure svg") && !allow_svg {
            continue;
        }
        let mut labels: Vec<&'static str> = Vec::new();
        for (ip, section, label, _) in DASH_SEARCH_INDEX {
            if *ip != page || !section.eq_ignore_ascii_case(title) {
                continue;
            }
            if label.eq_ignore_ascii_case(title) {
                continue;
            }
            if !labels.iter().any(|l| l.eq_ignore_ascii_case(label)) {
                labels.push(label);
            }
        }
        out.push((title, labels));
    }
    out
}

/// Résultats de recherche du dashboard (page, section/carte, libellé).
fn dash_search_results(
    query: &str,
    all_pages: bool,
    current: DashPage,
) -> Vec<(DashPage, &'static str, &'static str)> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (page, section, label, keywords) in DASH_SEARCH_INDEX {
        if !all_pages && *page != current {
            continue;
        }
        let hay = format!("{} {} {}", section, label, keywords).to_lowercase();
        if hay.contains(&q) {
            out.push((*page, *section, *label));
            if out.len() >= 80 {
                break;
            }
        }
    }
    out
}

/// Réglages (section, libellé) de la page courante qui correspondent à la
/// recherche locale. Mode strict : chaque mot de la requête doit correspondre
/// au titre de la carte ou au libellé du réglage (sans les mots-clés) ; sinon
/// la sous-chaîne est cherchée dans titre/libellé/mots-clés.
fn dash_matching_entries(
    query: &str,
    page: DashPage,
    strict: bool,
    allow_android: bool,
    allow_svg: bool,
) -> Vec<(&'static str, &'static str)> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let tokens: Vec<&str> = q.split_whitespace().collect();
    let mut out: Vec<(&'static str, &'static str)> = Vec::new();
    for (p, section, label, keywords) in DASH_SEARCH_INDEX {
        if *p != page {
            continue;
        }
        // Cartes conditionnelles : visibles seulement pour le bon type de
        // conteneur sélectionné (Android Folder, SVG Button).
        let sec_l = section.to_lowercase();
        if sec_l.contains("android folder") && !allow_android {
            continue;
        }
        if sec_l.contains("configure svg") && !allow_svg {
            continue;
        }
        let hay = format!("{} {} {}", section, label, keywords).to_lowercase();
        let matched = if strict {
            let visible = format!("{} {}", section, label).to_lowercase();
            !tokens.is_empty() && tokens.iter().all(|t| visible.contains(t))
        } else {
            hay.contains(&q) || section.to_lowercase().contains(&q)
        };
        if matched
            && !out
                .iter()
                .any(|(s, l)| s.eq_ignore_ascii_case(section) && l.eq_ignore_ascii_case(label))
        {
            out.push((*section, *label));
        }
    }
    out
}

/// Sections/cartes uniques correspondant à la recherche (filtrage des cartes).
fn dash_matching_sections_mode(query: &str, page: DashPage, strict: bool) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (section, _label) in dash_matching_entries(query, page, strict, true, true) {
        if !out.iter().any(|s| s.eq_ignore_ascii_case(section)) {
            out.push(section);
        }
    }
    out
}

fn dash_matching_sections(query: &str, page: DashPage) -> Vec<&'static str> {
    dash_matching_sections_mode(query, page, false)
}

fn search_result_row(ui: &mut Ui, page: &str, label: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
    let p = ui.painter().clone();
    if resp.hovered() {
        p.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 0x14));
    }
    let x = rect.left() + 24.0;
    let max_w = (rect.width() - 32.0).max(20.0);
    let page_t = crate::i18n::tr(page);
    let label_t = crate::i18n::tr(label);
    let title = truncate_to_width(ui, &page_t, egui::FontId::proportional(9.0), max_w);
    let lbl = truncate_to_width(ui, &label_t, egui::FontId::proportional(11.0), max_w);
    p.text(Pos2::new(x, rect.top() + 11.0), egui::Align2::LEFT_CENTER, title, egui::FontId::proportional(9.0), ACCENT);
    p.text(Pos2::new(x, rect.top() + 25.0), egui::Align2::LEFT_CENTER, lbl, egui::FontId::proportional(11.0), GUI_TEXT);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn semibold_family() -> egui::FontFamily {
    egui::FontFamily::Name("semibold".into())
}

fn semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, semibold_family())
}

fn paint_x(p: &egui::Painter, c: Pos2, r: f32, color: Color32, w: f32) {
    let s = Stroke::new(w, color);
    p.line_segment([Pos2::new(c.x - r, c.y - r), Pos2::new(c.x + r, c.y + r)], s);
    p.line_segment([Pos2::new(c.x - r, c.y + r), Pos2::new(c.x + r, c.y - r)], s);
}

fn paint_minus(p: &egui::Painter, c: Pos2, w: f32, color: Color32, stroke_w: f32) {
    p.line_segment(
        [Pos2::new(c.x - w, c.y), Pos2::new(c.x + w, c.y)],
        Stroke::new(stroke_w, color),
    );
}

/// Tronque un texte pour tenir dans `max_w` pixels (ellipse …).
pub(super) fn truncate_to_width(ui: &Ui, text: &str, font: egui::FontId, max_w: f32) -> String {
    if text.is_empty() {
        return String::new();
    }
    let measure = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_string(), font.clone(), egui::Color32::WHITE)
            .size()
            .x
    };
    if measure(text) <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut n = chars.len();
    while n > 1 {
        n -= 1;
        let mut s: String = chars.iter().take(n).collect();
        s.push('…');
        if measure(&s) <= max_w {
            return s;
        }
    }
    "…".to_string()
}

/// Formate des secondes en "m:ss" (ou "h:mm:ss").
fn fmt_secs(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let sec = s % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, sec)
    } else {
        format!("{}:{:02}", m, sec)
    }
}

/// Glyphe précédent/suivant dessiné (triangle + barre verticale).
fn draw_skip_glyph(p: &egui::Painter, c: Pos2, prev: bool, color: egui::Color32) {
    let dir = if prev { -1.0f32 } else { 1.0f32 };
    // Triangle.
    let a = Pos2::new(c.x - 4.5 * dir, c.y - 5.5);
    let b = Pos2::new(c.x - 4.5 * dir, c.y + 5.5);
    let d = Pos2::new(c.x + 3.5 * dir, c.y);
    p.add(egui::Shape::convex_polygon(vec![a, b, d], color, Stroke::NONE));
    // Barre verticale du côté opposé à la pointe.
    p.line_segment(
        [
            Pos2::new(c.x + 4.5 * dir, c.y - 5.5),
            Pos2::new(c.x + 4.5 * dir, c.y + 5.5),
        ],
        Stroke::new(1.6, color),
    );
}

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
    s.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);
    s.visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    s.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, GUI_BORDER);
    s.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, GUI_TEXT);
    s.visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    s.visuals.widgets.hovered.bg_fill = ACCENT;
    s.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 40);
    s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    s.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, GUI_BG);
    s.visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    s.visuals.widgets.active.bg_fill = ACCENT;
    s.visuals.widgets.active.weak_bg_fill = ACCENT;
    s.visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    s.visuals.widgets.active.fg_stroke = Stroke::new(1.0, GUI_BG);
    s.visuals.widgets.active.corner_radius = CornerRadius::same(8);
    s.visuals.widgets.open.bg_fill = GUI_CARD;
    s.visuals.widgets.open.weak_bg_fill = GUI_CARD;
    s.visuals.widgets.open.bg_stroke = Stroke::new(1.0, ACCENT);
    s.visuals.widgets.open.corner_radius = CornerRadius::same(8);
    s.visuals.window_corner_radius = CornerRadius::same(10);
    s.visuals.menu_corner_radius = CornerRadius::same(8);
    s.visuals.window_shadow = egui::epaint::Shadow::NONE;
    s.visuals.popup_shadow = egui::epaint::Shadow::NONE;
    s.spacing.item_spacing = Vec2::new(8.0, 6.0);
    s.spacing.button_padding = Vec2::new(10.0, 4.0);
    s.animation_time = if crate::core::anim::disabled() { 0.0 } else { 0.18 };
}

#[derive(Clone, Copy)]
enum NavIcon {
    Dashboard,
    Containers,
    Defaults,
    Desk,
    Snapshots,
    Themes,
    Plugins,
    Island,
    Macros,
    Ambient,
    Reboot,
    AppSettings,
}

fn paint_nav_icon(p: &egui::Painter, r: Rect, icon: NavIcon, c: Color32) {
    let s = r.width() / 24.0;
    let pt = |x: f32, y: f32| Pos2::new(r.left() + x * s, r.top() + y * s);
    let rr = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(pt(x, y), Vec2::new(w * s, h * s));
    match icon {
        NavIcon::Dashboard => {
            p.rect_filled(rr(3.0, 3.0, 18.0, 8.0), CornerRadius::same(1), c);
            p.rect_filled(rr(3.0, 13.0, 18.0, 8.0), CornerRadius::same(1), c);
        }
        NavIcon::Containers => {
            p.rect_filled(rr(2.0, 4.0, 8.0, 4.0), CornerRadius::same(1), c);
            p.rect_filled(rr(2.0, 6.0, 20.0, 14.0), CornerRadius::same(2), c);
        }
        NavIcon::Defaults => {
            let pts: Vec<Pos2> = vec![
                pt(12.0, 2.0), pt(22.0, 7.0), pt(22.0, 17.0),
                pt(12.0, 22.0), pt(2.0, 17.0), pt(2.0, 7.0),
            ];
            for i in 0..6 {
                p.line_segment([pts[i], pts[(i + 1) % 6]], Stroke::new(1.6, c));
            }
        }
        NavIcon::Desk => {
            p.rect_filled(rr(2.0, 3.0, 20.0, 5.0), CornerRadius::same(1), c);
            p.rect_filled(rr(2.0, 10.0, 20.0, 5.0), CornerRadius::same(1), c);
            p.rect_filled(rr(2.0, 17.0, 20.0, 4.0), CornerRadius::same(1), c);
        }
        NavIcon::Snapshots => {
            let mut pts = Vec::new();
            for i in 0..10 {
                let ang = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let rad = if i % 2 == 0 { 9.5 } else { 4.2 };
                pts.push(pt(12.0 + rad * ang.cos(), 12.5 + rad * ang.sin()));
            }
            for i in 0..10 {
                p.line_segment([pts[i], pts[(i + 1) % 10]], Stroke::new(1.4, c));
            }
        }
        NavIcon::Themes => {
            p.circle_stroke(pt(12.0, 12.0), 9.0 * s, Stroke::new(1.6, c));
            p.circle_filled(pt(8.0, 9.0), 1.8 * s, c);
            p.circle_filled(pt(14.0, 8.0), 1.8 * s, c);
            p.circle_filled(pt(16.5, 13.5), 1.8 * s, c);
            p.circle_filled(pt(9.0, 15.0), 1.8 * s, c);
        }
        NavIcon::Plugins => {
            p.rect_stroke(rr(4.0, 4.0, 16.0, 16.0), CornerRadius::same(2), Stroke::new(1.6, c), egui::StrokeKind::Inside);
            p.circle_filled(pt(12.0, 2.5), 2.4 * s, c);
            p.circle_filled(pt(21.5, 12.0), 2.4 * s, c);
        }
        NavIcon::Island => {
            p.rect_filled(rr(2.0, 2.0, 20.0, 10.0), CornerRadius::same(5), c);
            p.rect_filled(rr(2.0, 14.0, 9.0, 8.0), CornerRadius::same(4), c);
        }
        NavIcon::Ambient => {
            // Aurore / vagues.
            p.line_segment([pt(3.0, 16.0), pt(21.0, 16.0)], Stroke::new(1.6, c));
            let wave = |y0: f32, amp: f32, ph: f32| {
                let mut prev = pt(2.0, y0);
                for i in 1..=10 {
                    let u = i as f32 / 10.0;
                    let cur = pt(2.0 + u * 20.0, y0 + (u * 6.0 + ph).sin() * amp);
                    p.line_segment([prev, cur], Stroke::new(1.6, c));
                    prev = cur;
                }
            };
            wave(11.0, 3.0, 0.0);
            wave(7.0, 2.4, 1.4);
            p.circle_filled(pt(17.5, 4.5), 1.4, c);
        }
        NavIcon::Macros => {
            // Touche de clavier / raccourci.
            p.rect_stroke(
                rr(2.0, 5.0, 20.0, 14.0),
                CornerRadius::same(2),
                Stroke::new(1.5, c),
                egui::StrokeKind::Inside,
            );
            for x in [6.0, 10.0, 14.0, 18.0] {
                p.line_segment([pt(x, 9.0), pt(x, 11.0)], Stroke::new(1.4, c));
            }
            p.line_segment([pt(7.0, 15.0), pt(17.0, 15.0)], Stroke::new(1.4, c));
        }
        NavIcon::Reboot => {
            for i in 0..12 {
                let a0 = 0.6 + i as f32 * (std::f32::consts::TAU - 0.6) / 12.0;
                let a1 = 0.6 + (i + 1) as f32 * (std::f32::consts::TAU - 0.6) / 12.0;
                p.line_segment(
                    [
                        pt(12.0 + 8.5 * a0.cos(), 12.5 + 8.5 * a0.sin()),
                        pt(12.0 + 8.5 * a1.cos(), 12.5 + 8.5 * a1.sin()),
                    ],
                    Stroke::new(1.6, c),
                );
            }
            p.line_segment([pt(12.0, 2.5), pt(12.0, 10.0)], Stroke::new(1.8, c));
            p.line_segment([pt(8.0, 5.0), pt(12.0, 2.0)], Stroke::new(1.8, c));
            p.line_segment([pt(16.0, 5.0), pt(12.0, 2.0)], Stroke::new(1.8, c));
        }
        NavIcon::AppSettings => {
            p.circle_stroke(pt(12.0, 12.0), 6.0 * s, Stroke::new(1.8, c));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let p0 = pt(12.0 + 7.2 * a.cos(), 12.0 + 7.2 * a.sin());
                let p1 = pt(12.0 + 10.0 * a.cos(), 12.0 + 10.0 * a.sin());
                p.line_segment([p0, p1], Stroke::new(2.2, c));
            }
            p.circle_filled(pt(12.0, 12.0), 2.2 * s, c);
        }
    }
}

/// Bouton de sidebar calqué sur SidebarBtnStyle / SidebarBtnActiveStyle du XAML :
/// hauteur 44, marge verticale 4, bord gauche 4 px accent si actif, padding 18,
/// icône 16 px puis texte à +14 (colonne 22), fond #0F7DD3FC actif / #087DD3FC survol.
fn sidebar_button(
    ui: &mut Ui,
    label: &str,
    tex: Option<&egui::TextureHandle>,
    icon: NavIcon,
    active: bool,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
    let hover_t = crate::core::anim::bool_time(
        ui.ctx(),
        Id::new(("sb_hover", label)),
        resp.hovered(),
        0.13,
    );
    let active_t = crate::core::anim::bool_time(
        ui.ctx(),
        Id::new(("sb_active", label)),
        active,
        0.18,
    );
    let painter = ui.painter();
    let bg_alpha = ((0x0D as f32) * hover_t + (0x0D as f32) * active_t).clamp(0.0, 0x1A as f32) as u8;
    let bg = Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, bg_alpha);
    let pill = rect.shrink2(Vec2::new(8.0, 3.0));
    painter.rect_filled(pill, CornerRadius::same(8), bg);
    if active_t > 0.01 {
        painter.rect_filled(
            Rect::from_center_size(
                Pos2::new(pill.left() + 3.0, pill.center().y),
                Vec2::new(3.0, 8.0 + 12.0 * active_t),
            ),
            CornerRadius::same(2),
            Color32::from_rgba_unmultiplied(
                ACCENT.r(),
                ACCENT.g(),
                ACCENT.b(),
                (active_t * 255.0) as u8,
            ),
        );
    }
    let color = if active {
        ACCENT
    } else if resp.hovered() {
        GUI_TEXT
    } else {
        MUTED
    };
    // Contenu aligné à x=24 pour l'icône, libellé à x=58 ; léger glissement au survol.
    let dx = 2.0 * hover_t;
    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 24.0 + dx, rect.center().y - 8.0),
        Vec2::new(16.0, 16.0),
    );
    if let Some(t) = tex {
        painter.image(
            t.id(),
            icon_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            color,
        );
    } else {
        paint_nav_icon(painter, icon_rect, icon, color);
    }
    let label = crate::i18n::tr(label);
    painter.text(
        Pos2::new(rect.left() + 22.0 + 22.0 + 14.0 + dx, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        semibold(13.0),
        color,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Ligne de catégorie du sommaire de page (menu gauche repliable).
fn toc_section_row(ui: &mut Ui, title: &str, expanded: bool, has_children: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
    let painter = ui.painter().clone();
    if resp.hovered() || expanded {
        painter.rect_filled(
            rect.shrink2(Vec2::new(6.0, 2.0)),
            CornerRadius::same(6),
            Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, if expanded { 0x1A } else { 0x0D }),
        );
    }
    let color = if expanded {
        ACCENT
    } else if resp.hovered() {
        GUI_TEXT
    } else {
        GUI_TEXT
    };
    if has_children {
        let c = Pos2::new(rect.left() + 14.0, rect.center().y);
        let tri = if expanded {
            vec![
                Pos2::new(c.x - 4.0, c.y - 2.5),
                Pos2::new(c.x + 4.0, c.y - 2.5),
                Pos2::new(c.x, c.y + 3.0),
            ]
        } else {
            vec![
                Pos2::new(c.x - 2.5, c.y - 4.0),
                Pos2::new(c.x + 3.0, c.y),
                Pos2::new(c.x - 2.5, c.y + 4.0),
            ]
        };
        painter.add(egui::Shape::convex_polygon(
            tri,
            if expanded { ACCENT } else { MUTED },
            Stroke::NONE,
        ));
    }
    let label = crate::i18n::tr(title);
    let max_w = (rect.width() - 26.0 - 10.0).max(20.0);
    let label = truncate_to_width(ui, &label, semibold(12.5), max_w);
    painter.text(
        Pos2::new(rect.left() + 26.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        semibold(12.5),
        color,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Ligne de réglage dans une catégorie dépliée du sommaire de page.
fn toc_entry_row(ui: &mut Ui, label: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
    let painter = ui.painter().clone();
    if resp.hovered() {
        painter.rect_filled(
            rect.shrink2(Vec2::new(6.0, 1.0)),
            CornerRadius::same(5),
            Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 0x12),
        );
    }
    painter.vline(rect.left() + 18.0, rect.y_range(), Stroke::new(1.0, GUI_BORDER));
    let color = if resp.hovered() { ACCENT } else { MUTED };
    let label = crate::i18n::tr(label);
    let max_w = (rect.width() - 28.0 - 8.0).max(20.0);
    let label = truncate_to_width(ui, &label, egui::FontId::proportional(12.0), max_w);
    painter.text(
        Pos2::new(rect.left() + 28.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.0),
        color,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// Case à cocher Arctic Shelter (16x16, fond #0B0F13, coche 8x8 accent, coins carrés).
fn arctic_check(ui: &mut Ui, value: &mut bool, label: &str) -> bool {
    let label = crate::i18n::tr(label);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::click());
    let p = ui.painter().clone();
    let bx = Rect::from_min_size(Pos2::new(rect.left(), rect.center().y - 8.0), Vec2::new(16.0, 16.0));
    p.rect_filled(bx, CornerRadius::same(4), Color32::from_rgb(0x0B, 0x0F, 0x13));
    p.rect_stroke(bx, CornerRadius::same(4), Stroke::new(1.0, if *value { ACCENT } else { GUI_BORDER }), egui::StrokeKind::Inside);
    if *value {
        p.rect_filled(Rect::from_center_size(bx.center(), Vec2::new(8.0, 8.0)), CornerRadius::same(2), ACCENT);
    }
    p.text(
        Pos2::new(bx.right() + 6.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.0),
        GUI_TEXT,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        *value = !*value;
        true
    } else {
        false
    }
}

/// Interrupteur ArcticToggleSwitchStyle : 36x20 rayon 10, pouce 14 px,
/// coché = fond accent + pouce #11161B décalé de 16 px.
fn arctic_switch(ui: &mut Ui, value: &mut bool, label: &str) -> bool {
    let label = crate::i18n::tr(label);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
    let p = ui.painter().clone();
    let sw = Rect::from_min_size(Pos2::new(rect.left(), rect.center().y - 10.0), Vec2::new(36.0, 20.0));
    let border = if resp.hovered() || *value { ACCENT } else { GUI_BORDER };
    let bg = if *value { ACCENT } else { Color32::from_rgb(0x1E, 0x29, 0x3B) };
    p.rect_filled(sw, CornerRadius::same(10), bg);
    p.rect_stroke(sw, CornerRadius::same(10), Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let cx = if *value { sw.right() - 9.0 } else { sw.left() + 9.0 };
    let thumb_color = if *value { Color32::from_rgb(0x11, 0x16, 0x1B) } else { GUI_TEXT };
    p.circle_filled(Pos2::new(cx, sw.center().y), 7.0, thumb_color);
    p.text(
        Pos2::new(sw.right() + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.0),
        GUI_TEXT,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        *value = !*value;
        true
    } else {
        false
    }
}

/// Interrupteur compact 36x20 (sans libellé) pour les cartes plugin.
fn arctic_toggle(p: &egui::Painter, sw: Rect, value: bool, hovered: bool) {
    let border = if hovered || value { ACCENT } else { GUI_BORDER };
    let bg = if value { ACCENT } else { Color32::from_rgb(0x1E, 0x29, 0x3B) };
    p.rect_filled(sw, CornerRadius::same(10), bg);
    p.rect_stroke(sw, CornerRadius::same(10), Stroke::new(1.0, border), egui::StrokeKind::Inside);
    let cx = if value { sw.right() - 9.0 } else { sw.left() + 9.0 };
    let thumb_color = if value { Color32::from_rgb(0x11, 0x16, 0x1B) } else { GUI_TEXT };
    p.circle_filled(Pos2::new(cx, sw.center().y), 7.0, thumb_color);
}

/// Slider du thème Arctic : piste 4 px couleur bordure, pouce 12x20 accent.
/// ComboBox « Shortcut names max lines » (1..3) pour les conteneurs classiques.
fn shortcut_lines_combo(ui: &mut Ui, id_salt: &str, c: &mut Container) -> bool {
    let cur = c.shortcut_max_lines() as u32;
    let mut sel = cur;
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(crate::i18n::tr("Shortcut names max lines")).size(10.0).color(MUTED));
        egui::ComboBox::from_id_salt(id_salt)
            .width(90.0)
            .selected_text(format!("{} line{}", sel, if sel > 1 { "s" } else { "" }))
            .show_ui(ui, |ui| {
                for n in 1..=3u32 {
                    if ui
                        .selectable_label(sel == n, format!("{} line{}", n, if n > 1 { "s" } else { "" }))
                        .clicked()
                    {
                        sel = n;
                    }
                }
            });
    });
    if sel != cur {
        c.shortcut_lines = sel;
        c.two_line_shortcuts = sel > 1;
        true
    } else {
        false
    }
}

/// Theme pret a etre affiche dans l'apercu et applique a des conteneurs
/// (presets integres ou themes XAML personnalises).
#[derive(Clone)]
struct ThemeStyle {
    name: String,
    header: String,
    body: String,
    title: String,
    labels: String,
    border: String,
    corner: Option<f32>,
    gradient_end: Option<String>,
    gradient_angle: f32,
    header_gradient: bool,
    body_gradient: bool,
}

impl ThemeStyle {
    fn from_preset(t: &theme::Theme) -> Self {
        ThemeStyle {
            name: t.name.to_string(),
            header: t.header.to_string(),
            body: t.body.to_string(),
            title: t.title.to_string(),
            labels: t.labels.to_string(),
            border: t.border.to_string(),
            corner: None,
            gradient_end: None,
            gradient_angle: 0.0,
            header_gradient: false,
            body_gradient: false,
        }
    }

    fn from_custom(t: &theme::XamlTheme) -> Self {
        ThemeStyle {
            name: t.name.clone(),
            header: t.header.clone(),
            body: t.body.clone(),
            title: t.title.clone(),
            labels: t.labels.clone(),
            border: t.border.clone(),
            corner: Some(t.corner),
            gradient_end: t.gradient_end.clone(),
            gradient_angle: t.gradient_angle,
            header_gradient: t.header_gradient,
            body_gradient: t.body_gradient,
        }
    }

    fn preview_container(&self) -> Container {
        let mut c = Container::default();
        c.name = "Minecraft Castle".to_string();
        c.header_color = self.header.clone();
        c.body_color = self.body.clone();
        c.title_color = self.title.clone();
        c.labels_color = self.labels.clone();
        c.border_color = self.border.clone();
        c.gradient_end_color = self.gradient_end.clone();
        c.gradient_angle = self.gradient_angle;
        c.header_gradient_enabled = self.header_gradient;
        c.body_gradient_enabled = self.body_gradient;
        c.show_border = true;
        c.container_theme_name = self.name.clone();
        if let Some(cr) = self.corner {
            c.corner_radius = cr;
        }
        c
    }

    fn apply_to(&self, c: &mut Container) {
        c.header_color = self.header.clone();
        c.body_color = self.body.clone();
        c.title_color = self.title.clone();
        c.labels_color = self.labels.clone();
        c.border_color = self.border.clone();
        c.gradient_end_color = self.gradient_end.clone();
        c.gradient_angle = self.gradient_angle;
        c.header_gradient_enabled = self.header_gradient;
        c.body_gradient_enabled = self.body_gradient;
        if let Some(cr) = self.corner {
            c.corner_radius = cr;
        }
        c.container_theme_name = self.name.clone();
    }
}

fn theme_targets_container(c: &Container) -> bool {
    !c.is_curtain_mode
}

fn all_theme_styles() -> Vec<ThemeStyle> {
    let mut out: Vec<ThemeStyle> = theme::custom_themes()
        .iter()
        .map(ThemeStyle::from_custom)
        .collect();
    out.extend(theme::presets().iter().map(ThemeStyle::from_preset));
    out
}

fn container_type_label(c: &Container) -> &'static str {
    match c.default_type_key() {
        "android" => "Android Folder",
        "svg" => "SVG Button",
        "portal" => "Folder Portal",
        _ => "Container",
    }
}

fn container_type_label_tr(c: &Container) -> String {
    crate::i18n::tr(container_type_label(c))
}

/// Apercu schematique du conteneur par defaut du type selectionne dans la
/// page Defaults (memes couleurs, coins, en-tete, icones et tuile Android).
fn paint_default_preview(ui: &mut Ui, c: &Container) {
    let avail_w = ui.available_width();
    let area_w = avail_w.clamp(180.0, 380.0);
    let (area, _) = ui.allocate_exact_size(Vec2::new(avail_w, 220.0), Sense::hover());
    let p = ui.painter().clone();
    let frame = Rect::from_center_size(area.center(), Vec2::new(area_w, 205.0));
    p.rect_filled(frame, CornerRadius::same(10), Color32::from_rgb(0x0D, 0x12, 0x17));
    p.rect_stroke(
        frame,
        CornerRadius::same(10),
        Stroke::new(1.0, GUI_BORDER),
        egui::StrokeKind::Inside,
    );
    let op = (c.opacity.clamp(0.0, 100.0) / 100.0).clamp(0.0, 1.0);
    let text_op = op.max(0.30);
    let title_color = theme::parse_color(&c.title_color, text_op);
    let labels_color = theme::parse_color(&c.labels_color, text_op);
    let header_color = theme::parse_color(&c.header_color, op);
    let body_color = theme::parse_color(&c.body_color, op);
    let grad_end = c
        .gradient_end_color
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| theme::parse_color(s, op));

    if c.is_android_folder {
        let tile_size = 96.0f32;
        let label_h = if c.android_show_label { 18.0 } else { 0.0 };
        let tile = Rect::from_center_size(
            Pos2::new(frame.center().x, frame.center().y - label_h * 0.5),
            Vec2::splat(tile_size),
        );
        let rr = CornerRadius::same(c.android_tile_corner_radius.clamp(0.0, 43.0) as u8);
        let (start, end, grad) = super::android_tile_fill_colors(c, op);
        if grad {
            super::gradient_rounded_rect(&p, tile, rr, start, end, c.android_panel_gradient_angle);
        } else {
            p.rect_filled(tile, rr, start);
        }
        if c.android_tile_show_border {
            p.rect_stroke(
                tile,
                rr,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x40)),
                egui::StrokeKind::Inside,
            );
        }
        let gap = c.android_icon_gap.clamp(0.0, 20.0);
        let icon = c.android_icon_size.clamp(12.0, 30.0);
        let grid = icon * 3.0 + gap * 2.0;
        let origin = Pos2::new(tile.center().x - grid * 0.5, tile.center().y - grid * 0.5);
        for k in 0..9usize {
            let col = (k % 3) as f32;
            let row = (k / 3) as f32;
            let cell = Rect::from_min_size(
                Pos2::new(origin.x + col * (icon + gap), origin.y + row * (icon + gap)),
                Vec2::splat(icon),
            );
            let cell_rr = CornerRadius::same((icon * 0.28).clamp(2.0, 8.0) as u8);
            p.rect_filled(
                cell,
                cell_rr,
                Color32::from_rgba_unmultiplied(
                    labels_color.r(),
                    labels_color.g(),
                    labels_color.b(),
                    (labels_color.a() as f32 * 0.22) as u8,
                ),
            );
            p.rect_stroke(
                cell,
                cell_rr,
                Stroke::new(
                    1.0,
                    Color32::from_rgba_unmultiplied(
                        labels_color.r(),
                        labels_color.g(),
                        labels_color.b(),
                        (labels_color.a() as f32 * 0.35) as u8,
                    ),
                ),
                egui::StrokeKind::Inside,
            );
        }
        if c.android_show_label {
            let lbl_text = if c.name.trim().is_empty() {
                "Android Folder".to_string()
            } else {
                truncate_name(c.name.trim(), 18)
            };
            let gal = p.layout_no_wrap(lbl_text, egui::FontId::proportional(10.0), Color32::WHITE);
            let pill = Rect::from_center_size(
                Pos2::new(tile.center().x, tile.bottom() + 12.0),
                Vec2::new(gal.size().x + 14.0, gal.size().y + 6.0),
            );
            p.rect_filled(
                pill,
                CornerRadius::same(8),
                Color32::from_rgba_unmultiplied(0, 0, 0, 0xA6),
            );
            p.galley(
                Pos2::new(
                    pill.center().x - gal.size().x * 0.5,
                    pill.center().y - gal.size().y * 0.5,
                ),
                gal,
                Color32::WHITE,
            );
        }
        p.text(
            Pos2::new(frame.left() + 10.0, frame.bottom() - 11.0),
            Align2::LEFT_CENTER,
            crate::i18n::tr("Android Folder"),
            egui::FontId::proportional(10.0),
            MUTED,
        );
        return;
    }

    let card_w = (area_w - 48.0).clamp(160.0, 320.0);
    let card = Rect::from_center_size(Pos2::new(frame.center().x, frame.center().y), Vec2::new(card_w, 150.0));
    let radius = c.corner_radius.clamp(0.0, 30.0).round() as u8;
    let rr = CornerRadius::same(radius);
    if c.body_gradient_enabled {
        if let Some(ec) = grad_end {
            super::gradient_rounded_rect(&p, card, rr, body_color, ec, c.gradient_angle);
        } else {
            p.rect_filled(card, rr, body_color);
        }
    } else {
        p.rect_filled(card, rr, body_color);
    }
    let hdr_h = (c.collapsed_height * 0.55).clamp(20.0, 38.0);
    let hdr = Rect::from_min_size(card.min, Vec2::new(card.width(), hdr_h));
    let hdr_rr = CornerRadius { nw: radius, ne: radius, sw: 0, se: 0 };
    if c.header_gradient_enabled {
        if let Some(ec) = grad_end {
            super::gradient_rounded_rect(&p, hdr, hdr_rr, header_color, ec, c.gradient_angle);
        } else {
            p.rect_filled(hdr, hdr_rr, header_color);
        }
    } else {
        p.rect_filled(hdr, hdr_rr, header_color);
    }
    let mut left_inset = 8.0;
    let mut right_inset = 8.0;
    if c.show_hamburger {
        for k in 0..3 {
            let y = hdr.center().y - 4.0 + k as f32 * 4.0;
            p.line_segment(
                [
                    Pos2::new(hdr.left() + left_inset, y),
                    Pos2::new(hdr.left() + left_inset + 9.0, y),
                ],
                Stroke::new(1.2, title_color),
            );
        }
        left_inset += 16.0;
    }
    if c.show_collapse_button {
        let cx = hdr.right() - right_inset - 6.0;
        let cy = hdr.center().y;
        p.line_segment(
            [Pos2::new(cx - 3.0, cy - 2.0), Pos2::new(cx, cy + 2.0)],
            Stroke::new(1.2, title_color),
        );
        p.line_segment(
            [Pos2::new(cx, cy + 2.0), Pos2::new(cx + 3.0, cy - 2.0)],
            Stroke::new(1.2, title_color),
        );
        right_inset += 14.0;
    }
    if c.show_search {
        let cx = hdr.right() - right_inset - 6.0;
        let cy = hdr.center().y;
        let r = 3.5;
        p.circle_stroke(Pos2::new(cx, cy), r, Stroke::new(1.1, title_color));
        p.line_segment(
            [
                Pos2::new(cx + r * 0.7, cy + r * 0.7),
                Pos2::new(cx + r * 1.6, cy + r * 1.6),
            ],
            Stroke::new(1.1, title_color),
        );
        right_inset += 14.0;
    }
    if c.show_title {
        let title_text = if c.name.trim().is_empty() {
            "Container".to_string()
        } else {
            truncate_name(c.name.trim(), 24)
        };
        let font = egui::FontId::new(
            (c.title_font_size.clamp(8.0, 20.0) + 2.0).min(18.0),
            egui::FontFamily::Proportional,
        );
        let (pos, align) = match c.title_alignment.as_str() {
            "Left" => (
                Pos2::new(hdr.left() + left_inset, hdr.center().y),
                Align2::LEFT_CENTER,
            ),
            "Right" => (
                Pos2::new(hdr.right() - right_inset, hdr.center().y),
                Align2::RIGHT_CENTER,
            ),
            _ => (hdr.center(), Align2::CENTER_CENTER),
        };
        p.text(pos, align, title_text, font, title_color);
    }
    let inner = Rect::from_min_max(
        Pos2::new(card.left() + 10.0, hdr.bottom() + 8.0),
        Pos2::new(card.right() - 10.0, card.bottom() - 8.0),
    );
    if c.view_mode == "Details" || c.view_mode == "DetailsDate" {
        let row_h = 16.0;
        for r in 0..3 {
            let top = inner.top() + r as f32 * (row_h + 4.0);
            if top + row_h > inner.bottom() {
                break;
            }
            let dot = Rect::from_min_size(Pos2::new(inner.left(), top + 2.0), Vec2::splat(11.0));
            p.rect_filled(
                dot,
                CornerRadius::same(3),
                Color32::from_rgba_unmultiplied(
                    labels_color.r(),
                    labels_color.g(),
                    labels_color.b(),
                    (labels_color.a() as f32 * 0.5) as u8,
                ),
            );
            let line = Rect::from_min_size(
                Pos2::new(dot.right() + 6.0, top + 4.0),
                Vec2::new((inner.width() * 0.55).max(20.0), 6.0),
            );
            p.rect_filled(
                line,
                CornerRadius::same(3),
                Color32::from_rgba_unmultiplied(
                    labels_color.r(),
                    labels_color.g(),
                    labels_color.b(),
                    (labels_color.a() as f32 * 0.35) as u8,
                ),
            );
        }
    } else {
        let icon_s = c.shortcut_icon_size.clamp(18.0, 48.0) * 0.55;
        let cell = icon_s + 16.0;
        let cols = ((inner.width() / cell).floor() as usize).clamp(1, 4);
        let rows = ((inner.height() / (cell + 4.0)).floor() as usize).clamp(1, 2);
        for r in 0..rows {
            for col in 0..cols {
                if r * cols + col >= 8 {
                    break;
                }
                let x = inner.left() + col as f32 * cell;
                let y = inner.top() + r as f32 * (cell + 4.0);
                let ib = Rect::from_min_size(Pos2::new(x, y), Vec2::new(icon_s, icon_s));
                let ib_rr = CornerRadius::same((icon_s * 0.2).clamp(2.0, 8.0) as u8);
                p.rect_filled(
                    ib,
                    ib_rr,
                    Color32::from_rgba_unmultiplied(
                        labels_color.r(),
                        labels_color.g(),
                        labels_color.b(),
                        (labels_color.a() as f32 * 0.18) as u8,
                    ),
                );
                let label = Rect::from_min_size(
                    Pos2::new(x, ib.bottom() + 3.0),
                    Vec2::new(icon_s, 4.0),
                );
                p.rect_filled(
                    label,
                    CornerRadius::same(2),
                    Color32::from_rgba_unmultiplied(
                        labels_color.r(),
                        labels_color.g(),
                        labels_color.b(),
                        (labels_color.a() as f32 * 0.45) as u8,
                    ),
                );
            }
        }
    }
    if c.show_border {
        let bcol = theme::parse_color(&c.border_color, 1.0);
        p.rect_stroke(card, rr, Stroke::new(1.0, bcol), egui::StrokeKind::Inside);
    }
    p.text(
        Pos2::new(frame.left() + 10.0, frame.bottom() - 11.0),
        Align2::LEFT_CENTER,
        container_type_label_tr(c),
        egui::FontId::proportional(10.0),
        MUTED,
    );
}

fn arctic_slider(ui: &mut Ui, value: &mut f32, min: f32, max: f32, label: &str) -> bool {
    let label = crate::i18n::tr(label);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).size(10.0).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let decimals = if max - min <= 2.0 { 2 } else { 0 };
            ui.label(egui::RichText::new(format!("{:.*}", decimals, *value)).size(10.0).color(MUTED));
        });
    });
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click_and_drag());
    let p = ui.painter().clone();
    let track = Rect::from_min_max(
        Pos2::new(rect.left() + 6.0, rect.center().y - 2.0),
        Pos2::new(rect.right() - 6.0, rect.center().y + 2.0),
    );
    p.rect_filled(track, CornerRadius::same(2), GUI_BORDER);
    let t = ((*value - min) / (max - min).max(0.0001)).clamp(0.0, 1.0);
    let hx = track.left() + track.width() * t;
    p.rect_filled(
        Rect::from_min_max(Pos2::new(track.left(), track.top()), Pos2::new(hx, track.bottom())),
        CornerRadius::same(2),
        Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 0x60),
    );
    let thumb = Rect::from_center_size(Pos2::new(hx, rect.center().y), Vec2::new(12.0, 20.0));
    p.rect_filled(thumb, CornerRadius::same(6), ACCENT);
    let mut changed = false;
    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let nt = ((pos.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0);
            *value = min + nt * (max - min);
            changed = true;
        }
    }
    changed
}

fn field_label(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(crate::i18n::tr(text)).size(10.0).color(MUTED));
}

fn section_label(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(crate::i18n::tr(text)).size(12.0).strong().color(ACCENT));
}

/// Carte de page du dashboard : Border CornerRadius=8, Padding=20, marge basse 12.
fn arctic_card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    // Largeur imposée par la page (la carte ne doit jamais s'élargir au-delà
    // et passer sous le panneau latéral quand un enfant est trop large).
    let outer_w = ui.available_width();
    let inner_w = (outer_w - 40.0).max(120.0);
    let resp = Frame::new()
        .fill(GUI_CARD)
        .stroke(Stroke::new(1.0, GUI_BORDER))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.set_max_width(inner_w);
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
            add(ui);
        });
    let card_title = ui
        .ctx()
        .data(|d| d.get_temp::<String>(Id::new("dash_card_title")))
        .unwrap_or_default();
    if !card_title.is_empty() {
        ui.ctx().data_mut(|d| d.remove::<String>(Id::new("dash_card_title")));
        dash_card_fx(ui, &card_title, resp.response.rect);
    }
    ui.add_space(12.0);
}

/// Effet de navigation : scroll vers la carte ciblée (recherche globale/sidebar).
fn dash_card_fx(ui: &mut Ui, title: &str, rect: Rect) {
    let target = ui.ctx().data(|d| d.get_temp::<String>(Id::new("dash_scroll_target")));
    if let Some(t) = target {
        if t.eq_ignore_ascii_case(title) {
            ui.scroll_to_rect_animation(
                rect,
                Some(egui::Align::Center),
                egui::style::ScrollAnimation::none(),
            );
            ui.ctx().data_mut(|d| d.remove::<String>(Id::new("dash_scroll_target")));
            ui.ctx().request_repaint();
        }
    }
}

/// Retrouve le rectangle du libellé exact d'un réglage dans les shapes peintes
/// par la page (après le titre de la carte `section`).
fn dash_text_rect_in_shapes(
    ctx: &egui::Context,
    layer: egui::LayerId,
    start: usize,
    section: &str,
    label: &str,
) -> Option<Rect> {
    ctx.graphics(|g| {
        let list = g.get(layer)?;
        let entries: Vec<&egui::epaint::ClippedShape> = list.all_entries().skip(start).collect();
        let text_of = |cs: &egui::epaint::ClippedShape| -> Option<(String, Rect)> {
            if let egui::Shape::Text(ts) = &cs.shape {
                let txt = ts.galley.text().trim().to_lowercase();
                if txt.is_empty() {
                    return None;
                }
                let rect = Rect::from_min_size(ts.pos, ts.galley.size());
                Some((txt, rect))
            } else {
                None
            }
        };
        let mut card_idx = 0usize;
        if !section.is_empty() {
            for (i, cs) in entries.iter().enumerate() {
                if let Some((txt, _)) = text_of(cs) {
                    if txt == section {
                        card_idx = i;
                        break;
                    }
                }
            }
        }
        let mut best: Option<(u8, Rect)> = None;
        for cs in entries.iter().skip(card_idx) {
            if let Some((txt, rect)) = text_of(cs) {
                let score = if txt == label {
                    10
                } else if txt.contains(label) {
                    8
                } else if label.contains(&txt) && txt.len() >= 4 {
                    5
                } else {
                    0
                };
                if score > 0 && best.map_or(true, |(s, _)| score > s) {
                    best = Some((score, rect));
                    if score == 10 {
                        break;
                    }
                }
            }
        }
        best.map(|(_, r)| r)
    })
}

fn card_title(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(crate::i18n::tr(text)).size(16.0).strong().color(ACCENT));
    ui.add_space(8.0);
}

/// Vrai si la carte/section doit être affichée avec la recherche locale active.
fn dash_section_visible(ui: &Ui, title: &str) -> bool {
    let visible = ui
        .ctx()
        .data(|d| d.get_temp::<Vec<String>>(Id::new("dash_visible_sections")));
    match visible {
        None => true,
        Some(list) => list.iter().any(|s| s.eq_ignore_ascii_case(title)),
    }
}

fn dash_any_section_visible(ui: &Ui, titles: &[&str]) -> bool {
    let visible = ui
        .ctx()
        .data(|d| d.get_temp::<Vec<String>>(Id::new("dash_visible_sections")));
    match visible {
        None => true,
        Some(list) => titles
            .iter()
            .any(|t| list.iter().any(|s| s.eq_ignore_ascii_case(t))),
    }
}

/// Carte filtrée par la recherche locale : masque toute carte sans rapport.
fn arctic_card_if(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    if !dash_section_visible(ui, title) {
        return;
    }
    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new("dash_card_title"), title.to_string()));
    arctic_card(ui, |ui| {
        card_title(ui, title);
        add(ui);
    });
}

/// Carte avec titre déjà dessiné par son contenu : filtrée + scroll/highlight.
fn arctic_card_named(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    if !dash_section_visible(ui, title) {
        return;
    }
    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new("dash_card_title"), title.to_string()));
    arctic_card(ui, add);
}

fn arctic_text_edit(ui: &mut Ui, buf: &mut String, width: f32, hint: &str) -> bool {
    let hint = crate::i18n::tr(hint);
    ui.scope(|ui| {
        ui.visuals_mut().extreme_bg_color = Color32::from_rgb(0x1F, 0x27, 0x31);
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x2D, 0x3A, 0x4B));
        ui.visuals_mut().widgets.inactive.fg_stroke = Stroke::new(1.0, GUI_TEXT);
        ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        ui.visuals_mut().widgets.hovered.fg_stroke = Stroke::new(1.0, GUI_TEXT);
        let resp = ui.add(egui::TextEdit::singleline(buf).desired_width(width).hint_text(&hint));
        let mut ch = resp.changed();
        ch |= crate::app::textedit::context_menu(ui, &resp, buf, false);
        ch
    })
    .inner
}

/// Grille de 10 pastilles de couleur (UniformGrid Columns=11 du XAML).
fn color_swatches(ui: &mut Ui, current: &mut String) -> bool {
    const SWATCHES: [(&str, &str); 10] = [
        ("#000000", "#FF000000"),
        ("#1E3A5F", "#FF1E3A5F"),
        ("#3A1E5F", "#FF3A1E5F"),
        ("#1E4A3A", "#FF1E4A3A"),
        ("#5F4E1E", "#FF5F4E1E"),
        ("#5F2D1E", "#FF5F2D1E"),
        ("#4A1E3A", "#FF4A1E3A"),
        ("#1E4A5F", "#FF1E4A5F"),
        ("#151515", "#FF151515"),
        ("#1A1A2E", "#FF1A1A2E"),
    ];
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
        for (display, val) in SWATCHES {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(20.0, 24.0), Sense::click());
            let p = ui.painter().clone();
            p.rect_filled(rect, CornerRadius::same(3), theme::parse_color(display, 1.0));
            let is_cur = current.eq_ignore_ascii_case(val);
            if is_cur {
                p.rect_stroke(rect, CornerRadius::same(3), Stroke::new(2.0, ACCENT), egui::StrokeKind::Inside);
            } else if resp.hovered() {
                p.rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, ACCENT), egui::StrokeKind::Inside);
            }
            if resp.clicked() {
                *current = val.to_string();
                changed = true;
            }
        }
    });
    changed
}

fn hex_field(ui: &mut Ui, label: &str, value: &mut String) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        if !label.is_empty() {
            ui.label(egui::RichText::new(label).size(10.0).color(Color32::from_rgb(0x52, 0x64, 0x75)));
        }
        // Picker visuel (pastille cliquable : carré SV, teinte, alpha, RVB) en plus
        // du champ hexadécimal éditable.
        let mut col = theme::parse_color(value, 1.0);
        let resp = egui::color_picker::color_edit_button_srgba(
            ui,
            &mut col,
            egui::color_picker::Alpha::BlendOrAdditive,
        );
        if resp.changed() {
            let [r, g, b, a] = col.to_srgba_unmultiplied();
            *value = if a == 255 {
                format!("#FF{:02X}{:02X}{:02X}", r, g, b)
            } else {
                format!("#{:02X}{:02X}{:02X}{:02X}", a, r, g, b)
            };
            changed = true;
        }
        let resp = ui.add(egui::TextEdit::singleline(value).desired_width(110.0));
        changed |= resp.changed();
        changed |= crate::app::textedit::context_menu(ui, &resp, value, false);
    });
    changed
}

/// Editeur complet du theme de raccourcis : choix du theme (ou custom / off /
/// herite du global), color picker, hex, teinte, saturation et luminosite.
#[allow(clippy::too_many_arguments)]
fn shortcut_theme_editor(
    ui: &mut Ui,
    id_salt: &str,
    theme_key: &mut String,
    custom_color: &mut String,
    hue: &mut f32,
    saturation: &mut f32,
    brightness: &mut f32,
    allow_inherit: bool,
) -> bool {
    let mut changed = false;
    let cur = theme_key.trim().to_ascii_lowercase();
    let selected_label = if cur.is_empty() {
        if allow_inherit {
            crate::i18n::tr("Use global").to_string()
        } else {
            "Default".to_string()
        }
    } else if cur == "off" {
        crate::i18n::tr("Off").to_string()
    } else if cur == "custom" {
        crate::i18n::tr("Custom").to_string()
    } else {
        theme::shortcut_themes()
            .into_iter()
            .find(|t| t.key == cur && !t.key.is_empty())
            .map(|t| t.name.to_string())
            .unwrap_or_else(|| "Default".to_string())
    };
    egui::ComboBox::from_id_salt(id_salt)
        .width(220.0)
        .selected_text(selected_label)
        .show_ui(ui, |ui| {
            let reset_adj = |hue: &mut f32, sat: &mut f32, bright: &mut f32| {
                *hue = 0.0;
                *sat = 0.0;
                *bright = 0.0;
            };
            if allow_inherit {
                if ui
                    .selectable_label(cur.is_empty(), crate::i18n::tr("Use global"))
                    .clicked()
                {
                    *theme_key = String::new();
                    reset_adj(hue, saturation, brightness);
                    changed = true;
                }
                if ui
                    .selectable_label(cur == "off", crate::i18n::tr("Off"))
                    .clicked()
                {
                    *theme_key = "off".to_string();
                    reset_adj(hue, saturation, brightness);
                    changed = true;
                }
            } else if ui.selectable_label(cur.is_empty(), "Default").clicked() {
                *theme_key = String::new();
                reset_adj(hue, saturation, brightness);
                changed = true;
            }
            for st in theme::shortcut_themes() {
                if st.key.is_empty() || st.key == "custom" {
                    continue;
                }
                if ui
                    .selectable_label(cur == st.key, st.name)
                    .clicked()
                {
                    *theme_key = st.key.to_string();
                    reset_adj(hue, saturation, brightness);
                    changed = true;
                }
            }
            if ui
                .selectable_label(cur == "custom", crate::i18n::tr("Custom"))
                .clicked()
            {
                *theme_key = "custom".to_string();
                reset_adj(hue, saturation, brightness);
                changed = true;
            }
        });
    let mut base = theme::shortcut_base_color(theme_key, custom_color).unwrap_or_else(|| {
        if custom_color.trim().is_empty() {
            theme::parse_color(theme::CUSTOM_SHORTCUT_COLOR, 1.0)
        } else {
            theme::parse_color(custom_color, 1.0)
        }
    });
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(crate::i18n::tr("Shortcut color"))
                .size(10.0)
                .color(Color32::from_rgb(0x52, 0x64, 0x75)),
        );
        let resp = egui::color_picker::color_edit_button_srgba(
            ui,
            &mut base,
            egui::color_picker::Alpha::Opaque,
        );
        if resp.changed() {
            let [r, g, b, _] = base.to_srgba_unmultiplied();
            *custom_color = format!("#{:02X}{:02X}{:02X}", r, g, b);
            *theme_key = "custom".to_string();
            changed = true;
        }
        let cur_now = theme_key.trim().to_ascii_lowercase();
        let is_custom_key = cur_now == "custom" || cur_now.starts_with('#');
        let mut hex = if is_custom_key {
            custom_color.clone()
        } else {
            format!("#{:02X}{:02X}{:02X}", base.r(), base.g(), base.b())
        };
        let hex_resp = ui.add(egui::TextEdit::singleline(&mut hex).desired_width(80.0));
        if hex_resp.changed() {
            *custom_color = hex;
            *theme_key = "custom".to_string();
            changed = true;
        }
    });
    changed |= arctic_slider(ui, hue, -180.0, 180.0, "Hue");
    changed |= arctic_slider(ui, saturation, -100.0, 100.0, "Saturation");
    changed |= arctic_slider(ui, brightness, -100.0, 100.0, "Brightness");
    if ui.button(crate::i18n::tr("Reset")).clicked() {
        *hue = 0.0;
        *saturation = 0.0;
        *brightness = 0.0;
        changed = true;
    }
    changed
}

fn auto_color_field(ui: &mut Ui, label: &str, value: &mut String, hint: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(crate::i18n::tr(label));
        let mut col = if value.trim().is_empty() {
            Color32::from_rgb(0x7D, 0xD3, 0xFC)
        } else {
            theme::parse_color(value, 1.0)
        };
        let resp = egui::color_picker::color_edit_button_srgba(
            ui,
            &mut col,
            egui::color_picker::Alpha::Opaque,
        );
        if resp.changed() {
            let [r, g, b, _a] = col.to_srgba_unmultiplied();
            *value = format!("#FF{:02X}{:02X}{:02X}", r, g, b);
            changed = true;
        }
        let resp = ui.add(
            egui::TextEdit::singleline(value)
                .desired_width(110.0)
                .hint_text(hint),
        );
        changed |= resp.changed();
        changed |= crate::app::textedit::context_menu(ui, &resp, value, false);
    });
    changed
}

fn custom_str(g: &GadgetInstance, key: &str) -> String {
    g.custom.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string()
}

fn np_bar_custom_set(
    settings: &mut crate::core::config::Settings,
    key: &str,
    val: serde_json::Value,
) {
    if !settings.nowplaying_bar_custom.is_object() {
        settings.nowplaying_bar_custom = serde_json::json!({});
    }
    settings.nowplaying_bar_custom[key] = val;
}

fn custom_set(g: &mut GadgetInstance, key: &str, val: serde_json::Value) {
    if !g.custom.is_object() {
        g.custom = serde_json::json!({});
    }
    g.custom[key] = val;
}

/// Bouton rond 40x40 avec icone blanche teintee (GitHub / Buy Me a Coffee).
fn round_icon_button(
    ui: &mut Ui,
    tex: Option<&egui::TextureHandle>,
    hover_bg: Color32,
    hover_border: Color32,
    icon_tint: Color32,
    tooltip: &str,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(40.0, 40.0), Sense::click());
    let hovered = resp.hovered();
    let p = ui.painter();
    p.rect_filled(
        rect,
        CornerRadius::same(20),
        if hovered { hover_bg } else { GUI_CARD },
    );
    p.rect_stroke(
        rect,
        CornerRadius::same(20),
        Stroke::new(1.0, if hovered { hover_border } else { GUI_BORDER }),
        egui::StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(20.0));
    if let Some(t) = tex {
        p.image(
            t.id(),
            icon_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            icon_tint,
        );
    } else {
        p.circle_stroke(icon_rect.center(), 8.0, Stroke::new(1.5, icon_tint));
    }
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.on_hover_text(tooltip).clicked()
}

/// Image texturee decoupee en cercle (avatar contributeur).
fn paint_avatar_circle(
    painter: &egui::Painter,
    tex: &egui::TextureHandle,
    center: Pos2,
    radius: f32,
) {
    const SEG: usize = 32;
    let mut mesh = egui::epaint::Mesh::with_texture(tex.id());
    let center_idx = mesh.vertices.len() as u32;
    mesh.vertices.push(egui::epaint::Vertex {
        pos: center,
        uv: Pos2::new(0.5, 0.5),
        color: Color32::WHITE,
    });
    for i in 0..SEG {
        let a = i as f32 / SEG as f32 * std::f32::consts::TAU;
        let (dx, dy) = (a.cos(), a.sin());
        mesh.vertices.push(egui::epaint::Vertex {
            pos: center + Vec2::new(dx, dy) * radius,
            uv: Pos2::new(0.5 + 0.5 * dx, 0.5 + 0.5 * dy),
            color: Color32::WHITE,
        });
    }
    for i in 0..SEG {
        let a = center_idx + 1 + i as u32;
        let b = center_idx + 1 + ((i + 1) % SEG) as u32;
        mesh.indices.extend_from_slice(&[center_idx, a, b]);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Carte contributeur 84x88 : avatar rond 48 px + login centre.
fn contributor_card(ui: &mut Ui, login: &str, tex: Option<&egui::TextureHandle>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(84.0, 88.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(6), GUI_BG);
    p.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, GUI_BORDER),
        egui::StrokeKind::Inside,
    );
    let center = Pos2::new(rect.center().x, rect.top() + 8.0 + 24.0);
    let radius = 24.0;
    if let Some(t) = tex {
        paint_avatar_circle(&p, t, center, radius);
    } else {
        p.circle_filled(center, radius, Color32::from_rgb(0x25, 0x33, 0x42));
        let initial: String = login.chars().take(1).collect();
        p.text(center, Align2::CENTER_CENTER, initial, semibold(16.0), GUI_TEXT);
    }
    p.circle_stroke(center, radius, Stroke::new(1.0, GUI_BORDER));
    p.text(
        Pos2::new(rect.center().x, rect.bottom() - 12.0),
        Align2::CENTER_CENTER,
        login,
        egui::FontId::proportional(11.0),
        GUI_TEXT,
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PluginKind {
    Gadget(GadgetKind),
    Island,
    Macro,
    Ambient,
}

#[derive(Clone, Copy)]
struct PluginDef {
    kind: PluginKind,
    key: &'static str,
    name: &'static str,
    version: &'static str,
    author: &'static str,
    desc: &'static str,
    widget: &'static str,
}

fn plugin_defs() -> [PluginDef; 9] {
    [
        PluginDef {
            kind: PluginKind::Gadget(GadgetKind::Clock),
            key: "Clock",
            name: "Digital Clock Gadget",
            version: "1.0.0",
            author: "Palisades Team",
            desc: "Adds a clean, glowing digital clock and date widget to your desktop overlay.",
            widget: "Digital Clock",
        },
        PluginDef {
            kind: PluginKind::Gadget(GadgetKind::Sysmon),
            key: "Sysmon",
            name: "System Resource Monitor",
            version: "1.0.0",
            author: "Palisades Team",
            desc: "Displays live system-wide CPU and RAM utilization statistics.",
            widget: "System Monitor",
        },
        PluginDef {
            kind: PluginKind::Gadget(GadgetKind::PostIt),
            key: "PostIt",
            name: "Post-it Note Gadget",
            version: "1.0.0",
            author: "Palisades Team",
            desc: "A premium sticky note gadget supporting rich text formatting, alignment, custom text and background colors.",
            widget: "Post-it Note",
        },
        PluginDef {
            kind: PluginKind::Gadget(GadgetKind::NowPlaying),
            key: "NowPlaying",
            name: "Now Playing",
            version: "1.0.0",
            author: "Palisades Team",
            desc: "Displays the currently playing media with album art and playback controls.",
            widget: "Now Playing",
        },
        PluginDef {
            kind: PluginKind::Gadget(GadgetKind::Radio),
            key: "Radio",
            name: "Radio",
            version: "1.0.0",
            author: "Palisades Team",
            desc: "Live web radio widget (Radio Browser, 40k+ stations, no key needed).",
            widget: "Radio",
        },
        PluginDef {
            kind: PluginKind::Gadget(GadgetKind::Football),
            key: "Football",
            name: "Football",
            version: "1.0.0",
            author: "Palisades Team",
            desc: "Live scores and upcoming matches for your favorite teams and leagues (ESPN, no key needed).",
            widget: "Football",
        },
        PluginDef {
            kind: PluginKind::Island,
            key: crate::core::config::PLUGIN_ISLAND,
            name: "Dynamic Island",
            version: "1.0.0",
            author: "Palisades Team",
            desc: "Floating pill hosting your widgets (Now Playing, Clock, System...). Disabled by default; enable this plugin to show Dynamic Island.",
            widget: "",
        },
        PluginDef {
            kind: PluginKind::Macro,
            key: crate::core::config::PLUGIN_MACRO,
            name: "Macro",
            version: "1.0.0",
            author: "Palisades Team",
            desc: "Record a hotkey (key combination or single key) to open an app, shortcut, folder, URL or run a command. Disabled by default.",
            widget: "",
        },
        PluginDef {
            kind: PluginKind::Ambient,
            key: crate::core::config::PLUGIN_AMBIENT,
            name: "Ambient Scene",
            version: "1.0.0",
            author: "Palisades Team",
            desc: "Full-screen procedural ambience (rain, thunderstorm, fog, aurora, snow, starfield, embers) with custom texts and a now playing card. Overlay background or fullscreen on the monitor of your choice. Disabled by default.",
            widget: "",
        },
    ]
}

struct AmbientSceneParams<'a> {
    backdrop_color: &'a mut String,
    backdrop_opacity: &'a mut f32,
    intensity: &'a mut f32,
    speed: &'a mut f32,
    wind: &'a mut f32,
    tint_color: &'a mut String,
    secondary_color: &'a mut String,
    show_clouds: &'a mut bool,
    show_stars: &'a mut bool,
    transparent_bg: &'a mut bool,
    aurora_ribbons: &'a mut f32,
    vignette: &'a mut f32,
    fx_x: &'a mut f32,
    fx_y: &'a mut f32,
    fx_w: &'a mut f32,
    fx_h: &'a mut f32,
}

/// Reglages communs d'une scene (globaux ou scene custom).
fn ambient_scene_options_ui(ui: &mut Ui, p: AmbientSceneParams<'_>) -> bool {
    let mut changed = false;
    let lbl = crate::i18n::tr("Backdrop color");
    changed |= hex_field(ui, &lbl, p.backdrop_color);
    changed |= arctic_slider(ui, p.backdrop_opacity, 0.0, 100.0, "Backdrop opacity");
    changed |= arctic_slider(ui, p.intensity, 0.0, 100.0, "Intensity");
    changed |= arctic_slider(ui, p.speed, 10.0, 300.0, "Speed");
    changed |= arctic_slider(ui, p.wind, -100.0, 100.0, "Wind");
    let lbl = crate::i18n::tr("Tint color");
    changed |= hex_field(ui, &lbl, p.tint_color);
    let lbl = crate::i18n::tr("Secondary color");
    changed |= hex_field(ui, &lbl, p.secondary_color);
    changed |= arctic_switch(ui, p.show_clouds, "Show clouds");
    changed |= arctic_switch(ui, p.show_stars, "Show stars");
    changed |= arctic_switch(
        ui,
        p.transparent_bg,
        "Transparent background (keep wallpaper)",
    );
    changed |= arctic_slider(ui, p.aurora_ribbons, 1.0, 5.0, "Aurora ribbons");
    changed |= arctic_slider(ui, p.vignette, 0.0, 100.0, "Vignette");
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(crate::i18n::tr("Effect area (% of screen)"))
            .size(11.0)
            .color(MUTED),
    );
    changed |= arctic_slider(ui, p.fx_x, 0.0, 90.0, "Effect X (%)");
    changed |= arctic_slider(ui, p.fx_y, 0.0, 90.0, "Effect Y (%)");
    changed |= arctic_slider(ui, p.fx_w, 5.0, 100.0, "Effect width (%)");
    changed |= arctic_slider(ui, p.fx_h, 5.0, 100.0, "Effect height (%)");
    changed
}

fn config_path_label(key: &str) -> String {
    match key {
        "containers" => crate::i18n::tr("Containers"),
        "gadgets" => crate::i18n::tr("Gadgets"),
        "snapshots" => crate::i18n::tr("Snapshots"),
        "discord" => crate::i18n::tr("Discord Rich Presence"),
        "settings" => crate::i18n::tr("Settings"),
        "defaults" => crate::i18n::tr("Default container"),
        "type_defaults" => crate::i18n::tr("Container type defaults"),
        "desktop_icon_positions" => crate::i18n::tr("Desktop icon positions"),
        "macros" => crate::i18n::tr("Macros"),
        other => other.replace('_', " "),
    }
}

fn settings_group_label(group: &str) -> String {
    match group {
        "general" => crate::i18n::tr("General"),
        "ambient" => crate::i18n::tr("Ambient Scene"),
        "island" => crate::i18n::tr("Dynamic Island"),
        "nowplaying" => crate::i18n::tr("Now Playing"),
        "football" => crate::i18n::tr("Football"),
        "radio" => crate::i18n::tr("Radio"),
        "gui" => crate::i18n::tr("GUI"),
        "desk" => crate::i18n::tr("Desktop"),
        "macro" => crate::i18n::tr("Macros"),
        other => other.to_string(),
    }
}

/// Checklist generique des chemins de config (export/import selectifs).
/// Les chemins viennent du JSON de la config : tout nouveau champ ou section
/// apparait automatiquement, sans code dedie.
fn config_selection_ui(
    ui: &mut Ui,
    paths: &[String],
    excluded: &mut std::collections::HashSet<String>,
    salt: &str,
) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        if ui.button(crate::i18n::tr("All")).clicked() {
            excluded.clear();
            changed = true;
        }
        if ui.button(crate::i18n::tr("None")).clicked() {
            for p in paths {
                excluded.insert(p.clone());
            }
            changed = true;
        }
    });
    egui::ScrollArea::vertical()
        .id_salt(salt)
        .max_height(190.0)
        .show(ui, |ui| {
            for p in paths.iter().filter(|p| !p.contains('.')) {
                let mut on = !excluded.contains(p);
                if ui.checkbox(&mut on, config_path_label(p)).changed() {
                    if on {
                        excluded.remove(p);
                    } else {
                        excluded.insert(p.clone());
                    }
                    changed = true;
                }
            }
            let settings_paths: Vec<String> = paths
                .iter()
                .filter(|p| p.starts_with("settings."))
                .cloned()
                .collect();
            if !settings_paths.is_empty() {
                let on_count = settings_paths
                    .iter()
                    .filter(|p| !excluded.contains(*p))
                    .count();
                let mut all_on = on_count == settings_paths.len();
                if ui
                    .checkbox(
                        &mut all_on,
                        format!("{} ({}/{})", crate::i18n::tr("Settings"), on_count, settings_paths.len()),
                    )
                    .changed()
                {
                    if all_on {
                        for p in &settings_paths {
                            excluded.remove(p);
                        }
                    } else {
                        for p in &settings_paths {
                            excluded.insert(p.clone());
                        }
                    }
                    changed = true;
                }
                let mut groups: std::collections::BTreeMap<String, Vec<String>> =
                    std::collections::BTreeMap::new();
                for p in &settings_paths {
                    let field = p.strip_prefix("settings.").unwrap_or(p);
                    let group = match field.split_once('_') {
                        Some((g, _)) => g.to_string(),
                        None => "general".to_string(),
                    };
                    groups.entry(group).or_default().push(p.clone());
                }
                for (group, gpaths) in groups {
                    let enabled = gpaths.iter().filter(|p| !excluded.contains(*p)).count();
                    ui.collapsing(
                        format!("{} ({}/{})", settings_group_label(&group), enabled, gpaths.len()),
                        |ui| {
                            let mut gall = enabled == gpaths.len();
                            if ui.checkbox(&mut gall, crate::i18n::tr("All")).changed() {
                                if gall {
                                    for p in &gpaths {
                                        excluded.remove(p);
                                    }
                                } else {
                                    for p in &gpaths {
                                        excluded.insert(p.clone());
                                    }
                                }
                                changed = true;
                            }
                            for p in &gpaths {
                                let field = p.strip_prefix("settings.").unwrap_or(p);
                                let mut on = !excluded.contains(p);
                                if ui.checkbox(&mut on, field).changed() {
                                    if on {
                                        excluded.remove(p);
                                    } else {
                                        excluded.insert(p.clone());
                                    }
                                    changed = true;
                                }
                            }
                        },
                    );
                }
            }
        });
    changed
}

const MACRO_ACTIONS: [(&str, &str); 6] = [
        ("app", "Application"),
        ("shortcut", "Shortcut / File"),
        ("folder", "Folder"),
        ("url", "URL"),
        ("command", "Command"),
        ("text", "Text to paste"),
    ];

    fn macro_action_label(key: &str) -> &'static str {
        MACRO_ACTIONS
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, l)| *l)
            .unwrap_or("Application")
    }

    fn macro_target_hint(action: &str) -> &'static str {
        match action {
            "shortcut" => "C:\\path\\shortcut.lnk",
            "folder" => "C:\\path\\folder",
            "url" => "https://example.com",
            "command" => "echo hello",
            "text" => "Text to paste",
            _ => "C:\\path\\app.exe",
        }
    }

    fn macro_key_name(key: egui::Key) -> Option<String> {
        let raw = format!("{:?}", key);
        let s = match raw.as_str() {
            "Num0" => "0".to_string(),
            "Num1" => "1".to_string(),
            "Num2" => "2".to_string(),
            "Num3" => "3".to_string(),
            "Num4" => "4".to_string(),
            "Num5" => "5".to_string(),
            "Num6" => "6".to_string(),
            "Num7" => "7".to_string(),
            "Num8" => "8".to_string(),
            "Num9" => "9".to_string(),
            "Minus" => "-".to_string(),
            "Plus" | "Equals" => "=".to_string(),
            "Comma" => ",".to_string(),
            "Period" => ".".to_string(),
            "Slash" => "/".to_string(),
            "Semicolon" => ";".to_string(),
            "Quote" => "'".to_string(),
            "OpenBracket" => "[".to_string(),
            "CloseBracket" => "]".to_string(),
            "Backslash" => "\\".to_string(),
            "Backtick" => "`".to_string(),
            "ArrowLeft" => "Left".to_string(),
            "ArrowRight" => "Right".to_string(),
            "ArrowUp" => "Up".to_string(),
            "ArrowDown" => "Down".to_string(),
            "Space" => "Space".to_string(),
            "Enter" => "Enter".to_string(),
            "Tab" => "Tab".to_string(),
            "Backspace" => "Backspace".to_string(),
            "Delete" => "Delete".to_string(),
            "Insert" => "Insert".to_string(),
            "Home" => "Home".to_string(),
            "End" => "End".to_string(),
            "PageUp" => "PageUp".to_string(),
            "PageDown" => "PageDown".to_string(),
            _ => {
                if raw.len() == 1 && raw.chars().next().map_or(false, |c| c.is_ascii_alphanumeric()) {
                    raw.clone()
                } else if raw.starts_with('F')
                    && raw[1..].parse::<u32>().map_or(false, |n| (1..=24).contains(&n))
                {
                    raw.clone()
                } else {
                    return None;
                }
            }
        };
        Some(s)
    }

    fn format_macro_hotkey(mods: egui::Modifiers, key: &str) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if mods.ctrl || mods.command {
            parts.push("Ctrl");
        }
        if mods.alt {
            parts.push("Alt");
        }
        if mods.shift {
            parts.push("Shift");
        }
        parts.push(key);
        parts.join("+")
    }


impl PalisadesApp {
    /// Texture du logo Palisades officiel (rendu exact des Path du XAML Arctic Shelter).
    fn dash_logo_tex(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        texture_from_bytes(
            ctx,
            "palisades_logo",
            include_bytes!("../../assets/logo.png"),
            &mut self.dash_logo,
        )
    }

    /// Icône de navigation officielle (Path 24x24 du XAML rendu en blanc, teinté à l'affichage).
    fn nav_icon_tex(
        ctx: &egui::Context,
        cache: &mut HashMap<String, egui::TextureHandle>,
        key: &str,
    ) -> Option<egui::TextureHandle> {
        let bytes: &'static [u8] = match key {
            "DashboardBtn" => include_bytes!("../../assets/icons/nav_DashboardBtn.png"),
            "ContainersBtn" => include_bytes!("../../assets/icons/nav_ContainersBtn.png"),
            "DefaultsBtn" => include_bytes!("../../assets/icons/nav_DefaultsBtn.png"),
            "DeskBtn" => include_bytes!("../../assets/icons/nav_DeskBtn.png"),
            "SnapshotsBtn" => include_bytes!("../../assets/icons/nav_SnapshotsBtn.png"),
            "ThemesBtn" => include_bytes!("../../assets/icons/nav_ThemesBtn.png"),
            "PluginsBtn" => include_bytes!("../../assets/icons/nav_PluginsBtn.png"),
            "IslandBtn" => include_bytes!("../../assets/icons/nav_IslandBtn.png"),
            "RebootBtn" => include_bytes!("../../assets/icons/nav_RebootBtn.png"),
            "AppBtn" => include_bytes!("../../assets/icons/nav_AppBtn.png"),
            _ => return None,
        };
        texture_from_bytes(ctx, &format!("nav_{}", key), bytes, cache)
    }

    /// Sélectionne un conteneur compatible avant de naviguer vers une carte qui
    /// n'est affichée que pour un type de conteneur (Android Folder, SVG...).
    fn dash_ensure_section(&mut self, section: &str) {
        let sec = section.to_lowercase();
        let wants_android = sec.contains("android folder");
        let wants_svg = sec.contains("svg");
        if !wants_android && !wants_svg {
            return;
        }
        let ok = self
            .selected_container
            .and_then(|i| self.config.containers.get(i))
            .map(|c| {
                if wants_android {
                    c.is_android_folder
                } else {
                    c.is_svg_button_container
                }
            })
            .unwrap_or(false);
        if !ok {
            if let Some(i) = self.config.containers.iter().position(|c| {
                if wants_android {
                    c.is_android_folder
                } else {
                    c.is_svg_button_container
                }
            }) {
                self.selected_container = Some(i);
            }
        }
    }

    pub(super) fn page_visible(&self, page: DashPage) -> bool {
        let s = &self.config.settings;
        page_visible_with(
            page,
            s.plugin_enabled(PLUGIN_ISLAND),
            s.plugin_enabled(PLUGIN_MACRO),
            s.plugin_enabled(PLUGIN_AMBIENT),
        )
    }

    /// Dialogue modal Export / Import selectif : cases a cocher generees
    /// automatiquement depuis les chemins JSON de la config (aucune liste a
    /// maintenir quand un champ est ajoute).
    pub(super) fn draw_config_io_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dlg) = self.config_io_dialog.take() else {
            return;
        };
        if dlg.kind == ConfigIoKind::Export {
            if let Ok(v) = serde_json::to_value(&self.config) {
                dlg.paths = crate::core::config::config_leaf_paths(&v);
            }
        }
        let mut open = true;
        let mut keep = true;
        let is_export = dlg.kind == ConfigIoKind::Export;
        let title = if is_export {
            crate::i18n::tr("Export config")
        } else {
            crate::i18n::tr("Import config")
        };
        egui::Window::new(title)
            .id(Id::new("config_io_dialog_window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(
                egui::Frame::new()
                    .fill(GUI_BG)
                    .stroke(Stroke::new(1.0, GUI_BORDER))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(14)),
            )
            .show(ctx, |ui| {
                arctic_style(ui);
                ui.set_min_width(520.0);
                ui.label(
                    egui::RichText::new(crate::i18n::tr(
                        "Check what to include: new sections and settings appear automatically.",
                    ))
                    .size(11.0)
                    .color(SMALL),
                );
                ui.add_space(4.0);
                if is_export {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(crate::i18n::tr("Export file"));
                        let w = (ui.available_width() - 170.0).clamp(180.0, 360.0);
                        arctic_text_edit(ui, &mut dlg.path, w, "config_export.json");
                        if ui.button(crate::i18n::tr("Choose export file...")).clicked() {
                            let (y, mo, d, _, _, _, _) = clock::now_parts();
                            let default_name =
                                format!("Palisades_config_{:04}{:02}{:02}.json", y, mo, d);
                            if let Some(path) =
                                dialogs::save_file("Export config JSON", &default_name)
                            {
                                dlg.path = path.to_string_lossy().to_string();
                            }
                        }
                    });
                    ui.label(
                        egui::RichText::new(crate::i18n::tr("Sections to export"))
                            .size(11.0)
                            .color(MUTED),
                    );
                    let paths = dlg.paths.clone();
                    config_selection_ui(ui, &paths, &mut dlg.excluded, "config_io_export_sel");
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(crate::i18n::tr("Export")).clicked() {
                            if dlg.path.trim().is_empty() {
                                dlg.msg = crate::i18n::tr("Choose an export file first.");
                            } else {
                                let path =
                                    std::path::PathBuf::from(dlg.path.trim());
                                let selected: HashSet<String> = paths
                                    .iter()
                                    .filter(|p| !dlg.excluded.contains(*p))
                                    .cloned()
                                    .collect();
                                if selected.is_empty() {
                                    dlg.msg =
                                        crate::i18n::tr("Select at least one section to export.");
                                } else {
                                    match self.config.export_selected_to(&path, &selected) {
                                        Ok(()) => {
                                            self.config_io_path = dlg.path.trim().to_string();
                                            self.config_io_msg = crate::i18n::tr_fmt(
                                                "Exported to {}",
                                                &[path.display().to_string()],
                                            );
                                            keep = false;
                                        }
                                        Err(e) => {
                                            dlg.msg = crate::i18n::tr_fmt(
                                                "Export failed: {}",
                                                &[e.to_string()],
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        if ui.button(crate::i18n::tr("Cancel")).clicked() {
                            keep = false;
                        }
                    });
                } else {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(crate::i18n::tr("Import file"));
                        let w = (ui.available_width() - 170.0).clamp(180.0, 360.0);
                        arctic_text_edit(ui, &mut dlg.path, w, "config_import.json");
                        if ui.button(crate::i18n::tr("Choose import file...")).clicked() {
                            if let Some(path) = dialogs::open_file("Import config JSON") {
                                let ps = path.to_string_lossy().to_string();
                                dlg.path = ps.clone();
                                match AppConfig::import_file_leaf_paths(&path) {
                                    Ok(paths) => {
                                        let n = paths.len();
                                        dlg.paths = paths;
                                        dlg.loaded_path = ps;
                                        dlg.excluded.clear();
                                        dlg.msg = crate::i18n::tr_fmt(
                                            "File loaded ({} sections).",
                                            &[n.to_string()],
                                        );
                                    }
                                    Err(e) => {
                                        dlg.paths.clear();
                                        dlg.loaded_path.clear();
                                        dlg.msg = crate::i18n::tr_fmt(
                                            "Import failed: {}",
                                            &[e.to_string()],
                                        );
                                    }
                                }
                            }
                        }
                    });
                    if !dlg.paths.is_empty() {
                        ui.label(
                            egui::RichText::new(crate::i18n::tr(
                                "Sections to import (from file)",
                            ))
                            .size(11.0)
                            .color(MUTED),
                        );
                        let paths = dlg.paths.clone();
                        config_selection_ui(
                            ui,
                            &paths,
                            &mut dlg.excluded,
                            "config_io_import_sel",
                        );
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(crate::i18n::tr("Import")).clicked() {
                                let path_str = dlg.path.trim().to_string();
                                if path_str.is_empty() {
                                    dlg.msg = crate::i18n::tr("Choose an import file first.");
                                } else {
                                    let path = std::path::PathBuf::from(&path_str);
                                    let mut loaded_ok = dlg.loaded_path == path_str;
                                    if !loaded_ok {
                                        match AppConfig::import_file_leaf_paths(&path) {
                                            Ok(paths) => {
                                                dlg.paths = paths;
                                                dlg.loaded_path = path_str.clone();
                                                dlg.excluded.clear();
                                                loaded_ok = true;
                                            }
                                            Err(e) => {
                                                dlg.paths.clear();
                                                dlg.loaded_path.clear();
                                                dlg.msg = crate::i18n::tr_fmt(
                                                    "Import failed: {}",
                                                    &[e.to_string()],
                                                );
                                            }
                                        }
                                    }
                                    if loaded_ok {
                                        let cur_paths = dlg.paths.clone();
                                        let selected: HashSet<String> = cur_paths
                                            .iter()
                                            .filter(|p| !dlg.excluded.contains(*p))
                                            .cloned()
                                            .collect();
                                        if selected.is_empty() {
                                            dlg.msg = crate::i18n::tr(
                                                "Select at least one section to import.",
                                            );
                                        } else {
                                            match AppConfig::import_selected_into(
                                                &self.config,
                                                &path,
                                                &selected,
                                            ) {
                                                Ok((cfg, warn, applied)) => {
                                                    if applied.is_empty() {
                                                        dlg.msg = crate::i18n::tr(
                                                            "No matching sections to import.",
                                                        );
                                                    } else {
                                                        let n = applied.len();
                                                        self.config = cfg;
                                                        self.unlocked.clear();
                                                        self.unlocked_at.clear();
                                                        self.unlocked_pw.clear();
                                                        for c in &self.config.containers {
                                                            if !c.is_password_locked {
                                                                self.unlocked
                                                                    .insert(c.id.clone());
                                                            }
                                                        }
                                                        self.config_io_path = path_str.clone();
                                                        self.config_io_msg = warn.unwrap_or_else(|| {
                                                            crate::i18n::tr_fmt(
                                                                "Imported {} section(s) from {}",
                                                                &[
                                                                    n.to_string(),
                                                                    path.display().to_string(),
                                                                ],
                                                            )
                                                        });
                                                        self.mark_dirty();
                                                        keep = false;
                                                    }
                                                }
                                                Err(e) => {
                                                    dlg.msg = crate::i18n::tr_fmt(
                                                        "Import failed: {}",
                                                        &[e.to_string()],
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if ui.button(crate::i18n::tr("Cancel")).clicked() {
                                keep = false;
                            }
                        });
                    } else {
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(crate::i18n::tr(
                                "Choose an import file to see the sections to include.",
                            ))
                            .size(11.0)
                            .color(SMALL),
                        );
                        ui.add_space(4.0);
                        if ui.button(crate::i18n::tr("Cancel")).clicked() {
                            keep = false;
                        }
                    }
                }
                if !dlg.msg.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(&dlg.msg)
                            .size(11.0)
                            .color(ACCENT),
                    );
                }
            });
        if !open {
            keep = false;
        }
        if keep {
            self.config_io_dialog = Some(dlg);
        }
    }

    pub(super) fn draw_dashboard(&mut self, ui: &mut Ui) {
        self.fx.cleanup(4.0);
        // Intro à l'ouverture : détecte un retour après fermeture (trou de frames).
        let frame_nr = ui.ctx().cumulative_frame_nr();
        let last_frame = ui
            .ctx()
            .data(|d| d.get_temp::<u64>(egui::Id::new("dash_intro_frame")));
        if last_frame.map_or(true, |f| frame_nr.saturating_sub(f) > 2) {
            self.fx.trigger("dash_intro");
        }
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::new("dash_intro_frame"), frame_nr));

        if ui.ctx().input(|i| i.viewport().close_requested()) {
            self.dashboard_open = false;
        }

        arctic_style(ui);
        // Un onglet de plugin desactive n'existe pas : si la page courante
        // vient d'etre masquee (plugin coupe), on revient sur Plugins Manager.
        if !self.page_visible(self.dash_page) {
            self.dash_page = DashPage::Plugins;
            self.dash_page_search.clear();
            self.dash_match_key.clear();
            self.dash_toc_open = false;
            self.dash_toc_expanded.clear();
        }

        // Ferme le menu New + si clic en dehors.
        if self.new_menu.is_some() && ui.ctx().input(|i| i.pointer.any_click()) {
            if let (Some(p), Some(r)) = (ui.ctx().input(|i| i.pointer.interact_pos()), self.menu_rect) {
                if !r.contains(p) {
                    self.new_menu = None;
                }
            }
        }

        // Fond opaque : la fenêtre est déclarée transparente au niveau OS (pour
        // ne plus afficher de chrome Windows), donc on peint nous-mêmes le fond
        // et la bordure 1 px du XAML Arctic Shelter.
        super::gradient_rounded_rect(
            ui.painter(),
            ui.max_rect(),
            CornerRadius::same(0),
            Color32::from_rgb(0x0B, 0x10, 0x16),
            Color32::from_rgb(0x12, 0x19, 0x22),
            90.0,
        );
        self.dashboard_titlebar(ui);

        let remove_c = std::cell::Cell::new(None::<usize>);
        let remove_g = std::cell::Cell::new(None::<usize>);
        let remove_s = std::cell::Cell::new(None::<usize>);

        let logo_tex = self.dash_logo_tex(ui.ctx());
        let mut nav_pick: Option<DashPage> = None;
        let mut nav_section: Option<&'static str> = None;
        let mut nav_label: Option<&'static str> = None;
        let mut do_reboot = false;
        let nav_enabled = (
            self.config.settings.plugin_enabled(PLUGIN_ISLAND),
            self.config.settings.plugin_enabled(PLUGIN_MACRO),
            self.config.settings.plugin_enabled(PLUGIN_AMBIENT),
        );
        let nav_pages: [(DashPage, &str, NavIcon, &str); 10] = [
            (DashPage::Dashboard, "Dashboard", NavIcon::Dashboard, "DashboardBtn"),
            (DashPage::Containers, "Containers", NavIcon::Containers, "ContainersBtn"),
            (DashPage::Defaults, "Defaults", NavIcon::Defaults, "DefaultsBtn"),
            (DashPage::DeskSettings, "Desk Settings", NavIcon::Desk, "DeskBtn"),
            (DashPage::Snapshots, "Snapshots", NavIcon::Snapshots, "SnapshotsBtn"),
            (DashPage::Themes, "Themes Manager", NavIcon::Themes, "ThemesBtn"),
            (DashPage::Plugins, "Plugins Manager", NavIcon::Plugins, "PluginsBtn"),
            (DashPage::Island, "Dynamic Island", NavIcon::Island, "IslandBtn"),
            (DashPage::Macros, "Macros", NavIcon::Macros, "MacrosBtn"),
            (DashPage::Ambient, "Ambient Scene", NavIcon::Ambient, "AmbientBtn"),
        ];
        egui::Panel::left("dash_nav")
            .exact_size(220.0)
            .frame(Frame::new().fill(SIDEBAR_BG).inner_margin(egui::Margin::ZERO))
            .show(ui, |ui| {
                ui.set_min_width(220.0);
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                // StackPanel Margin=24,24,24,32 : logo 54x54, PALISADES 18 bold, sous-titre 10.
                ui.add_space(24.0);
                let (logo_slot, _) = ui.allocate_exact_size(Vec2::new(220.0, 54.0), Sense::hover());
                let logo_rect = Rect::from_min_size(
                    Pos2::new(logo_slot.left() + 24.0, logo_slot.top()),
                    Vec2::new(54.0, 54.0),
                );
                if let Some(t) = &logo_tex {
                    ui.painter().image(
                        t.id(),
                        logo_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                ui.add_space(12.0);
                ui.allocate_ui_with_layout(Vec2::new(220.0, 34.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(24.0);
                        ui.label(egui::RichText::new(crate::i18n::tr("P A L I S A D E S")).font(semibold(18.0)).color(GUI_TEXT));
                    });
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.add_space(24.0);
                        ui.label(egui::RichText::new(crate::i18n::tr("Desktop Customization Suite")).size(10.0).color(SMALL));
                    });
                });
                // Recherche globale : toutes les pages (la recherche de la page
                // courante est en haut de la page, pas dans la sidebar).
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.add_space(24.0);
                    let w = 172.0;
                    let _ = arctic_text_edit(ui, &mut self.dash_search, w, "Search all settings...");
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(24.0);
                    ui.label(egui::RichText::new(crate::i18n::tr("All pages")).size(9.0).color(SMALL));
                });
                ui.add_space(8.0);
                let nav_h = (ui.available_height() - 116.0).max(120.0);
                let dash_page = self.dash_page;
                let query = self.dash_search.trim().to_lowercase();
                let cache = &mut self.dash_logo;
                egui::ScrollArea::vertical()
                    .id_salt("dash_nav_scroll")
                    .max_height(nav_h)
                    .show(ui, |ui| {
                        if !query.is_empty() {
                            let results = dash_search_results(&query, true, dash_page);
                            for (page, section, label) in &results {
                                if !page_visible_with(*page, nav_enabled.0, nav_enabled.1, nav_enabled.2) {
                                    continue;
                                }
                                if search_result_row(ui, dash_page_title(*page), label) {
                                    nav_pick = Some(*page);
                                    nav_section = Some(section);
                                    nav_label = Some(label);
                                }
                            }
                            let any_visible = results.iter().any(|(p, _, _)| {
                                page_visible_with(*p, nav_enabled.0, nav_enabled.1, nav_enabled.2)
                            });
                            if !any_visible {
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.add_space(24.0);
                                    ui.label(egui::RichText::new(crate::i18n::tr("No matches")).size(11.0).color(MUTED));
                                });
                            }
                        } else {
                        for (page, label, icon, key) in nav_pages {
                            if !page_visible_with(page, nav_enabled.0, nav_enabled.1, nav_enabled.2) {
                                continue;
                            }
                            let tex = Self::nav_icon_tex(ui.ctx(), cache, key);
                            ui.add_space(4.0);
                            if sidebar_button(ui, label, tex.as_ref(), icon, dash_page == page) {
                                nav_pick = Some(page);
                            }
                        }
                        }
                    });
                let reboot_tex = Self::nav_icon_tex(ui.ctx(), cache, "RebootBtn");
                ui.add_space(4.0);
                if sidebar_button(ui, "Restart Palisades", reboot_tex.as_ref(), NavIcon::Reboot, false) {
                    do_reboot = true;
                }
                let app_tex = Self::nav_icon_tex(ui.ctx(), cache, "AppBtn");
                ui.add_space(4.0);
                if sidebar_button(ui, "App Settings", app_tex.as_ref(), NavIcon::AppSettings, dash_page == DashPage::AppSettings) {
                    nav_pick = Some(DashPage::AppSettings);
                }
                ui.add_space(16.0);
                // Bordure droite 1 px de la sidebar (BorderThickness=0,0,1,0).
                let r = ui.max_rect();
                ui.painter().vline(r.right() - 0.5, r.y_range(), Stroke::new(1.0, GUI_BORDER));
            });
        if let Some(p) = nav_pick {
            if p != self.dash_page {
                self.dash_toc_open = false;
                self.dash_toc_expanded.clear();
                self.fx.trigger("dash_page");
            }
            self.dash_page = p;
            self.dash_page_search.clear();
            self.dash_match_key.clear();
            self.dash_match_index = 0;
            self.dash_highlight_label = None;
            self.dash_scroll_label = None;
            if let Some(sec) = nav_section {
                // Scroll d'abord vers la carte (son rect est connu même hors
                // écran, contrairement au texte non peint hors viewport), puis
                // l'effet de surbrillance affine sur le libellé exact.
                ui.ctx().data_mut(|d| {
                    d.insert_temp(Id::new("dash_scroll_target"), sec.to_string())
                });
                if let Some(lbl) = nav_label {
                    self.dash_ensure_section(sec);
                    let key = (sec.to_lowercase(), lbl.to_lowercase());
                    self.dash_scroll_label = Some(key.clone());
                    self.dash_highlight_label = Some((key.0, key.1, Instant::now()));
                }
                ui.ctx().request_repaint();
            }
        }
        if do_reboot {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).arg("--restart").spawn();
            }
            self.quit_requested = true;
        }

        // Menu des catégories de la page courante (replié par défaut) :
        // chaque catégorie se déplie pour lister ses réglages ; cliquer
        // défile jusqu'à l'endroit exact et l'illumine brièvement.
        let (allow_android, allow_svg) = self
            .selected_container
            .and_then(|i| self.config.containers.get(i))
            .map(|c| (c.is_android_folder, c.is_svg_button_container))
            .unwrap_or((false, false));
        let toc_sections = dash_toc_sections(self.dash_page, allow_android, allow_svg);
        if self.dash_toc_open && toc_sections.len() >= 2 {
            let dash_page = self.dash_page;
            let mut toc_action: Option<(&'static str, Option<&'static str>)> = None;
            let mut toc_close = false;
            egui::Panel::left("dash_page_toc")
                .exact_size(236.0)
                .frame(Frame::new().fill(SIDEBAR_BG).inner_margin(egui::Margin::ZERO))
                .show(ui, |ui| {
                    ui.set_min_width(236.0);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.add_space(14.0);
                        ui.label(
                            egui::RichText::new(crate::i18n::tr("Categories"))
                                .font(semibold(13.0))
                                .color(ACCENT),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(8.0);
                            if ui.small_button(crate::i18n::tr("Close")).clicked() {
                                toc_close = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    let toc_h = (ui.available_height() - 12.0).max(80.0);
                    egui::ScrollArea::vertical()
                        .id_salt("dash_toc_scroll")
                        .max_height(toc_h)
                        .show(ui, |ui| {
                            for (title, labels) in &toc_sections {
                                let key = (dash_page, title.to_string());
                                let expanded = self.dash_toc_expanded.contains(&key);
                                if toc_section_row(ui, title, expanded, !labels.is_empty()) {
                                    if expanded {
                                        self.dash_toc_expanded.remove(&key);
                                    } else {
                                        // Une seule catégorie ouverte à la fois.
                                        self.dash_toc_expanded.clear();
                                        self.dash_toc_expanded.insert(key.clone());
                                        toc_action = Some((title, None));
                                    }
                                }
                                if expanded && !labels.is_empty() {
                                    for label in labels {
                                        if toc_entry_row(ui, label) {
                                            toc_action = Some((title, Some(label)));
                                        }
                                    }
                                }
                            }
                        });
                    let r = ui.max_rect();
                    ui.painter().vline(r.right() - 0.5, r.y_range(), Stroke::new(1.0, GUI_BORDER));
                });
            if toc_close {
                self.dash_toc_open = false;
            }
            if let Some((sec, lbl)) = toc_action {
                self.dash_page_search.clear();
                self.dash_match_key.clear();
                self.dash_match_index = 0;
                self.dash_highlight_label = None;
                self.dash_scroll_label = None;
                self.dash_ensure_section(sec);
                ui.ctx().data_mut(|d| {
                    d.insert_temp(Id::new("dash_scroll_target"), sec.to_string());
                    d.remove::<Vec<String>>(Id::new("dash_visible_sections"));
                });
                let target_label = lbl.unwrap_or(sec);
                let key = (sec.to_lowercase(), target_label.to_lowercase());
                self.dash_scroll_label = Some(key.clone());
                self.dash_highlight_label = Some((key.0, key.1, Instant::now()));
                ui.ctx().request_repaint();
            }
        } else if self.dash_toc_open {
            self.dash_toc_open = false;
        }

        // Le panneau latéral de personnalisation n'existe que sur la page
        // Dashboard (colonne droite de 340 px du XAML .NET) ; les autres pages
        // disposent de toute la largeur (Themes/Plugins ont leur propre colonne).
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(egui::Margin::symmetric(20, 16)),
            )
            .show(ui, |ui| {
                // Sélecteur de conteneur toujours visible en haut de la page
                // Containers (la carte « Container Properties » défile hors écran).
                if self.dash_page == DashPage::Containers {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(crate::i18n::tr("Editing container")).size(11.0).color(MUTED));
                        let cur_name = self
                            .selected_container
                            .and_then(|i| self.config.containers.get(i))
                            .map(|c| c.name.clone())
                            .unwrap_or_else(|| "(none)".to_string());
                        let mut pick: Option<usize> = None;
                        egui::ComboBox::from_id_salt("dash_sticky_container")
                            .width(200.0)
                            .selected_text(cur_name)
                            .show_ui(ui, |ui| {
                                for i in 0..self.config.containers.len() {
                                    let nm = self.config.containers[i].name.clone();
                                    if ui
                                        .selectable_label(self.selected_container == Some(i), nm)
                                        .clicked()
                                    {
                                        pick = Some(i);
                                    }
                                }
                            });
                        if let Some(i) = pick {
                            self.selected_container = Some(i);
                        }
                    });
                    ui.add_space(4.0);
                }
                // Recherche de la page courante : en haut de la page (filtre les
                // cartes/sections sans rapport avec la requête). Mode Strict =
                // tous les mots doivent correspondre ; Prev/Next navigue entre
                // les réglages résultats (1/5, 2/5...) avec scroll + surbrillance
                // du libellé exact du réglage.
                let mut query_changed = false;
                let mut nav_entries: Vec<(&'static str, &'static str)> = Vec::new();
                let mut page_q = String::new();
                let dash_page = self.dash_page;
                let (allow_android, allow_svg) = self
                    .selected_container
                    .and_then(|i| self.config.containers.get(i))
                    .map(|c| (c.is_android_folder, c.is_svg_button_container))
                    .unwrap_or((false, false));
                ui.horizontal(|ui| {
                    if toc_sections.len() >= 2 {
                        // Bouton accent plein : visible d'emblée comme point
                        // d'entrée vers le sommaire des catégories de la page.
                        let cat_btn = egui::Button::new(
                            egui::RichText::new(crate::i18n::tr("Categories"))
                                .strong()
                                .color(GUI_BG),
                        )
                        .fill(ACCENT)
                        .stroke(Stroke::new(1.0, ACCENT));
                        if ui
                            .add(cat_btn)
                            .on_hover_text(crate::i18n::tr("Show or hide the page categories"))
                            .clicked()
                        {
                            self.dash_toc_open = !self.dash_toc_open;
                        }
                        ui.separator();
                    }
                    ui.label(egui::RichText::new(crate::i18n::tr("Search this page")).size(11.0).color(MUTED));
                    let w = (ui.available_width() - 290.0).clamp(120.0, 320.0);
                    if arctic_text_edit(
                        ui,
                        &mut self.dash_page_search,
                        w,
                        "Filter settings on this page...",
                    ) {
                        query_changed = true;
                    }
                    if ui
                        .selectable_label(self.dash_page_strict, crate::i18n::tr("Strict"))
                        .on_hover_text(crate::i18n::tr("Only show settings matching every word"))
                        .clicked()
                    {
                        self.dash_page_strict = !self.dash_page_strict;
                        query_changed = true;
                    }
                    page_q = self.dash_page_search.trim().to_lowercase();
                    if !page_q.is_empty() {
                        if ui.button(crate::i18n::tr("Clear")).clicked() {
                            self.dash_page_search.clear();
                            page_q.clear();
                            query_changed = true;
                        }
                        nav_entries = dash_matching_entries(
                            &page_q,
                            dash_page,
                            self.dash_page_strict,
                            allow_android,
                            allow_svg,
                        );
                        let total = nav_entries.len();
                        if total > 0 {
                            let key = format!("{:?}|{}|{}", dash_page, page_q, self.dash_page_strict);
                            if query_changed || self.dash_match_key != key {
                                self.dash_match_key = key;
                                self.dash_match_index = 0;
                                self.dash_highlight_label = None;
                                self.dash_scroll_label = None;
                            }
                            if self.dash_match_index >= total {
                                self.dash_match_index = 0;
                            }
                            let cur = self.dash_match_index;
                            ui.separator();
                            if ui.small_button(crate::i18n::tr("◀")).on_hover_text(crate::i18n::tr("Previous match")).clicked() {
                                self.dash_match_index = (cur + total - 1) % total;
                                let (sec, lbl) = nav_entries[self.dash_match_index];
                                self.dash_ensure_section(sec);
                                let key = (sec.to_lowercase(), lbl.to_lowercase());
                                self.dash_scroll_label = Some(key.clone());
                                self.dash_highlight_label = Some((key.0, key.1, Instant::now()));
                                ui.ctx().request_repaint();
                            }
                            ui.label(
                                egui::RichText::new(format!("{}/{}", cur + 1, total))
                                    .size(12.0)
                                    .strong()
                                    .color(ACCENT),
                            );
                            if ui.small_button(crate::i18n::tr("▶")).on_hover_text(crate::i18n::tr("Next match")).clicked() {
                                self.dash_match_index = (cur + 1) % total;
                                let (sec, lbl) = nav_entries[self.dash_match_index];
                                self.dash_ensure_section(sec);
                                let key = (sec.to_lowercase(), lbl.to_lowercase());
                                self.dash_scroll_label = Some(key.clone());
                                self.dash_highlight_label = Some((key.0, key.1, Instant::now()));
                                ui.ctx().request_repaint();
                            }
                        }
                    }
                });
                ui.add_space(6.0);
                if page_q.is_empty() {
                    ui.ctx()
                        .data_mut(|d| d.remove::<Vec<String>>(Id::new("dash_visible_sections")));
                } else {
                    let entries = dash_matching_entries(
                        &page_q,
                        self.dash_page,
                        self.dash_page_strict,
                        allow_android,
                        allow_svg,
                    );
                    let mut sections: Vec<&'static str> = Vec::new();
                    for (sec, _) in &entries {
                        if !sections.iter().any(|s| s.eq_ignore_ascii_case(sec)) {
                            sections.push(sec);
                        }
                    }
                    if sections.is_empty() {
                        ui.ctx()
                            .data_mut(|d| d.remove::<Vec<String>>(Id::new("dash_visible_sections")));
                        ui.add_space(16.0);
                        ui.label(
                            egui::RichText::new(crate::i18n::tr_fmt(
                                "No settings on this page match \"{}\".",
                                &[self.dash_page_search.trim().to_string()],
                            ))
                            .size(12.0)
                            .color(MUTED),
                        );
                        return;
                    }
                    let list: Vec<String> = sections.iter().map(|s| s.to_lowercase()).collect();
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(Id::new("dash_visible_sections"), list)
                    });
                }
                // Transition de page (slide + fondu, 0,32 s) + intro à l'ouverture.
                let page_p = self.fx.progress("dash_page", 0.32).unwrap_or(1.0);
                let intro_p = self.fx.progress("dash_intro", 0.26).unwrap_or(1.0);
                if page_p < 1.0 || intro_p < 1.0 {
                    ui.ctx().request_repaint();
                }
                let page_e = crate::core::anim::ease_out_cubic(page_p);
                let intro_e = crate::core::anim::ease_out_cubic(intro_p);
                let dash_rect = ui.available_rect_before_wrap();
                let dash_dx = (1.0 - page_e) * 26.0;
                let dash_dy = (1.0 - intro_e) * 10.0;
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(dash_rect.translate(Vec2::new(dash_dx, dash_dy)))
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                    |ui| {
                ui.set_clip_rect(dash_rect.intersect(ui.clip_rect()));
                ui.set_opacity((0.25 + 0.75 * page_e) * intro_e);
                egui::ScrollArea::vertical().id_salt("dash_main").show(ui, |ui| {
                    let layer = ui.layer_id();
                    let start_idx = ui
                        .ctx()
                        .graphics(|g| g.get(layer).map(|p| p.next_idx().0).unwrap_or(0));
                    match self.dash_page {
                        DashPage::Dashboard => self.page_dashboard(ui, &remove_c, &remove_g),
                        DashPage::Containers => self.page_containers(ui, &remove_c),
                        DashPage::Defaults => self.page_defaults(ui),
                        DashPage::DeskSettings => self.page_desk(ui),
                        DashPage::Snapshots => self.page_snapshots(ui, &remove_s),
                        DashPage::Themes => self.page_themes(ui),
                        DashPage::Plugins => self.page_plugins(ui, &remove_g),
                        DashPage::Island => self.page_island(ui),
                        DashPage::Macros => self.page_macros(ui),
                        DashPage::Ambient => self.page_ambient(ui),
                        DashPage::AppSettings => self.page_app(ui),
                    }
                    // Localise le libellé exact du réglage ciblé dans les shapes
                    // peintes par la page, scrolle dessus et l'illumine (~2 s).
                    let target = self
                        .dash_highlight_label
                        .as_ref()
                        .map(|(s, l, _)| (s.clone(), l.clone()))
                        .or_else(|| self.dash_scroll_label.clone());
                    if let Some((sec, lbl)) = target {
                        if let Some(rect) =
                            dash_text_rect_in_shapes(ui.ctx(), layer, start_idx, &sec, &lbl)
                        {
                            if self.dash_scroll_label.is_some() {
                                // Ramène directement le réglage ciblé dans la zone
                                // visible (scroll instantané) ; on garde la demande
                                // jusqu'à ce que le rect soit réellement visible.
                                let clip = ui.clip_rect();
                                let visible = clip.contains_rect(rect);
                                if visible {
                                    self.dash_scroll_label = None;
                                } else {
                                    ui.scroll_to_rect_animation(
                                        rect.expand(36.0),
                                        Some(egui::Align::Center),
                                        egui::style::ScrollAnimation::none(),
                                    );
                                    ui.ctx().request_repaint();
                                }
                            }
                            if let Some((_, _, t0)) = self.dash_highlight_label.clone() {
                                let el = t0.elapsed().as_secs_f32();
                                if el >= 2.0 || crate::core::anim::disabled() {
                                    self.dash_highlight_label = None;
                                    self.dash_scroll_label = None;
                                } else {
                                    let fade_in = (el / 0.15).clamp(0.0, 1.0);
                                    let fade_out = ((2.0 - el) / 0.45).clamp(0.0, 1.0);
                                    let pulse = 0.65 + 0.35 * (el * 9.0).sin().abs();
                                    let a = (fade_in * fade_out * pulse).clamp(0.0, 1.0);
                                    let r = rect.expand2(Vec2::new(10.0, 6.0));
                                    let p = ui.painter();
                                    p.rect_filled(
                                        r,
                                        CornerRadius::same(6),
                                        Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, (a * 60.0) as u8),
                                    );
                                    p.rect_stroke(
                                        r,
                                        CornerRadius::same(6),
                                        Stroke::new(2.5, Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, (a * 255.0) as u8)),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.ctx().request_repaint();
                                }
                            }
                        } else if self.dash_highlight_label.is_some() {
                            // Libellé pas encore trouvé (carte repliée/anim) : réessayer.
                            ui.ctx().request_repaint();
                        }
                    }
                });
                    },
                );
            });

        if let Some(i) = remove_c.get() {
            if i < self.config.containers.len() {
                if let Some(r) = self.container_ghost_rect(i) {
                    self.spawn_delete_ghost(r);
                }
                let removed_id = self.config.containers[i].id.clone();
                self.config.containers.remove(i);
                self.container_selected.clear();
                self.container_rect_sel = None;
                self.shortcut_drag = None;
                if self.open_android.as_deref() == Some(removed_id.as_str()) {
                    self.open_android = None;
                    self.android_closing = false;
                    self.android_rename = None;
                }
                self.overlay_sel_container = None;
                if self.selected_container == Some(i) {
                    self.selected_container = None;
                } else if let Some(s) = self.selected_container {
                    if s > i {
                        self.selected_container = Some(s - 1);
                    }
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
                let s = self.config.snapshots.remove(i);
                crate::platform::screenshot::remove_snapshot_file(s.screenshot_path.as_deref());
                self.mark_dirty();
            }
        }
        // Menu "New +" (style Kali, comme le ContextMenu WPF du bouton).
        if let Some(pos) = self.new_menu {
            let entries = vec![
                menu::Entry::item("std", "Standard Container"),
                menu::Entry::item("svg", "SVG Button Container"),
                menu::Entry::item("android", "Android Folder"),
                menu::Entry::item("portal", "Folder Portal"),
                menu::Entry::sep(),
                menu::Entry::sub(
                    "Widgets",
                    vec![
                        menu::Entry::item("w:Clock", "Clock Gadget"),
                        menu::Entry::item("w:Sysmon", "System Monitor"),
                        menu::Entry::item("w:PostIt", "Post-it Note"),
                        menu::Entry::item("w:NowPlaying", "Now Playing"),
                        menu::Entry::item("w:Radio", "Radio"),
                        menu::Entry::item("w:Football", "Football"),
                    ],
                ),
            ];
            let (rect, clicked) = menu::show(ui.ctx(), egui::Id::new("dash_new_menu"), pos, &entries, 218.0);
            self.menu_rect = Some(rect);
            if let Some(id) = clicked {
                self.new_menu = None;
                let n = self.config.containers.len() as f32;
                let kind = match id.as_str() {
                    "svg" => "svg",
                    "android" => "android",
                    "portal" => "portal",
                    _ => "container",
                };
                let mut base = self.config.default_for_type(kind);
                base.id = crate::core::container::new_id();
                base.x = 60.0 + (n * 36.0) % 600.0;
                base.y = 60.0 + (n * 44.0) % 500.0;
                if base.name.is_empty() {
                    base.name = "New Container".to_string();
                }
                match id.as_str() {
                    "std" => {
                        base.is_android_folder = false;
                        base.is_svg_button_container = false;
                        self.config.containers.push(base);
                        self.selected_container = Some(self.config.containers.len() - 1);
                        self.selected_gadget = None;
                        self.mark_dirty();
                    }
                    "svg" => {
                        base.is_svg_button_container = true;
                        base.is_android_folder = false;
                        self.config.containers.push(base);
                        self.mark_dirty();
                    }
                    "android" => {
                        base.is_android_folder = true;
                        base.is_svg_button_container = false;
                        base.width = 96.0;
                        base.height = 96.0;
                        self.config.containers.push(base);
                        self.selected_container = Some(self.config.containers.len() - 1);
                        self.selected_gadget = None;
                        self.mark_dirty();
                    }
                    "portal" => {
                        if base.folder_portal_path.is_empty() {
                            base.folder_portal_path = "C:\\".to_string();
                        }
                        base.is_android_folder = false;
                        base.is_svg_button_container = false;
                        self.config.containers.push(base);
                        self.mark_dirty();
                    }
                    other => {
                        if let Some(kind) = other.strip_prefix("w:") {
                            let (kind, title, w, h) = match kind {
                                "Clock" => (GadgetKind::Clock, "Clock Gadget", 270.0, 100.0),
                                "Sysmon" => (GadgetKind::Sysmon, "System Monitor", 240.0, 96.0),
                                "PostIt" => (GadgetKind::PostIt, "Post-it Note", 260.0, 190.0),
                                "NowPlaying" => (GadgetKind::NowPlaying, "Now Playing", 300.0, 110.0),
                                "Radio" => (GadgetKind::Radio, "Radio", 380.0, 300.0),
                                _ => (GadgetKind::Football, "Football", 380.0, 300.0),
                            };
                            let m = self.config.gadgets.len() as f32;
                            let mut g = GadgetInstance::new(kind, title, 120.0 + (m * 30.0) % 700.0, 140.0 + (m * 40.0) % 500.0);
                            g.width = w;
                            g.height = h;
                            match kind {
                                GadgetKind::PostIt => g.custom = serde_json::json!({ "text": "Note...", "font_size": 16.0 }),
                                GadgetKind::Clock => g.custom = serde_json::json!({ "show_seconds": true, "font_size": 36.0, "text_color": "#7DD3FC" }),
                                _ => {}
                            }
                            self.config.gadgets.push(g);
                            self.selected_gadget = Some(self.config.gadgets.len() - 1);
                            self.selected_container = None;
                            self.mark_dirty();
                        }
                    }
                }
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
        let dctx = ui.ctx().clone();
        self.draw_config_io_dialog(&dctx);
    }

    /// Barre de titre 48 px maison (le XAML n'a pas de chrome Windows :
    /// logo 16x16 + "Palisades Desktop Suite" à gauche, − et × dessinés en 46x34
    /// à droite, zone centrale draggable).
    fn dashboard_titlebar(&mut self, ui: &mut Ui) {
        let logo_tex = self.dash_logo_tex(ui.ctx());
        let mut minimize = false;
        let mut close = false;
        egui::Panel::top("dash_title")
            .exact_size(48.0)
            .frame(Frame::new().fill(SIDEBAR_BG).inner_margin(egui::Margin::ZERO))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                ui.horizontal_centered(|ui| {
                    ui.add_space(16.0);
                    let (mark, _) = ui.allocate_exact_size(Vec2::new(16.0, 16.0), Sense::hover());
                    if let Some(t) = &logo_tex {
                        ui.painter().image(
                            t.id(),
                            mark,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        ui.painter().rect_stroke(
                            mark,
                            CornerRadius::same(2),
                            Stroke::new(1.0, ACCENT),
                            egui::StrokeKind::Inside,
                        );
                    }
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(crate::i18n::tr("Palisades Desktop Suite"))
                            .font(semibold(12.0))
                            .color(GUI_TEXT),
                    );

                    let drag_w = (ui.available_width() - 92.0).max(10.0);
                    let (_, dresp) = ui.allocate_exact_size(Vec2::new(drag_w, 48.0), Sense::click_and_drag());
                    if dresp.drag_started() {
                        let (cx, cy) = crate::platform::dwm::cursor_pos();
                        let (wx, wy) = ui
                            .ctx()
                            .input(|i| i.viewport().outer_rect.map(|r| (r.min.x, r.min.y)))
                            .unwrap_or((0.0, 0.0));
                        self.dash_drag = Some((cx, cy, wx, wy));
                        if self.dash_pos.is_none() {
                            self.dash_pos = Some((wx, wy));
                        }
                    }
                    if let Some((sx, sy, ox, oy)) = self.dash_drag {
                        if crate::platform::dwm::left_button_down() {
                            let ppp = ui.ctx().pixels_per_point().max(0.01);
                            let (cx, cy) = crate::platform::dwm::cursor_pos();
                            let nx = ox + (cx - sx) / ppp;
                            let ny = oy + (cy - sy) / ppp;
                            self.dash_pos = Some((nx, ny));
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::OuterPosition(
                                egui::pos2(nx, ny),
                            ));
                            ui.ctx().request_repaint();
                        } else {
                            self.dash_drag = None;
                        }
                    }
                    if dresp.double_clicked() {
                        let maxed = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maxed));
                    }
                    let (min_rect, min_resp) =
                        ui.allocate_exact_size(Vec2::new(46.0, 34.0), Sense::click());
                    if min_resp.hovered() {
                        ui.painter().rect_filled(min_rect.shrink(5.0), CornerRadius::same(6), Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 0x30));
                    }
                    paint_minus(
                        ui.painter(),
                        min_rect.center(),
                        5.0,
                        if min_resp.hovered() { ACCENT } else { GUI_TEXT },
                        1.4,
                    );
                    if min_resp.clicked() {
                        minimize = true;
                    }
                    let (cl_rect, cl_resp) =
                        ui.allocate_exact_size(Vec2::new(46.0, 34.0), Sense::click());
                    if cl_resp.hovered() {
                        ui.painter().rect_filled(cl_rect.shrink(5.0), CornerRadius::same(6), Color32::from_rgb(0xE8, 0x4A, 0x5A));
                    }
                    paint_x(
                        ui.painter(),
                        cl_rect.center(),
                        4.5,
                        if cl_resp.hovered() { Color32::WHITE } else { GUI_TEXT },
                        1.4,
                    );
                    if cl_resp.clicked() {
                        close = true;
                    }
                });
                let r = ui.max_rect();
                ui.painter().hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, GUI_BORDER));
            });
        if minimize {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        if close {
            self.dashboard_open = false;
        }
        // Flash de capture / restauration de snapshot.
        let content = ui.ctx().content_rect();
        if let Some(p) = self.fx.progress("snap_flash", 0.42) {
            let a = ((1.0 - p) * 0.55).clamp(0.0, 1.0);
            let pnt = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("snap_flash_layer"),
            ));
            pnt.rect_filled(
                content,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(255, 255, 255, (a * 255.0) as u8),
            );
            ui.ctx().request_repaint();
        }
        if let Some(p) = self.fx.progress("snap_restore", 0.5) {
            let e = crate::core::anim::ease_out_cubic(p);
            let fade = 1.0 - e;
            let pnt = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("snap_restore_layer"),
            ));
            pnt.rect_filled(
                content,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, (fade * 55.0) as u8),
            );
            pnt.rect_stroke(
                content.shrink(4.0 + 10.0 * p),
                CornerRadius::same(10),
                Stroke::new(
                    3.0,
                    Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, (fade * 230.0) as u8),
                ),
                egui::StrokeKind::Inside,
            );
            ui.ctx().request_repaint();
        }
        if let Some(p) = self.fx.progress("theme_flash", 0.55) {
            // Balayage lumineux diagonal + teinte + bordure qui pulse.
            let e = crate::core::anim::ease_out_cubic(p);
            let fade = (1.0 - p).powf(1.2);
            let pnt = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("theme_flash_layer"),
            ));
            pnt.rect_filled(
                content,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(125, 211, 252, (34.0 * fade) as u8),
            );
            let band_w = (content.width() * 0.24).max(120.0);
            let x = content.left() - band_w + (content.width() + band_w * 2.0) * e;
            let skew = 70.0;
            pnt.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(x, content.bottom()),
                    Pos2::new(x + band_w, content.bottom()),
                    Pos2::new(x + band_w + skew, content.top()),
                    Pos2::new(x + skew, content.top()),
                ],
                Color32::from_rgba_unmultiplied(125, 211, 252, (72.0 * fade) as u8),
                Stroke::NONE,
            ));
            let inner_w = band_w * 0.35;
            let x2 = x + band_w * 0.32;
            pnt.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(x2, content.bottom()),
                    Pos2::new(x2 + inner_w, content.bottom()),
                    Pos2::new(x2 + inner_w + skew, content.top()),
                    Pos2::new(x2 + skew, content.top()),
                ],
                Color32::from_rgba_unmultiplied(255, 255, 255, (115.0 * fade) as u8),
                Stroke::NONE,
            ));
            pnt.rect_stroke(
                content.shrink(3.0 + 8.0 * p),
                CornerRadius::same(10),
                Stroke::new(
                    2.5,
                    Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, (fade * 230.0) as u8),
                ),
                egui::StrokeKind::Inside,
            );
            ui.ctx().request_repaint();
        }
        // Fantômes de suppression locaux au dashboard (snapshots, thèmes...).
        self.draw_dash_ghosts(ui.ctx());
        // Toast de confirmation animé (export/import/thème/snapshot).
        if let Some((msg, start)) = self.dash_toast.clone() {
            const TOAST_DUR: f32 = 2.1;
            let elapsed = start.elapsed().as_secs_f32();
            if elapsed >= TOAST_DUR {
                self.dash_toast = None;
            } else {
                let no_anim = crate::core::anim::disabled();
                let pin = if no_anim { 1.0 } else { (elapsed / 0.20).clamp(0.0, 1.0) };
                let pout = if no_anim { 1.0 } else { ((TOAST_DUR - elapsed) / 0.40).clamp(0.0, 1.0) };
                let pop = if no_anim { 1.0 } else { crate::core::anim::ease_out_back(pin) };
                let alpha = if no_anim { 1.0 } else { (pin * pout).clamp(0.0, 1.0) };
                let pnt = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    egui::Id::new("dash_toast_layer"),
                ));
                let galley = pnt.layout_no_wrap(
                    msg,
                    egui::FontId::proportional(12.5),
                    Color32::from_white_alpha((alpha * 255.0) as u8),
                );
                let size = galley.size() + Vec2::new(44.0, 18.0);
                let scale = 0.86 + 0.14 * pop;
                let sz = size * scale;
                let r = Rect::from_min_size(
                    Pos2::new(
                        content.right() - sz.x - 26.0,
                        content.bottom() - sz.y - 24.0 - (1.0 - pop) * 12.0,
                    ),
                    sz,
                );
                pnt.rect_filled(
                    r.translate(Vec2::new(0.0, 4.0)),
                    CornerRadius::same(10),
                    Color32::from_black_alpha((90.0 * alpha) as u8),
                );
                pnt.rect_filled(
                    r,
                    CornerRadius::same(10),
                    Color32::from_rgba_unmultiplied(0x17, 0x1D, 0x24, (245.0 * alpha) as u8),
                );
                pnt.rect_stroke(
                    r,
                    CornerRadius::same(10),
                    Stroke::new(
                        1.2,
                        Color32::from_rgba_unmultiplied(0x86, 0xEF, 0xAC, (220.0 * alpha) as u8),
                    ),
                    egui::StrokeKind::Inside,
                );
                let cc = Pos2::new(r.left() + 19.0, r.center().y);
                pnt.circle_filled(
                    cc,
                    8.0,
                    Color32::from_rgba_unmultiplied(0x22, 0xC5, 0x5E, (alpha * 255.0) as u8),
                );
                let white = Color32::from_white_alpha((alpha * 255.0) as u8);
                pnt.line_segment(
                    [Pos2::new(cc.x - 3.5, cc.y), Pos2::new(cc.x - 0.8, cc.y + 2.7)],
                    Stroke::new(1.8, white),
                );
                pnt.line_segment(
                    [Pos2::new(cc.x - 0.8, cc.y + 2.7), Pos2::new(cc.x + 3.8, cc.y - 2.6)],
                    Stroke::new(1.8, white),
                );
                pnt.galley(
                    Pos2::new(r.left() + 33.0, r.center().y - galley.size().y * 0.5),
                    galley,
                    white,
                );
                if no_anim {
                    ui.ctx().request_repaint_after(Duration::from_secs_f32(
                        (TOAST_DUR - elapsed).max(0.004),
                    ));
                } else {
                    ui.ctx().request_repaint();
                }
            }
        }
        menu::draw_closing(ui.ctx());
    }

    fn theme_combo(&mut self, ui: &mut Ui) {
        let current = if self.config.settings.theme_name.is_empty() {
            "Dark".to_string()
        } else {
            self.config.settings.theme_name.clone()
        };
        let mut changed = false;
        // ComboBox 180x30, fond carte, bordure, texte accent (ArcticShelterTheme).
        ui.scope(|ui| {
            ui.spacing_mut().interact_size.y = 30.0;
            ui.visuals_mut().widgets.inactive.bg_fill = GUI_CARD;
            ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, GUI_BORDER);
            ui.visuals_mut().widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 40);
            ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
            ui.visuals_mut().widgets.hovered.fg_stroke = Stroke::new(1.0, ACCENT);
            ui.visuals_mut().widgets.inactive.fg_stroke = Stroke::new(1.0, ACCENT);
            egui::ComboBox::from_id_salt("dash_theme_combo")
                .width(180.0)
                .selected_text(egui::RichText::new(current).color(ACCENT))
                .show_ui(ui, |ui| {
                    for t in theme::presets() {
                        changed |= ui
                            .selectable_value(&mut self.config.settings.theme_name, t.name.to_string(), t.name)
                            .changed();
                    }
                });
        });
        if changed {
            self.fx.trigger("theme_flash");
            ui.ctx().request_repaint();
            self.mark_dirty();
        }
    }

    fn page_dashboard(&mut self, ui: &mut Ui, remove_c: &std::cell::Cell<Option<usize>>, remove_g: &std::cell::Cell<Option<usize>>) {
        let gap = 16.0;
        let total_w = ui.available_width();
        // Grille DashboardPanel du XAML : colonne * + colonne fixe 340 px.
        let right_w = 340.0f32.min(total_w);
        let left_w = (total_w - right_w - gap).max(220.0);
        ui.horizontal_top(|ui| {
            // item_spacing à zéro : les deux colonnes doivent tenir côte à côte
            // sans jamais passer à la ligne (sinon le panneau de droite disparaît
            // sous le pli).
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 6.0);
            // -------- Colonne gauche : containers + widgets actifs --------
            let left_resp = ui.allocate_ui_with_layout(
                Vec2::new(left_w, ui.available_height().max(400.0)),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(left_w);
                    // En-tête du Dashboard : titre + sélecteur de thème à gauche,
                    // bouton « New + » bleu (30 px, padding 15, radius 6) aligné en bas
                    // à droite, comme le Grid du XAML .NET.
                    let hdr_rect = Rect::from_min_size(
                        ui.available_rect_before_wrap().min,
                        Vec2::new(left_w, 78.0),
                    );
                    let left_rect = Rect::from_min_size(
                        hdr_rect.min,
                        Vec2::new((left_w - 104.0).max(120.0), 78.0),
                    );
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(left_rect)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                        |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                            ui.label(
                                egui::RichText::new(crate::i18n::tr("Dashboard"))
                                    .font(semibold(28.0))
                                    .color(GUI_TEXT),
                            );
                            ui.add_space(10.0);
                            self.theme_combo(ui);
                        },
                    );
                    let btn_w = 86.0f32;
                    let btn_h = 30.0f32;
                    let btn_rect = Rect::from_min_size(
                        Pos2::new(hdr_rect.right() - btn_w, hdr_rect.bottom() - btn_h),
                        Vec2::new(btn_w, btn_h),
                    );
                    let btn_resp = ui.interact(btn_rect, Id::new("dash_new_btn"), Sense::click());
                    let hovered_btn = btn_resp.hovered();
                    let fill = if btn_resp.is_pointer_button_down_on() {
                        Color32::from_rgb(0x1D, 0x4E, 0xD8)
                    } else if hovered_btn {
                        Color32::from_rgb(0x25, 0x63, 0xEB)
                    } else {
                        Color32::from_rgb(0x3B, 0x82, 0xF6)
                    };
                    ui.painter().rect_filled(btn_rect, CornerRadius::same(6), fill);
                    ui.painter().text(
                        btn_rect.center(),
                        Align2::CENTER_CENTER,
                        crate::i18n::tr("New +"),
                        semibold(13.0),
                        Color32::WHITE,
                    );
                    if hovered_btn {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let btn_resp = btn_resp.on_hover_text(
                        crate::i18n::tr("Create a container, gadget or note. Everything is saved automatically and included in backup export/import."),
                    );
                    if btn_resp.clicked() {
                        let mx = (btn_rect.right() - 218.0).max(8.0);
                        self.new_menu = Some(Pos2::new(mx, btn_rect.bottom() + 4.0));
                    }
                    // scope_builder n'avance pas le curseur parent : réserver la
                    // hauteur de l'en-tête (78) + marge (16) avant la suite.
                    let _ = ui.allocate_space(Vec2::new(left_w, 94.0));

                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new(crate::i18n::tr("Active Shortcut Containers"))
                                .font(semibold(16.0))
                                .color(ACCENT),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(10.0);
                            egui::ComboBox::from_id_salt("dash_cont_view")
                                .width(140.0)
                                .selected_text(egui::RichText::new(if self.dash_container_list { "Simple list" } else { "Cards" }).color(ACCENT))
                                .show_ui(ui, |ui| {
                                    if ui.selectable_label(!self.dash_container_list, crate::i18n::tr("Cards")).clicked() {
                                        self.dash_container_list = false;
                                    }
                                    if ui.selectable_label(self.dash_container_list, crate::i18n::tr("Simple list")).clicked() {
                                        self.dash_container_list = true;
                                    }
                                });
                        });
                    });
                    ui.add_space(6.0);

                    if self.dash_container_list {
                        for i in 0..self.config.containers.len() {
                            let c = self.config.containers[i].clone();
                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(left_w, 42.0), Sense::click());
                            let r = rect.shrink2(Vec2::new(10.0, 3.0));
                            let p = ui.painter().clone();
                            p.rect_filled(r, CornerRadius::same(8), Color32::from_rgba_unmultiplied(255, 255, 255, 0x12));
                            p.rect_stroke(r, CornerRadius::same(8), Stroke::new(1.0, if resp.hovered() { ACCENT } else { Color32::from_rgb(0x1C, 0x26, 0x30) }), egui::StrokeKind::Inside);
                            p.text(Pos2::new(r.left() + 12.0, r.center().y), egui::Align2::LEFT_CENTER, truncate_name(&c.name, 30), semibold(13.0), GUI_TEXT);
                            p.text(Pos2::new(r.right() - 40.0, r.center().y), egui::Align2::RIGHT_CENTER, c.shortcuts.len().to_string(), egui::FontId::proportional(11.0), SMALL);
                            let x_rect = Rect::from_center_size(Pos2::new(r.right() - 16.0, r.center().y), Vec2::new(22.0, 22.0));
                            paint_x(&p, x_rect.center(), 3.0, SMALL, 1.1);
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() {
                                if let Some(pp) = resp.interact_pointer_pos() {
                                    if x_rect.contains(pp) {
                                        remove_c.set(Some(i));
                                    } else {
                                        self.selected_container = Some(i);
                                        self.selected_gadget = None;
                                        self.island_selected_widget = None;
                                        self.dash_page = DashPage::Containers;
                                    }
                                }
                            }
                        }
                    } else {
                        // Cartes XAML : Border Margin=10 Width=HalfWidth (floor(w/2)-22),
                        // CornerRadius=12, Padding=14, fond PreviewBackgroundBrush (body/gradient),
                        // bord = HeaderColor à 50%, survol = accent. 1 colonne si étroit.
                        let cols = if left_w >= 360.0 { 2usize } else { 1usize };
                        let card_w = ((left_w / cols as f32).floor() - 22.0).max(110.0);
                        let card_h = 212.0f32;
                        let mut row_start = 0usize;
                        while row_start < self.config.containers.len() {
                            let row_end = (row_start + cols).min(self.config.containers.len());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                                for i in row_start..row_end {
                                    let c = self.config.containers[i].clone();
                                    ui.add_space(10.0);
                                    // Border Margin=10 : la carte est en retrait de 10 px dans sa case.
                                    let (outer, resp) = ui.allocate_exact_size(Vec2::new(card_w, card_h + 20.0), Sense::click());
                                    let card = outer.shrink2(Vec2::new(0.0, 10.0));
                                    let p = ui.painter().clone();
                                    let body_c = theme::parse_color(&c.body_color, 1.0);
                                    if c.body_gradient_enabled {
                                        if let Some(g) = &c.gradient_end_color {
                                            let end_c = theme::parse_color(g, 1.0);
                                            gradient_rounded_rect(&p, card, CornerRadius::same(12), body_c, end_c, c.gradient_angle);
                                        } else {
                                            p.rect_filled(card, CornerRadius::same(12), body_c);
                                        }
                                    } else {
                                        p.rect_filled(card, CornerRadius::same(12), body_c);
                                    }
                                    let brd = if self.selected_container == Some(i) || resp.hovered() {
                                        ACCENT
                                    } else {
                                        theme::parse_color(&c.header_color, 0.5)
                                    };
                                    p.rect_stroke(card, CornerRadius::same(12), Stroke::new(1.0, brd), egui::StrokeKind::Inside);
                                    // En-tête : nom 15 SemiBold, compteur 11, bouton × 10.
                                    let hdr_y = card.top() + 14.0 + 10.0;
                                    p.text(
                                        Pos2::new(card.left() + 14.0, hdr_y),
                                        egui::Align2::LEFT_CENTER,
                                        truncate_name(&c.name, 20),
                                        semibold(15.0),
                                        GUI_TEXT,
                                    );
                                    let x_rect = Rect::from_center_size(Pos2::new(card.right() - 21.0, hdr_y), Vec2::new(18.0, 18.0));
                                    p.text(
                                        Pos2::new(x_rect.left() - 8.0, hdr_y),
                                        egui::Align2::RIGHT_CENTER,
                                        c.shortcuts.len().to_string(),
                                        egui::FontId::proportional(11.0),
                                        SMALL,
                                    );
                                    paint_x(&p, x_rect.center(), 3.2, if x_rect.contains(ui.ctx().input(|i| i.pointer.hover_pos()).unwrap_or(Pos2::ZERO)) { ACCENT } else { SMALL }, 1.1);
                                    if c.is_android_folder {
                                        // Aperçu Android Folder : tuile 96x96, grille 3 colonnes (padding 10).
                                        let tile_size = 96.0f32;
                                        let content_top = card.top() + 46.0;
                                        let content_h = (card.height() - 46.0 - 14.0).max(tile_size);
                                        let tile_top = content_top
                                            + if c.android_show_label {
                                                ((content_h - tile_size - 18.0) / 2.0).max(0.0)
                                            } else {
                                                (content_h - tile_size) / 2.0
                                            };
                                        let tile = Rect::from_min_size(
                                            Pos2::new(card.center().x - tile_size / 2.0, tile_top),
                                            Vec2::new(tile_size, tile_size),
                                        );
                                        let rr = CornerRadius::same(c.android_tile_corner_radius.clamp(0.0, 43.0) as u8);
                                        let (tile_start, tile_end, tile_grad) =
                                            super::android_tile_fill_colors(&c, 1.0);
                                        if tile_grad {
                                            super::gradient_rounded_rect(
                                                &p,
                                                tile,
                                                rr,
                                                tile_start,
                                                tile_end,
                                                c.android_panel_gradient_angle,
                                            );
                                        } else {
                                            p.rect_filled(tile, rr, tile_start);
                                        }
                                        if c.android_tile_show_border {
                                            p.rect_stroke(tile, rr, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x40)), egui::StrokeKind::Inside);
                                        }
                                        let inner = tile.shrink(10.0);
                                        let cell = inner.width() / 3.0;
                                        for k in 0..9usize {
                                            if let Some(item) = c.shortcuts.get(k) {
                                                let r = k / 3;
                                                let col = k % 3;
                                                let ic = Rect::from_center_size(
                                                    Pos2::new(inner.left() + cell * (col as f32 + 0.5), inner.top() + cell * (r as f32 + 0.5)),
                                                    Vec2::new(20.0, 20.0),
                                                );
                                                if let Some(t) = self.icons.get(ui.ctx(), &item.icon_source()) {
                                                    p.image(t.id, ic, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                                                }
                                            }
                                        }
                                        if c.android_show_label {
                                            let lbl = truncate_name(&c.name, 18);
                                            let gal = p.layout_no_wrap(
                                                lbl,
                                                egui::FontId::proportional(10.0),
                                                Color32::WHITE,
                                            );
                                            let pill = Rect::from_center_size(
                                                Pos2::new(card.center().x, tile.bottom() + 6.0 + gal.size().y * 0.5),
                                                Vec2::new(gal.size().x + 14.0, gal.size().y + 6.0),
                                            );
                                            p.rect_filled(
                                                pill,
                                                CornerRadius::same(8),
                                                Color32::from_rgba_unmultiplied(0, 0, 0, 0xA6),
                                            );
                                            p.galley(
                                                Pos2::new(pill.center().x - gal.size().x * 0.5, pill.center().y - gal.size().y * 0.5),
                                                gal,
                                                Color32::WHITE,
                                            );
                                        }
                                    } else {
                                        // TopFourShortcuts : WrapPanel, cellules Grid Margin=6,4
                                        // (icône 44x44 radius 8 + libellé 10 px largeur 60).
                                        let shown = c.shortcuts.len().min(4);
                                        let inner_w = (card_w - 28.0).max(60.0);
                                        let cols = ((inner_w / 72.0).floor() as usize).clamp(1, 4);
                                        let first_row = card.top() + 14.0 + 20.0 + 12.0 + 4.0;
                                        for (k, item) in c.shortcuts.iter().take(shown).enumerate() {
                                            let col = k % cols;
                                            let row = k / cols;
                                            let center_x = card.left() + 14.0 + col as f32 * 72.0 + 6.0 + 30.0;
                                            let box_top = first_row + row as f32 * 69.0;
                                            let ib = Rect::from_min_size(Pos2::new(center_x - 22.0, box_top), Vec2::new(44.0, 44.0));
                                            p.rect_filled(ib, CornerRadius::same(8), Color32::from_rgb(0x0C, 0x11, 0x16));
                                            p.rect_stroke(ib, CornerRadius::same(8), Stroke::new(1.0, Color32::from_rgb(0x1C, 0x26, 0x30)), egui::StrokeKind::Inside);
                                            if let Some(t) = self.icons.get(ui.ctx(), &item.icon_source()) {
                                                p.image(t.id, Rect::from_center_size(ib.center(), Vec2::new(32.0, 32.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                                            } else {
                                                let initials: String = item.display_name().chars().take(2).collect::<String>().to_uppercase();
                                                p.text(ib.center(), egui::Align2::CENTER_CENTER, initials, semibold(13.0), Color32::WHITE);
                                            }
                                            p.text(
                                                Pos2::new(center_x, ib.bottom() + 4.0),
                                                egui::Align2::CENTER_TOP,
                                                truncate_name(&item.display_name(), 11),
                                                egui::FontId::proportional(10.0),
                                                GUI_TEXT,
                                            );
                                        }
                                    }
                                    if resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if resp.clicked() {
                                        if let Some(pp) = resp.interact_pointer_pos() {
                                            if x_rect.contains(pp) {
                                                remove_c.set(Some(i));
                                            } else {
                                                self.selected_container = Some(i);
                                                self.selected_gadget = None;
                                                self.island_selected_widget = None;
                                                self.dash_page = DashPage::Containers;
                                            }
                                        }
                                    }
                                }
                            });
                            row_start = row_end;
                        }
                    }

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new(crate::i18n::tr("Active Desktop Widgets"))
                                .font(semibold(16.0))
                                .color(ACCENT),
                        );
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        Frame::new()
                            .fill(GUI_CARD)
                            .stroke(Stroke::new(1.0, GUI_BORDER))
                            .inner_margin(egui::Margin::same(4))
                            .show(ui, |ui| {
                                ui.set_min_width((left_w - 28.0).max(120.0));
                                ui.spacing_mut().item_spacing = Vec2::new(0.0, 4.0);
                                egui::ScrollArea::vertical()
                                    .id_salt("dash_widgets_list")
                                    .max_height(250.0)
                                    .show(ui, |ui| {
                                        for gi in 0..self.config.gadgets.len() {
                                            let g = self.config.gadgets[gi].clone();
                                            let type_name = match g.kind {
                                                GadgetKind::Clock => "Clock",
                                                GadgetKind::Sysmon => "SystemMonitor",
                                                GadgetKind::PostIt => "PostIt",
                                                GadgetKind::NowPlaying => "NowPlaying",
                                                GadgetKind::Radio => "Radio",
                                                GadgetKind::Football => "Football",
                                            };
                                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::click());
                                            let r = rect.shrink2(Vec2::new(2.0, 1.0));
                                            let sel = self.selected_gadget == Some(gi) && self.selected_container.is_none();
                                            let p = ui.painter().clone();
                                            p.rect_filled(r, CornerRadius::same(6), Color32::from_rgb(0x1C, 0x24, 0x2E));
                                            p.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, if sel { ACCENT } else { Color32::from_rgb(0x2A, 0x35, 0x42) }), egui::StrokeKind::Inside);
                                            p.text(Pos2::new(r.left() + 12.0, r.top() + 13.0), egui::Align2::LEFT_CENTER, truncate_name(&g.title, 26), semibold(13.0), GUI_TEXT);
                                            p.text(Pos2::new(r.left() + 12.0, r.top() + 31.0), egui::Align2::LEFT_CENTER, type_name, egui::FontId::proportional(10.0), SMALL);
                                            let coord = format!("{:.0}, {:.0}", g.x, g.y);
                                            p.text(Pos2::new(r.right() - 34.0, r.center().y), egui::Align2::RIGHT_CENTER, coord, egui::FontId::proportional(11.0), SMALL);
                                            let x_rect = Rect::from_center_size(Pos2::new(r.right() - 14.0, r.center().y), Vec2::new(20.0, 20.0));
                                            paint_x(&p, x_rect.center(), 3.6, Color32::from_rgb(0xFF, 0x5F, 0x56), 1.4);
                                            if resp.hovered() {
                                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                            }
                                            if resp.clicked() {
                                                if let Some(pp) = resp.interact_pointer_pos() {
                                                    if x_rect.contains(pp) {
                                                        remove_g.set(Some(gi));
                                                    } else {
                                                        self.selected_gadget = Some(gi);
                                                        self.selected_container = None;
                                                        self.island_selected_widget = None;
                                                    }
                                                }
                                            }
                                        }
                                    });
                            });
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new(crate::i18n::tr("Dynamic Island Widgets"))
                                .font(semibold(16.0))
                                .color(ACCENT),
                        );
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        Frame::new()
                            .fill(GUI_CARD)
                            .stroke(Stroke::new(1.0, GUI_BORDER))
                            .inner_margin(egui::Margin::same(4))
                            .show(ui, |ui| {
                                ui.set_min_width((left_w - 28.0).max(120.0));
                                ui.spacing_mut().item_spacing = Vec2::new(0.0, 4.0);
                                egui::ScrollArea::vertical()
                                    .id_salt("dash_island_widgets_list")
                                    .max_height(250.0)
                                    .show(ui, |ui| {
                                        let keys = self.config.settings.island_widgets.clone();
                                        for key in keys {
                                            let display = self.island_widget_label(&key);
                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(ui.available_width(), 48.0),
                                                Sense::click(),
                                            );
                                            let r = rect.shrink2(Vec2::new(2.0, 1.0));
                                            let sel = self.island_selected_widget.as_deref() == Some(key.as_str());
                                            let p = ui.painter().clone();
                                            p.rect_filled(r, CornerRadius::same(6), Color32::from_rgb(0x1C, 0x24, 0x2E));
                                            p.rect_stroke(
                                                r,
                                                CornerRadius::same(6),
                                                Stroke::new(
                                                    1.0,
                                                    if sel { ACCENT } else { Color32::from_rgb(0x2A, 0x35, 0x42) },
                                                ),
                                                egui::StrokeKind::Inside,
                                            );
                                            p.text(
                                                Pos2::new(r.left() + 12.0, r.top() + 13.0),
                                                egui::Align2::LEFT_CENTER,
                                                truncate_name(&display, 26),
                                                semibold(13.0),
                                                GUI_TEXT,
                                            );
                                            p.text(
                                                Pos2::new(r.left() + 12.0, r.top() + 31.0),
                                                egui::Align2::LEFT_CENTER,
                                                truncate_name(&key, 34),
                                                egui::FontId::proportional(10.0),
                                                SMALL,
                                            );
                                            let x_rect = Rect::from_center_size(
                                                Pos2::new(r.right() - 14.0, r.center().y),
                                                Vec2::new(20.0, 20.0),
                                            );
                                            paint_x(&p, x_rect.center(), 3.6, Color32::from_rgb(0xFF, 0x5F, 0x56), 1.4);
                                            if resp.hovered() {
                                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                            }
                                            if resp.clicked() {
                                                if let Some(pp) = resp.interact_pointer_pos() {
                                                    if x_rect.contains(pp) {
                                                        self.config.settings.island_widgets.retain(|k| k != &key);
                                                        self.mark_dirty();
                                                    } else {
                                                        self.open_island_widget_editor(&key);
                                                    }
                                                }
                                            }
                                        }
                                    });
                            });
                    });
                },
            );
            let left_h = left_resp.response.rect.height();
            ui.add_space(gap);
            // -------- Colonne droite : Widget Customization (340 px) --------
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, ui.available_height().max(400.0)),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(right_w);
                    let panel_h = (left_h - 32.0).max(320.0);
                    Frame::new()
                        .fill(GUI_CARD)
                        .stroke(Stroke::new(1.0, GUI_BORDER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(egui::Margin::same(16))
                        .outer_margin(egui::Margin::ZERO)
                        .show(ui, |ui| {
                            let inner_w = (right_w - 32.0).max(120.0);
                            ui.set_width(inner_w);
                            ui.set_max_width(inner_w);
                            ui.set_min_size(Vec2::new(inner_w, panel_h));
                            let widget_sel = self.selected_container.is_none()
                                && self.selected_gadget.map(|i| i < self.config.gadgets.len()).unwrap_or(false);
                            if widget_sel || self.island_selected_widget.is_some() {
                                egui::ScrollArea::vertical()
                                    .id_salt("dash_widget_custom")
                                    .show(ui, |ui| {
                                        self.draw_customization(ui);
                                    });
                            } else {
                                ui.allocate_ui_with_layout(
                                    ui.available_size(),
                                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(crate::i18n::tr("Select an active widget from the list to customize it."))
                                                .size(12.0)
                                                .color(SMALL),
                                        );
                                    },
                                );
                            }
                        });
                },
            );
        });
    }

    fn page_containers(&mut self, ui: &mut Ui, remove_c: &std::cell::Cell<Option<usize>>) {
        ui.label(egui::RichText::new(crate::i18n::tr("Containers")).size(28.0).strong().color(GUI_TEXT));
        ui.add_space(8.0);
        let mut changed = false;

        // -------- Container Properties --------
        self.selected_gadget = None;
        let sel_idx = self.selected_container.filter(|i| *i < self.config.containers.len());
        arctic_card_if(ui, "Container Properties", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Select Container"));
                let combo_w = (ui.available_width() - 8.0).clamp(120.0, 260.0);
                let cur_name = sel_idx.map(|i| self.config.containers[i].name.clone()).unwrap_or_default();
                egui::ComboBox::from_id_salt("cont_select_combo")
                    .width(combo_w)
                    .selected_text(cur_name)
                    .show_ui(ui, |ui| {
                        for i in 0..self.config.containers.len() {
                            let nm = self.config.containers[i].name.clone();
                            if ui.selectable_label(sel_idx == Some(i), nm).clicked() {
                                self.selected_container = Some(i);
                                self.island_selected_widget = None;
                            }
                        }
                    });
            });
            if let Some(i) = sel_idx {
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Container Name"));
                    let edit_w = (ui.available_width() - 8.0).clamp(120.0, 260.0);
                    let mut nm = self.config.containers[i].name.clone();
                    if arctic_text_edit(ui, &mut nm, edit_w, "") {
                        self.config.containers[i].name = nm;
                        changed = true;
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Copy settings from"));
                    let choices: Vec<(usize, String)> = self
                        .config
                        .containers
                        .iter()
                        .enumerate()
                        .filter(|(j, _)| *j != i)
                        .map(|(j, c)| (j, c.name.clone()))
                        .collect();
                    let valid = self
                        .copy_source_container
                        .filter(|s| *s < self.config.containers.len() && *s != i);
                    let cur_name = valid.map(|s| self.config.containers[s].name.clone());
                    let combo_w = (ui.available_width() - 240.0).clamp(100.0, 240.0);
                    let mut sel_src = self.copy_source_container;
                    egui::ComboBox::from_id_salt("cont_copy_source")
                        .width(combo_w)
                        .selected_text(cur_name.unwrap_or_else(|| "Choose container...".to_string()))
                        .show_ui(ui, |ui| {
                            for (j, nm) in &choices {
                                if ui.selectable_label(valid == Some(*j), nm).clicked() {
                                    sel_src = Some(*j);
                                }
                            }
                        });
                    if sel_src != self.copy_source_container {
                        self.copy_source_container = sel_src;
                    }
                    let has_src = self
                        .copy_source_container
                        .map(|s| s < self.config.containers.len() && s != i)
                        .unwrap_or(false);
                    if ui
                        .add_enabled(has_src, egui::Button::new(crate::i18n::tr("Copy settings (no shortcuts)")))
                        .on_hover_text(crate::i18n::tr("Copy this source container's settings, keeping the current container's shortcuts and position"))
                        .clicked()
                    {
                        if let Some(src_i) = self
                            .copy_source_container
                            .filter(|s| *s < self.config.containers.len() && *s != i)
                        {
                            let src = self.config.containers[src_i].clone();
                            self.config.containers[i].copy_settings_from(&src);
                            changed = true;
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button(crate::i18n::tr("Reset to Defaults")).clicked() {
                        let kind = self.config.containers[i].default_type_key();
                        let id = self.config.containers[i].id.clone();
                        let mut d = self.config.default_for_type(kind);
                        d.id = id;
                        d.x = self.config.containers[i].x;
                        d.y = self.config.containers[i].y;
                        d.shortcuts = self.config.containers[i].shortcuts.clone();
                        if kind == "portal" {
                            d.folder_portal_path = self.config.containers[i].folder_portal_path.clone();
                        }
                        self.config.containers[i] = d;
                        changed = true;
                    }
                    if ui.button(crate::i18n::tr("Save Defaults")).clicked() {
                        let c = self.config.containers[i].clone();
                        self.config.set_default_for_container(&c);
                        changed = true;
                    }
                    if ui.button(crate::i18n::tr("Duplicate")).clicked() {
                        let mut dup = self.config.containers[i].clone();
                        dup.id = crate::core::container::new_id();
                        dup.x += 30.0;
                        dup.y += 30.0;
                        self.config.containers.push(dup);
                        changed = true;
                    }
                    if ui.button(crate::i18n::tr("Duplicate without shortcuts")).clicked() {
                        let mut dup = self.config.containers[i].clone();
                        dup.id = crate::core::container::new_id();
                        dup.x += 30.0;
                        dup.y += 30.0;
                        dup.shortcuts.clear();
                        dup.encrypted_shortcuts = None;
                        self.config.containers.push(dup);
                        changed = true;
                    }
                    if ui.button(crate::i18n::tr("Delete Container")).clicked() {
                        remove_c.set(Some(i));
                    }
                });
            }
        });

        // -------- Ajout de raccourci (chemin) --------
        arctic_card_if(ui, "Shortcuts", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Shortcut / folder path:"));
                // Largeur adaptée pour que le bouton "+ Add" et la marge droite
                // de la carte restent toujours visibles (pas de débordement).
                let edit_w = (ui.available_width() - 70.0).clamp(120.0, 320.0);
                arctic_text_edit(ui, &mut self.new_path, edit_w, "C:\\...\\app.exe or folder");
                if ui.button(crate::i18n::tr("+ Add")).clicked() {
                    if let Some(i) = sel_idx {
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
                            changed = true;
                        }
                    }
                }
            });
            if let Some(i) = sel_idx {
                let shortcuts: Vec<Item> = self.config.containers[i].shortcuts.clone();
                ui.label(crate::i18n::tr_fmt("{} items", &[shortcuts.len().to_string()]));
                if shortcuts.is_empty() {
                    ui.label(
                        egui::RichText::new(crate::i18n::tr("No shortcuts yet. Paste a path above and click + Add."))
                            .size(11.0)
                            .color(Color32::from_rgb(0x52, 0x64, 0x75)),
                    );
                } else {
                    let mut remove_k: Option<usize> = None;
                    let icons = &mut self.icons;
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                        for (k, item) in shortcuts.iter().take(24).enumerate() {
                            let (cell, resp) = ui.allocate_exact_size(Vec2::new(82.0, 84.0), Sense::click());
                            let p = ui.painter().clone();
                            let hovered = resp.hovered();
                            p.rect_filled(cell, CornerRadius::same(8), Color32::from_rgb(0x12, 0x19, 0x21));
                            p.rect_stroke(
                                cell,
                                CornerRadius::same(8),
                                Stroke::new(1.0, if hovered { ACCENT } else { Color32::from_rgb(0x1C, 0x26, 0x30) }),
                                egui::StrokeKind::Inside,
                            );
                            let ic_rect = Rect::from_center_size(
                                Pos2::new(cell.center().x, cell.top() + 34.0),
                                Vec2::splat(40.0),
                            );
                            if let Some(t) = icons.get(ui.ctx(), &item.icon_source()) {
                                p.image(
                                    t.id,
                                    ic_rect,
                                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                    Color32::WHITE,
                                );
                            } else {
                                let initials: String = item
                                    .display_name()
                                    .chars()
                                    .filter(|c| c.is_alphanumeric())
                                    .take(2)
                                    .collect::<String>()
                                    .to_uppercase();
                                p.rect_filled(ic_rect, CornerRadius::same(8), category_color(item.category()));
                                p.text(
                                    ic_rect.center(),
                                    Align2::CENTER_CENTER,
                                    if initials.is_empty() { "?".to_string() } else { initials },
                                    semibold(15.0),
                                    Color32::WHITE,
                                );
                            }
                            let nm = item.display_name();
                            let mut njob = egui::text::LayoutJob::simple(
                                nm,
                                egui::FontId::proportional(10.0),
                                GUI_TEXT,
                                74.0,
                            );
                            njob.wrap.max_rows = 2;
                            njob.wrap.break_anywhere = true;
                            njob.wrap.overflow_character = Some('…');
                            njob.halign = egui::Align::Center;
                            let ngal = p.layout_job(njob);
                            p.galley(
                                Pos2::new(
                                    cell.center().x,
                                    (cell.bottom() - 4.0 - ngal.size().y).max(cell.top() + 52.0),
                                ),
                                ngal,
                                GUI_TEXT,
                            );
                            // Bouton retirer (×) en haut à droite de la tuile.
                            let xr = Rect::from_center_size(
                                Pos2::new(cell.right() - 11.0, cell.top() + 11.0),
                                Vec2::splat(16.0),
                            );
                            let xh = ui
                                .ctx()
                                .input(|i| i.pointer.hover_pos())
                                .map(|q| xr.contains(q))
                                .unwrap_or(false);
                            p.circle_filled(
                                xr.center(),
                                8.0,
                                if xh {
                                    Color32::from_rgb(0x7F, 0x1D, 0x1D)
                                } else {
                                    Color32::from_rgba_unmultiplied(0, 0, 0, 120)
                                },
                            );
                            let xs = Stroke::new(
                                1.3,
                                if xh { Color32::WHITE } else { Color32::from_rgb(0xFC, 0xA5, 0xA5) },
                            );
                            p.line_segment(
                                [
                                    Pos2::new(xr.center().x - 3.0, xr.center().y - 3.0),
                                    Pos2::new(xr.center().x + 3.0, xr.center().y + 3.0),
                                ],
                                xs,
                            );
                            p.line_segment(
                                [
                                    Pos2::new(xr.center().x + 3.0, xr.center().y - 3.0),
                                    Pos2::new(xr.center().x - 3.0, xr.center().y + 3.0),
                                ],
                                xs,
                            );
                            if hovered {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            let tip = if item.target_path.is_empty() {
                                item.display_name()
                            } else {
                                item.target_path.clone()
                            };
                            let resp = resp.on_hover_text(tip);
                            if resp.clicked() {
                                if let Some(pp) = resp.interact_pointer_pos() {
                                    if xr.contains(pp) {
                                        remove_k = Some(k);
                                    }
                                }
                            }
                        }
                    });
                    if let Some(k) = remove_k {
                        if k < self.config.containers[i].shortcuts.len() {
                            self.config.containers[i].shortcuts.remove(k);
                            self.fx.trigger(format!("cfx:{}", i));
                            changed = true;
                        }
                    }
                }
            }
        });

        if let Some(i) = self.selected_container.filter(|i| *i < self.config.containers.len()) {
            // -------- Configure SVG Buttons (SVG Button Container) --------
            if self.config.containers[i].is_svg_button_container {
                arctic_card_if(ui, "Configure SVG Buttons", |ui| {
                    let n = self.config.containers[i].shortcuts.len();
                    ui.label(crate::i18n::tr("Select Button to Edit"));
                    ui.horizontal_wrapped(|ui| {
                        for k in 0..n {
                            let nm = self.config.containers[i].shortcuts[k].display_name();
                            if ui.selectable_label(self.svg_edit_index == Some(k), truncate_name(&nm, 16)).clicked() {
                                self.svg_edit_index = Some(k);
                            }
                        }
                    });
                    if ui.button(crate::i18n::tr("Add Button")).clicked() {
                        let mut it = Item::default();
                        it.name = "Button".to_string();
                        it.svg_content = Some("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"9\" fill=\"#7DD3FC\"/></svg>".to_string());
                        self.config.containers[i].shortcuts.push(it);
                        self.svg_edit_index = Some(self.config.containers[i].shortcuts.len() - 1);
                        changed = true;
                    }
                    let mut del_idx: Option<usize> = None;
                    if let Some(k) = self.svg_edit_index {
                        if k < self.config.containers[i].shortcuts.len() {
                            ui.add_space(6.0);
                            section_label(ui, "Edit Button Properties");
                            let it = &mut self.config.containers[i].shortcuts[k];
                            ui.horizontal_wrapped(|ui| {
                                ui.label(crate::i18n::tr("Button Name"));
                                changed |= arctic_text_edit(ui, &mut it.name, (ui.available_width() - 8.0).clamp(100.0, 220.0), "");
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label(crate::i18n::tr("Target / URL"));
                                changed |= arctic_text_edit(ui, &mut it.target_path, (ui.available_width() - 8.0).clamp(100.0, 260.0), "C:\\... or https://...");
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label(crate::i18n::tr("Arguments"));
                                changed |= arctic_text_edit(ui, &mut it.arguments, (ui.available_width() - 8.0).clamp(100.0, 220.0), "(optional)");
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label(crate::i18n::tr("Global Hotkey"));
                                changed |= arctic_text_edit(ui, &mut it.hotkey, (ui.available_width() - 8.0).clamp(100.0, 160.0), "Ctrl+Alt+K");
                            });
                            ui.label(crate::i18n::tr("SVG Vector Content (XML code)"));
                            let mut svg = it.svg_content.clone().unwrap_or_default();
                            let before = svg.clone();
                            ui.scope(|ui| {
                                ui.visuals_mut().extreme_bg_color = Color32::from_rgb(0x1F, 0x27, 0x31);
                                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x2D, 0x3A, 0x4B));
                                let resp = ui.add(egui::TextEdit::multiline(&mut svg).desired_width(f32::INFINITY).desired_rows(6));
                                crate::app::textedit::context_menu(ui, &resp, &mut svg, true);
                            });
                            if svg != before {
                                it.svg_content = Some(svg);
                                changed = true;
                            }
                            if ui.button(crate::i18n::tr("Delete Button")).clicked() {
                                del_idx = Some(k);
                            }
                        }
                    }
                    if let Some(k) = del_idx {
                        if k < self.config.containers[i].shortcuts.len() {
                            self.config.containers[i].shortcuts.remove(k);
                            self.fx.trigger(format!("cfx:{}", i));
                        }
                        self.svg_edit_index = None;
                        changed = true;
                    }
                });
            }
            // -------- Android Folder Settings --------
            if self.config.containers[i].is_android_folder {
                arctic_card_if(ui, "Android Folder Settings", |ui| {
                    let c = &mut self.config.containers[i];
                    ui.label(
                        egui::RichText::new(crate::i18n::tr_fmt("Container: {}", &[c.name.clone()]))
                            .size(10.0)
                            .color(MUTED),
                    );
                    changed |= arctic_switch(ui, &mut c.android_open_at_click, "Open the panel where you clicked");
                    changed |= arctic_slider(ui, &mut c.android_panel_width, 280.0, 900.0, "Panel width");
                    changed |= arctic_slider(ui, &mut c.android_panel_height, 200.0, 700.0, "Panel height");
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(crate::i18n::tr("View mode")).size(10.0).color(MUTED));
                        egui::ComboBox::from_id_salt("android_view_mode")
                            .width(110.0)
                            .selected_text(if c.view_mode == "Details" { "Details" } else { "Icons" })
                            .show_ui(ui, |ui| {
                                for v in ["Icons", "Details"] {
                                    changed |= ui
                                        .selectable_value(&mut c.view_mode, v.to_string(), v)
                                        .changed();
                                }
                            });
                    });
                    changed |= arctic_switch(ui, &mut c.auto_hide, "Auto-close panel when idle");
                    if c.auto_hide {
                        changed |= arctic_slider(ui, &mut c.auto_hide_delay_ms, 0.0, 10000.0, "Idle close delay (ms, 0 = instant)");
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(crate::i18n::tr("Exact delay")).size(10.0).color(MUTED));
                            let r = ui.add(
                                egui::DragValue::new(&mut c.auto_hide_delay_ms)
                                    .range(0.0..=10000.0)
                                    .speed(25.0)
                                    .max_decimals(0)
                                    .suffix(" ms"),
                            );
                            changed |= r.changed();
                        });
                    }
                    ui.add_space(4.0);
                    section_label(ui, "Grid");
                    changed |= arctic_slider(ui, &mut c.android_icon_size, 32.0, 120.0, "Icon size");
                    changed |= arctic_slider(ui, &mut c.android_icon_gap, 0.0, 40.0, "Icon spacing");
                    let mut slines = c.android_shortcut_max_lines() as u32;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(crate::i18n::tr("Shortcut names max lines")).size(10.0).color(MUTED));
                        egui::ComboBox::from_id_salt("android_shortcut_lines")
                            .width(90.0)
                            .selected_text(format!("{} line{}", slines, if slines > 1 { "s" } else { "" }))
                            .show_ui(ui, |ui| {
                                for n in 1..=3u32 {
                                    if ui
                                        .selectable_label(slines == n, format!("{} line{}", n, if n > 1 { "s" } else { "" }))
                                        .clicked()
                                    {
                                        slines = n;
                                    }
                                }
                            });
                    });
                    if slines != c.android_shortcut_max_lines() as u32 {
                        // 1/2 lignes restent portées par two_line_shortcuts (compat .NET) ;
                        // 3 lignes est un réglage explicite.
                        if slines == 3 {
                            c.android_shortcut_lines = 3;
                            c.two_line_shortcuts = true;
                        } else {
                            c.android_shortcut_lines = 0;
                            c.two_line_shortcuts = slines > 1;
                        }
                        changed = true;
                    }
                    ui.label(
                        egui::RichText::new(crate::i18n::tr("Shortcut names in the open panel wrap up to this limit and end with an ellipsis beyond it."))
                            .size(10.0)
                            .color(Color32::from_rgb(0x52, 0x64, 0x75)),
                    );
                    ui.add_space(4.0);
                    section_label(ui, "Title & Label");
                    changed |= arctic_switch(ui, &mut c.android_show_header, "Show panel title");
                    changed |= arctic_switch(ui, &mut c.show_hamburger, "Show hamburger menu");
                    changed |= arctic_switch(ui, &mut c.show_search, "Show search button");
                    if c.android_show_header {
                        changed |= arctic_slider(ui, &mut c.android_header_font_size, 14.0, 40.0, "Title size");
                        changed |= arctic_switch(ui, &mut c.android_title_two_line, "Two-line title");
                    }
                    changed |= arctic_switch(ui, &mut c.android_show_label, "Show name under the tile");
                    if c.android_show_label {
                        changed |= arctic_slider(ui, &mut c.android_label_gap, -10.0, 40.0, "Gap below the tile");
                    }
                });
                arctic_card_if(ui, "Android Folder Appearance", |ui| {
                    let c = &mut self.config.containers[i];
                    field_label(ui, "Theme");
                    let cur_ct = if c.container_theme_name.is_empty() {
                        "Custom".to_string()
                    } else {
                        c.container_theme_name.clone()
                    };
                    egui::ComboBox::from_id_salt("android_theme_combo")
                        .width(200.0)
                        .selected_text(cur_ct)
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(c.container_theme_name.is_empty(), crate::i18n::tr("Custom")).clicked() {
                                c.container_theme_name.clear();
                                changed = true;
                            }
                            for t in theme::presets() {
                                if ui
                                    .selectable_label(c.container_theme_name == t.name, t.name)
                                    .clicked()
                                {
                                    c.header_color = t.header.to_string();
                                    c.body_color = t.body.to_string();
                                    c.title_color = t.title.to_string();
                                    c.labels_color = t.labels.to_string();
                                    c.android_panel_background_color = t.body.to_string();
                                    c.android_panel_gradient_end_color = Some(t.header.to_string());
                                    c.container_theme_name = t.name.to_string();
                                    changed = true;
                                }
                            }
                        });
                    field_label(ui, "Panel background color");
                    changed |= color_swatches(ui, &mut c.android_panel_background_color);
                    changed |= hex_field(ui, "Custom", &mut c.android_panel_background_color);
                    changed |= arctic_switch(ui, &mut c.android_panel_gradient_enabled, "Gradient background");
                    if c.android_panel_gradient_enabled {
                        let mut end = c.android_panel_gradient_end_color.clone().unwrap_or_default();
                        if hex_field(ui, "Gradient end (empty = auto)", &mut end) {
                            c.android_panel_gradient_end_color = if end.trim().is_empty() { None } else { Some(end) };
                            changed = true;
                        }
                        changed |= arctic_slider(ui, &mut c.android_panel_gradient_angle, 0.0, 360.0, "Gradient angle (°)");
                    }
                    changed |= arctic_slider(ui, &mut c.android_panel_background_opacity, 0.0, 100.0, "Panel background opacity (%)");
                    changed |= arctic_slider(ui, &mut c.android_open_opacity, 0.0, 100.0, "Open panel opacity (%)");
                    changed |= arctic_slider(ui, &mut c.android_closed_opacity, 0.0, 100.0, "Closed tile opacity (%)");
                    ui.add_space(4.0);
                    section_label(ui, "Shape & Borders");
                    changed |= arctic_slider(ui, &mut c.android_panel_corner_radius, 0.0, 60.0, "Panel corner radius");
                    changed |= arctic_switch(ui, &mut c.android_panel_show_border, "Panel border");
                    changed |= arctic_slider(ui, &mut c.android_tile_corner_radius, 0.0, 40.0, "Tile corner radius");
                    changed |= arctic_switch(ui, &mut c.android_tile_show_border, "Tile border");
                    ui.add_space(4.0);
                    section_label(ui, "Animation");
                    field_label(ui, "Open animation");
                    egui::ComboBox::from_id_salt("android_open_anim")
                        .width(180.0)
                        .selected_text(c.android_open_animation.clone())
                        .show_ui(ui, |ui| {
                            for anim in ["Scale", "Fade", "Zoom", "SlideUp", "Elastic"] {
                                changed |= ui
                                    .selectable_value(
                                        &mut c.android_open_animation,
                                        anim.to_string(),
                                        anim,
                                    )
                                    .changed();
                            }
                        });
                    changed |= arctic_slider(ui, &mut c.android_animation_duration_ms, 50.0, 1000.0, "Animation duration (ms)");
                    ui.add_space(4.0);
                    section_label(ui, "Backdrop");
                    field_label(ui, "Backdrop mode");
                    egui::ComboBox::from_id_salt("android_backdrop_mode")
                        .width(180.0)
                        .selected_text(match c.android_backdrop_mode.as_str() {
                            "Panel" => "Panel size",
                            _ => "Full screen",
                        })
                        .show_ui(ui, |ui| {
                            for (m, label) in [("Panel", "Panel size"), ("FullScreen", "Full screen")] {
                                changed |= ui
                                    .selectable_value(&mut c.android_backdrop_mode, m.to_string(), label)
                                    .changed();
                            }
                        });
                    if c.android_backdrop_mode != "Panel" && !c.android_backdrop_mode.is_empty() {
                        field_label(ui, "Backdrop style");
                        egui::ComboBox::from_id_salt("android_backdrop_style")
                            .width(180.0)
                            .selected_text(match c.android_backdrop_style.as_str() {
                                "Blur" => "Blur",
                                "Darkening" => "Darkening",
                                _ => "Color",
                            })
                            .show_ui(ui, |ui| {
                                for (s, label) in [("Color", "Color"), ("Blur", "Blur"), ("Darkening", "Darkening")] {
                                    changed |= ui
                                        .selectable_value(&mut c.android_backdrop_style, s.to_string(), label)
                                        .changed();
                                }
                            });
                        if c.android_backdrop_style == "Blur" || c.android_backdrop_style == "Darkening" {
                            let mut dim_pct = (c.android_backdrop_dim * 100.0).round();
                            if arctic_slider(ui, &mut dim_pct, 0.0, 100.0, "Backdrop dimming (%)") {
                                c.android_backdrop_dim = (dim_pct / 100.0).clamp(0.0, 1.0);
                                changed = true;
                            }
                            ui.label(
                                egui::RichText::new(crate::i18n::tr("0% = no dimming, 100% = fully dark backdrop."))
                                    .size(10.0)
                                    .color(Color32::from_rgb(0x52, 0x64, 0x75)),
                            );
                        } else {
                            field_label(ui, "Backdrop color");
                            changed |= color_swatches(ui, &mut c.android_backdrop_color);
                            changed |= hex_field(ui, "Custom", &mut c.android_backdrop_color);
                        }
                    }
                });
            }

            // -------- Behavior --------
            arctic_card_if(ui, "Behavior", |ui| {
                let c = &mut self.config.containers[i];
                ui.label(
                    egui::RichText::new(crate::i18n::tr_fmt("Container: {}", &[c.name.clone()]))
                        .size(10.0)
                        .color(MUTED),
                );
                changed |= arctic_switch(ui, &mut c.auto_hide, "Auto-close when idle (when mouse leaves)");
                changed |= arctic_slider(ui, &mut c.auto_hide_delay_ms, 0.0, 10000.0, "Idle close delay (ms, 0 = instant)");
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(crate::i18n::tr("Exact delay")).size(10.0).color(MUTED));
                    let r = ui.add(
                        egui::DragValue::new(&mut c.auto_hide_delay_ms)
                            .range(0.0..=10000.0)
                            .speed(25.0)
                            .max_decimals(0)
                            .suffix(" ms"),
                    );
                    changed |= r.changed();
                });
                changed |= arctic_switch(ui, &mut c.is_curtain_mode, "Curtain Mode");
                changed |= arctic_switch(ui, &mut c.is_curtain_pinned, "Curtain pinned");
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Direction"));
                    egui::ComboBox::from_id_salt("cont_curtain_dir")
                        .selected_text(c.curtain_direction.clone())
                        .show_ui(ui, |ui| {
                            for d in ["LeftToRight", "RightToLeft", "TopToBottom", "BottomToTop"] {
                                changed |= ui.selectable_value(&mut c.curtain_direction, d.to_string(), d).changed();
                            }
                        });
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Curtain title"));
                    if c.curtain_header_mode.is_empty() {
                        c.curtain_header_mode = "Vertical".to_string();
                    }
                    egui::ComboBox::from_id_salt("cont_curtain_hdr")
                        .selected_text(c.curtain_header_mode.clone())
                        .show_ui(ui, |ui| {
                            for m in ["Vertical", "Stacked", "Hidden"] {
                                changed |= ui.selectable_value(&mut c.curtain_header_mode, m.to_string(), m).changed();
                            }
                        });
                });
                changed |= arctic_slider(ui, &mut c.curtain_open_width, 100.0, 800.0, "Open Width");
                changed |= arctic_slider(ui, &mut c.curtain_shortcut_icon_size, 16.0, 64.0, "Icon Size");
                changed |= arctic_switch(ui, &mut c.is_locked, "Lock position");
                changed |= arctic_slider(ui, &mut c.collapsed_height, 20.0, 200.0, "Collapsed height (px)");
                let mut single = !c.open_on_double_click;
                if arctic_switch(ui, &mut single, "Single-click to open") {
                    c.open_on_double_click = !single;
                    changed = true;
                }
                changed |= arctic_switch(ui, &mut c.is_visible, "Visible");
                changed |= arctic_switch(ui, &mut c.is_android_folder, "Android Folder");
                changed |= arctic_switch(ui, &mut c.use_shell_context_menu, "Use shell context menu");
            });

            // -------- Containers (affichage) --------
            arctic_card_if(ui, "Containers", |ui| {
                let c = &mut self.config.containers[i];
                changed |= arctic_switch(ui, &mut c.show_shortcut_arrow, "Show shortcut arrow");
                section_label(ui, "Header controls");
                changed |= arctic_switch(ui, &mut c.show_hamburger, "Show hamburger menu");
                changed |= arctic_switch(ui, &mut c.show_search, "Show search button");
                changed |= arctic_switch(ui, &mut c.show_collapse_button, "Show collapse button");
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("View mode"));
                    egui::ComboBox::from_id_salt("cont_view_mode")
                        .selected_text(if c.view_mode.is_empty() { "Icons".to_string() } else { c.view_mode.clone() })
                        .show_ui(ui, |ui| {
                            for v in ["Icons", "Details"] {
                                changed |= ui.selectable_value(&mut c.view_mode, v.to_string(), v).changed();
                            }
                        });
                });
                changed |= arctic_slider(ui, &mut c.shortcut_icon_size, 24.0, 64.0, "Icon size");
                changed |= arctic_slider(ui, &mut c.animation_speed_ms, 100.0, 1000.0, "Animation speed");
                changed |= shortcut_lines_combo(ui, "cont_shortcut_lines", c);
                changed |= arctic_switch(ui, &mut c.show_counter, "Show item counter");
                ui.label(crate::i18n::tr("Auto-Sort Categories"));
                ui.horizontal_wrapped(|ui| {
                    for f in crate::core::autosort::CATEGORIES {
                        let has = c.auto_sort_categories.iter().any(|x| x.eq_ignore_ascii_case(f));
                        if ui.selectable_label(has, f).clicked() {
                            if has {
                                c.auto_sort_categories.retain(|x| !x.eq_ignore_ascii_case(f));
                            } else {
                                c.auto_sort_categories.push(f.to_string());
                            }
                            changed = true;
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button(crate::i18n::tr("Import matching")).clicked() {
                        if crate::core::autosort::collect_into_container(&mut self.config, i) > 0 {
                            changed = true;
                        }
                    }
                    if ui.button(crate::i18n::tr("Sort all")).clicked() {
                        if crate::core::autosort::sort_all_shortcuts(&mut self.config) {
                            changed = true;
                        }
                    }
                });
            });

            // -------- Colors --------
            arctic_card_if(ui, "Colors", |ui| {
                let c = &mut self.config.containers[i];
                field_label(ui, "Theme");
                let cur_ct = if c.container_theme_name.is_empty() {
                    "Custom".to_string()
                } else {
                    c.container_theme_name.clone()
                };
                egui::ComboBox::from_id_salt("cont_theme_combo")
                    .width(200.0)
                    .selected_text(cur_ct)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(c.container_theme_name.is_empty(), crate::i18n::tr("Custom")).clicked() {
                            c.container_theme_name.clear();
                            changed = true;
                        }
                        for t in theme::presets() {
                            if ui
                                .selectable_label(c.container_theme_name == t.name, t.name)
                                .clicked()
                            {
                                c.header_color = t.header.to_string();
                                c.body_color = t.body.to_string();
                                c.title_color = t.title.to_string();
                                c.labels_color = t.labels.to_string();
                                c.container_theme_name = t.name.to_string();
                                changed = true;
                            }
                        }
                    });
                field_label(ui, "Header Background");
                changed |= color_swatches(ui, &mut c.header_color);
                hex_field(ui, "Custom", &mut c.header_color);
                field_label(ui, "Body Background");
                changed |= color_swatches(ui, &mut c.body_color);
                hex_field(ui, "Custom", &mut c.body_color);
                ui.add_space(4.0);
                hex_field(ui, "Title Color", &mut c.title_color);
                hex_field(ui, "Labels Color", &mut c.labels_color);
                field_label(ui, "Shortcut theme");
                changed |= shortcut_theme_editor(
                    ui,
                    "cont_shortcut_theme",
                    &mut c.shortcut_theme,
                    &mut c.shortcut_color,
                    &mut c.shortcut_hue,
                    &mut c.shortcut_saturation,
                    &mut c.shortcut_brightness,
                    true,
                );
                ui.add_space(4.0);
                ui.label(crate::i18n::tr("Gradient"));
                match &mut c.gradient_end_color {
                    Some(s) => {
                        changed |= hex_field(ui, "Gradient end", s);
                        if ui.button(crate::i18n::tr("Disable gradient")).clicked() {
                            c.gradient_end_color = None;
                            changed = true;
                        }
                    }
                    None => {
                        if ui.button(crate::i18n::tr("Enable gradient")).clicked() {
                            c.gradient_end_color = Some("#FF1A1A2E".to_string());
                            changed = true;
                        }
                    }
                }
                changed |= arctic_slider(ui, &mut c.gradient_angle, 0.0, 360.0, "Gradient angle");
                changed |= arctic_switch(ui, &mut c.header_gradient_enabled, "Header gradient");
                changed |= arctic_switch(ui, &mut c.body_gradient_enabled, "Body gradient");
                changed |= arctic_slider(ui, &mut c.opacity, 0.0, 100.0, "Opacity");
                changed |= arctic_slider(ui, &mut c.body_opacity, 0.0, 100.0, "Body Opacity");
                changed |= arctic_slider(ui, &mut c.idle_opacity, 0.0, 100.0, "Opacity Inactive");
                changed |= arctic_slider(ui, &mut c.active_opacity, 0.0, 100.0, "Opacity Active");
                changed |= arctic_slider(ui, &mut c.corner_radius, 0.0, 30.0, "Corner radius");
                changed |= arctic_switch(ui, &mut c.rounded_corners, "Rounded Corners");
                changed |= arctic_switch(ui, &mut c.show_border, "Show Border");
                if c.border_color.is_empty() {
                    c.border_color = "#25FFFFFF".to_string();
                }
                changed |= hex_field(ui, "Border Color", &mut c.border_color);
                changed |= arctic_switch(ui, &mut c.show_title, "Show Title");
                changed |= arctic_slider(ui, &mut c.title_font_size, 9.0, 20.0, "Title Font Size");
                changed |= arctic_slider(ui, &mut c.header_icon_size, 6.0, 16.0, "Icon size (header)");
                changed |= arctic_switch(ui, &mut c.title_hover_effect, "Highlight on hover");
                changed |= arctic_switch(ui, &mut c.show_resize_handle, "Show resize handle");
            });

            // -------- Application Settings --------
            arctic_card_if(ui, "Application Settings", |ui| {
                let c = &mut self.config.containers[i];
                changed |= arctic_switch(ui, &mut c.filter_enabled, "Enable filter");
                changed |= arctic_switch(ui, &mut c.is_svg_button_container, "SVG Button Container");
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Type (filter)"));
                    egui::ComboBox::from_id_salt("cont_filter_type")
                        .selected_text(c.filter_type.clone())
                        .show_ui(ui, |ui| {
                            for f in ["All", "Applications", "Documents", "Folders", "Images", "Music", "Archives", "Links"] {
                                changed |= ui.selectable_value(&mut c.filter_type, f.to_string(), f).changed();
                            }
                        });
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Pattern (filter)"));
                    changed |= arctic_text_edit(ui, &mut c.filter_pattern, (ui.available_width() - 8.0).clamp(100.0, 240.0), "Filter pattern");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Title Font Family"));
                    changed |= arctic_text_edit(ui, &mut c.title_font_family, (ui.available_width() - 8.0).clamp(100.0, 160.0), "Segoe UI");
                });
            });

            // -------- Folder Portal --------
            arctic_card_if(ui, "Folder Portal", |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Path:"));
                    let edit_w = (ui.available_width() - 8.0).clamp(120.0, 320.0);
                    let c = &mut self.config.containers[i];
                    changed |= arctic_text_edit(ui, &mut c.folder_portal_path, edit_w, "C:\\Users\\...");
                });
                ui.label(crate::i18n::tr("Content is synced live from this folder (overrides stored shortcuts, including Android Folders)."));
            });

            // -------- Private Box --------
            arctic_card_if(ui, "Private Box", |ui| {
                if self.config.containers[i].password_hash.is_empty() {
                    ui.label(crate::i18n::tr("Set a password"));
                    arctic_text_edit(ui, &mut self.lock_new_pw, (ui.available_width() - 8.0).clamp(120.0, 220.0), "New Password");
                    arctic_text_edit(ui, &mut self.lock_confirm_pw, (ui.available_width() - 8.0).clamp(120.0, 220.0), "Confirm Password");
                    if ui.button(crate::i18n::tr("Set Password")).clicked() {
                        if !self.lock_new_pw.is_empty() && self.lock_new_pw == self.lock_confirm_pw {
                            let c = &mut self.config.containers[i];
                            c.password_hash = crypto::hash_password(&self.lock_new_pw);
                            c.is_password_locked = true;
                            let json = serde_json::to_string(&c.shortcuts).unwrap_or_default();
                            let pw = self.lock_new_pw.clone();
                            c.encrypted_shortcuts = Some(crypto::encrypt_string(&json, &pw));
                            c.locked_path_hashes = c.current_path_hashes();
                            c.shortcuts.clear();
                            self.lock_new_pw.clear();
                            self.lock_confirm_pw.clear();
                            self.unlocked.remove(&c.id.clone());
                            self.unlocked_pw.remove(&c.id.clone());
                            self.unlocked_at.remove(&c.id.clone());
                            changed = true;
                        }
                    }
                } else {
                    ui.label(crate::i18n::tr("Password active (shortcuts are encrypted)."));
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(crate::i18n::tr("Lock now")).clicked() {
                            self.relock_container(i);
                        }
                        if ui.button(crate::i18n::tr("Delete password")).clicked() {
                            let c = &mut self.config.containers[i];
                            c.password_hash.clear();
                            c.is_password_locked = false;
                            c.encrypted_shortcuts = None;
                            c.locked_path_hashes.clear();
                            let cid = c.id.clone();
                            self.unlocked.insert(cid.clone());
                            self.unlocked_pw.remove(&cid);
                            self.unlocked_at.remove(&cid);
                            changed = true;
                        }
                    });
                    changed |= ui
                        .add(
                            egui::Slider::new(&mut self.config.settings.private_box_auto_lock_seconds, 0..=3600)
                                .text("Auto-lock after (seconds, 0 = off)"),
                        )
                        .changed();
                    changed |= arctic_switch(
                        ui,
                        &mut self.config.settings.private_box_auto_unlock,
                        "Unlock automatically when password is correct",
                    );
                }
            });

            // -------- Backup & Administration (debug info) --------
            arctic_card_if(ui, "Backup & Administration", |ui| {
                let c = self.config.containers[i].clone();
                ui.label(crate::i18n::tr_fmt("X: {}   Y: {}   Width: {}   Height: {}", &[format!("{:.1}", c.x), format!("{:.1}", c.y), format!("{:.1}", c.width), format!("{:.1}", c.height)]));
                ui.label(crate::i18n::tr_fmt("Curtain: {} ({:?})", &[c.is_curtain_mode.to_string(), format!("{:?}", c.curtain_direction)]));
                ui.horizontal_wrapped(|ui| {
                    if ui.button(crate::i18n::tr("Recenter")).clicked() {
                        let pr = self.primary_rect;
                        self.config.containers[i].x =
                            (pr.left() + (pr.width() - c.width) * 0.5).max(pr.left());
                        self.config.containers[i].y =
                            (pr.top() + (pr.height() - c.height) * 0.5).max(pr.top());
                        changed = true;
                    }
                });
            });
        }
        if changed {
            self.mark_dirty();
        }
    }

    fn page_defaults(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new(crate::i18n::tr("Defaults")).size(28.0).strong().color(GUI_TEXT));
        ui.add_space(8.0);
        let mut changed = false;
        const DEFAULT_TYPES: [(&str, &str); 4] = [
            ("container", "Standard Container"),
            ("android", "Android Folder"),
            ("svg", "SVG Button Container"),
            ("portal", "Folder Portal"),
        ];
        let cur_type = if DEFAULT_TYPES.iter().any(|(k, _)| *k == self.dash_default_type) {
            self.dash_default_type.clone()
        } else {
            "container".to_string()
        };
        self.dash_default_type = cur_type.clone();
        let type_label = DEFAULT_TYPES
            .iter()
            .find(|(k, _)| *k == cur_type)
            .map(|(_, l)| *l)
            .unwrap_or("Standard Container");

        arctic_card_if(ui, "Default Options", |ui| {
            ui.label(crate::i18n::tr("These settings apply to new containers of the selected type."));
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Default type"));
                egui::ComboBox::from_id_salt("def_target_type")
                    .width(190.0)
                    .selected_text(type_label)
                    .show_ui(ui, |ui| {
                        for (k, l) in DEFAULT_TYPES {
                            if ui
                                .selectable_label(self.dash_default_type == k, l)
                                .clicked()
                            {
                                self.dash_default_type = k.to_string();
                            }
                        }
                    });
            });
            ui.label(
                egui::RichText::new(match cur_type.as_str() {
                    "android" => "Tile, panel and shortcut settings for new Android Folders.",
                    "svg" => "Style and behavior for new SVG Button Containers.",
                    "portal" => "Style and behavior for new Folder Portals.",
                    _ => "Style and behavior for new standard containers.",
                })
                .size(10.0)
                .color(SMALL),
            );
            ui.label(
                egui::RichText::new(crate::i18n::tr("Widgets and gadgets keep their own settings (Plugins and Dynamic Island pages)."))
                    .size(10.0)
                    .color(SMALL),
            );
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Use existing container"));
                let sel = self
                    .default_source_container
                    .filter(|i| *i < self.config.containers.len());
                let sel_name = sel.map(|i| {
                    let c = &self.config.containers[i];
                    format!("{} ({})", c.name, container_type_label_tr(c))
                });
                egui::ComboBox::from_id_salt("def_existing_container")
                    .width((ui.available_width() - 130.0).clamp(120.0, 220.0))
                    .selected_text(sel_name.unwrap_or_else(|| "Choose container...".to_string()))
                    .show_ui(ui, |ui| {
                        for i in 0..self.config.containers.len() {
                            let label = {
                                let c = &self.config.containers[i];
                                format!("{} ({})", c.name, container_type_label_tr(c))
                            };
                            if ui
                                .selectable_label(self.default_source_container == Some(i), label)
                                .clicked()
                            {
                                self.default_source_container = Some(i);
                            }
                        }
                    });
                let has_src = self
                    .default_source_container
                    .map(|i| i < self.config.containers.len())
                    .unwrap_or(false);
                if ui
                    .add_enabled(has_src, egui::Button::new(crate::i18n::tr("Use as default")))
                    .on_hover_text(crate::i18n::tr("Copy this container's appearance and behavior into the selected default type (keeps the default name and ignores shortcuts/position)"))
                    .clicked()
                {
                    if let Some(src_i) = self
                        .default_source_container
                        .filter(|i| *i < self.config.containers.len())
                    {
                        let src = self.config.containers[src_i].clone();
                        let kind = self.dash_default_type.clone();
                        let target = self.config.default_for_type_mut(&kind);
                        target.copy_settings_from(&src);
                        changed = true;
                    }
                }
            });
            if self.config.containers.is_empty() {
                ui.label(
                    egui::RichText::new(crate::i18n::tr("No existing containers to copy from yet."))
                        .size(10.0)
                        .color(SMALL),
                );
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Default name"));
                let mut nm = self.config.default_for_type(&cur_type).name;
                if arctic_text_edit(ui, &mut nm, (ui.available_width() - 8.0).clamp(120.0, 240.0), "") {
                    self.config.default_for_type_mut(&cur_type).name = nm;
                    changed = true;
                }
            });
        });
        let preview_c = self.config.default_for_type(&cur_type);
        arctic_card_if(ui, "Preview", |ui| {
            ui.label(
                egui::RichText::new(crate::i18n::tr_fmt("Preview: {} defaults", &[type_label.to_string()]))
                    .size(11.0)
                    .color(MUTED),
            );
            paint_default_preview(ui, &preview_c);
        });
        arctic_card_if(ui, "Colors", |ui| {
            let d = self.config.default_for_type_mut(&cur_type);
            changed |= arctic_slider(ui, &mut d.idle_opacity, 0.0, 100.0, "Opacity (inactive)");
            changed |= arctic_slider(ui, &mut d.active_opacity, 0.0, 100.0, "Opacity (active)");
            changed |= arctic_slider(ui, &mut d.opacity, 0.0, 100.0, "Opacity");
            changed |= arctic_slider(ui, &mut d.body_opacity, 0.0, 100.0, "Body Opacity");
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("View mode"));
                egui::ComboBox::from_id_salt("def_view_mode")
                    .selected_text(if d.view_mode.is_empty() { "Icons".to_string() } else { d.view_mode.clone() })
                    .show_ui(ui, |ui| {
                        for v in ["Icons", "Details", "DetailsDate"] {
                            changed |= ui.selectable_value(&mut d.view_mode, v.to_string(), v).changed();
                        }
                    });
            });
            changed |= arctic_slider(ui, &mut d.shortcut_icon_size, 24.0, 64.0, "Icon size");
            changed |= arctic_slider(ui, &mut d.animation_speed_ms, 100.0, 1000.0, "Anim. speed");
            changed |= arctic_slider(ui, &mut d.corner_radius, 0.0, 30.0, "Corner radius");
        });
        arctic_card_if(ui, "Header", |ui| {
            let d = self.config.default_for_type_mut(&cur_type);
            changed |= arctic_switch(ui, &mut d.show_title, "Show title");
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Font"));
                changed |= arctic_text_edit(ui, &mut d.title_font_family, (ui.available_width() - 8.0).clamp(100.0, 140.0), "Segoe UI");
            });
            changed |= arctic_slider(ui, &mut d.title_font_size, 9.0, 20.0, "Title font size");
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Alignment"));
                if d.title_alignment.is_empty() {
                    d.title_alignment = "Center".to_string();
                }
                egui::ComboBox::from_id_salt("def_title_align")
                    .selected_text(d.title_alignment.clone())
                    .show_ui(ui, |ui| {
                        for a in ["Left", "Center", "Right"] {
                            changed |= ui.selectable_value(&mut d.title_alignment, a.to_string(), a).changed();
                        }
                    });
            });
            changed |= arctic_slider(ui, &mut d.header_icon_size, 6.0, 16.0, "Icon size");
            changed |= arctic_switch(ui, &mut d.show_hamburger, "Show hamburger menu");
            changed |= arctic_switch(ui, &mut d.show_search, "Show search button");
            changed |= arctic_switch(ui, &mut d.show_collapse_button, "Show collapse button");
            changed |= arctic_switch(ui, &mut d.title_hover_effect, "Highlight on hover");
        });
        arctic_card_if(ui, "Behavior", |ui| {
            {
                let d = self.config.default_for_type_mut(&cur_type);
                changed |= arctic_switch(ui, &mut d.auto_hide, "Auto-close when idle (when mouse leaves)");
                changed |= arctic_slider(ui, &mut d.auto_hide_delay_ms, 0.0, 10000.0, "Idle close delay (ms, 0 = instant)");
                changed |= arctic_slider(ui, &mut d.collapsed_height, 20.0, 200.0, "Collapsed height (px)");
                changed |= arctic_switch(ui, &mut d.is_locked, "Lock");
                let mut single = !d.open_on_double_click;
                if arctic_switch(ui, &mut single, "Open with single click") {
                    d.open_on_double_click = !single;
                    changed = true;
                }
                changed |= shortcut_lines_combo(ui, "default_shortcut_lines", d);
                changed |= arctic_switch(ui, &mut d.rounded_corners, "Rounded Corners");
                changed |= arctic_switch(ui, &mut d.show_border, "Show Border");
                if d.border_color.is_empty() {
                    d.border_color = "#25FFFFFF".to_string();
                }
                changed |= hex_field(ui, "Border Color", &mut d.border_color);
                changed |= arctic_switch(ui, &mut d.show_counter, "Show Item Counter");
                changed |= arctic_switch(ui, &mut d.show_shortcut_arrow, "Show shortcut arrow");
                changed |= arctic_switch(ui, &mut d.show_resize_handle, "Show resize handle");
                changed |= arctic_switch(ui, &mut d.only_shell_context_menu, "Only native shell menu on right-click");
                changed |= arctic_switch(ui, &mut d.use_shell_context_menu, "Use shell context menu");
            }
            // Global desktop options stay on the standard defaults entry.
            changed |= arctic_switch(ui, &mut self.config.defaults.show_recycle_bin, "Show Recycle Bin");
            changed |= arctic_switch(ui, &mut self.config.defaults.is_auto_sort_enabled, "Auto-sort new desktop shortcuts");
        });
        arctic_card_if(ui, "Default Colors", |ui| {
            let d = self.config.default_for_type_mut(&cur_type);
            field_label(ui, "Theme");
            let cur_theme = if d.container_theme_name.is_empty() {
                "Custom".to_string()
            } else {
                d.container_theme_name.clone()
            };
            let styles = all_theme_styles();
            egui::ComboBox::from_id_salt("default_theme_combo")
                .width(200.0)
                .selected_text(cur_theme)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(d.container_theme_name.is_empty(), crate::i18n::tr("Custom"))
                        .clicked()
                    {
                        d.container_theme_name.clear();
                        changed = true;
                    }
                    for t in &styles {
                        if ui
                            .selectable_label(d.container_theme_name == t.name, t.name.as_str())
                            .clicked()
                        {
                            t.apply_to(d);
                            changed = true;
                        }
                    }
                });
            field_label(ui, "Header Background");
            changed |= color_swatches(ui, &mut d.header_color);
            hex_field(ui, "Custom", &mut d.header_color);
            field_label(ui, "Body Background");
            changed |= color_swatches(ui, &mut d.body_color);
            hex_field(ui, "Custom", &mut d.body_color);
            ui.add_space(4.0);
            hex_field(ui, "Title Color", &mut d.title_color);
            hex_field(ui, "Labels Color", &mut d.labels_color);
            if d.border_color.is_empty() {
                d.border_color = "#25FFFFFF".to_string();
            }
            hex_field(ui, "Border Color", &mut d.border_color);
            ui.add_space(4.0);
            ui.label(crate::i18n::tr("Gradient"));
            match &mut d.gradient_end_color {
                Some(s) => {
                    changed |= hex_field(ui, "Gradient end", s);
                    if ui.button(crate::i18n::tr("Disable gradient")).clicked() {
                        d.gradient_end_color = None;
                        changed = true;
                    }
                }
                None => {
                    if ui.button(crate::i18n::tr("Enable gradient")).clicked() {
                        d.gradient_end_color = Some("#FF1A1A2E".to_string());
                        changed = true;
                    }
                }
            }
            changed |= arctic_slider(ui, &mut d.gradient_angle, 0.0, 360.0, "Gradient angle");
            changed |= arctic_switch(ui, &mut d.header_gradient_enabled, "Header gradient");
            changed |= arctic_switch(ui, &mut d.body_gradient_enabled, "Body gradient");
        });
        if changed {
            self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
            self.mark_dirty();
        }
    }

    fn page_desk(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new(crate::i18n::tr("Desk Settings")).size(28.0).strong().color(GUI_TEXT));
        ui.add_space(8.0);
        let mut changed = false;
        arctic_card_if(ui, "Global Theme", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Theme"));
                self.theme_combo(ui);
            });
            changed |= arctic_slider(ui, &mut self.config.settings.global_opacity, 0.0, 100.0, "Global opacity");
        });
        arctic_card_if(ui, "Widgets", |ui| {
            let mut island_on = self.config.settings.plugin_enabled(PLUGIN_ISLAND);
            if arctic_switch(ui, &mut island_on, "Show Dynamic Island on desktop") {
                self.config.settings.island_enabled = island_on;
                self.config
                    .settings
                    .plugins_enabled
                    .insert(PLUGIN_ISLAND.to_string(), island_on);
                changed = true;
            }
            changed |= arctic_switch(ui, &mut self.config.settings.now_playing_bar, "Pin Now Playing bar to taskbar");
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Football league (ESPN slug):"));
                changed |= arctic_text_edit(ui, &mut self.config.settings.football_league, (ui.available_width() - 8.0).clamp(60.0, 90.0), "eng.1");
            });
            ui.label(crate::i18n::tr("Detailed island settings are on the Dynamic Island page."));
        });
        arctic_card_if(ui, "Now Playing Bar (taskbar)", |ui| {
            ui.label(
                egui::RichText::new(crate::i18n::tr(
                    "These settings apply to the taskbar bar only. The desktop widget has its own settings (right-click the widget > Edit Properties).",
                ))
                .size(10.0)
                .color(Color32::from_rgb(0x52, 0x64, 0x75)),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Layout"));
                let cur_l = self.config.settings.nowplaying_layout.clone();
                egui::ComboBox::from_id_salt("np_layout_combo")
                    .width(160.0)
                    .selected_text(cur_l.clone())
                    .show_ui(ui, |ui| {
                        for l in crate::gadgets::nowplaying::LAYOUTS {
                            changed |= ui
                                .selectable_value(&mut self.config.settings.nowplaying_layout, l.to_string(), l)
                                .changed();
                        }
                    });
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Style"));
                let cur_s = self.config.settings.nowplaying_style.clone();
                egui::ComboBox::from_id_salt("np_style_combo")
                    .width(160.0)
                    .selected_text(crate::i18n::tr(&cur_s))
                    .show_ui(ui, |ui| {
                        for s in crate::gadgets::nowplaying::STYLES {
                            changed |= ui
                                .selectable_value(
                                    &mut self.config.settings.nowplaying_style,
                                    s.to_string(),
                                    crate::i18n::tr(s),
                                )
                                .changed();
                        }
                    });
            });
            changed |= arctic_switch(ui, &mut self.config.settings.nowplaying_neutral_colors, "Neutral colors");
            changed |= arctic_switch(ui, &mut self.config.settings.nowplaying_dark_mode, "Dark mode");
            changed |= hex_field(ui, "Background", &mut self.config.settings.nowplaying_bg_color);
            changed |= hex_field(ui, "Text", &mut self.config.settings.nowplaying_text_color);
            changed |= hex_field(ui, "Accent", &mut self.config.settings.nowplaying_accent_color);
            changed |= hex_field(ui, "Buttons", &mut self.config.settings.nowplaying_buttons_color);
            ui.add_space(4.0);
            changed |= arctic_switch(ui, &mut self.config.settings.nowplaying_show_seek_bar, "Show Seek Bar");
            changed |= arctic_switch(ui, &mut self.config.settings.nowplaying_show_controls, "Show Controls");
            changed |= arctic_switch(ui, &mut self.config.settings.nowplaying_show_app_label, "Show App Label");
            changed |= arctic_switch(ui, &mut self.config.settings.nowplaying_show_cover, "Show Album Cover");
            ui.add_space(6.0);
            field_label(ui, "Taskbar bar");
            if ui
                .add(egui::Slider::new(&mut self.config.settings.nowplaying_bar_width, 240.0..=2000.0).text("Width"))
                .changed()
            {
                self.config.settings.nowplaying_bar_full_width = false;
                changed = true;
            }
            changed |= ui
                .add(egui::Slider::new(&mut self.config.settings.nowplaying_bar_height, 0.0..=240.0).text("Height (0 = taskbar)"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut self.config.settings.nowplaying_bar_scale, 0.7..=1.5).text("Content scale"))
                .changed();
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.config.settings.nowplaying_bar_corner_radius, 0.0..=60.0)
                        .text("Corner radius"),
                )
                .changed();
            changed |= arctic_switch(ui, &mut self.config.settings.nowplaying_bar_full_width, "Full width");
            changed |= arctic_switch(ui, &mut self.config.settings.nowplaying_bar_show_resize_handle, "Show resize handle");
            changed |= arctic_switch(ui, &mut self.config.settings.nowplaying_bar_hide_fullscreen, "Hide in fullscreen");
            ui.horizontal(|ui| {
                if ui.button("Center on taskbar").clicked() {
                    self.config.settings.nowplaying_bar_pos_x = None;
                    changed = true;
                }
                if ui.button("Reset bar size").clicked() {
                    self.config.settings.nowplaying_bar_width = 580.0;
                    self.config.settings.nowplaying_bar_height = 0.0;
                    self.config.settings.nowplaying_bar_scale = 1.0;
                    self.config.settings.nowplaying_bar_corner_radius = 20.0;
                    self.config.settings.nowplaying_bar_full_width = false;
                    self.config.settings.nowplaying_bar_pos_x = None;
                    changed = true;
                }
            });
            // ----- Options avancées de la barre (mêmes réglages que le widget) -----
            {
                let mut bapp = nowplaying::NpAppearance::resolve(
                    &self.config.settings.nowplaying_bar_custom,
                    &self.config.settings,
                );
                let bbefore = bapp.clone();
                let mut bop = self
                    .config
                    .settings
                    .nowplaying_bar_custom
                    .get("bg_opacity")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(100.0) as f32;
                if arctic_slider(ui, &mut bop, 0.0, 100.0, "Bg Opacity") {
                    np_bar_custom_set(&mut self.config.settings, "bg_opacity", serde_json::json!(bop));
                    changed = true;
                }
                let mut bbc = self
                    .config
                    .settings
                    .nowplaying_bar_custom
                    .get("border_color")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if hex_field(ui, "Border Color", &mut bbc) {
                    np_bar_custom_set(&mut self.config.settings, "border_color", serde_json::json!(bbc));
                    changed = true;
                }
                let mut bbw = self
                    .config
                    .settings
                    .nowplaying_bar_custom
                    .get("border_width")
                    .and_then(|v| v.as_f64())
                    .map(|v| v as f32)
                    .unwrap_or(1.0);
                if arctic_slider(ui, &mut bbw, 0.0, 8.0, "Border Width") {
                    np_bar_custom_set(&mut self.config.settings, "border_width", serde_json::json!(bbw));
                    changed = true;
                }
                ui.add_space(6.0);
                field_label(ui, "Album Colors (automatic)");
                if arctic_switch(ui, &mut bapp.adaptive.enabled, "Adapt colors to album cover")
                    && bapp.adaptive.enabled
                {
                    let op = self
                        .config
                        .settings
                        .nowplaying_bar_custom
                        .get("bg_opacity")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(100.0);
                    if op <= 0.0 {
                        np_bar_custom_set(&mut self.config.settings, "bg_opacity", serde_json::json!(100.0));
                    }
                }
                if bapp.adaptive.enabled {
                    let cur_src = bapp.adaptive.source;
                    ui.label(crate::i18n::tr("Color source"));
                    egui::ComboBox::from_id_salt("bar_np_adapt_src")
                        .width(ui.available_width())
                        .selected_text(crate::i18n::tr(cur_src.name()))
                        .show_ui(ui, |ui| {
                            for src in nowplaying::NpColorSource::ALL {
                                if ui
                                    .selectable_label(bapp.adaptive.source == src, crate::i18n::tr(src.name()))
                                    .clicked()
                                {
                                    bapp.adaptive.source = src;
                                }
                            }
                        });
                    let mut strength = bapp.adaptive.strength * 100.0;
                    if arctic_slider(ui, &mut strength, 0.0, 100.0, "Color strength") {
                        bapp.adaptive.strength = strength / 100.0;
                    }
                    let mut darken = bapp.adaptive.darken * 100.0;
                    if arctic_slider(ui, &mut darken, 0.0, 100.0, "Background darkening") {
                        bapp.adaptive.darken = darken / 100.0;
                    }
                    ui.label(crate::i18n::tr("Apply album colors to:"));
                    ui.horizontal_wrapped(|ui| {
                        arctic_switch(ui, &mut bapp.adaptive.bg, "Background");
                        arctic_switch(ui, &mut bapp.adaptive.text, "Text");
                        arctic_switch(ui, &mut bapp.adaptive.accent, "Accent");
                        arctic_switch(ui, &mut bapp.adaptive.buttons, "Buttons");
                        arctic_switch(ui, &mut bapp.adaptive.border, "Border");
                        arctic_switch(ui, &mut bapp.adaptive.glow, "Cover glow");
                    });
                }
                field_label(ui, "Album Cover");
                arctic_switch(ui, &mut bapp.cover_full, "Fill height (full square)");
                arctic_slider(ui, &mut bapp.cover_scale, 0.4, 2.5, "Cover size");
                arctic_slider(ui, &mut bapp.cover_aspect, 0.4, 2.5, "Cover aspect (W/H)");
                let mut cr = if bapp.cover_radius < 0.0 { 14.0 } else { bapp.cover_radius };
                if arctic_slider(ui, &mut cr, 0.0, 48.0, "Cover corner radius") {
                    bapp.cover_radius = cr;
                }
                arctic_slider(ui, &mut bapp.cover_glow, 0.0, 150.0, "Cover glow");
                let _ = auto_color_field(ui, "Cover glow color", &mut bapp.cover_glow_color, "Auto (accent)");
                arctic_slider(ui, &mut bapp.cover_border_width, 0.0, 6.0, "Cover border width");
                let _ = auto_color_field(ui, "Cover border color", &mut bapp.cover_border_color, "Auto");
                arctic_switch(ui, &mut bapp.cover_shadow, "Cover shadow");
                field_label(ui, "Buttons");
                let cur_bs = bapp.button_style.clone();
                egui::ComboBox::from_id_salt("bar_np_btnstyle")
                    .width(ui.available_width())
                    .selected_text(crate::i18n::tr(&cur_bs))
                    .show_ui(ui, |ui| {
                        for bs in nowplaying::NpButtonStyle::ALL {
                            if ui
                                .selectable_label(
                                    bapp.button_style.eq_ignore_ascii_case(bs.name()),
                                    crate::i18n::tr(bs.name()),
                                )
                                .clicked()
                            {
                                bapp.button_style = bs.name().to_string();
                            }
                        }
                    });
                arctic_slider(ui, &mut bapp.button_scale, 0.6, 1.6, "Button size");
                arctic_switch(ui, &mut bapp.play_between, "Play button between Previous and Next");
                arctic_switch(ui, &mut bapp.show_prev, "Show Previous button");
                arctic_switch(ui, &mut bapp.show_play, "Show Play/Pause button");
                arctic_switch(ui, &mut bapp.show_next, "Show Next button");
                field_label(ui, "Text & Progress Bar");
                arctic_slider(ui, &mut bapp.text_scale, 0.6, 1.8, "Text size");
                arctic_slider(ui, &mut bapp.seek_scale, 0.5, 2.5, "Progress bar thickness");
                if bapp != bbefore {
                    let mut c = self.config.settings.nowplaying_bar_custom.clone();
                    nowplaying::store_bar_extras(&mut c, &bapp);
                    self.config.settings.nowplaying_bar_custom = c;
                    changed = true;
                }
            }
            let pinned = self.config.settings.nowplaying_pinned_source.clone();
            ui.label(egui::RichText::new(crate::i18n::tr_fmt(
                "Pinned source: {}",
                &[if pinned.is_empty() || pinned == "none" {
                    crate::i18n::tr("(automatic)")
                } else {
                    pinned.clone()
                }],
            )).size(11.0).color(Color32::from_rgb(0x52, 0x64, 0x75)));
            if pinned != "none" && !pinned.is_empty() && ui.button(crate::i18n::tr("Unpin source")).clicked() {
                self.config.settings.nowplaying_pinned_source = "none".to_string();
                let _ = self.media_cmd.send(nowplaying::MediaCmd::PinSource(None));
                changed = true;
            }
        });
        arctic_card_if(ui, "Snap / Grid", |ui| {
            changed |= arctic_switch(ui, &mut self.config.settings.snap_enabled, "Snap to screen edges and other containers (Alt disables)");
        });
        arctic_card_if(ui, "Desktop", |ui| {
            if arctic_switch(ui, &mut self.config.defaults.show_recycle_bin, "Show Recycle Bin on desktop overlay") {
                self.desktop_scan_at = Instant::now() - Duration::from_secs(10);
                changed = true;
            }
            ui.label(
                egui::RichText::new(crate::i18n::tr("Shows the Windows Recycle Bin icon on the overlay desktop (double-click to open)."))
                    .size(10.0)
                    .color(Color32::from_rgb(0x52, 0x64, 0x75)),
            );
            changed |= arctic_switch(ui, &mut self.config.settings.show_desktop_resize_handle, "Show resize handle");
            ui.label(
                egui::RichText::new(crate::i18n::tr("Hides the corner grip on widgets and containers. Resizing stays available."))
                    .size(10.0)
                    .color(Color32::from_rgb(0x52, 0x64, 0x75)),
            );
            changed |= arctic_switch(
                ui,
                &mut self.config.settings.desktop_single_click,
                "Single-click: desktop icons (overlay)",
            );
            changed |= arctic_switch(
                ui,
                &mut self.config.settings.containers_single_click,
                "Single-click: containers (shortcuts, Android Folder panel)",
            );
            ui.label(
                egui::RichText::new(crate::i18n::tr("Choose either, both, or none. Off = double-click. The containers switch overrides each container's own Single-click to open option."))
                    .size(10.0)
                    .color(Color32::from_rgb(0x52, 0x64, 0x75)),
            );
            ui.add_space(6.0);
            changed |= arctic_switch(
                ui,
                &mut self.config.settings.desktop_overlay_hidden,
                "Hide desktop containers & shortcuts",
            );
            changed |= arctic_switch(
                ui,
                &mut self.config.settings.desktop_hide_widgets,
                "Also hide widgets (gadgets, Dynamic Island, Now Playing bar)",
            );
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Double-click toggle button"));
                let cur = crate::core::config::desktop_toggle_button_key(
                    &self.config.settings.desktop_toggle_button,
                );
                let label_for = |key: &str| match key {
                    "Middle" => crate::i18n::tr("Middle click (wheel button)"),
                    "Mouse4" => crate::i18n::tr("Mouse 4 (back)"),
                    "Mouse5" => crate::i18n::tr("Mouse 5 (forward)"),
                    "WheelUp" => crate::i18n::tr("Wheel up"),
                    "WheelDown" => crate::i18n::tr("Wheel down"),
                    _ => crate::i18n::tr("Left click"),
                };
                egui::ComboBox::from_id_salt("desk_toggle_button_combo")
                    .width(210.0)
                    .selected_text(label_for(cur))
                    .show_ui(ui, |ui| {
                        for key in ["Left", "Middle", "Mouse4", "Mouse5", "WheelUp", "WheelDown"] {
                            if ui
                                .selectable_value(
                                    &mut self.config.settings.desktop_toggle_button,
                                    key.to_string(),
                                    label_for(key),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
            });
            ui.label(
                egui::RichText::new(crate::i18n::tr(
                    "Double-click the chosen button on the empty desktop overlay to hide or show containers and desktop shortcuts. Also available from the desktop right-click menu.",
                ))
                .size(10.0)
                .color(Color32::from_rgb(0x52, 0x64, 0x75)),
            );
        });
        arctic_card_if(ui, "Football", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Card style"));
                let cur = self.config.settings.football_card_style.clone();
                egui::ComboBox::from_id_salt("fb_style_combo")
                    .width(140.0)
                    .selected_text(cur.clone())
                    .show_ui(ui, |ui| {
                        for s in ["Default", "Cards", "Compact"] {
                            changed |= ui
                                .selectable_value(&mut self.config.settings.football_card_style, s.to_string(), s)
                                .changed();
                        }
                    });
            });
            changed |= arctic_switch(ui, &mut self.config.settings.football_show_crests, "Show crests");
            let mut mins = self.config.settings.football_refresh_minutes as f32;
            if arctic_slider(ui, &mut mins, 0.0, 60.0, "Auto-refresh (min, 0 = off)") {
                self.config.settings.football_refresh_minutes = mins.round() as u32;
                changed = true;
            }
            let mut leagues = self.config.settings.football_favorite_leagues.join(", ");
            if arctic_text_edit(ui, &mut leagues, (ui.available_width() - 8.0).clamp(110.0, 240.0), "eng.1, fra.1 (empty = all)") {
                self.config.settings.football_favorite_leagues = leagues
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                changed = true;
            }
        });
        if changed {
            self.mark_dirty();
        }
    }

    /// Aperçu miniature d'un snapshot (écran + containers + gadgets) sans
    /// capture d'écran système : rendu schématique fidèle à la disposition.
    fn snapshot_texture(
        ctx: &egui::Context,
        snap: &crate::core::config::Snapshot,
        cache: &mut HashMap<String, egui::TextureHandle>,
    ) -> Option<egui::TextureHandle> {
        let path = snap.screenshot_path.as_deref()?;
        if path.is_empty() {
            return None;
        }
        let key = format!("snap|{}", path);
        if let Some(t) = cache.get(&key) {
            return Some(t.clone());
        }
        let bytes = std::fs::read(path).ok()?;
        crate::icons::cache::texture_from_bytes_capped(ctx, &key, &bytes, cache, 1600)
    }

    fn paint_snapshot_preview(
        p: &egui::Painter,
        rect: Rect,
        s: &crate::core::config::Snapshot,
        tex: Option<&egui::TextureHandle>,
    ) {
        let clip = p.with_clip_rect(rect);
        clip.rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(0x14, 0x1B, 0x26));
        if let Some(t) = tex {
            clip.image(
                t.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            p.rect_stroke(
                rect,
                CornerRadius::same(4),
                Stroke::new(1.0, GUI_BORDER),
                egui::StrokeKind::Inside,
            );
            return;
        }
        let sw = if s.screen_w > 10.0 { s.screen_w } else { 1920.0 };
        let sh = if s.screen_h > 10.0 { s.screen_h } else { 1080.0 };
        let sx = rect.width() / sw;
        let sy = rect.height() / sh;
        let work_bottom = overlay_work_bottom(sh);
        // Barre des tâches stylisée en bas (hauteur réelle hors zone de travail).
        let taskbar_h = ((sh - work_bottom).max(0.0) * sy).max(rect.height() * 0.04);
        clip.rect_filled(
            Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - taskbar_h), rect.max),
            CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(8, 12, 18, 220),
        );
        let k = (rect.width() / 110.0).max(0.8);
        // Les tuiles Android restent sous les autres containers.
        let mut order: Vec<&crate::core::container::Container> =
            s.containers.iter().filter(|c| c.is_visible).collect();
        order.sort_by_key(|c| if c.is_android_folder { 0u8 } else { 1u8 });
        for c in order {
            if c.is_android_folder {
                // Tuile Android : taille réelle (96x96), couleur/dégradé du panneau,
                // mini-grille 2x2 et étiquette optionnelle.
                let tw = c.width.max(48.0);
                let th = c.height.max(48.0);
                let tr = Rect::from_min_size(
                    Pos2::new(rect.left() + c.x * sx, rect.top() + c.y * sy),
                    Vec2::new((tw * sx).max(3.0), (th * sy).max(3.0)),
                )
                .intersect(rect);
                if tr.width() < 1.0 || tr.height() < 1.0 {
                    continue;
                }
                let rad = CornerRadius::same((c.android_tile_corner_radius * sx.min(sy)).clamp(0.0, 8.0) as u8);
                let (ts, te, tg) = super::android_tile_fill_colors(c, 1.0);
                if tg {
                    gradient_rounded_rect(&clip, tr, rad, ts, te, c.android_panel_gradient_angle);
                } else {
                    clip.rect_filled(tr, rad, ts);
                }
                let n = c.shortcuts.len().min(4);
                let cell = (tr.width().min(tr.height()) * 0.30).max(1.2);
                let slot = cell * 1.3;
                for j in 0..n {
                    let col = (j % 2) as f32;
                    let row = (j / 2) as f32;
                    let center = Pos2::new(
                        tr.center().x - slot * 0.5 + col * slot,
                        tr.center().y - slot * 0.5 + row * slot,
                    );
                    let ic = Rect::from_center_size(center, Vec2::splat(cell));
                    clip.rect_filled(ic, CornerRadius::same((cell * 0.25) as u8), Color32::from_rgba_unmultiplied(255, 255, 255, 210));
                }
                if c.android_show_label {
                    let ly = tr.bottom() + (2.0 * sy).max(1.0);
                    let lw = (tr.width() * 0.75).max(4.0);
                    let lh = (9.0 * sy).clamp(1.5, 4.0);
                    if ly + lh <= rect.bottom() {
                        let pill = Rect::from_center_size(
                            Pos2::new(tr.center().x, ly + lh * 0.5),
                            Vec2::new(lw, lh),
                        );
                        clip.rect_filled(pill, CornerRadius::same(2), Color32::from_rgba_unmultiplied(0, 0, 0, 170));
                    }
                }
                continue;
            }
            let r = if c.is_curtain_mode {
                let (rx, ry, rw, rh) = overlay::container_rect(c, false, sw, sh, work_bottom);
                Rect::from_min_size(
                    Pos2::new(rect.left() + rx * sx, rect.top() + ry * sy),
                    Vec2::new((rw * sx).max(2.0), (rh * sy).max(2.0)),
                )
            } else {
                let h = if c.is_expanded { c.height } else { c.collapsed_height.max(36.0) };
                Rect::from_min_size(
                    Pos2::new(rect.left() + c.x * sx, rect.top() + c.y * sy),
                    Vec2::new((c.width * sx).max(3.0), (h * sy).max(2.0)),
                )
            }
            .intersect(rect);
            if r.width() < 1.0 || r.height() < 1.0 {
                continue;
            }
            let rad = CornerRadius::same((c.corner_radius.min(16.0) * sx.min(sy)).clamp(0.0, 4.0) as u8);
            let body_start = theme::parse_color(&c.body_color, 0.90);
            if c.body_gradient_enabled {
                if let Some(g) = &c.gradient_end_color {
                    let body_end = theme::parse_color(g, 0.90);
                    gradient_rounded_rect(&clip, r, rad, body_start, body_end, c.gradient_angle);
                } else {
                    clip.rect_filled(r, rad, body_start);
                }
            } else {
                clip.rect_filled(r, rad, body_start);
            }
            let head = theme::parse_color(&c.header_color, 0.95);
            let head_h = (r.height() * 0.16).clamp(1.5, 5.0 * k);
            let hr = Rect::from_min_size(r.min, Vec2::new(r.width(), head_h));
            clip.rect_filled(hr, CornerRadius { nw: rad.nw, ne: rad.ne, sw: 0, se: 0 }, head);
        }
        for g in &s.gadgets {
            let gw = g.width.clamp(30.0, sw);
            let gh = g.height.clamp(24.0, sh);
            let r = Rect::from_min_size(
                Pos2::new(rect.left() + g.x * sx, rect.top() + g.y * sy),
                Vec2::new((gw * sx).max(4.0), (gh * sy).max(3.0)),
            )
            .intersect(rect);
            if r.width() < 1.0 || r.height() < 1.0 {
                continue;
            }
            let fill = theme::parse_color(&custom_str(g, "bg_color"), 0.9);
            clip.rect_filled(r, CornerRadius::same(2), fill);
            clip.rect_stroke(
                r,
                CornerRadius::same(2),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 170)),
                egui::StrokeKind::Inside,
            );
        }
        p.rect_stroke(
            rect,
            CornerRadius::same(4),
            Stroke::new(1.0, GUI_BORDER),
            egui::StrokeKind::Inside,
        );
    }

    fn page_snapshots(&mut self, ui: &mut Ui, remove_s: &std::cell::Cell<Option<usize>>) {
        ui.label(egui::RichText::new(crate::i18n::tr("Snapshots")).size(28.0).strong().color(GUI_TEXT));
        ui.add_space(8.0);
        let mut changed = false;
        let mut clear_all = false;
        let mut restore: Option<usize> = None;
        let mut new_rename: Option<(usize, String)> = None;
        arctic_card_named(ui, "Snapshots", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr("Snapshots")).size(16.0).strong().color(ACCENT));
                {
                    if ui.button(crate::i18n::tr("+ Capture Snapshot")).clicked() {
                        let (y, mo, d, h, mi, _s, _) = clock::now_parts();
                        let stamp = format!("{:04}-{:02}-{:02} {:02}:{:02}", y, mo, d, h, mi);
                        let name = if self.snap_name.is_empty() {
                            crate::i18n::tr_fmt("Snapshot {}", &[(self.config.snapshots.len() + 1).to_string()])
                        } else {
                            self.snap_name.clone()
                        };
                        let (_, _, scr_w, scr_h) = crate::platform::dwm::virtual_desktop();
                        let ppp = ui.ctx().pixels_per_point().max(0.01);
                        let id = crate::core::container::new_id();
                        let screenshot_path = self.take_snapshot_screenshot(&id);
                        self.config.snapshots.push(crate::core::config::Snapshot {
                            id,
                            name,
                            created_at: stamp,
                            containers: self.config.containers.clone(),
                            gadgets: self.config.gadgets.clone(),
                            kind: "Manual".to_string(),
                            theme_name: self.config.settings.theme_name.clone(),
                            global_opacity: self.config.settings.global_opacity,
                            screen_w: scr_w as f32 / ppp,
                            screen_h: scr_h as f32 / ppp,
                            screenshot_path,
                        });
                        let max = self.config.settings.max_snapshots.max(1);
                        while self.config.snapshots.len() > max {
                            let old = self.config.snapshots.remove(0);
                            crate::platform::screenshot::remove_snapshot_file(
                                old.screenshot_path.as_deref(),
                            );
                        }
                        self.snap_name.clear();
                        self.fx.trigger("snap_flash");
                        ui.ctx().request_repaint();
                        changed = true;
                    }
                    if ui.button(crate::i18n::tr("Clear all")).clicked() {
                        clear_all = true;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Snapshot name"));
                let w = (ui.available_width() - 8.0).clamp(100.0, 220.0);
                arctic_text_edit(ui, &mut self.snap_name, w, "Optional name");
            });
            ui.add_space(4.0);
            let n = self.config.snapshots.len();
            for i in (0..n).rev() {
                let s = self.config.snapshots[i].clone();
                let snap_tex = Self::snapshot_texture(ui.ctx(), &s, &mut self.dash_logo);
                let row_resp = Frame::new()
                    .fill(GUI_BG)
                    .stroke(Stroke::new(1.0, GUI_BORDER))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(&s.name).size(13.0).strong().color(GUI_TEXT));
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(egui::RichText::new(&s.created_at).size(10.0).color(Color32::from_rgb(0x52, 0x64, 0x75)));
                                    let kind = if s.kind.is_empty() { "Manual" } else { s.kind.as_str() };
                                    ui.label(egui::RichText::new(kind).size(10.0).color(ACCENT));
                                    if !s.theme_name.is_empty() {
                                        ui.label(egui::RichText::new(&s.theme_name).size(10.0).color(Color32::from_rgb(0x52, 0x64, 0x75)));
                                    }
                                });
                                ui.label(crate::i18n::tr_fmt("{} containers, {} widgets", &[s.containers.len().to_string(), s.gadgets.len().to_string()]));
                            });
                            ui.horizontal(|ui| {
                                // Aperçu écran 110x66 (cliquable pour agrandir).
                                let (prev_rect, prev_resp) = ui.allocate_exact_size(Vec2::new(110.0, 66.0), Sense::click());
                                Self::paint_snapshot_preview(ui.painter(), prev_rect, &s, snap_tex.as_ref());
                                if prev_resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    ui.painter().rect_stroke(
                                        prev_rect,
                                        CornerRadius::same(4),
                                        Stroke::new(1.0, ACCENT),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                                if prev_resp.clicked() {
                                    self.snap_preview = Some(i);
                                    self.snap_preview_guard = true;
                                }
                                ui.add_space(6.0);
                                let res = egui::Button::new(crate::i18n::tr("↩")).min_size(Vec2::new(26.0, 26.0));
                                if ui.add(res).on_hover_text(crate::i18n::tr("Restore")).clicked() {
                                    restore = Some(i);
                                }
                                let ren = egui::Button::new(crate::i18n::tr("✎")).min_size(Vec2::new(26.0, 26.0));
                                if ui.add(ren).on_hover_text(crate::i18n::tr("Rename")).clicked() {
                                    new_rename = Some((i, s.name.clone()));
                                }
                                let del = egui::Button::new(egui::RichText::new(crate::i18n::tr("✕")).size(10.0).color(Color32::from_rgb(0xFC, 0xA5, 0xA5)))
                                    .fill(Color32::from_rgb(0x2C, 0x1A, 0x1A))
                                    .min_size(Vec2::new(26.0, 26.0));
                                if ui.add(del).on_hover_text(crate::i18n::tr("Delete")).clicked() {
                                    remove_s.set(Some(i));
                                }
                            });
                        });
                    });
                if remove_s.get() == Some(i) {
                    self.spawn_dash_ghost(row_resp.response.rect);
                }
                if let Some((ri, mut buf)) = self.snap_rename.clone() {
                    if ri == i {
                        ui.horizontal(|ui| {
                            arctic_text_edit(ui, &mut buf, (ui.available_width() - 140.0).clamp(80.0, 200.0), "Snapshot name");
                            if ui.button(crate::i18n::tr("OK")).clicked() {
                                self.config.snapshots[i].name = buf.clone();
                                self.snap_rename = None;
                                changed = true;
                            }
                            if ui.button(crate::i18n::tr("Cancel")).clicked() {
                                self.snap_rename = None;
                            }
                        });
                    }
                }
                ui.add_space(4.0);
            }
            if n == 0 {
                ui.label(egui::RichText::new(crate::i18n::tr("No snapshots yet. Use + Capture Snapshot to save the current layout.")).size(11.0).color(Color32::from_rgb(0x52, 0x64, 0x75)));
            }
        });
        if let Some(i) = restore {
            let snap = self.config.snapshots[i].clone();
            self.config.containers = snap.containers;
            self.config.gadgets = snap.gadgets;
            if !snap.theme_name.is_empty() {
                self.config.settings.theme_name = snap.theme_name;
            }
            if snap.global_opacity > 0.0 {
                self.config.settings.global_opacity = snap.global_opacity;
            }
            self.fx.trigger("snap_restore");
            changed = true;
        }
        if let Some((i, buf)) = new_rename {
            self.snap_rename = Some((i, buf));
        }
        if clear_all {
            for s in &self.config.snapshots {
                crate::platform::screenshot::remove_snapshot_file(s.screenshot_path.as_deref());
            }
            self.config.snapshots.clear();
            changed = true;
            self.snap_preview = None;
            self.snap_preview_guard = false;
        }
        // Aperçu agrandi (clic sur une miniature ou Échap / clic pour fermer).
        if let Some(pi) = self.snap_preview {
            if let Some(snap) = self.config.snapshots.get(pi).cloned() {
                let screen = ui.ctx().content_rect();
                let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("snap_preview_modal")));
                painter.rect_filled(screen, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, 200));
                let sw = if snap.screen_w > 10.0 { snap.screen_w } else { 1920.0 };
                let sh = if snap.screen_h > 10.0 { snap.screen_h } else { 1080.0 };
                let max_w = (screen.width() * 0.76).min(1200.0);
                let max_h = (screen.height() * 0.68).max(120.0);
                let aspect = (sw / sh).clamp(0.5, 4.0);
                let mut w = max_w;
                let mut h = w / aspect;
                if h > max_h {
                    h = max_h;
                    w = h * aspect;
                }
                let rect = Rect::from_center_size(screen.center(), Vec2::new(w, h));
                painter.text(
                    Pos2::new(rect.center().x, rect.top() - 26.0),
                    Align2::CENTER_CENTER,
                    snap.name.clone(),
                    egui::FontId::proportional(18.0),
                    GUI_TEXT,
                );
                let tex = Self::snapshot_texture(ui.ctx(), &snap, &mut self.dash_logo);
                Self::paint_snapshot_preview(&painter, rect, &snap, tex.as_ref());
                painter.text(
                    Pos2::new(rect.center().x, rect.bottom() + 20.0),
                    Align2::CENTER_CENTER,
                    crate::i18n::tr("Click anywhere or press Esc to close"),
                    egui::FontId::proportional(11.0),
                    SMALL,
                );
                let esc = ui.ctx().input(|i| i.key_pressed(egui::Key::Escape));
                let clicked = ui.ctx().input(|i| i.pointer.any_click());
                if self.snap_preview_guard {
                    self.snap_preview_guard = false;
                } else if esc || clicked {
                    self.snap_preview = None;
                    self.snap_preview_guard = false;
                }
            } else {
                self.snap_preview = None;
                self.snap_preview_guard = false;
            }
        }
        if changed {
            self.mark_dirty();
        }
    }

    fn page_themes(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new(crate::i18n::tr("Themes Manager")).size(28.0).strong().color(GUI_TEXT));
        ui.add_space(8.0);
        let mut changed = false;
        let presets = theme::presets();
        let cur_theme_name = if self.config.settings.theme_name.is_empty() {
            "Dark".to_string()
        } else {
            self.config.settings.theme_name.clone()
        };
        let customs = theme::custom_themes();
        let cur = customs
            .iter()
            .find(|t| t.name == cur_theme_name)
            .map(ThemeStyle::from_custom)
            .or_else(|| {
                presets
                    .iter()
                    .find(|t| t.name == cur_theme_name)
                    .map(ThemeStyle::from_preset)
            })
            .unwrap_or_else(|| ThemeStyle::from_preset(&theme::by_name("Dark")));
        arctic_card_named(ui, "Themes Manager", |ui| {
            let inner_w = ui.available_width();
            // En-tête : titre 16 SemiBold accent + Open Themes Folder.
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr("Themes Manager")).font(semibold(16.0)).color(ACCENT));
                if ui.button(crate::i18n::tr("Open Themes Folder")).clicked() {
                    let dir = theme::themes_dir();
                    shell::launch(&dir.to_string_lossy());
                }
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(crate::i18n::tr("Create custom themes by adding XAML files to the Themes folder. Select a theme below to apply it."))
                    .size(12.0)
                    .color(GUI_TEXT),
            );
            ui.add_space(14.0);
            // Grille 2*/3* (liste à gauche, aperçu + actions à droite) ; empilée si étroit.
            let stacked = inner_w < 640.0;
            if stacked {
                self.themes_list_ui(ui, inner_w, &presets, &customs, &cur_theme_name, &mut changed);
                ui.add_space(12.0);
                self.themes_preview_ui(ui, inner_w, &cur, &mut changed);
            } else {
                let left_w = ((inner_w - 16.0) * 0.4).max(190.0);
                let right_w = (inner_w - 16.0 - left_w).max(200.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(left_w);
                        ui.set_max_width(left_w);
                        self.themes_list_ui(ui, left_w, &presets, &customs, &cur_theme_name, &mut changed);
                    });
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.set_width(right_w);
                        ui.set_max_width(right_w);
                        self.themes_preview_ui(ui, right_w, &cur, &mut changed);
                    });
                });
            }
            ui.add_space(16.0);
            ui.label(
                egui::RichText::new(crate::i18n::tr("Shortcut Theme"))
                    .font(semibold(14.0))
                    .color(ACCENT),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(crate::i18n::tr(
                    "Recolors all shortcut labels, icons and selection highlights unless a container overrides it in Colors.",
                ))
                .size(11.0)
                .color(MUTED),
            );
            ui.add_space(4.0);
            changed |= shortcut_theme_editor(
                ui,
                "global_shortcut_theme",
                &mut self.config.settings.shortcut_theme,
                &mut self.config.settings.shortcut_color,
                &mut self.config.settings.shortcut_hue,
                &mut self.config.settings.shortcut_saturation,
                &mut self.config.settings.shortcut_brightness,
                false,
            );
        });
        if changed {
            self.mark_dirty();
        }
    }

    /// Colonne gauche Themes Manager : Liste de thèmes (cartes radius 6, hauteur 34,
    /// MinWidth 200, ✕ #FCA5A5 24x24 pour les thèmes XAML personnalisés).
    fn themes_list_ui(
        &mut self,
        ui: &mut Ui,
        width: f32,
        presets: &[theme::Theme],
        customs: &[theme::XamlTheme],
        cur_theme_name: &str,
        changed: &mut bool,
    ) {
        let mut del_custom: Option<String> = None;
        let entries: Vec<(String, bool, Option<theme::XamlTheme>)> = customs
            .iter()
            .map(|t| (t.name.clone(), true, Some(t.clone())))
            .chain(presets.iter().map(|t| (t.name.to_string(), false, None)))
            .collect();
        for (name, is_custom, custom) in entries {
            let selected = name == cur_theme_name;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 42.0), Sense::click());
            let card = Rect::from_min_max(
                Pos2::new(rect.left(), rect.top() + 4.0),
                Pos2::new(rect.right(), rect.bottom() - 4.0),
            );
            let p = ui.painter().clone();
            let bg = if selected { Color32::from_rgb(0x1C, 0x26, 0x33) } else { GUI_CARD };
            p.rect_filled(card, CornerRadius::same(6), bg);
            p.rect_stroke(
                card,
                CornerRadius::same(6),
                Stroke::new(1.0, if selected || resp.hovered() { ACCENT } else { GUI_BORDER }),
                egui::StrokeKind::Inside,
            );
            if is_custom {
                if let Some(t) = &custom {
                    // Mini pastilles de couleurs du thème XAML.
                    let cols = [
                        theme::parse_color(&t.header, 1.0),
                        theme::parse_color(&t.body, 1.0),
                        theme::parse_color(&t.title, 1.0),
                    ];
                    for (k, col) in cols.iter().enumerate() {
                        let sw = Rect::from_min_size(
                            Pos2::new(card.left() + 10.0 + k as f32 * 12.0, card.center().y - 5.0),
                            Vec2::new(9.0, 10.0),
                        );
                        p.rect_filled(sw, CornerRadius::same(2), *col);
                    }
                }
            }
            let text_x = if is_custom { card.left() + 50.0 } else { card.left() + 12.0 };
            p.text(
                Pos2::new(text_x, card.center().y),
                egui::Align2::LEFT_CENTER,
                truncate_name(&name, if is_custom { 22 } else { 28 }),
                egui::FontId::proportional(13.0),
                if selected { ACCENT } else { GUI_TEXT },
            );
            let mut x_hit = false;
            if is_custom {
                let xr = Rect::from_center_size(Pos2::new(card.right() - 18.0, card.center().y), Vec2::new(24.0, 24.0));
                let x_hover = resp.hover_pos().map(|hp| xr.contains(hp)).unwrap_or(false);
                p.text(
                    xr.center(),
                    egui::Align2::CENTER_CENTER,
                    "✕",
                    egui::FontId::proportional(10.0),
                    if x_hover { Color32::WHITE } else { Color32::from_rgb(0xFC, 0xA5, 0xA5) },
                );
                x_hit = x_hover;
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                if let Some(pp) = resp.interact_pointer_pos() {
                    if x_hit && pp.x >= card.right() - 32.0 {
                        self.spawn_dash_ghost(card);
                        del_custom = Some(name.clone());
                        continue;
                    }
                }
                self.config.settings.theme_name = name.clone();
                *changed = true;
            }
        }
        if let Some(name) = del_custom {
            match theme::delete_custom_theme(&name) {
                Ok(()) => {
                    self.theme_status = crate::i18n::tr_fmt("Deleted theme '{}'", &[name.clone()]);
                    *changed = true;
                }
                Err(e) => self.theme_status = crate::i18n::tr_fmt("Delete failed: {}", &[e.to_string()]),
            }
        }
        if customs.is_empty() {
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(crate::i18n::tr("No .xaml theme files found in the Themes folder."))
                    .size(11.0)
                    .color(SMALL),
            );
        }
        {
            let msg = self.theme_status.clone();
            let prev = ui
                .ctx()
                .data(|d| d.get_temp::<String>(egui::Id::new("dash_theme_status_prev")));
            if prev.as_deref() != Some(msg.as_str()) {
                ui.ctx()
                    .data_mut(|d| d.insert_temp(egui::Id::new("dash_theme_status_prev"), msg.clone()));
                if !msg.is_empty() {
                    self.show_dash_toast(&msg);
                }
            }
        }
        if !self.theme_status.is_empty() {
            ui.add_space(2.0);
            ui.label(egui::RichText::new(&self.theme_status).size(11.0).color(ACCENT));
        }
    }

    /// Colonne droite Themes Manager : Sync + aperçu 260x170 ("Minecraft Castle",
    /// "Shortcuts Preview", 3 cases 42x42), Style & Theme Customization, Apply to
    /// All Containers, Apply to Specific Container, Create theme from container.
    fn themes_preview_ui(&mut self, ui: &mut Ui, width: f32, cur: &ThemeStyle, changed: &mut bool) {
        ui.label(egui::RichText::new(crate::i18n::tr("Preview")).font(semibold(14.0)).color(ACCENT));
        ui.add_space(8.0);
        let preview_c = cur.preview_container();
        paint_default_preview(ui, &preview_c);
        ui.add_space(16.0);
        ui.label(egui::RichText::new(crate::i18n::tr("Style & Theme Customization")).font(semibold(14.0)).color(ACCENT));
        ui.add_space(8.0);
        let btn_w = 260.0f32.min(width.max(120.0));
        let combo_w = (btn_w - 66.0).max(80.0);
        let containers: Vec<(String, String)> = self
            .config
            .containers
            .iter()
            .filter(|c| theme_targets_container(c))
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect();
        if containers.is_empty() {
            ui.label(
                egui::RichText::new(crate::i18n::tr("No containers to apply this theme to."))
                    .size(11.0)
                    .color(SMALL),
            );
        } else {
            ui.horizontal_wrapped(|ui| {
                if ui.button(crate::i18n::tr("Check all")).clicked() {
                    for (id, _) in &containers {
                        self.theme_checked.insert(id.clone());
                    }
                }
                if ui.button(crate::i18n::tr("Uncheck all")).clicked() {
                    self.theme_checked.clear();
                }
                let selected_n = containers
                    .iter()
                    .filter(|(id, _)| self.theme_checked.contains(id))
                    .count();
                ui.label(
                    egui::RichText::new(crate::i18n::tr_fmt("{} checked", &[selected_n.to_string()]))
                        .size(11.0)
                        .color(MUTED),
                );
            });
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .id_salt("theme_checked_containers")
                .max_height(160.0)
                .show(ui, |ui| {
                    for (id, name) in &containers {
                        let mut checked = self.theme_checked.contains(id);
                        if ui.checkbox(&mut checked, name).changed() {
                            if checked {
                                self.theme_checked.insert(id.clone());
                            } else {
                                self.theme_checked.remove(id);
                            }
                        }
                    }
                });
            ui.add_space(6.0);
            let selected_n = containers
                .iter()
                .filter(|(id, _)| self.theme_checked.contains(id))
                .count();
            let apply_btn = egui::Button::new(
                egui::RichText::new(crate::i18n::tr_fmt("Apply to Checked Containers ({})", &[selected_n.to_string()]))
                    .color(ACCENT),
            )
            .fill(GUI_CARD)
            .stroke(Stroke::new(1.0, GUI_BORDER))
            .min_size(Vec2::new(btn_w, 30.0));
            if ui.add_enabled(selected_n > 0, apply_btn).clicked() {
                let mut applied = 0usize;
                for c in self.config.containers.iter_mut() {
                    // Le mode curtain garde son style : on ne l'ecrase pas.
                    if !theme_targets_container(c) {
                        continue;
                    }
                    if self.theme_checked.contains(&c.id) {
                        cur.apply_to(c);
                        applied += 1;
                    }
                }
                self.theme_status = crate::i18n::tr_fmt(
                    "Applied '{}' to {} container(s)",
                    &[cur.name.clone(), applied.to_string()],
                );
                self.fx.trigger("theme_flash");
                if let Some(octx) = self.overlay_ctx.as_ref() {
                    octx.request_repaint();
                }
                ui.ctx().request_repaint();
                *changed = true;
            }
        }
        ui.add_space(16.0);
        ui.label(egui::RichText::new(crate::i18n::tr("Create theme from container")).font(semibold(14.0)).color(ACCENT));
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(crate::i18n::tr("Pick a container to save its colors as a reusable theme."))
                .size(11.0)
                .color(GUI_TEXT),
        );
        ui.add_space(4.0);
        if let Some(i) = self.theme_source_idx {
            if i >= self.config.containers.len() {
                self.theme_source_idx = None;
            }
        }
        let src_label = self
            .theme_source_idx
            .and_then(|i| self.config.containers.get(i))
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Select container".to_string());
        let mut create_now = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
            egui::ComboBox::from_id_salt("theme_create_container")
                .width(combo_w)
                .selected_text(truncate_name(&src_label, 22))
                .show_ui(ui, |ui| {
                    for i in 0..self.config.containers.len() {
                        let nm = self.config.containers[i].name.clone();
                        if ui.selectable_label(self.theme_source_idx == Some(i), nm).clicked() {
                            self.theme_source_idx = Some(i);
                        }
                    }
                });
            if ui.add(egui::Button::new(egui::RichText::new(crate::i18n::tr("Create")).color(ACCENT))).clicked() {
                create_now = true;
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(crate::i18n::tr("Theme name")).size(11.0).color(MUTED));
            let w = (btn_w - 80.0).max(80.0);
            arctic_text_edit(ui, &mut self.new_theme_name, w, "Optional (default: container name)");
        });
        if create_now {
            if let Some(i) = self.theme_source_idx.filter(|i| *i < self.config.containers.len()) {
                let c = self.config.containers[i].clone();
                let name = if self.new_theme_name.trim().is_empty() {
                    crate::i18n::tr_fmt("{} Theme", &[c.name.clone()])
                } else {
                    self.new_theme_name.trim().to_string()
                };
                match theme::create_xaml_theme_with_gradient(
                    &name,
                    &c.header_color,
                    &c.body_color,
                    &c.title_color,
                    &c.labels_color,
                    c.corner_radius,
                    c.gradient_end_color.as_deref(),
                    c.gradient_angle,
                    c.header_gradient_enabled,
                    c.body_gradient_enabled,
                ) {
                    Ok(path) => {
                        self.theme_status = crate::i18n::tr_fmt("Theme '{}' saved to {}", &[name.clone(), path.display().to_string()]);
                        self.new_theme_name.clear();
                        *changed = true;
                    }
                    Err(e) => self.theme_status = crate::i18n::tr_fmt("Failed: {}", &[e.to_string()]),
                }
            }
        }
    }
    fn page_plugins(&mut self, ui: &mut Ui, _remove_g: &std::cell::Cell<Option<usize>>) {
            ui.label(egui::RichText::new(crate::i18n::tr("Plugins Manager")).size(28.0).strong().color(GUI_TEXT));
            ui.add_space(8.0);
            let defs = plugin_defs();
            if let Some(i) = self.plugin_selected {
                if i >= defs.len() {
                    self.plugin_selected = None;
                }
            }
            let mut changed = false;
            arctic_card_named(ui, "Plugins Manager", |ui| {
                let inner_w = ui.available_width();
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(crate::i18n::tr("Plugins Manager")).font(semibold(16.0)).color(ACCENT));
                    if ui.button(crate::i18n::tr("Refresh Plugins")).clicked() {
                        self.icons = IconCache::default();
                    }
                    if ui.button(crate::i18n::tr("Open Plugins Folder")).clicked() {
                        let dir = std::env::var("APPDATA")
                            .map(|a| std::path::PathBuf::from(a).join("Palisades").join("Plugins"))
                            .unwrap_or_else(|_| std::path::PathBuf::from("Plugins"));
                        let _ = std::fs::create_dir_all(&dir);
                        shell::launch(&dir.to_string_lossy());
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(crate::i18n::tr("Extend Palisades with plugins and widgets. Enabled plugins will run and register gadgets."))
                        .size(12.0)
                        .color(GUI_TEXT),
                );
                ui.add_space(14.0);
                let stacked = inner_w < 640.0;
                let (left_w, right_w) = if stacked {
                    (inner_w, inner_w)
                } else {
                    let lw = ((inner_w - 16.0) * (2.2 / 5.0)).max(220.0);
                    (lw, (inner_w - 16.0 - lw).max(220.0))
                };
                let mut add_kind: Option<(GadgetKind, String)> = None;
                if stacked {
                    self.plugins_list_ui(ui, left_w, &defs, &mut changed);
                    ui.add_space(12.0);
                    self.plugins_details_ui(ui, right_w, &defs, &mut add_kind);
                } else {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(left_w);
                            ui.set_max_width(left_w);
                            self.plugins_list_ui(ui, left_w, &defs, &mut changed);
                        });
                        ui.add_space(16.0);
                        ui.vertical(|ui| {
                            ui.set_width(right_w);
                            ui.set_max_width(right_w);
                            self.plugins_details_ui(ui, right_w, &defs, &mut add_kind);
                        });
                    });
                }
                if let Some((kind, name)) = add_kind {
                    let n = self.config.gadgets.len() as f32;
                    let mut g = GadgetInstance::new(kind, &name, 120.0 + (n * 30.0) % 700.0, 140.0 + (n * 40.0) % 500.0);
                    match kind {
                        GadgetKind::Clock => {
                            g.custom = serde_json::json!({ "show_seconds": true, "is_24hour": true, "font_size": 36.0, "text_color": "#7DD3FC" });
                            g.width = 260.0;
                            g.height = 110.0;
                        }
                        GadgetKind::Sysmon => {
                            g.width = 260.0;
                            g.height = 140.0;
                        }
                        GadgetKind::PostIt => {
                            g.custom = serde_json::json!({ "text": "", "font_size": 16.0, "bg_color": "#FFE39C", "text_color": "#000000" });
                            g.width = 260.0;
                            g.height = 200.0;
                        }
                        GadgetKind::NowPlaying => {
                            g.width = 320.0;
                            g.height = 130.0;
                        }
                        GadgetKind::Radio => {
                            g.width = 320.0;
                            g.height = 200.0;
                        }
                        GadgetKind::Football => {
                            g.width = 320.0;
                            g.height = 260.0;
                        }
                    }
                    self.config.gadgets.push(g);
                    changed = true;
                }
            });
            if changed {
                self.mark_dirty();
            }
        }

        /// Colonne gauche Plugins Manager : ListBox de cartes plugin (radius 6,
        /// bordure, padding 10,8, margin 0,4, MinWidth 220) : nom 13 SemiBold +
        /// version 10 #526475 � gauche, switch � droite.
        fn plugins_list_ui(
            &mut self,
            ui: &mut Ui,
            width: f32,
            defs: &[PluginDef],
            changed: &mut bool,
        ) {
            for (idx, def) in defs.iter().enumerate() {
                let key = def.key;
                let mut enabled = self.config.settings.plugin_enabled(key);
                let selected = self.plugin_selected == Some(idx);
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 54.0), Sense::click());
                let card = Rect::from_min_max(
                    Pos2::new(rect.left(), rect.top() + 4.0),
                    Pos2::new(rect.right(), rect.bottom() - 4.0),
                );
                let p = ui.painter().clone();
                p.rect_filled(card, CornerRadius::same(6), GUI_CARD);
                p.rect_stroke(
                    card,
                    CornerRadius::same(6),
                    Stroke::new(1.0, if selected { ACCENT } else if resp.hovered() { Color32::from_rgb(0x3B, 0x53, 0x6B) } else { GUI_BORDER }),
                    egui::StrokeKind::Inside,
                );
                let name = crate::i18n::tr(def.name);
                p.text(
                    Pos2::new(card.left() + 10.0, card.top() + 8.0),
                    egui::Align2::LEFT_TOP,
                    truncate_name(&name, 32),
                    FontId::new(13.0, semibold_family()),
                    GUI_TEXT,
                );
                p.text(
                    Pos2::new(card.left() + 10.0, card.top() + 28.0),
                    egui::Align2::LEFT_TOP,
                    def.version,
                    FontId::proportional(10.0),
                    SMALL,
                );
                // Switch compact � droite (36x20).
                let sw_rect = Rect::from_center_size(Pos2::new(card.right() - 28.0, card.center().y), Vec2::new(36.0, 20.0));
                arctic_toggle(ui.painter(), sw_rect, enabled, resp.hover_pos().map(|hp| sw_rect.contains(hp)).unwrap_or(false));
                let sw_id = ui.id().with(("plugin_sw", idx));
                let sw_resp = ui.interact(sw_rect, sw_id, Sense::click());
                if resp.clicked() && !sw_rect.contains(resp.interact_pointer_pos().unwrap_or(Pos2::ZERO)) {
                    self.plugin_selected = Some(idx);
                }
                if sw_resp.clicked() {
                    enabled = !enabled;
                    self.config.settings.plugins_enabled.insert(key.to_string(), enabled);
                    if key == PLUGIN_AMBIENT && enabled {
                        self.config.settings.ambient_scene_enabled = true;
                        self.ambient_screen_open = true;
                    }
                    if def.kind == PluginKind::Island {
                        self.config.settings.island_enabled = enabled;
                    }
                    *changed = true;
                }
                if resp.hovered() || sw_resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
        }

        /// Colonne droite Plugins Manager : carte d�tails (radius 8, padding 16) :
        /// placeholder ou nom 15 SemiBold accent, description 12 wrap, Author / Type
        /// (label 60 px), s�parateur, "Available Widgets:" + bouton "Add {Nom} to Desktop".
        fn plugins_details_ui(
            &mut self,
            ui: &mut Ui,
            width: f32,
            defs: &[PluginDef],
            add_kind: &mut Option<(GadgetKind, String)>,
        ) {
            let inner = (width - 34.0).max(100.0);
            Frame::new()
                .fill(GUI_CARD)
                .stroke(Stroke::new(1.0, GUI_BORDER))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(inner);
                    ui.set_max_width(inner);
                    let Some(idx) = self.plugin_selected else {
                        ui.add_space(16.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new(crate::i18n::tr("Select a plugin to view details and add widgets."))
                                    .size(12.0)
                                    .color(SMALL),
                            );
                        });
                        ui.add_space(16.0);
                        return;
                    };
                    let def = defs[idx];
                    ui.label(egui::RichText::new(crate::i18n::tr(def.name)).font(semibold(15.0)).color(ACCENT));
                    ui.add_space(2.0);
                    ui.label(egui::RichText::new(crate::i18n::tr(def.desc)).size(12.0).color(GUI_TEXT));
                    ui.add_space(12.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.allocate_ui_with_layout(Vec2::new(60.0, 16.0), egui::Layout::left_to_right(egui::Align::Min), |ui| {
                            ui.label(egui::RichText::new(crate::i18n::tr("Author")).size(11.0).color(SMALL));
                        });
                        ui.label(egui::RichText::new(def.author).size(11.0).color(GUI_TEXT));
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.allocate_ui_with_layout(Vec2::new(60.0, 16.0), egui::Layout::left_to_right(egui::Align::Min), |ui| {
                            ui.label(egui::RichText::new(crate::i18n::tr("Type")).size(11.0).color(SMALL));
                        });
                        ui.label(egui::RichText::new(crate::i18n::tr("Built-in Extension")).size(11.0).color(GUI_TEXT));
                    });
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(10.0);
                    match def.kind {
                        PluginKind::Gadget(kind) => {
                            ui.label(egui::RichText::new(crate::i18n::tr("Available Widgets:")).font(semibold(12.0)).color(ACCENT));
                            ui.add_space(6.0);
                            let label = crate::i18n::tr_fmt("Add {} to Desktop", &[def.widget.to_string()]);
                            let btn = egui::Button::new(egui::RichText::new(label).color(ACCENT))
                                .fill(GUI_CARD)
                                .stroke(Stroke::new(1.0, GUI_BORDER))
                                .min_size(Vec2::new(inner, 30.0));
                            if ui.add(btn).clicked() {
                                *add_kind = Some((kind, def.widget.to_string()));
                            }
                        }
                        PluginKind::Island => {
                            ui.label(
                                egui::RichText::new(crate::i18n::tr("Each plugin has its own settings page in the sidebar."))
                                    .size(11.0)
                                    .color(SMALL),
                            );
                            ui.add_space(6.0);
                            let btn = egui::Button::new(egui::RichText::new(crate::i18n::tr("Open Dynamic Island")).color(ACCENT))
                                .fill(GUI_CARD)
                                .stroke(Stroke::new(1.0, GUI_BORDER))
                                .min_size(Vec2::new(inner, 30.0));
                            if ui.add(btn).clicked() {
                                self.dash_page = DashPage::Island;
                                self.dash_page_search.clear();
                                self.dash_match_key.clear();
                            }
                        }
                        PluginKind::Macro => {
                            ui.label(
                                egui::RichText::new(crate::i18n::tr("Each plugin has its own settings page in the sidebar."))
                                    .size(11.0)
                                    .color(SMALL),
                            );
                            ui.add_space(6.0);
                            let btn = egui::Button::new(egui::RichText::new(crate::i18n::tr("Open Macros")).color(ACCENT))
                                .fill(GUI_CARD)
                                .stroke(Stroke::new(1.0, GUI_BORDER))
                                .min_size(Vec2::new(inner, 30.0));
                            if ui.add(btn).clicked() {
                                self.dash_page = DashPage::Macros;
                                self.dash_page_search.clear();
                                self.dash_match_key.clear();
                            }
                        }
                        PluginKind::Ambient => {
                            ui.label(
                                egui::RichText::new(crate::i18n::tr("Each plugin has its own settings page in the sidebar."))
                                    .size(11.0)
                                    .color(SMALL),
                            );
                            ui.add_space(6.0);
                            let btn = egui::Button::new(egui::RichText::new(crate::i18n::tr("Open Ambient Settings")).color(ACCENT))
                                .fill(GUI_CARD)
                                .stroke(Stroke::new(1.0, GUI_BORDER))
                                .min_size(Vec2::new(inner, 30.0));
                            if ui.add(btn).clicked() {
                                self.dash_page = DashPage::Ambient;
                                self.dash_page_search.clear();
                                self.dash_match_key.clear();
                            }
                        }
                    }
                });
        }

        fn page_ambient(&mut self, ui: &mut Ui) {
            ui.label(egui::RichText::new(crate::i18n::tr("Ambient Scene")).size(28.0).strong().color(GUI_TEXT));
            ui.add_space(8.0);
            let mut changed = false;
            let mut reopen_screen = false;
            let screen_open_now = self.ambient_screen_open;
            {
                let s = &mut self.config.settings;
                arctic_card_if(ui, "Ambient Scene", |ui| {
                    let mut on = s.plugin_enabled(PLUGIN_AMBIENT) && s.ambient_scene_enabled;
                    if arctic_switch(ui, &mut on, "Enable Ambient Scene") {
                        // Coupe uniquement la scene : le plugin reste actif et
                        // cette page reste accessible (le plugin se coupe dans
                        // Plugins Manager).
                        s.ambient_scene_enabled = on;
                        if on {
                            reopen_screen = true;
                        }
                        changed = true;
                    }
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(crate::i18n::tr(
                            "Disabling the scene keeps the Ambient plugin enabled. Use Plugins Manager to disable the plugin itself.",
                        ))
                        .size(11.0)
                        .color(SMALL),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.label(crate::i18n::tr("Scene"));
                        let scene_choices: Vec<(String, String)> =
                            crate::window::ambient::SCENES
                                .iter()
                                .map(|(k, l)| (k.to_string(), crate::i18n::tr(l).to_string()))
                                .chain(s.ambient_custom_scenes.iter().map(|c| {
                                    let name = if c.name.trim().is_empty() {
                                        crate::window::ambient::scene_label(&c.base).to_string()
                                    } else {
                                        c.name.trim().to_string()
                                    };
                                    (format!("custom:{}", c.id), name)
                                }))
                                .collect();
                        let cur_label =
                            crate::window::ambient::scene_ref_label(s, &s.ambient_scene);
                        egui::ComboBox::from_id_salt("ambient_scene_combo")
                            .width(190.0)
                            .selected_text(cur_label)
                            .show_ui(ui, |ui| {
                                for (key, label) in &scene_choices {
                                    if ui
                                        .selectable_value(
                                            &mut s.ambient_scene,
                                            key.clone(),
                                            label.as_str(),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                            });
                        let key_now = crate::window::ambient::scene_key(&s.ambient_scene);
                        ui.label(
                            egui::RichText::new(format!("#{}", key_now))
                                .size(10.0)
                                .color(SMALL),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(crate::i18n::tr("Target"));
                        let target_label = if s.ambient_target.eq_ignore_ascii_case("overlay") {
                            "Overlay (desktop background)"
                        } else {
                            "Fullscreen window"
                        };
                        egui::ComboBox::from_id_salt("ambient_target_combo")
                            .width(220.0)
                            .selected_text(crate::i18n::tr(target_label))
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_value(
                                        &mut s.ambient_target,
                                        "overlay".to_string(),
                                        crate::i18n::tr("Overlay (desktop background)"),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                                if ui
                                    .selectable_value(
                                        &mut s.ambient_target,
                                        "screen".to_string(),
                                        crate::i18n::tr("Fullscreen window"),
                                    )
                                    .changed()
                                {
                                    reopen_screen = true;
                                    changed = true;
                                }
                            });
                    });
                    if s.ambient_target.eq_ignore_ascii_case("screen") {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(crate::i18n::tr("Monitor"));
                            let mons = crate::platform::dwm::monitors();
                            if s.ambient_monitor >= mons.len() {
                                s.ambient_monitor = 0;
                            }
                            let cur = mons
                                .get(s.ambient_monitor)
                                .map(|(x, y, w, h)| format!("Monitor {} ({}x{} @ {}, {})", s.ambient_monitor + 1, w, h, x, y))
                                .unwrap_or_else(|| "Monitor 1".to_string());
                            egui::ComboBox::from_id_salt("ambient_monitor_combo")
                                .width(300.0)
                                .selected_text(cur)
                                .show_ui(ui, |ui| {
                                    for (i, (x, y, w, h)) in mons.iter().enumerate() {
                                        if ui
                                            .selectable_value(
                                                &mut s.ambient_monitor,
                                                i,
                                                format!("Monitor {} ({}x{} @ {}, {})", i + 1, w, h, x, y),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });
                        });
                        ui.add_space(4.0);
                        if !s.ambient_scene_enabled {
                            ui.label(
                                egui::RichText::new(crate::i18n::tr(
                                    "Ambient Scene is disabled. Enable it above to show the fullscreen window.",
                                ))
                                .size(11.0)
                                .color(SMALL),
                            );
                        } else if screen_open_now {
                            ui.label(
                                egui::RichText::new(crate::i18n::tr(
                                    "Esc or the X button closes the fullscreen window; the plugin stays enabled.",
                                ))
                                .size(10.0)
                                .color(SMALL),
                            );
                        } else {
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(crate::i18n::tr("Show fullscreen now")).color(ACCENT),
                                    )
                                    .fill(GUI_CARD)
                                    .stroke(Stroke::new(1.0, GUI_BORDER)),
                                )
                                .clicked()
                            {
                                reopen_screen = true;
                            }
                            ui.label(
                                egui::RichText::new(crate::i18n::tr(
                                    "Fullscreen closed. The plugin is still active; reopen it with the button above.",
                                ))
                                .size(10.0)
                                .color(SMALL),
                            );
                        }
                    }
                    ui.add_space(6.0);
                    changed |= arctic_slider(
                        ui,
                        &mut s.ambient_fps,
                        10.0,
                        30.0,
                        "Animation FPS (max 30)",
                    );
                    let selected_ref = s.ambient_scene.clone();
                    if let Some(idx) =
                        crate::window::ambient::custom_scene_index(s, &selected_ref)
                    {
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(crate::i18n::tr("Custom scene settings"))
                                .size(11.0)
                                .color(MUTED),
                        );
                        let c = &mut s.ambient_custom_scenes[idx];
                        ui.horizontal_wrapped(|ui| {
                            ui.label(crate::i18n::tr("Scene name"));
                            changed |= arctic_text_edit(ui, &mut c.name, 180.0, "Custom scene");
                            ui.label(crate::i18n::tr("Base scene"));
                            let base_cur = crate::window::ambient::scene_label(&c.base);
                            egui::ComboBox::from_id_salt("ambient_custom_base_combo")
                                .width(150.0)
                                .selected_text(base_cur)
                                .show_ui(ui, |ui| {
                                    for (k, l) in crate::window::ambient::SCENES {
                                        if ui
                                            .selectable_value(
                                                &mut c.base,
                                                k.to_string(),
                                                crate::i18n::tr(l),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });
                        });
                        changed |= ambient_scene_options_ui(
                            ui,
                            AmbientSceneParams {
                                backdrop_color: &mut c.backdrop_color,
                                backdrop_opacity: &mut c.backdrop_opacity,
                                intensity: &mut c.intensity,
                                speed: &mut c.speed,
                                wind: &mut c.wind,
                                tint_color: &mut c.tint_color,
                                secondary_color: &mut c.secondary_color,
                                show_clouds: &mut c.show_clouds,
                                show_stars: &mut c.show_stars,
                                transparent_bg: &mut c.transparent_bg,
                                aurora_ribbons: &mut c.aurora_ribbons,
                                vignette: &mut c.vignette,
                                fx_x: &mut c.fx_x,
                                fx_y: &mut c.fx_y,
                                fx_w: &mut c.fx_w,
                                fx_h: &mut c.fx_h,
                            },
                        );
                    } else {
                        changed |= ambient_scene_options_ui(
                            ui,
                            AmbientSceneParams {
                                backdrop_color: &mut s.ambient_backdrop_color,
                                backdrop_opacity: &mut s.ambient_backdrop_opacity,
                                intensity: &mut s.ambient_intensity,
                                speed: &mut s.ambient_speed,
                                wind: &mut s.ambient_wind,
                                tint_color: &mut s.ambient_tint_color,
                                secondary_color: &mut s.ambient_secondary_color,
                                show_clouds: &mut s.ambient_show_clouds,
                                show_stars: &mut s.ambient_show_stars,
                                transparent_bg: &mut s.ambient_transparent_bg,
                                aurora_ribbons: &mut s.ambient_aurora_ribbons,
                                vignette: &mut s.ambient_vignette,
                                fx_x: &mut s.ambient_fx_x,
                                fx_y: &mut s.ambient_fx_y,
                                fx_w: &mut s.ambient_fx_w,
                                fx_h: &mut s.ambient_fx_h,
                            },
                        );
                    }
                });
                let mut create_custom = false;
                let mut custom_op: Option<(u8, usize)> = None;
                arctic_card_if(ui, "Custom Scenes", |ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::tr(
                            "Create your own scene variants (same base with your colors and settings). Use them here or in the time schedule.",
                        ))
                        .size(11.0)
                        .color(SMALL),
                    );
                    if ui.button(crate::i18n::tr("Create from current scene")).clicked() {
                        create_custom = true;
                    }
                    ui.add_space(4.0);
                    if s.ambient_custom_scenes.is_empty() {
                        ui.label(
                            egui::RichText::new(crate::i18n::tr(
                                "No custom scenes yet. Create one, then tweak its colors and settings.",
                            ))
                            .size(11.0)
                            .color(SMALL),
                        );
                    }
                    for (i, c) in s.ambient_custom_scenes.iter().enumerate() {
                        let cid = format!("custom:{}", c.id);
                        let active = s.ambient_scene == cid;
                        ui.horizontal_wrapped(|ui| {
                            let name = if c.name.trim().is_empty() {
                                crate::window::ambient::scene_label(&c.base).to_string()
                            } else {
                                c.name.trim().to_string()
                            };
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} ({})",
                                    name,
                                    crate::i18n::tr(crate::window::ambient::scene_label(&c.base))
                                ))
                                .color(if active { ACCENT } else { GUI_TEXT }),
                            );
                            if active {
                                ui.label(
                                    egui::RichText::new(crate::i18n::tr("Active"))
                                        .size(10.0)
                                        .color(ACCENT),
                                );
                            }
                            if ui.button(crate::i18n::tr("Use")).clicked() {
                                custom_op = Some((0, i));
                            }
                            if ui.button(crate::i18n::tr("Duplicate")).clicked() {
                                custom_op = Some((1, i));
                            }
                            if ui.button(crate::i18n::tr("Delete")).clicked() {
                                custom_op = Some((2, i));
                            }
                        });
                    }
                });
                if create_custom {
                    let cur_ref = s.ambient_scene.clone();
                    let id = s.next_custom_scene_id();
                    let num = id
                        .rsplit('-')
                        .next()
                        .and_then(|n| n.parse::<u32>().ok())
                        .unwrap_or((s.ambient_custom_scenes.len() + 1) as u32);
                    let name = format!("{} {}", crate::i18n::tr("Custom scene"), num);
                    let src_custom = crate::window::ambient::custom_scene(s, &cur_ref).cloned();
                    let mut ns = match src_custom {
                        Some(c) => {
                            let mut n = c;
                            n.id = id.clone();
                            n.name = name;
                            n
                        }
                        None => crate::core::config::CustomAmbientScene::from_settings(
                            s,
                            id.clone(),
                            name,
                        ),
                    };
                    ns.id = id.clone();
                    s.ambient_custom_scenes.push(ns);
                    s.ambient_scene = format!("custom:{}", id);
                    changed = true;
                }
                if let Some((op, i)) = custom_op {
                    if i < s.ambient_custom_scenes.len() {
                        match op {
                            0 => {
                                let id = s.ambient_custom_scenes[i].id.clone();
                                s.ambient_scene = format!("custom:{}", id);
                                changed = true;
                            }
                            1 => {
                                let mut n = s.ambient_custom_scenes[i].clone();
                                let id = s.next_custom_scene_id();
                                n.id = id;
                                n.name = format!("{} copy", n.name.trim());
                                s.ambient_custom_scenes.push(n);
                                changed = true;
                            }
                            _ => {
                                let removed = s.ambient_custom_scenes.remove(i);
                                let rem_ref = format!("custom:{}", removed.id);
                                if s.ambient_scene == rem_ref {
                                    s.ambient_scene = "aurora".to_string();
                                }
                                for e in &mut s.ambient_schedule {
                                    if e.scene == rem_ref {
                                        e.scene = crate::window::ambient::SCENE_NONE.to_string();
                                    }
                                }
                                changed = true;
                            }
                        }
                    }
                }
                arctic_card_if(ui, "Ambient Schedule", |ui| {
                    changed |= arctic_slider(
                        ui,
                        &mut s.ambient_fade_seconds,
                        0.0,
                        10.0,
                        "Fade between scenes (seconds)",
                    );
                    changed |= arctic_switch(
                        ui,
                        &mut s.ambient_schedule_enabled,
                        "Time schedule (switch scenes at set times)",
                    );
                    let sched_choices: Vec<(String, String)> = std::iter::once((
                        crate::window::ambient::SCENE_NONE.to_string(),
                        crate::i18n::tr("None").to_string(),
                    ))
                    .chain(
                        crate::window::ambient::SCENES
                            .iter()
                            .map(|(k, l)| (k.to_string(), crate::i18n::tr(l).to_string())),
                    )
                    .chain(s.ambient_custom_scenes.iter().map(|c| {
                        let name = if c.name.trim().is_empty() {
                            crate::window::ambient::scene_label(&c.base).to_string()
                        } else {
                            c.name.trim().to_string()
                        };
                        (format!("custom:{}", c.id), name)
                    }))
                    .collect();
                    if s.ambient_schedule_enabled {
                        let mut remove_slot: Option<usize> = None;
                        for i in 0..s.ambient_schedule.len() {
                            let time_bad = crate::window::ambient::parse_hhmm(
                                &s.ambient_schedule[i].time,
                            )
                            .is_none();
                            ui.horizontal_wrapped(|ui| {
                                ui.label(crate::i18n::tr("At"));
                                changed |= arctic_text_edit(
                                    ui,
                                    &mut s.ambient_schedule[i].time,
                                    70.0,
                                    "20:00",
                                );
                                ui.label("->");
                                let cur = s.ambient_schedule[i].scene.clone();
                                let cur_label = sched_choices
                                    .iter()
                                    .find(|(k, _)| *k == cur)
                                    .map(|(_, l)| l.clone())
                                    .unwrap_or(cur);
                                egui::ComboBox::from_id_salt(("amb_sched_scene", i))
                                    .width(170.0)
                                    .selected_text(cur_label)
                                    .show_ui(ui, |ui| {
                                        for (k, l) in &sched_choices {
                                            if ui
                                                .selectable_value(
                                                    &mut s.ambient_schedule[i].scene,
                                                    k.clone(),
                                                    l.as_str(),
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                    });
                                if ui.button(crate::i18n::tr("Remove")).clicked() {
                                    remove_slot = Some(i);
                                }
                                if time_bad {
                                    ui.label(
                                        egui::RichText::new(crate::i18n::tr("Use HH:MM"))
                                            .size(10.0)
                                            .color(Color32::from_rgb(0xFC, 0xA5, 0xA5)),
                                    );
                                }
                            });
                        }
                        if let Some(i) = remove_slot {
                            s.ambient_schedule.remove(i);
                            changed = true;
                        }
                        if ui.button(crate::i18n::tr("Add time slot")).clicked() {
                            let next_time = s
                                .ambient_schedule
                                .iter()
                                .rev()
                                .find_map(|e| crate::window::ambient::parse_hhmm(&e.time))
                                .map(|(h, m)| format!("{:02}:{:02}", (h + 1) % 24, m))
                                .unwrap_or_else(|| "20:00".to_string());
                            s.ambient_schedule
                                .push(crate::core::config::AmbientScheduleEntry {
                                    time: next_time,
                                    scene: crate::window::ambient::SCENE_NONE.to_string(),
                                });
                            changed = true;
                        }
                        ui.label(
                            egui::RichText::new(crate::i18n::tr(
                                "At each time the chosen scene replaces the previous one. The last slot before the current time applies (including overnight); None hides the scene.",
                            ))
                            .size(10.5)
                            .color(SMALL),
                        );
                        let resolved = crate::window::ambient::resolve_active_scene(s);
                        ui.label(
                            egui::RichText::new(format!(
                                "{}: {}",
                                crate::i18n::tr("Active now"),
                                crate::window::ambient::scene_ref_label(s, &resolved)
                            ))
                            .size(11.0)
                            .color(ACCENT),
                        );
                    }
                });
                arctic_card_if(ui, "Ambient Media", |ui| {
                    changed |= arctic_switch(ui, &mut s.ambient_media_enabled, "Show now playing");
                    changed |= arctic_switch(ui, &mut s.ambient_media_controls, "Show playback controls");
                    changed |= arctic_switch(ui, &mut s.ambient_media_seek, "Allow click to seek");
                    changed |= arctic_slider(ui, &mut s.ambient_media_x, 0.0, 95.0, "Media X (%)");
                    changed |= arctic_slider(ui, &mut s.ambient_media_y, 0.0, 95.0, "Media Y (%)");
                    changed |= arctic_slider(ui, &mut s.ambient_media_width, 240.0, 900.0, "Media width");
                    changed |= arctic_slider(ui, &mut s.ambient_media_opacity, 0.0, 100.0, "Media opacity");
                    if ui.button(crate::i18n::tr("Place at bottom")).clicked() {
                        s.ambient_media_x = 6.0;
                        s.ambient_media_y = 82.0;
                        s.ambient_media_width = 420.0;
                        changed = true;
                    }
                });
                let mut remove_text: Option<usize> = None;
                arctic_card_if(ui, "Ambient Texts", |ui| {
                    if ui.button(crate::i18n::tr("Add Text")).clicked() {
                        let mut t = crate::core::config::AmbientText::default();
                        t.text = crate::i18n::tr("Text");
                        s.ambient_texts.push(t);
                        changed = true;
                    }
                    ui.add_space(4.0);
                    if s.ambient_texts.is_empty() {
                        ui.label(
                            egui::RichText::new(crate::i18n::tr("No ambient texts. Add one and place it anywhere on screen."))
                                .size(11.0)
                                .color(SMALL),
                        );
                    }
                    for (i, t) in s.ambient_texts.iter_mut().enumerate() {
                        ui.push_id(("ambient_text", i), |ui| {
                            Frame::new()
                                .fill(Color32::from_rgb(0x0B, 0x0F, 0x13))
                                .stroke(Stroke::new(1.0, GUI_BORDER))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::same(10))
                                .show(ui, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(crate::i18n::tr("Text"));
                                        changed |= arctic_text_edit(ui, &mut t.text, 220.0, "Ambient");
                                        if ui.button(crate::i18n::tr("Delete")).clicked() {
                                            remove_text = Some(i);
                                        }
                                    });
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(crate::i18n::tr("Font"));
                                        let cur = match t.font.to_ascii_lowercase().as_str() {
                                            "light" => "Light",
                                            "monospace" => "Monospace",
                                            "proportional" => "Regular",
                                            _ => "Semibold",
                                        };
                                        egui::ComboBox::from_id_salt("amb_text_font")
                                            .width(120.0)
                                            .selected_text(cur)
                                            .show_ui(ui, |ui| {
                                                for (k, l) in [
                                                    ("semibold", "Semibold"),
                                                    ("proportional", "Regular"),
                                                    ("light", "Light"),
                                                    ("monospace", "Monospace"),
                                                ] {
                                                    if ui
                                                        .selectable_value(&mut t.font, k.to_string(), l)
                                                        .changed()
                                                    {
                                                        changed = true;
                                                    }
                                                }
                                            });
                                        let lbl = crate::i18n::tr("Color");
                                        changed |= hex_field(ui, &lbl, &mut t.color);
                                    });
                                    changed |= arctic_slider(ui, &mut t.x, -10.0, 100.0, "Position X (%)");
                                    changed |= arctic_slider(ui, &mut t.y, -10.0, 100.0, "Position Y (%)");
                                    changed |= arctic_slider(ui, &mut t.size, 8.0, 220.0, "Font size");
                                    changed |= arctic_slider(ui, &mut t.opacity, 0.0, 100.0, "Opacity");
                                    ui.horizontal_wrapped(|ui| {
                                        changed |= ui.checkbox(&mut t.shadow, crate::i18n::tr("Shadow")).changed();
                                        changed |= ui.checkbox(&mut t.uppercase, crate::i18n::tr("Uppercase")).changed();
                                    });
                                });
                        });
                    }
                });
                if let Some(i) = remove_text {
                    if i < s.ambient_texts.len() {
                        s.ambient_texts.remove(i);
                        changed = true;
                    }
                }
            }
            if reopen_screen {
                self.ambient_screen_open = true;
            }
            if changed {
                self.mark_dirty();
            }
        }

        fn page_macros(&mut self, ui: &mut Ui) {
            ui.label(egui::RichText::new(crate::i18n::tr("Macros")).size(28.0).strong().color(GUI_TEXT));
            ui.add_space(8.0);
            if !self.config.settings.plugin_enabled(crate::core::config::PLUGIN_MACRO) {
                arctic_card_named(ui, "Macro Plugin", |ui| {
                    ui.label(egui::RichText::new(crate::i18n::tr("Macro plugin")).font(semibold(15.0)).color(ACCENT));
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(crate::i18n::tr(
                            "The Macro plugin is disabled. Enable it in Plugins Manager to record hotkeys and launch apps, shortcuts, folders, URLs or commands.",
                        ))
                        .size(12.0)
                        .color(GUI_TEXT),
                    );
                    ui.add_space(8.0);
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new(crate::i18n::tr("Open Plugins Manager")).color(ACCENT))
                                .fill(GUI_CARD)
                                .stroke(Stroke::new(1.0, GUI_BORDER)),
                        )
                        .clicked()
                    {
                        self.dash_page = DashPage::Plugins;
                        self.dash_page_search.clear();
                        self.dash_match_key.clear();
                    }
                });
                return;
            }
            let mut changed = false;
            arctic_card_named(ui, "Macro Feedback", |ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::tr("Macro feedback"))
                        .font(semibold(15.0))
                        .color(ACCENT),
                );
                changed |= arctic_switch(
                    ui,
                    &mut self.config.settings.macro_notifications,
                    "Show macro notifications",
                );
                changed |= arctic_switch(
                    ui,
                    &mut self.config.settings.macro_sound,
                    "Play a sound when a macro runs",
                );
                ui.label(
                    egui::RichText::new(crate::i18n::tr(
                        "Notifications show the macro name, its shortcut and what it launches. The sound and notifications can be enabled or disabled at any time.",
                    ))
                    .size(11.0)
                    .color(SMALL),
                );
            });
            // Enregistrement via le hook clavier global : capture toutes les
            // touches jusqu'au relachement complet (combinaisons arbitraires,
            // AltGr, Win, deux touches, touche seule ; Echap annule).
            if let Some(ri) = self.macro_recording {
                if ri >= self.config.macros.len() {
                    self.macro_recording = None;
                    self.macro_record_egui.reset();
                    crate::platform::hotkeys::cancel_record();
                } else {
                    // Hook clavier global d'abord, capture egui du dashboard en
                    // secours si le hook n'a rien recu (meme apres plusieurs
                    // frames sans touche).
                    let mut res = crate::platform::hotkeys::take_record_result();
                    if res.is_none() {
                        if let Some(r) = self.macro_record_egui.poll(ui.ctx()) {
                            crate::platform::hotkeys::cancel_record();
                            res = Some(r);
                        }
                    }
                    if let Some(r) = res {
                        match r {
                            Ok(chord) => {
                                crate::platform::dwm::log_line(&format!("hotkey recorded: {}", chord));
                                self.config.macros[ri].hotkey = chord;
                                changed = true;
                            }
                            Err(()) => {
                                crate::platform::dwm::log_line("hotkey record cancelled");
                            }
                        }
                        self.macro_recording = None;
                        self.macro_record_egui.reset();
                    } else {
                        ui.memory_mut(|m| m.stop_text_input());
                        ui.ctx().request_repaint();
                    }
                }
            }
            arctic_card_named(ui, "Macros", |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(crate::i18n::tr("Macros")).font(semibold(16.0)).color(ACCENT));
                    if ui.button(crate::i18n::tr("Add Macro")).clicked() {
                        let n = self.config.macros.len() + 1;
                        let mut m = MacroEntry::default();
                        m.name = crate::i18n::tr_fmt("Macro {}", &[n.to_string()]);
                        self.config.macros.push(m);
                        changed = true;
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(crate::i18n::tr(
                        "Record a key combination, a single key (F9, Fn, Menu) or a mouse button (Left, Right, Middle, Mouse 4/5), then choose what it launches: application, shortcut, folder, URL or command.",
                    ))
                    .size(12.0)
                    .color(GUI_TEXT),
                );
                ui.add_space(10.0);
                if self.config.macros.is_empty() {
                    ui.label(
                        egui::RichText::new(crate::i18n::tr("No macros yet. Add one, record a hotkey, then choose what it launches."))
                            .size(11.0)
                            .color(SMALL),
                    );
                    return;
                }
                let mut remove: Option<usize> = None;
                for i in 0..self.config.macros.len() {
                    let is_recording = self.macro_recording == Some(i);
                    let mut start_rec = false;
                    let mut cancel_rec = false;
                    let mut browse_clicked = false;
                    ui.push_id(("macro_row", i), |ui| {
                        Frame::new()
                            .fill(Color32::from_rgb(0x0B, 0x0F, 0x13))
                            .stroke(Stroke::new(1.0, GUI_BORDER))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                let m = &mut self.config.macros[i];
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(crate::i18n::tr("Name"));
                                    changed |= arctic_text_edit(ui, &mut m.name, 180.0, "Macro name");
                                    changed |= ui.checkbox(&mut m.enabled, crate::i18n::tr("Enabled")).changed();
                                    if ui.button(crate::i18n::tr("Delete")).clicked() {
                                        remove = Some(i);
                                    }
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(crate::i18n::tr("Trigger"));
                                    if is_recording {
                                        if ui.button(crate::i18n::tr("Cancel")).clicked() {
                                            cancel_rec = true;
                                        }
                                        ui.label(
                                            egui::RichText::new(crate::i18n::tr(
                                                "Press a key, Fn/Menu or a mouse button... (Esc to cancel)",
                                            ))
                                                .size(11.0)
                                                .color(ACCENT),
                                        );
                                    } else {
                                        changed |= arctic_text_edit(ui, &mut m.hotkey, 180.0, "Ctrl+Alt+K");
                                        if ui.button(crate::i18n::tr("Record")).clicked() {
                                            start_rec = true;
                                        }
                                    }
                                    if !m.hotkey.trim().is_empty()
                                        && !crate::platform::hotkeys::is_valid_chord(&m.hotkey)
                                    {
                                        ui.label(
                                            egui::RichText::new(crate::i18n::tr("Unsupported shortcut"))
                                                .size(11.0)
                                                .color(Color32::from_rgb(0xFC, 0xA5, 0xA5)),
                                        );
                                    }
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(crate::i18n::tr("Action"));
                                    let cur_label = crate::i18n::tr(macro_action_label(&m.action));
                                    egui::ComboBox::from_id_salt(("macro_action", i))
                                        .width(190.0)
                                        .selected_text(cur_label)
                                        .show_ui(ui, |ui| {
                                            for (key, label) in MACRO_ACTIONS {
                                                if ui
                                                    .selectable_value(&mut m.action, key.to_string(), crate::i18n::tr(label))
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                            }
                                        });
                                    if m.action == "command" {
                                        ui.label(crate::i18n::tr("Shell"));
                                        let cur_shell = if m.shell.eq_ignore_ascii_case("powershell") {
                                            "PowerShell"
                                        } else {
                                            "CMD"
                                        };
                                        egui::ComboBox::from_id_salt(("macro_shell", i))
                                            .width(130.0)
                                            .selected_text(cur_shell)
                                            .show_ui(ui, |ui| {
                                                let mut v = if m.shell.eq_ignore_ascii_case("powershell") {
                                                    "powershell".to_string()
                                                } else {
                                                    "cmd".to_string()
                                                };
                                                if ui.selectable_value(&mut v, "cmd".to_string(), "CMD").changed() {
                                                    m.shell = v;
                                                    changed = true;
                                                } else if ui
                                                    .selectable_value(&mut v, "powershell".to_string(), "PowerShell")
                                                    .changed()
                                                {
                                                    m.shell = v;
                                                    changed = true;
                                                }
                                            });
                                    }
                                });
                                if m.action == "text" {
                                    ui.label(crate::i18n::tr("Text to paste"));
                                    changed |= ui
                                        .add(
                                            egui::TextEdit::multiline(&mut m.target)
                                                .desired_rows(3)
                                                .desired_width(380.0)
                                                .hint_text(crate::i18n::tr(
                                                    "Text typed into the active window",
                                                )),
                                        )
                                        .changed();
                                } else {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(crate::i18n::tr("Target"));
                                        changed |= arctic_text_edit(
                                            ui,
                                            &mut m.target,
                                            300.0,
                                            macro_target_hint(&m.action),
                                        );
                                        if matches!(m.action.as_str(), "app" | "shortcut" | "folder")
                                            && ui.button(crate::i18n::tr("Browse...")).clicked()
                                        {
                                            browse_clicked = true;
                                        }
                                    });
                                }
                                if m.action != "url" && m.action != "folder" && m.action != "text" {
                                    changed |= ui
                                        .checkbox(&mut m.run_as_admin, crate::i18n::tr("Run as administrator"))
                                        .changed();
                                }
                            });
                    });
                    if browse_clicked {
                        let action = self.config.macros[i].action.clone();
                        let picked = if action == "folder" {
                            dialogs::browse_folder(&crate::i18n::tr("Select folder"))
                        } else {
                            dialogs::open_file_any(&crate::i18n::tr("Select target"))
                        };
                        if let Some(p) = picked {
                            self.config.macros[i].target = p.to_string_lossy().to_string();
                            changed = true;
                        }
                    }
                    if start_rec {
                        self.macro_recording = Some(i);
                        self.macro_record_egui.reset();
                        ui.memory_mut(|m| m.stop_text_input());
                        crate::platform::dwm::log_line("hotkey record started");
                        crate::platform::hotkeys::begin_record();
                        ui.ctx().request_repaint();
                    }
                    if cancel_rec {
                        self.macro_recording = None;
                        self.macro_record_egui.reset();
                        crate::platform::dwm::log_line("hotkey record cancelled");
                        crate::platform::hotkeys::cancel_record();
                    }
                }
                if let Some(i) = remove {
                    self.config.macros.remove(i);
                    self.macro_recording = None;
                    changed = true;
                }
            });
            if changed {
                self.mark_dirty();
            }
        }

    fn page_island(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new(crate::i18n::tr("Dynamic Island")).size(28.0).strong().color(GUI_TEXT));
        ui.add_space(8.0);
        let mut changed = false;
        let available_all = self.island_available_widgets();
        let mut edit_key: Option<String> = None;
        arctic_card_if(ui, "Dynamic Island", |ui| {
            ui.label(crate::i18n::tr("Floating pill hosting your widgets (Now Playing, Clock, System...). Scroll to switch, click to expand."));
            ui.add_space(4.0);
            let mut island_on = self.config.settings.plugin_enabled(PLUGIN_ISLAND);
            if arctic_switch(ui, &mut island_on, "Show Dynamic Island on desktop") {
                self.config.settings.island_enabled = island_on;
                self.config
                    .settings
                    .plugins_enabled
                    .insert(PLUGIN_ISLAND.to_string(), island_on);
                changed = true;
            }
            changed |= arctic_switch(ui, &mut self.config.settings.island_pin_taskbar, "Pin in front of the taskbar");
            changed |= arctic_switch(
                ui,
                &mut self.config.settings.island_bar_hide_fullscreen,
                "Hide island in fullscreen",
            );
            changed |= arctic_switch(ui, &mut self.config.settings.island_expand_up, "Expand upwards");
            changed |= arctic_switch(
                ui,
                &mut self.config.settings.island_expand_on_hover,
                "Expand on mouse hover",
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr("Theme")).size(12.0).color(Color32::from_rgb(0x52, 0x64, 0x75)));
                let current = self.config.settings.island_theme.clone();
                egui::ComboBox::from_id_salt("island_theme_combo")
                    .width(200.0)
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        for t in theme::island_presets() {
                            changed |= ui
                                .selectable_value(&mut self.config.settings.island_theme, t.name.to_string(), t.name)
                                .changed();
                        }
                    });
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Position"));
                let cur_p = self.config.settings.island_placement.clone();
                egui::ComboBox::from_id_salt("island_placement_combo")
                    .width(180.0)
                    .selected_text(cur_p.clone())
                    .show_ui(ui, |ui| {
                        for p in ["TopCenter", "TopLeft", "TopRight", "BottomCenter", "BottomLeft", "BottomRight", "Custom"] {
                            changed |= ui
                                .selectable_value(&mut self.config.settings.island_placement, p.to_string(), p)
                                .changed();
                        }
                    });
            });
            changed |= arctic_slider(ui, &mut self.config.settings.island_width, 180.0, 1600.0, "Length");
            changed |= arctic_slider(ui, &mut self.config.settings.island_max_width, 220.0, 1600.0, "Max width");
            changed |= arctic_slider(ui, &mut self.config.settings.island_corner_radius, 8.0, 32.0, "Roundness");
            changed |= arctic_slider(ui, &mut self.config.settings.island_opacity, 20.0, 100.0, "Opacity");
            changed |= arctic_slider(
                ui,
                &mut self.config.settings.island_spring_stiffness,
                160.0,
                460.0,
                "Spring stiffness",
            );
            let mut bounce = self.config.settings.island_spring_bounce as f32;
            if arctic_slider(ui, &mut bounce, 0.0, 40.0, "Spring bounce") {
                self.config.settings.island_spring_bounce = bounce.round() as u32;
                changed = true;
            }
        });
        arctic_card_if(ui, "Animations", |ui| {
            let mut open_ms = self.config.settings.island_open_delay_ms as f32;
            if arctic_slider(ui, &mut open_ms, 0.0, 1000.0, "Hover open (ms)") {
                self.config.settings.island_open_delay_ms = open_ms.round() as u64;
                changed = true;
            }
            let mut close_ms = self.config.settings.island_close_delay_ms as f32;
            if arctic_slider(ui, &mut close_ms, 100.0, 2000.0, "Hover close (ms)") {
                self.config.settings.island_close_delay_ms = close_ms.round() as u64;
                changed = true;
            }
            let mut expand_ms = self.config.settings.island_expand_duration_ms as f32;
            if arctic_slider(ui, &mut expand_ms, 100.0, 800.0, "Expand (ms)") {
                self.config.settings.island_expand_duration_ms = expand_ms.round() as u64;
                changed = true;
            }
            let mut fade_ms = self.config.settings.island_fade_ms as f32;
            if arctic_slider(ui, &mut fade_ms, 50.0, 500.0, "Fade (ms)") {
                self.config.settings.island_fade_ms = fade_ms.round() as u64;
                changed = true;
            }
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    crate::i18n::tr("Tip: drag the island background to place it anywhere (or ALT + drag from any spot)."),
                )
                .size(11.0)
                .italics()
                .color(Color32::from_rgb(0x52, 0x64, 0x75)),
            );
        });
        arctic_card_if(ui, "Widgets in the island", |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr("Check the widgets to host. Order defines scroll order (use arrows). New plugins appear here automatically.")).size(11.0).color(Color32::from_rgb(0x52, 0x64, 0x75)));
            let order = self.config.settings.island_widgets.clone();
            for (i, key) in order.iter().enumerate() {
                let display = self.island_widget_label(key);
                let mut remove = false;
                let mut up = false;
                let mut down = false;
                let mut edit = false;
                Frame::new()
                    .fill(GUI_BG)
                    .stroke(Stroke::new(1.0, GUI_BORDER))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(&display).size(13.0).strong().color(GUI_TEXT));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button(crate::i18n::tr("✕")).clicked() {
                                    remove = true;
                                }
                                if i + 1 < order.len() && ui.small_button(crate::i18n::tr("▼")).clicked() {
                                    down = true;
                                }
                                if i > 0 && ui.small_button(crate::i18n::tr("▲")).clicked() {
                                    up = true;
                                }
                                if ui.small_button(crate::i18n::tr("Edit")).clicked() {
                                    edit = true;
                                }
                            });
                        });
                        let mut h = self
                            .config
                            .settings
                            .island_widget_heights
                            .iter()
                            .find(|(k, _)| k.eq_ignore_ascii_case(key))
                            .map(|(_, v)| *v)
                            .unwrap_or(260.0);
                        if arctic_slider(ui, &mut h, 120.0, 700.0, "Height") {
                            self.config.settings.island_widget_heights.insert(key.clone(), h);
                            changed = true;
                        }
                    });
                if remove {
                    self.config.settings.island_widgets.retain(|k| k != key);
                    changed = true;
                }
                if up {
                    self.config.settings.island_widgets.swap(i, i - 1);
                    changed = true;
                }
                if down {
                    self.config.settings.island_widgets.swap(i, i + 1);
                    changed = true;
                }
                if edit {
                    edit_key = Some(key.clone());
                }
                ui.add_space(4.0);
            }
            let available: Vec<(String, String)> = available_all
                .iter()
                .filter(|(k, _)| !self.config.settings.island_widgets.iter().any(|p| p.eq_ignore_ascii_case(k)))
                .cloned()
                .collect();
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr("Add")).size(12.0).color(Color32::from_rgb(0x52, 0x64, 0x75)));
                egui::ComboBox::from_id_salt("island_add_widget")
                    .width(200.0)
                    .selected_text(crate::i18n::tr("Select a widget..."))
                    .show_ui(ui, |ui| {
                        for (key, name) in &available {
                            if ui.selectable_label(false, name).clicked() {
                                self.config.settings.island_widgets.push(key.clone());
                                changed = true;
                            }
                        }
                    });
            });
        });
        if let Some(key) = edit_key {
            self.open_island_widget_editor(&key);
        }
        if self.island_widgets_len_changed() {
            let n = self.config.settings.island_widgets.len();
            if n > 0 {
                self.island.index = self.island.index.min(n - 1);
                self.config.settings.island_selected_index = self.island.index;
            } else {
                self.island.index = 0;
            }
        }
        if changed {
            self.mark_dirty();
        }
    }

    fn island_widgets_len_changed(&self) -> bool {
        let n = self.config.settings.island_widgets.len();
        if n == 0 {
            self.island.index != 0
        } else {
            self.island.index >= n
        }
    }

    /// Équivalent de IslandOptionCustomize_Click / ShowIslandWidgetProperties :
    /// ouvre le dashboard sur le widget de l'îlot à personnaliser.
    pub(super) fn open_island_widget_editor(&mut self, key: &str) {
        self.dash_page = DashPage::Dashboard;
        if key.starts_with("ContainerPortal:") || key == "Portal" {
            self.island_selected_widget = Some(key.to_string());
            self.selected_container = None;
            self.selected_gadget = None;
            return;
        }
        let kind = match key {
            "Clock" => Some(GadgetKind::Clock),
            "System" | "SystemMonitor" | "Sysmon" => Some(GadgetKind::Sysmon),
            "NowPlaying" => Some(GadgetKind::NowPlaying),
            "Radio" => Some(GadgetKind::Radio),
            "Football" => Some(GadgetKind::Football),
            "PostIt" => Some(GadgetKind::PostIt),
            _ => None,
        };
        if let Some(k) = kind {
            if let Some(gi) = self.config.gadgets.iter().position(|g| g.kind == k) {
                self.selected_gadget = Some(gi);
                self.selected_container = None;
                self.island_selected_widget = None;
                return;
            }
        }
        self.island_selected_widget = Some(key.to_string());
        self.selected_container = None;
        self.selected_gadget = None;
    }
    fn page_app(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new(crate::i18n::tr("App Settings")).size(28.0).strong().color(GUI_TEXT));
        ui.add_space(8.0);
        let logo_tex = self.dash_logo_tex(ui.ctx());
        let github_tex = texture_from_bytes(
            ui.ctx(),
            "icon_github",
            include_bytes!("../../assets/icons/github.png"),
            &mut self.dash_logo,
        );
        let coffee_tex = texture_from_bytes(
            ui.ctx(),
            "icon_coffee",
            include_bytes!("../../assets/icons/coffee.png"),
            &mut self.dash_logo,
        );
        let walkoud_tex = texture_from_bytes(
            ui.ctx(),
            "contrib_walkoud",
            include_bytes!("../../assets/contributors/walkoud.jpg"),
            &mut self.dash_logo,
        );
        let xstoudi_tex = texture_from_bytes(
            ui.ctx(),
            "contrib_xstoudi",
            include_bytes!("../../assets/contributors/xstoudi.jpg"),
            &mut self.dash_logo,
        );
        let mut changed = false;
        arctic_card_if(ui, "Application Settings", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Language"));
                let cur_lang = if self.config.settings.language == "fr" { "fr" } else { "en" };
                egui::ComboBox::from_id_salt("app_lang")
                    .width(180.0f32.min(ui.available_width().max(80.0)))
                    .selected_text(if cur_lang == "fr" { "Français" } else { "English" })
                    .show_ui(ui, |ui| {
                        changed |= ui.selectable_value(&mut self.config.settings.language, "en".to_string(), crate::i18n::tr("English")).changed();
                        changed |= ui.selectable_value(&mut self.config.settings.language, "fr".to_string(), crate::i18n::tr("Français")).changed();
                    });
            });
            ui.label(
                egui::RichText::new(crate::i18n::tr("Language changes apply immediately."))
                    .size(11.0)
                    .color(SMALL),
            );
            let mut autostart = self.config.settings.autostart;
            if arctic_switch(ui, &mut autostart, "Start with Windows") {
                self.config.settings.autostart = autostart;
                let _ = shell::set_autostart(autostart);
                changed = true;
            }
        });
        arctic_card_if(ui, "Desktop Auto-Sort", |ui| {
            let mut enabled = self.config.defaults.is_auto_sort_enabled;
            if arctic_switch(ui, &mut enabled, "Auto-sort new desktop shortcuts") {
                self.config.defaults.is_auto_sort_enabled = enabled;
                changed = true;
            }
            let cur_id = self.config.defaults.auto_sort_target_identifier.clone();
            let cur_name = if cur_id.is_empty() {
                "By category".to_string()
            } else {
                self.config
                    .containers
                    .iter()
                    .find(|c| c.id == cur_id)
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| "By category".to_string())
            };
            let opts: Vec<(String, String)> = self
                .config
                .containers
                .iter()
                .map(|c| (c.id.clone(), c.name.clone()))
                .collect();
            let mut new_target: Option<String> = None;
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Destination container"));
                egui::ComboBox::from_id_salt("autosort_target")
                    .width(180.0f32.min(ui.available_width().max(80.0)))
                    .selected_text(cur_name)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(cur_id.is_empty(), crate::i18n::tr("By category")).clicked() {
                            new_target = Some(String::new());
                        }
                        for (id, name) in &opts {
                            if ui.selectable_label(&cur_id == id, name).clicked() {
                                new_target = Some(id.clone());
                            }
                        }
                    });
            });
            if let Some(t) = new_target {
                self.config.defaults.auto_sort_target_identifier = t;
                changed = true;
            }
        });
        arctic_card_if(ui, "Discord Rich Presence", |ui| {
            let detected_sources: Vec<String> = self.media.sources.clone();
            let d = &mut self.config.discord;
            changed |= arctic_switch(ui, &mut d.enabled, "Show what I listen to on Discord");
            changed |= arctic_switch(ui, &mut d.private_mode, "Private mode (hide titles and covers)");
            changed |= arctic_switch(ui, &mut d.show_when_idle, "Show when nothing is playing");
            changed |= arctic_switch(ui, &mut d.show_when_paused, "Show when paused");
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Client ID"));
                let w = (ui.available_width() - 8.0).clamp(80.0, 220.0);
                changed |= arctic_text_edit(ui, &mut d.client_id, w, "Application Client ID");
            });
            changed |= arctic_switch(ui, &mut d.show_elapsed, "Show elapsed timer");
            changed |= arctic_switch(ui, &mut d.show_app, "Show source app");
            changed |= arctic_switch(ui, &mut d.show_cover, "Show cover art");
            changed |= arctic_switch(ui, &mut d.buttons_enabled, "Show buttons on presence");
            ui.add_space(4.0);
            ui.label(egui::RichText::new(crate::i18n::tr("Source filter")).size(11.0).color(Color32::from_rgb(0x52, 0x64, 0x75)));
            let mode_label = match d.source_filter_mode.as_str() {
                "blacklist" => "Blacklist (hide these sources)",
                "whitelist" => "Whitelist (only these sources)",
                _ => "All sources",
            };
            egui::ComboBox::from_id_salt("discord_source_filter_mode")
                .width(240.0)
                .selected_text(crate::i18n::tr(mode_label))
                .show_ui(ui, |ui| {
                    for (val, label) in [
                        ("all", "All sources"),
                        ("blacklist", "Blacklist (hide these sources)"),
                        ("whitelist", "Whitelist (only these sources)"),
                    ] {
                        if ui
                            .selectable_label(d.source_filter_mode == val, crate::i18n::tr(label))
                            .clicked()
                        {
                            d.source_filter_mode = val.to_string();
                            changed = true;
                        }
                    }
                });
            if d.source_filter_mode != "all" {
                // Sources detectees par SMTC : cases a cocher pour ajouter/retirer.
                let mut detected: Vec<String> = detected_sources
                    .iter()
                    .map(|s| short_app_name(s))
                    .filter(|s| !s.is_empty())
                    .collect();
                detected.sort();
                detected.dedup();
                let is_blacklist = d.source_filter_mode == "blacklist";
                let list = if is_blacklist {
                    &mut d.source_blacklist
                } else {
                    &mut d.source_whitelist
                };
                if !detected.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        for src in &detected {
                            let mut on = list.iter().any(|x| {
                                let xl = x.to_lowercase();
                                !xl.is_empty() && (src.to_lowercase().contains(&xl) || xl.contains(&src.to_lowercase()))
                            });
                            if ui.checkbox(&mut on, src).changed() {
                                if on {
                                    if !list.iter().any(|x| x.eq_ignore_ascii_case(src)) {
                                        list.push(src.clone());
                                    }
                                } else {
                                    list.retain(|x| {
                                        let xl = x.to_lowercase();
                                        !(src.to_lowercase().contains(&xl) || xl.contains(&src.to_lowercase()))
                                    });
                                }
                                changed = true;
                            }
                        }
                    });
                }
                let mut text = list.join(", ");
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Sources (comma separated)"));
                    let w = (ui.available_width() - 8.0).clamp(120.0, 320.0);
                    if arctic_text_edit(ui, &mut text, w, "Spotify, chrome, Brave...") {
                        *list = text
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        changed = true;
                    }
                });
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Button 1 label"));
                changed |= arctic_text_edit(ui, &mut d.button1_label, 110.0, "Label");
                ui.label(crate::i18n::tr("link"));
                changed |= arctic_text_edit(ui, &mut d.button1_url, 170.0f32.min(ui.available_width().max(80.0)), "https://...");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::i18n::tr("Button 2 label"));
                changed |= arctic_text_edit(ui, &mut d.button2_label, 110.0, "Label (empty = hidden)");
                ui.label(crate::i18n::tr("link"));
                changed |= arctic_text_edit(ui, &mut d.button2_url, 170.0f32.min(ui.available_width().max(80.0)), "https://...");
            });
        });
        arctic_card_if(ui, "Snapshots & Auto-backup", |ui| {
            changed |= arctic_switch(ui, &mut self.config.settings.auto_snapshot_enabled, "Auto snapshot on resolution change");
            ui.add(egui::Slider::new(&mut self.config.settings.max_snapshots, 1..=50).text("Max snapshots"));
            ui.label(
                egui::RichText::new(crate::i18n::tr("Auto-backup: every 5 min, last 20 files kept in backups/ next to the config."))
                    .size(11.0)
                    .color(SMALL),
            );
        });
        arctic_card_if(ui, "Backup & Administration", |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(crate::i18n::tr("Backup Configuration")).clicked() {
                    let (y, mo, d, _, _, _, _) = clock::now_parts();
                    let default_name = format!("Palisades_config_{:04}{:02}{:02}.json", y, mo, d);
                    if let Some(path) = dialogs::save_file("Backup Configuration", &default_name) {
                        self.config_io_path = path.to_string_lossy().to_string();
                        match self.config.export_to(&path) {
                            Ok(()) => self.config_io_msg = crate::i18n::tr_fmt("Exported to {}", &[path.display().to_string()]),
                            Err(e) => self.config_io_msg = crate::i18n::tr_fmt("Export failed: {}", &[e.to_string()]),
                        }
                    }
                }
                if ui.button(crate::i18n::tr("Restore Configuration")).clicked() {
                    if let Some(path) = dialogs::open_file("Restore Configuration") {
                        self.config_io_path = path.to_string_lossy().to_string();
                        let imported = AppConfig::import_from(&path)
                            .map(|(cfg, warn)| (cfg, warn))
                            .or_else(|_| import_legacy::import_file(&path).map(|cfg| (cfg, None)));
                        match imported {
                            Ok((cfg, warn)) => {
                                self.config = cfg;
                                self.unlocked.clear();
                                self.unlocked_at.clear();
                                self.unlocked_pw.clear();
                                for c in &self.config.containers {
                                    if !c.is_password_locked {
                                        self.unlocked.insert(c.id.clone());
                                    }
                                }
                                self.config_io_msg = warn.unwrap_or_else(|| crate::i18n::tr_fmt("Restored from {}", &[path.display().to_string()]));
                                changed = true;
                            }
                            Err(e) => self.config_io_msg = crate::i18n::tr_fmt("Restore failed: {}", &[e.to_string()]),
                        }
                    }
                }
                if ui.button(crate::i18n::tr("Reset Database")).clicked() {
                    self.config = AppConfig::default_config();
                    self.unlocked.clear();
                    self.unlocked_at.clear();
                    self.unlocked_pw.clear();
                    self.config_io_msg = crate::i18n::tr("Database reset to default configuration");
                    changed = true;
                }
                if ui.button(crate::i18n::tr("Restart Palisades")).clicked() {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe).arg("--restart").spawn();
                    }
                    self.quit_requested = true;
                }
                if ui.button(crate::i18n::tr("Exit")).clicked() {
                    self.quit_requested = true;
                }
            });
            ui.label(
                egui::RichText::new(crate::i18n::tr_fmt("Config: {}", &[self.path.display().to_string()]))
                    .size(11.0)
                    .color(SMALL),
            );
            // ---- Export / import selectifs : ouvre un dialogue avec cases a cocher ----
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(crate::i18n::tr("Export config JSON...")).clicked() {
                    let (y, mo, d, _, _, _, _) = clock::now_parts();
                    let default_name = format!("Palisades_config_{:04}{:02}{:02}.json", y, mo, d);
                    if let Some(path) = dialogs::save_file("Export config JSON", &default_name) {
                        self.config_io_path = path.to_string_lossy().to_string();
                    }
                    let paths = serde_json::to_value(&self.config)
                        .map(|v| crate::core::config::config_leaf_paths(&v))
                        .unwrap_or_default();
                    self.config_io_dialog = Some(ConfigIoDialog {
                        kind: ConfigIoKind::Export,
                        path: self.config_io_path.clone(),
                        paths,
                        excluded: HashSet::new(),
                        loaded_path: String::new(),
                        msg: String::new(),
                    });
                }
                if ui.button(crate::i18n::tr("Import config JSON...")).clicked() {
                    self.config_io_dialog = Some(ConfigIoDialog {
                        kind: ConfigIoKind::Import,
                        path: self.config_io_path.clone(),
                        paths: Vec::new(),
                        excluded: HashSet::new(),
                        loaded_path: String::new(),
                        msg: String::new(),
                    });
                }
            });
            {
                let msg = self.config_io_msg.clone();
                let prev = ui
                    .ctx()
                    .data(|d| d.get_temp::<String>(egui::Id::new("dash_io_msg_prev")));
                if prev.as_deref() != Some(msg.as_str()) {
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(egui::Id::new("dash_io_msg_prev"), msg.clone())
                    });
                    if !msg.is_empty() {
                        self.show_dash_toast(&msg);
                    }
                }
            }
            if !self.config_io_msg.is_empty() {
                ui.label(egui::RichText::new(&self.config_io_msg).size(11.0).color(ACCENT));
            }
        });
        arctic_card_if(ui, "Performance", |ui| {
            changed |= arctic_switch(
                ui,
                &mut self.config.settings.disable_animations,
                "Disable all animations",
            );
            ui.label(
                egui::RichText::new(crate::i18n::tr(
                    "Instant UI without transitions or effects, for slower PCs.",
                ))
                .size(10.0)
                .color(Color32::from_rgb(0x52, 0x64, 0x75)),
            );
            ui.add_space(4.0);
            changed |= arctic_switch(
                ui,
                &mut self.config.settings.pause_when_fullscreen,
                "Pause Palisades when a fullscreen app is focused",
            );
            if self.config.settings.pause_when_fullscreen {
                changed |= arctic_slider(
                    ui,
                    &mut self.config.settings.pause_fullscreen_delay_secs,
                    0.0,
                    60.0,
                    "Delay before pausing (seconds)",
                );
            }
            ui.label(
                egui::RichText::new(crate::i18n::tr("The pause starts only after the delay; switching back before cancels it."))
                    .size(10.0)
                    .color(Color32::from_rgb(0x52, 0x64, 0x75)),
            );
            ui.label(
                egui::RichText::new(crate::i18n::tr("Suspends the overlay and widgets while a game or fullscreen video is active, then resumes automatically."))
                    .size(10.0)
                    .color(Color32::from_rgb(0x52, 0x64, 0x75)),
            );
            ui.add_space(4.0);
            ui.label(crate::i18n::tr_fmt("System CPU: {} %", &[format!("{:.0}", self.sysmon.cpu_percent)]));
            ui.label(crate::i18n::tr_fmt("System RAM: {} / {} GB ({} %)", &[format!("{:.1}", self.sysmon.mem_used_gb), format!("{:.1}", self.sysmon.mem_total_gb), format!("{:.0}", self.sysmon.mem_percent)]));
            ui.label(crate::i18n::tr_fmt("Palisades: {} MB", &[format!("{:.1}", self.sysmon.app_mem_mb)]));
        });
        arctic_card_if(ui, "Updates", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr("Current version:")).size(13.0).color(GUI_TEXT));
                ui.label(
                    egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .strong()
                        .size(13.0)
                        .color(GUI_TEXT),
                );
            });
            let status = self.update_state.status().clone();
            let (status_text, status_color) = match &status {
                update::UpdateStatus::Idle => (crate::i18n::tr("Not checked yet"), MUTED),
                update::UpdateStatus::Checking => (crate::i18n::tr("Checking for updates..."), ACCENT),
                update::UpdateStatus::UpToDate { version } => (
                    crate::i18n::tr_fmt("Up to date (latest: v{})", &[version.clone()]),
                    Color32::from_rgb(0x86, 0xEF, 0xAC),
                ),
                update::UpdateStatus::Available(rel) => {
                    (crate::i18n::tr_fmt("Update v{} available", &[rel.version.clone()]), ACCENT)
                }
                update::UpdateStatus::Downloading { version } => {
                    (crate::i18n::tr_fmt("Downloading update v{}...", &[version.clone()]), ACCENT)
                }
                update::UpdateStatus::Ready { version, .. } => (
                    crate::i18n::tr_fmt("Update v{} ready to install", &[version.clone()]),
                    Color32::from_rgb(0x86, 0xEF, 0xAC),
                ),
                update::UpdateStatus::Installing { version } => (
                    crate::i18n::tr_fmt("Installing update v{} and restarting...", &[version.clone()]),
                    ACCENT,
                ),
                update::UpdateStatus::Error(msg) => {
                    (msg.clone(), Color32::from_rgb(0xFC, 0xA5, 0xA5))
                }
            };
            {
                let prev = ui
                    .ctx()
                    .data(|d| d.get_temp::<String>(egui::Id::new("dash_upd_status_prev")));
                if prev.as_deref() != Some(status_text.as_str()) {
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(egui::Id::new("dash_upd_status_prev"), status_text.clone())
                    });
                    self.fx.trigger("upd_pulse");
                    ui.ctx().request_repaint();
                }
                let up_p = self.fx.progress("upd_pulse", 0.55).unwrap_or(1.0);
                let up_e = crate::core::anim::ease_out_cubic(up_p);
                if up_p < 1.0 {
                    ui.ctx().request_repaint();
                }
                ui.horizontal(|ui| {
                    let (dot_rect, _) =
                        ui.allocate_exact_size(Vec2::new(14.0, 14.0), egui::Sense::hover());
                    let r = 3.0 + 2.5 * (1.0 - up_e);
                    ui.painter().circle_filled(dot_rect.center(), r, status_color);
                    if up_p < 1.0 {
                        ui.painter().circle_stroke(
                            dot_rect.center(),
                            3.0 + 7.0 * up_e,
                            Stroke::new(
                                1.5,
                                Color32::from_rgba_unmultiplied(
                                    status_color.r(),
                                    status_color.g(),
                                    status_color.b(),
                                    ((1.0 - up_e) * 200.0) as u8,
                                ),
                            ),
                        );
                    }
                    ui.scope(|ui| {
                        ui.set_opacity(0.35 + 0.65 * up_e);
                        ui.label(egui::RichText::new(status_text).size(12.5).color(status_color));
                    });
                });
            }
            ui.label(
                egui::RichText::new(crate::i18n::tr("Updates are checked automatically at startup and every 6 hours, then downloaded and installed automatically with a restart."))
                    .size(10.5)
                    .color(SMALL),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let busy = self.update_state.busy();
                if ui
                    .add_enabled(!busy, egui::Button::new(crate::i18n::tr("Check for updates")))
                    .clicked()
                {
                    self.update_state.begin_check();
                    let _ = self.update_cmd.send(update::UpdateCmd::Check);
                    ui.ctx().request_repaint_after(Duration::from_millis(1200));
                }
                if let update::UpdateStatus::Ready { version, path } = &status {
                    if ui
                        .button(crate::i18n::tr_fmt("Restart & update to v{}", &[version.clone()]))
                        .clicked()
                    {
                        match update::launch_installer(path) {
                            Ok(()) => {
                                self.quit_requested = true;
                            }
                            Err(e) => {
                                self.update_state.apply(update::UpdateEvent::Error(crate::i18n::tr_fmt("Cannot start installer: {}", &[e.to_string()])));
                            }
                        }
                    }
                } else if let Some(rel) = self.update_state.latest.clone() {
                    if rel.setup_url.is_none()
                        || matches!(self.update_state.status(), update::UpdateStatus::Error(_))
                    {
                        if ui.button(crate::i18n::tr("Open release page")).clicked() {
                            shell::open_url(&rel.page_url);
                        }
                    }
                }
            });
        });
        arctic_card_if(ui, "Palisades", |ui| {
            ui.horizontal(|ui| {
                let (logo_rect, _) = ui.allocate_exact_size(Vec2::new(44.0, 44.0), Sense::hover());
                if let Some(t) = &logo_tex {
                    ui.painter().image(
                        t.id(),
                        logo_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    ui.painter().rect_stroke(
                        logo_rect,
                        CornerRadius::same(6),
                        Stroke::new(1.0, ACCENT),
                        egui::StrokeKind::Inside,
                    );
                }
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(crate::i18n::tr("Palisades"))
                            .font(semibold(16.0))
                            .color(GUI_TEXT),
                    );
                    ui.add_space(1.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(
                            egui::RichText::new(crate::i18n::tr_fmt("Version v{}", &[env!("CARGO_PKG_VERSION").to_string()]))
                                .size(12.0)
                                .color(GUI_TEXT),
                        );
                        ui.label(egui::RichText::new(crate::i18n::tr("•")).size(12.0).color(SMALL));
                        ui.label(egui::RichText::new(crate::i18n::tr("Walkoud")).size(12.0).color(ACCENT));
                    });
                });
                let gap = (ui.available_width() - 88.0).max(8.0);
                ui.add_space(gap);
                if round_icon_button(
                    ui,
                    github_tex.as_ref(),
                    Color32::from_rgb(0x25, 0x33, 0x42),
                    ACCENT,
                    GUI_TEXT,
                    "GitHub",
                ) {
                    shell::open_url("https://github.com/Walkoud/Palisades");
                }
                ui.add_space(8.0);
                if round_icon_button(
                    ui,
                    coffee_tex.as_ref(),
                    Color32::from_rgb(0x2A, 0x24, 0x1F),
                    Color32::from_rgb(0xF5, 0x9E, 0x0B),
                    Color32::from_rgb(0xF5, 0x9E, 0x0B),
                    "Buy Me a Coffee",
                ) {
                    shell::open_url("https://buymeacoffee.com/walkoud");
                }
            });
        });
        arctic_card_if(ui, "Contributors", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                contributor_card(ui, "Walkoud", walkoud_tex.as_ref());
                contributor_card(ui, "Xstoudi", xstoudi_tex.as_ref());
            });
        });
        if changed {
            crate::i18n::set_language(&self.config.settings.language);
            self.mark_dirty();
        }
    }
    fn custom_set_val(custom: &mut serde_json::Value, key: &str, val: serde_json::Value) {
        if !custom.is_object() {
            *custom = serde_json::json!({});
        }
        custom[key] = val;
    }
    fn custom_str_val(custom: &serde_json::Value, key: &str) -> String {
        custom.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string()
    }
    /// Settings for one widget type (Clock, System Monitor, Now Playing, Post It,
    /// Football, Radio). Shared by the dashboard customization for a desktop
    /// gadget and for an island-only widget (Settings.island_widget_custom).
    fn draw_widget_kind_settings(
        ui: &mut Ui,
        kind: &GadgetKind,
        custom: &mut serde_json::Value,
        widget_opacity: Option<&mut f32>,
        settings: &mut crate::core::config::Settings,
        football_favorites: &[String],
    ) -> bool {
        let mut changed = false;
        if *kind == GadgetKind::NowPlaying {
            // Personnalisation complète du widget Now Playing du bureau :
            // stockée dans son `custom`, indépendante de la barre de tâches.
            let mut widget_opacity = widget_opacity;
            let mut app = nowplaying::NpAppearance::resolve(custom, settings);
            let before = app.clone();
            let set = |custom: &mut serde_json::Value, k: &str, v: serde_json::Value| {
                Self::custom_set_val(custom, k, v);
            };

            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(crate::i18n::tr(
                    "Desktop widget only. The taskbar bar has its own settings (right-click the bar > Design, or Desk Settings).",
                ))
                .size(10.0)
                .color(Color32::from_rgb(0x52, 0x64, 0x75)),
            );

            // ----- Apparence générale -----
            ui.add_space(8.0);
            field_label(ui, "Appearance");
            egui::ComboBox::from_id_salt("w_np_layout")
                .width(ui.available_width())
                .selected_text(app.layout.clone())
                .show_ui(ui, |ui| {
                    for l in nowplaying::LAYOUTS {
                        if ui
                            .selectable_label(app.layout.eq_ignore_ascii_case(l), l)
                            .clicked()
                        {
                            app.layout = l.to_string();
                        }
                    }
                });
            ui.add_space(4.0);
            egui::ComboBox::from_id_salt("w_np_style")
                .width(ui.available_width())
                .selected_text(crate::i18n::tr(&app.style))
                .show_ui(ui, |ui| {
                    for s in nowplaying::STYLES {
                        if ui
                            .selectable_label(app.style.eq_ignore_ascii_case(s), crate::i18n::tr(s))
                            .clicked()
                        {
                            app.style = s.to_string();
                        }
                    }
                });
            ui.add_space(4.0);
            arctic_switch(ui, &mut app.neutral_colors, "Neutral colors");
            arctic_switch(ui, &mut app.dark_mode, "Dark mode");
            arctic_switch(ui, &mut app.show_cover, "Show Album Cover");
            arctic_switch(ui, &mut app.show_controls, "Show Controls");
            arctic_switch(ui, &mut app.show_app_label, "Show App Label");
            arctic_switch(ui, &mut app.show_seek_bar, "Show Seek Bar");

            field_label(ui, "Accent color");
            let cur_acc = app.accent_color.clone();
            egui::ComboBox::from_id_salt("w_np_accent")
                .width(ui.available_width())
                .selected_text(
                    NP_COLORS
                        .iter()
                        .find(|(_, h)| cur_acc.eq_ignore_ascii_case(h))
                        .map(|(l, _)| *l)
                        .unwrap_or("Ice Blue"),
                )
                .show_ui(ui, |ui| {
                    for (label, hex) in NP_COLORS.iter() {
                        if ui.selectable_label(app.accent_color.eq_ignore_ascii_case(hex), *label).clicked() {
                            app.accent_color = hex.to_string();
                        }
                    }
                });
            field_label(ui, "Buttons color");
            let cur_btn = app.buttons_color.clone();
            egui::ComboBox::from_id_salt("w_np_buttons")
                .width(ui.available_width())
                .selected_text(if cur_btn.eq_ignore_ascii_case("#A0FFFFFF") {
                    "Default".to_string()
                } else {
                    NP_COLORS
                        .iter()
                        .find(|(_, h)| cur_btn.eq_ignore_ascii_case(h))
                        .map(|(l, _)| l.to_string())
                        .unwrap_or(cur_btn.clone())
                })
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(app.buttons_color.eq_ignore_ascii_case("#A0FFFFFF"), crate::i18n::tr("Default"))
                        .clicked()
                    {
                        app.buttons_color = "#A0FFFFFF".to_string();
                    }
                    for (label, hex) in NP_COLORS.iter() {
                        if ui.selectable_label(app.buttons_color.eq_ignore_ascii_case(hex), *label).clicked() {
                            app.buttons_color = hex.to_string();
                        }
                    }
                });
            field_label(ui, "Text color");
            let cur_txt = app.text_color.clone();
            egui::ComboBox::from_id_salt("w_np_text")
                .width(ui.available_width())
                .selected_text(if cur_txt.eq_ignore_ascii_case("#FFF0F0F0") {
                    "Default".to_string()
                } else {
                    NP_COLORS
                        .iter()
                        .find(|(_, h)| cur_txt.eq_ignore_ascii_case(h))
                        .map(|(l, _)| l.to_string())
                        .unwrap_or(cur_txt.clone())
                })
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(app.text_color.eq_ignore_ascii_case("#FFF0F0F0"), crate::i18n::tr("Default"))
                        .clicked()
                    {
                        app.text_color = "#FFF0F0F0".to_string();
                    }
                    for (label, hex) in NP_COLORS.iter() {
                        if ui.selectable_label(app.text_color.eq_ignore_ascii_case(hex), *label).clicked() {
                            app.text_color = hex.to_string();
                        }
                    }
                });

            // ----- Surface : fond, opacité, bordure, coins -----
            ui.add_space(8.0);
            field_label(ui, "Surface");
            let bg_was = app.bg_color.clone();
            if hex_field(ui, "Background Color", &mut app.bg_color) && app.bg_color != bg_was {
                if let Some(op) = widget_opacity.as_deref_mut() {
                    if *op <= 0.0 {
                        *op = 100.0;
                    }
                }
            }
            if let Some(op) = widget_opacity.as_deref_mut() {
                arctic_slider(ui, op, 0.0, 100.0, "Bg Opacity");
            }
            let mut bc = Self::custom_str_val(custom, "border_color");
            if hex_field(ui, "Border Color", &mut bc) {
                set(custom, "border_color", serde_json::json!(bc));
                changed = true;
            }
            let mut bw = custom.get("border_width").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
            if arctic_slider(ui, &mut bw, 0.0, 8.0, "Border Width") {
                set(custom, "border_width", serde_json::json!(bw));
                changed = true;
            }
            let mut rad = custom
                .get("radius")
                .and_then(|v| v.as_f64())
                .map(|v| v as f32)
                .unwrap_or(10.0);
            if arctic_slider(ui, &mut rad, 0.0, 60.0, "Corner Radius") {
                set(custom, "radius", serde_json::json!(rad));
                changed = true;
            }

            // ----- Couleurs adaptatives depuis la pochette -----
            ui.add_space(8.0);
            field_label(ui, "Album Colors (automatic)");
            if arctic_switch(ui, &mut app.adaptive.enabled, "Adapt colors to album cover")
                && app.adaptive.enabled
            {
                // Sans opacité, le fond adaptatif serait invisible : on remet
                // l'opacité du widget à 100 % si elle était à 0.
                if let Some(op) = widget_opacity.as_deref_mut() {
                    if *op <= 0.0 {
                        *op = 100.0;
                    }
                }
            }
            if app.adaptive.enabled {
                let cur_src = app.adaptive.source;
                ui.label(crate::i18n::tr("Color source"));
                egui::ComboBox::from_id_salt("w_np_adapt_src")
                    .width(ui.available_width())
                    .selected_text(crate::i18n::tr(cur_src.name()))
                    .show_ui(ui, |ui| {
                        for src in nowplaying::NpColorSource::ALL {
                            if ui
                                .selectable_label(app.adaptive.source == src, crate::i18n::tr(src.name()))
                                .clicked()
                            {
                                app.adaptive.source = src;
                            }
                        }
                    });
                let mut strength = app.adaptive.strength * 100.0;
                if arctic_slider(ui, &mut strength, 0.0, 100.0, "Color strength") {
                    app.adaptive.strength = strength / 100.0;
                }
                let mut darken = app.adaptive.darken * 100.0;
                if arctic_slider(ui, &mut darken, 0.0, 100.0, "Background darkening") {
                    app.adaptive.darken = darken / 100.0;
                }
                ui.label(crate::i18n::tr("Apply album colors to:"));
                ui.horizontal_wrapped(|ui| {
                    arctic_switch(ui, &mut app.adaptive.bg, "Background");
                    arctic_switch(ui, &mut app.adaptive.text, "Text");
                    arctic_switch(ui, &mut app.adaptive.accent, "Accent");
                    arctic_switch(ui, &mut app.adaptive.buttons, "Buttons");
                    arctic_switch(ui, &mut app.adaptive.border, "Border");
                    arctic_switch(ui, &mut app.adaptive.glow, "Cover glow");
                });
            }

            // ----- Pochette personnalisable -----
            ui.add_space(8.0);
            field_label(ui, "Album Cover");
            arctic_switch(ui, &mut app.cover_full, "Fill height (full square)");
            arctic_slider(ui, &mut app.cover_scale, 0.4, 2.5, "Cover size");
            arctic_slider(ui, &mut app.cover_aspect, 0.4, 2.5, "Cover aspect (W/H)");
            let mut cr = if app.cover_radius < 0.0 { 14.0 } else { app.cover_radius };
            if arctic_slider(ui, &mut cr, 0.0, 48.0, "Cover corner radius") {
                app.cover_radius = cr;
            }
            arctic_slider(ui, &mut app.cover_glow, 0.0, 150.0, "Cover glow");
            let _ = auto_color_field(ui, "Cover glow color", &mut app.cover_glow_color, "Auto (accent)");
            arctic_slider(ui, &mut app.cover_border_width, 0.0, 6.0, "Cover border width");
            let _ = auto_color_field(ui, "Cover border color", &mut app.cover_border_color, "Auto");
            arctic_switch(ui, &mut app.cover_shadow, "Cover shadow");

            // ----- Boutons / contrôles -----
            ui.add_space(8.0);
            field_label(ui, "Buttons");
            let cur_bs = app.button_style.clone();
            egui::ComboBox::from_id_salt("w_np_btnstyle")
                .width(ui.available_width())
                .selected_text(crate::i18n::tr(&cur_bs))
                .show_ui(ui, |ui| {
                    for bs in nowplaying::NpButtonStyle::ALL {
                        if ui
                            .selectable_label(app.button_style.eq_ignore_ascii_case(bs.name()), crate::i18n::tr(bs.name()))
                            .clicked()
                        {
                            app.button_style = bs.name().to_string();
                        }
                    }
                });
            arctic_slider(ui, &mut app.button_scale, 0.6, 1.6, "Button size");
            arctic_switch(ui, &mut app.play_between, "Play button between Previous and Next");
            arctic_switch(ui, &mut app.show_prev, "Show Previous button");
            arctic_switch(ui, &mut app.show_play, "Show Play/Pause button");
            arctic_switch(ui, &mut app.show_next, "Show Next button");

            // ----- Texte et barre de progression -----
            ui.add_space(8.0);
            field_label(ui, "Text & Progress Bar");
            arctic_slider(ui, &mut app.text_scale, 0.6, 1.8, "Text size");
            arctic_slider(ui, &mut app.seek_scale, 0.5, 2.5, "Progress bar thickness");

            if app != before {
                nowplaying::store_appearance(custom, &app);
                changed = true;
            }
        }
        if *kind == GadgetKind::Clock {
                    ui.add_space(8.0);
                    let mut ss = custom.get("show_seconds").and_then(|v| v.as_bool()).unwrap_or(true);
                    if arctic_switch(ui, &mut ss, "Show Seconds") {
                        Self::custom_set_val(custom, "show_seconds", serde_json::json!(ss));
                        changed = true;
                    }
                    ui.add_space(8.0);
                    let mut is24 = custom.get("is_24hour").and_then(|v| v.as_bool()).unwrap_or(true);
                    if arctic_switch(ui, &mut is24, "24-Hour Format") {
                        Self::custom_set_val(custom, "is_24hour", serde_json::json!(is24));
                        changed = true;
                    }
                    ui.add_space(8.0);
                    field_label(ui, "Clock Text Color");
                    let cur_col = {
                        let c = Self::custom_str_val(custom, "text_color").to_uppercase();
                        if c.is_empty() { "#7DD3FC".to_string() } else { c }
                    };
                    let col_label = match cur_col.as_str() {
                        "#FFFFFF" => "White",
                        "#4AF626" => "Matrix Green",
                        "#FFB000" => "Amber Orange",
                        "#FF3E3E" => "Cyber Red",
                        _ => "Ice Blue",
                    };
                    ui.scope(|ui| {
                        ui.visuals_mut().widgets.inactive.bg_fill = Color32::from_rgb(0x1F, 0x27, 0x31);
                        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x2D, 0x3A, 0x4B));
                        ui.visuals_mut().widgets.inactive.fg_stroke = Stroke::new(1.0, ACCENT);
                        ui.visuals_mut().widgets.hovered.bg_fill = ACCENT;
                        ui.visuals_mut().widgets.hovered.fg_stroke = Stroke::new(1.0, GUI_BG);
                        egui::ComboBox::from_id_salt("w_clock_color")
                            .width(ui.available_width())
                            .selected_text(egui::RichText::new(col_label).color(ACCENT))
                            .show_ui(ui, |ui| {
                                for (label, hex) in [
                                    ("Ice Blue", "#7DD3FC"),
                                    ("White", "#FFFFFF"),
                                    ("Matrix Green", "#4AF626"),
                                    ("Amber Orange", "#FFB000"),
                                    ("Cyber Red", "#FF3E3E"),
                                ] {
                                    if ui.selectable_label(cur_col == hex, label).clicked() {
                                        Self::custom_set_val(custom, "text_color", serde_json::json!(hex));
                                        changed = true;
                                    }
                                }
                            });
                    });
                    ui.add_space(6.0);
                    let mut fs = custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(36.0) as f32;
                    if arctic_slider(ui, &mut fs, 16.0, 72.0, "Font Size") {
                        Self::custom_set_val(custom, "font_size", serde_json::json!(fs));
                        changed = true;
                    }
                }
                if *kind == GadgetKind::Sysmon {
                    ui.add_space(8.0);
                    let mut cpu = custom.get("show_cpu").and_then(|v| v.as_bool()).unwrap_or(true);
                    if arctic_switch(ui, &mut cpu, "Show CPU stats") {
                        Self::custom_set_val(custom, "show_cpu", serde_json::json!(cpu));
                        changed = true;
                    }
                    ui.add_space(8.0);
                    let mut mem = custom.get("show_mem").and_then(|v| v.as_bool()).unwrap_or(true);
                    if arctic_switch(ui, &mut mem, "Show Memory stats") {
                        Self::custom_set_val(custom, "show_mem", serde_json::json!(mem));
                        changed = true;
                    }
                }
                if *kind == GadgetKind::PostIt {
                    ui.add_space(6.0);
                    let mut fs = custom.get("font_size").and_then(|v| v.as_f64()).unwrap_or(16.0) as f32;
                    if arctic_slider(ui, &mut fs, 10.0, 40.0, "Font Size") {
                        Self::custom_set_val(custom, "font_size", serde_json::json!(fs));
                        changed = true;
                    }
                }
                if *kind == GadgetKind::Football {
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);
                    section_label(ui, "Football Settings");
                    ui.add_space(4.0);
                    let fget_u = |g: &serde_json::Value, k: &str, d: f64| {
                        g
                            .get(k)
                            .or_else(|| {
                                g.as_object().and_then(|o| {
                                    o.iter()
                                        .find(|(ok, _)| ok.eq_ignore_ascii_case(k))
                                        .map(|(_, v)| v)
                                })
                            })
                            .and_then(|v| v.as_f64())
                            .unwrap_or(d)
                    };
                    let fget_b = |g: &serde_json::Value, k: &str, d: bool| {
                        g
                            .get(k)
                            .or_else(|| {
                                g.as_object().and_then(|o| {
                                    o.iter()
                                        .find(|(ok, _)| ok.eq_ignore_ascii_case(k))
                                        .map(|(_, v)| v)
                                })
                            })
                            .and_then(|v| v.as_bool())
                            .unwrap_or(d)
                    };
                    let fget_s = |g: &serde_json::Value, k: &str, d: &str| -> String {
                        g
                            .get(k)
                            .or_else(|| {
                                g.as_object().and_then(|o| {
                                    o.iter()
                                        .find(|(ok, _)| ok.eq_ignore_ascii_case(k))
                                        .map(|(_, v)| v)
                                })
                            })
                            .and_then(|v| v.as_str())
                            .unwrap_or(d)
                            .to_string()
                    };
                    let mut refresh_m = fget_u(custom, "RefreshMinutes", 10.0) as u32;
                    ui.horizontal_wrapped(|ui| {
                        field_label(ui, "Refresh");
                        egui::ComboBox::from_id_salt("fb_refresh_min")
                            .width(110.0)
                            .selected_text(format!("{} min", refresh_m))
                            .show_ui(ui, |ui| {
                                for m in [1u32, 2, 3, 5, 10, 15] {
                                    if ui.selectable_label(refresh_m == m, format!("{} min", m)).clicked() {
                                        refresh_m = m;
                                    }
                                }
                            });
                    });
                    if refresh_m != fget_u(custom, "RefreshMinutes", 10.0) as u32 {
                        Self::custom_set_val(custom, "RefreshMinutes", serde_json::json!(refresh_m));
                        changed = true;
                    }
                    let mut max_m = fget_u(custom, "MaxMatches", 8.0) as usize;
                    ui.horizontal_wrapped(|ui| {
                        field_label(ui, "Max Matches");
                        egui::ComboBox::from_id_salt("fb_max_matches")
                            .width(110.0)
                            .selected_text(format!("{}", max_m))
                            .show_ui(ui, |ui| {
                                for m in [4usize, 6, 8, 12, 16, 24, 32, 50] {
                                    if ui.selectable_label(max_m == m, format!("{}", m)).clicked() {
                                        max_m = m;
                                    }
                                }
                            });
                    });
                    if max_m != fget_u(custom, "MaxMatches", 8.0) as usize {
                        Self::custom_set_val(custom, "MaxMatches", serde_json::json!(max_m));
                        changed = true;
                    }
                    let mut show_crests = fget_b(custom, "ShowCrests", true);
                    if arctic_switch(ui, &mut show_crests, "Show Crests") {
                        Self::custom_set_val(custom, "ShowCrests", serde_json::json!(show_crests));
                        changed = true;
                    }
                    let mut logo_sz = fget_u(custom, "LogoSize", 0.0) as f32;
                    if arctic_slider(ui, &mut logo_sz, 0.0, 64.0, "Logo size (0 = auto)") {
                        Self::custom_set_val(custom, "LogoSize", serde_json::json!(logo_sz));
                        changed = true;
                    }
                    let mut fin_h = fget_u(custom, "FinishedHours", 24.0) as i64;
                    ui.horizontal_wrapped(|ui| {
                        field_label(ui, "Finished (hours)");
                        egui::ComboBox::from_id_salt("fb_finished_hours")
                            .width(110.0)
                            .selected_text(match fin_h {
                                0 => "Off".to_string(),
                                72 => "3 days".to_string(),
                                168 => "7 days".to_string(),
                                336 => "14 days".to_string(),
                                v => format!("{} h", v),
                            })
                            .show_ui(ui, |ui| {
                                for (h, label) in [
                                    (0i64, "Off"),
                                    (1, "1 h"),
                                    (2, "2 h"),
                                    (6, "6 h"),
                                    (12, "12 h"),
                                    (24, "24 h"),
                                    (48, "48 h"),
                                    (72, "3 days"),
                                    (168, "7 days"),
                                    (336, "14 days"),
                                ] {
                                    if ui.selectable_label(fin_h == h, label).clicked() {
                                        fin_h = h;
                                    }
                                }
                            });
                    });
                    if fin_h != fget_u(custom, "FinishedHours", 24.0) as i64 {
                        Self::custom_set_val(custom, "FinishedHours", serde_json::json!(fin_h));
                        changed = true;
                    }
                    let mut fin_pos = fget_s(custom, "FinishedPosition", "top").to_lowercase();
                    ui.horizontal_wrapped(|ui| {
                        field_label(ui, "Finished Position");
                        egui::ComboBox::from_id_salt("fb_finished_pos")
                            .width(110.0)
                            .selected_text(if fin_pos == "top" { "Top" } else { "Bottom" })
                            .show_ui(ui, |ui| {
                                if ui.selectable_label(fin_pos == "top", crate::i18n::tr("Top")).clicked() {
                                    fin_pos = "top".to_string();
                                }
                                if ui.selectable_label(fin_pos == "bottom", crate::i18n::tr("Bottom")).clicked() {
                                    fin_pos = "bottom".to_string();
                                }
                            });
                    });
                    if fin_pos != fget_s(custom, "FinishedPosition", "top").to_lowercase() {
                        Self::custom_set_val(custom, "FinishedPosition", serde_json::json!(fin_pos));
                        changed = true;
                    }
                    field_label(ui, "Finished Text Color");
                    let mut fin_col = fget_s(custom, "FinishedTextColor", "#808080");
                    if hex_field(ui, "", &mut fin_col) {
                        Self::custom_set_val(custom, "FinishedTextColor", serde_json::json!(fin_col));
                        changed = true;
                    }
                    let mut show_fin_hdr = fget_b(custom, "ShowFinishedHeader", true);
                    if arctic_switch(ui, &mut show_fin_hdr, "Finished Header") {
                        Self::custom_set_val(custom, "ShowFinishedHeader", serde_json::json!(show_fin_hdr));
                        changed = true;
                    }
                    let mut show_fin_dates = fget_b(custom, "ShowFinishedDates", true);
                    if arctic_switch(ui, &mut show_fin_dates, "Finished Dates") {
                        Self::custom_set_val(custom, "ShowFinishedDates", serde_json::json!(show_fin_dates));
                        changed = true;
                    }
                    let mut card_theme = fget_s(custom, "CardTheme", "classic").to_lowercase();
                    ui.horizontal_wrapped(|ui| {
                        field_label(ui, "Theme");
                        egui::ComboBox::from_id_salt("fb_card_theme")
                            .width(110.0)
                            .selected_text(if card_theme == "dark" { "Dark" } else { "Classic" })
                            .show_ui(ui, |ui| {
                                if ui.selectable_label(card_theme == "classic", crate::i18n::tr("Classic")).clicked() {
                                    card_theme = "classic".to_string();
                                }
                                if ui.selectable_label(card_theme == "dark", crate::i18n::tr("Dark")).clicked() {
                                    card_theme = "dark".to_string();
                                }
                            });
                    });
                    if card_theme != fget_s(custom, "CardTheme", "classic").to_lowercase() {
                        Self::custom_set_val(custom, "CardTheme", serde_json::json!(card_theme));
                        changed = true;
                    }
                    let mut date_fmt = fget_s(custom, "DateFormat", "daynumeric").to_lowercase();
                    ui.horizontal_wrapped(|ui| {
                        field_label(ui, "Date Format");
                        let fmt_lbl = match date_fmt.as_str() {
                            "numeric" => "Numeric",
                            "daynumeric" => "Day + Numeric",
                            _ => "Text",
                        };
                        egui::ComboBox::from_id_salt("fb_date_fmt")
                            .width(110.0)
                            .selected_text(fmt_lbl)
                            .show_ui(ui, |ui| {
                                for (v, l) in [("text", "Text"), ("numeric", "Numeric"), ("daynumeric", "Day + Numeric")] {
                                    if ui.selectable_label(date_fmt == v, l).clicked() {
                                        date_fmt = v.to_string();
                                    }
                                }
                            });
                    });
                    if date_fmt != fget_s(custom, "DateFormat", "daynumeric").to_lowercase() {
                        Self::custom_set_val(custom, "DateFormat", serde_json::json!(date_fmt));
                        changed = true;
                    }
                    let mut scale = fget_u(custom, "CardScale", 1.0) as f32;
                    if arctic_slider(ui, &mut scale, 0.7, 1.3, "Card Size") {
                        Self::custom_set_val(custom, "CardScale", serde_json::json!(scale));
                        changed = true;
                    }
                    // ----- Customisation complète : noms d'équipes, couleurs et tailles des textes -----
                    ui.add_space(4.0);
                    section_label(ui, "Text & Team Names");
                    let mut team_fmt = fget_s(custom, "TeamNameFormat", "full").to_lowercase();
                    ui.horizontal_wrapped(|ui| {
                        field_label(ui, "Team names");
                        egui::ComboBox::from_id_salt("fb_team_fmt")
                            .width(140.0)
                            .selected_text(match team_fmt.as_str() {
                                "abbr" => "3-letter code",
                                "compact" => "First word",
                                _ => "Full name",
                            })
                            .show_ui(ui, |ui| {
                                for (v, l) in [
                                    ("full", "Full name"),
                                    ("compact", "First word"),
                                    ("abbr", "3-letter code"),
                                ] {
                                    if ui.selectable_label(team_fmt == v, l).clicked() {
                                        team_fmt = v.to_string();
                                    }
                                }
                            });
                    });
                    if team_fmt != fget_s(custom, "TeamNameFormat", "full").to_lowercase() {
                        Self::custom_set_val(custom, "TeamNameFormat", serde_json::json!(team_fmt));
                        changed = true;
                    }
                    field_label(ui, "Text colors (empty = theme default)");
                    for (key, label) in [
                        ("TodayColor", "Today label color"),
                        ("TeamColor", "Team name color"),
                        ("ScoreColor", "Score / time color"),
                        ("DateColor", "Date color"),
                        ("LeagueColor", "League color"),
                        ("FinishedTextColor", "Finished (past) text color"),
                        ("LiveColor", "Live text color"),
                    ] {
                        let mut col = fget_s(custom, key, "");
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(label).size(10.0).color(MUTED));
                            if hex_field(ui, "", &mut col) {
                                Self::custom_set_val(custom, key, serde_json::json!(col));
                                changed = true;
                            }
                            if !col.is_empty() && ui.small_button(crate::i18n::tr("Reset")).clicked() {
                                Self::custom_set_val(custom, key, serde_json::json!(""));
                                changed = true;
                            }
                        });
                    }
                    field_label(ui, "Text sizes (0 = auto)");
                    for (key, label, max) in [
                        ("TodayFontSize", "Today label size", 28.0f32),
                        ("TeamFontSize", "Team name size", 26.0),
                        ("ScoreFontSize", "Score / time size", 28.0),
                        ("DateFontSize", "Date size", 24.0),
                        ("LeagueFontSize", "League size", 22.0),
                    ] {
                        let mut v = fget_u(custom, key, 0.0) as f32;
                        if arctic_slider(ui, &mut v, 0.0, max, label) {
                            Self::custom_set_val(custom, key, serde_json::json!(v));
                            changed = true;
                        }
                    }
                    ui.add_space(4.0);
                    section_label(ui, "Spacing / Gaps (px)");
                    for (key, label, def, max) in [
                        ("RowGap", "Row gap (classic)", 8.0f64, 40.0f32),
                        ("CardGap", "Card gap (dark)", 6.0, 40.0),
                        ("LineGap", "Line gap (date to teams)", 0.0, 40.0),
                        ("VsGap", "VS / score gap", 0.0, 40.0),
                        ("TeamGap", "Crest to team name gap", 4.0, 24.0),
                        ("DateGap", "Gap after date band", 4.0, 30.0),
                    ] {
                        let mut v = fget_u(custom, key, def) as f32;
                        if arctic_slider(ui, &mut v, -max, max, label) {
                            Self::custom_set_val(custom, key, serde_json::json!(v));
                            changed = true;
                        }
                    }
                    let mut click_act = fget_s(custom, "MatchClickAction", "details").to_lowercase();
                    ui.horizontal_wrapped(|ui| {
                        field_label(ui, "Match Click");
                        egui::ComboBox::from_id_salt("fb_click_act")
                            .width(110.0)
                            .selected_text(if click_act == "google" { "Google" } else { "Details" })
                            .show_ui(ui, |ui| {
                                if ui.selectable_label(click_act == "details", crate::i18n::tr("Details")).clicked() {
                                    click_act = "details".to_string();
                                }
                                if ui.selectable_label(click_act == "google", crate::i18n::tr("Google")).clicked() {
                                    click_act = "google".to_string();
                                }
                            });
                    });
                    if click_act != fget_s(custom, "MatchClickAction", "details").to_lowercase() {
                        Self::custom_set_val(custom, "MatchClickAction", serde_json::json!(click_act));
                        changed = true;
                    }
                    let mut live_dc = fget_b(custom, "ShowLiveOnDiscord", true);
                    if arctic_switch(ui, &mut live_dc, "Show Live on Discord") {
                        Self::custom_set_val(custom, "ShowLiveOnDiscord", serde_json::json!(live_dc));
                        changed = true;
                    }
                    ui.add_space(4.0);
                    field_label(ui, "Favorite teams (click a star in the widget to follow)");
                    let favs = football_favorites.to_vec();
                    if favs.is_empty() {
                        ui.label(egui::RichText::new(crate::i18n::tr("None")).size(11.0).color(SMALL));
                    } else {
                        for f in favs {
                            ui.label(egui::RichText::new(f).size(11.0).color(GUI_TEXT));
                        }
                    }
                }
                if *kind == GadgetKind::PostIt {
                    field_label(ui, "Background Color");
                    let cur_bg = custom.get("bg_color").and_then(|v| v.as_str()).unwrap_or("#FFE39C").to_uppercase();
                    egui::ComboBox::from_id_salt("w_postit_bg")
                        .width(ui.available_width())
                        .selected_text(if cur_bg == "#FFE39C" || cur_bg == "#FFE39C" { "Yellow Notes" } else if cur_bg == "#FFCCD5" { "Pink Notes" } else if cur_bg == "#D4ECD5" { "Green Notes" } else if cur_bg == "#CFE8FC" { "Blue Notes" } else if cur_bg == "#ECD4FC" { "Purple Notes" } else { "Custom" })
                        .show_ui(ui, |ui| {
                            for (hex, label) in [
                                ("#FFE39C", "Yellow Notes"),
                                ("#FFCCD5", "Pink Notes"),
                                ("#D4ECD5", "Green Notes"),
                                ("#CFE8FC", "Blue Notes"),
                                ("#ECD4FC", "Purple Notes"),
                                ("#FF2B2B2B", "Dark Notes"),
                                ("#FF1E3A5F", "Dark Blue Notes"),
                                ("#FF3A1E5F", "Dark Purple Notes"),
                                ("#FF1E4A3A", "Dark Green Notes"),
                            ] {
                                if ui.selectable_label(cur_bg == hex, label).clicked() {
                                    Self::custom_set_val(custom, "bg_color", serde_json::json!(hex));
                                    changed = true;
                                }
                            }
                        });
                    field_label(ui, "Text Color");
                    let cur_fg = custom.get("text_color").and_then(|v| v.as_str()).unwrap_or("#000000").to_uppercase();
                    egui::ComboBox::from_id_salt("w_postit_fg")
                        .width(ui.available_width())
                        .selected_text(if cur_fg == "#000000" { "Black Text" } else if cur_fg == "#EF4444" { "Red Text" } else if cur_fg == "#3B82F6" { "Blue Text" } else if cur_fg == "#10B981" { "Green Text" } else if cur_fg == "#FFFFFF" { "White Text" } else { "Custom" })
                        .show_ui(ui, |ui| {
                            for (hex, label) in [
                                ("#000000", "Black Text"),
                                ("#EF4444", "Red Text"),
                                ("#3B82F6", "Blue Text"),
                                ("#10B981", "Green Text"),
                                ("#FFFFFF", "White Text"),
                            ] {
                                if ui.selectable_label(cur_fg == hex, label).clicked() {
                                    Self::custom_set_val(custom, "text_color", serde_json::json!(hex));
                                    changed = true;
                                }
                            }
                        });
                }
                if *kind == GadgetKind::Radio {
                    ui.add_space(8.0);
                    let mut vol = settings.radio_volume;
                    if arctic_slider(ui, &mut vol, 0.0, 1.0, "Volume") {
                        settings.radio_volume = vol.clamp(0.0, 1.0);
                        changed = true;
                    }
                    ui.add_space(6.0);
                    changed |= arctic_switch(ui, &mut settings.radio_show_in_nowplaying, "Show in Now Playing");
                    changed |= arctic_switch(ui, &mut settings.radio_show_on_discord, "Show on Discord");
                    field_label(ui, "Accent color");
                    let cur_ra = settings.radio_accent_color.clone();
                    egui::ComboBox::from_id_salt("w_radio_accent")
                        .width(ui.available_width())
                        .selected_text(RADIO_COLORS.iter().find(|(_, h)| cur_ra.eq_ignore_ascii_case(h)).map(|(l, _)| *l).unwrap_or("Ice Blue"))
                        .show_ui(ui, |ui| {
                            for (label, hex) in RADIO_COLORS.iter() {
                                if ui.selectable_label(cur_ra.eq_ignore_ascii_case(hex), *label).clicked() {
                                    settings.radio_accent_color = hex.to_string();
                                    changed = true;
                                }
                            }
                        });
                    let mut cop = custom
                        .get("card_opacity")
                        .or_else(|| custom.get("CardOpacity"))
                        .and_then(|v| v.as_f64())
                        .unwrap_or(1.0) as f32;
                    if arctic_slider(ui, &mut cop, 0.15, 1.0, "Card opacity") {
                        Self::custom_set_val(custom, "card_opacity", serde_json::json!(cop));
                        changed = true;
                    }
                    field_label(ui, "Artwork");
                    let cur_art = settings.radio_artwork_source.to_lowercase();
                    egui::ComboBox::from_id_salt("w_radio_art")
                        .width(ui.available_width())
                        .selected_text(if cur_art == "itunes" { "iTunes cover" } else { "Station logo" })
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(cur_art == "favicon", crate::i18n::tr("Station logo")).clicked() {
                                settings.radio_artwork_source = "favicon".to_string();
                                changed = true;
                            }
                            if ui.selectable_label(cur_art == "itunes", crate::i18n::tr("iTunes cover")).clicked() {
                                settings.radio_artwork_source = "itunes".to_string();
                                changed = true;
                            }
                        });
                }        changed
    }
    fn draw_island_widget_customization(&mut self, ui: &mut Ui, key: &str) {
        const SMALL: Color32 = Color32::from_rgb(0x52, 0x64, 0x75);
        ui.label(egui::RichText::new(crate::i18n::tr("Widget Customization")).size(16.0).strong().color(ACCENT));
        ui.add_space(10.0);
        if !key.starts_with("ContainerPortal:") && key != "Portal" {
            let Some(kind) = island_key_kind(key) else {
                ui.label(
                    egui::RichText::new(crate::i18n::tr_fmt("No settings available for \"{}\".", &[key.to_string()]))
                        .size(11.0)
                        .color(SMALL),
                );
                return;
            };
            let favs = self.football.favorites.clone();
            let mut changed = false;
            if let Some(gi) = self.config.gadgets.iter().position(|g| g.kind == kind) {
                changed |= Self::draw_widget_kind_settings(
                    ui,
                    &kind,
                    &mut self.config.gadgets[gi].custom,
                    None,
                    &mut self.config.settings,
                    &favs,
                );
            } else {
                let key_l = island_custom_key(key);
                let mut entry = self
                    .config
                    .settings
                    .island_widget_custom
                    .get(&key_l)
                    .cloned()
                    .unwrap_or_else(|| serde_json::json!({}));
                if !entry.is_object() {
                    entry = serde_json::json!({});
                }
                changed |= Self::draw_widget_kind_settings(
                    ui,
                    &kind,
                    &mut entry,
                    None,
                    &mut self.config.settings,
                    &favs,
                );
                self.config
                    .settings
                    .island_widget_custom
                    .insert(key_l, entry);
            }
            if changed {
                self.mark_dirty();
            }
            return;
        }
        let cid = if let Some(id) = key.strip_prefix("ContainerPortal:") {
            id.to_string()
        } else {
            self.config
                .containers
                .iter()
                .find(|c| c.is_visible)
                .map(|c| c.id.clone())
                .unwrap_or_default()
        };
        if cid.is_empty() {
            ui.label(egui::RichText::new(crate::i18n::tr("No container available.")).size(11.0).color(SMALL));
            return;
        }
        let cname = self
            .config
            .containers
            .iter()
            .find(|c| c.id.eq_ignore_ascii_case(&cid))
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Container".to_string());
        ui.label(egui::RichText::new(crate::i18n::tr_fmt("Container: {}", &[cname.clone()])).size(10.0).color(SMALL));
        section_label(ui, "Portal settings");
        ui.add_space(6.0);
        let mut changed = false;
        {
            let s = self
                .config
                .settings
                .island_portals
                .entry(cid.to_lowercase())
                .or_default();
            field_label(ui, "Display");
            egui::ComboBox::from_id_salt("island_portal_style")
                .width(ui.available_width())
                .selected_text(s.style.clone())
                .show_ui(ui, |ui| {
                    for style in ["Grid", "Compact", "List", "Details"] {
                        changed |= ui
                            .selectable_value(&mut s.style, style.to_string(), style)
                            .changed();
                    }
                });
            ui.add_space(6.0);
            changed |= arctic_switch(ui, &mut s.show_labels, "Show labels");
            ui.add_space(4.0);
            changed |= arctic_slider(ui, &mut s.icon_size, 24.0, 64.0, "Icon size");
            ui.horizontal_wrapped(|ui| {
                field_label(ui, "Columns");
                let cur_cols = if s.columns == 0 {
                    "Auto".to_string()
                } else {
                    s.columns.to_string()
                };
                egui::ComboBox::from_id_salt("island_portal_cols")
                    .width(90.0)
                    .selected_text(cur_cols)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(s.columns == 0, crate::i18n::tr("Auto")).clicked() {
                            s.columns = 0;
                            changed = true;
                        }
                        for c in [2u32, 3, 4, 5, 6] {
                            if ui.selectable_label(s.columns == c, c.to_string()).clicked() {
                                s.columns = c;
                                changed = true;
                            }
                        }
                    });
            });
            changed |= arctic_slider(ui, &mut s.gap, 4.0, 16.0, "Spacing");
            let mut op = s.bg_opacity * 100.0;
            if arctic_slider(ui, &mut op, 0.0, 100.0, "Background opacity") {
                s.bg_opacity = op / 100.0;
                changed = true;
            }
        }
        if changed {
            self.mark_dirty();
        }
    }

    fn draw_customization(&mut self, ui: &mut Ui) {
        if let Some(key) = self.island_selected_widget.clone() {
            self.draw_island_widget_customization(ui, &key);
            return;
        }
        if let Some(i) = self.selected_container {
            if i >= self.config.containers.len() {
                self.selected_container = None;
                return;
            }
            ui.label(
                egui::RichText::new(crate::i18n::tr("Style & Theme Customization"))
                    .font(semibold(16.0))
                    .color(ACCENT),
            );
            ui.add_space(8.0);
            let mut changed = false;
            {
                let c = &mut self.config.containers[i];
                field_label(ui, "Select Container");
                let r = ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(240.0));
                changed |= r.changed();
                changed |= crate::app::textedit::context_menu(ui, &r, &mut c.name, false);
                changed |= hex_field(ui, "Header", &mut c.header_color);
                changed |= hex_field(ui, "Body", &mut c.body_color);
                changed |= hex_field(ui, "Title", &mut c.title_color);
                changed |= hex_field(ui, "Labels", &mut c.labels_color);
                if c.border_color.is_empty() {
                    c.border_color = "#25FFFFFF".to_string();
                }
                changed |= hex_field(ui, "Border", &mut c.border_color);
                match &mut c.gradient_end_color {
                    Some(s) => {
                        changed |= hex_field(ui, "Gradient end", s);
                        if ui.button(crate::i18n::tr("Disable gradient")).clicked() {
                            c.gradient_end_color = None;
                            changed = true;
                        }
                    }
                    None => {
                        if ui.button(crate::i18n::tr("Enable gradient")).clicked() {
                            c.gradient_end_color = Some("#FF2A6B8A".to_string());
                            changed = true;
                        }
                    }
                }
                changed |= arctic_slider(ui, &mut c.opacity, 0.0, 100.0, "Opacity");
                changed |= arctic_slider(ui, &mut c.body_opacity, 0.0, 100.0, "Body Opacity");
                changed |= arctic_slider(ui, &mut c.idle_opacity, 0.0, 100.0, "Opacity Inactive");
                changed |= arctic_slider(ui, &mut c.active_opacity, 0.0, 100.0, "Opacity Active");
                changed |= arctic_slider(ui, &mut c.corner_radius, 0.0, 32.0, "Corner radius");
                changed |= arctic_slider(ui, &mut c.shortcut_icon_size, 20.0, 72.0, "Icon size");
                changed |= arctic_slider(ui, &mut c.title_font_size, 0.0, 20.0, "Title Font Size");
                changed |= arctic_switch(ui, &mut c.show_title, "Show Title");
                changed |= arctic_switch(ui, &mut c.rounded_corners, "Rounded Corners");
                changed |= arctic_switch(ui, &mut c.show_border, "Show Border");
                changed |= arctic_switch(ui, &mut c.show_counter, "Show item counter");
                changed |= shortcut_lines_combo(ui, "palisades_shortcut_lines", c);
                changed |= arctic_switch(ui, &mut c.show_shortcut_arrow, "Show shortcut arrow");
                changed |= arctic_switch(ui, &mut c.show_resize_handle, "Show resize handle");
                changed |= arctic_switch(ui, &mut c.title_hover_effect, "Highlight on hover");
                changed |= arctic_switch(ui, &mut c.is_locked, "Lock position");
                changed |= arctic_switch(ui, &mut c.auto_hide, "Auto-hide when inactive");
                changed |= arctic_switch(ui, &mut c.is_curtain_mode, "Curtain Mode");
                changed |= arctic_switch(ui, &mut c.is_curtain_pinned, "Curtain pinned");
                changed |= arctic_switch(ui, &mut c.is_android_folder, "Android Folder");
                egui::ComboBox::from_label("Curtain direction")
                    .selected_text(c.curtain_direction.clone())
                    .show_ui(ui, |ui| {
                        for d in ["LeftToRight", "RightToLeft", "TopToBottom", "BottomToTop"] {
                            changed |= ui.selectable_value(&mut c.curtain_direction, d.to_string(), d).changed();
                        }
                    });
                if c.curtain_header_mode.is_empty() {
                    c.curtain_header_mode = "Vertical".to_string();
                }
                egui::ComboBox::from_label("Curtain title")
                    .selected_text(c.curtain_header_mode.clone())
                    .show_ui(ui, |ui| {
                        for m in ["Vertical", "Stacked", "Hidden"] {
                            changed |= ui.selectable_value(&mut c.curtain_header_mode, m.to_string(), m).changed();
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
                let r = ui.add(egui::TextEdit::singleline(&mut c.filter_pattern).desired_width(240.0).hint_text(crate::i18n::tr("Filter pattern")));
                changed |= r.changed();
                changed |= crate::app::textedit::context_menu(ui, &r, &mut c.filter_pattern, false);
                let r = ui.add(egui::TextEdit::singleline(&mut c.folder_portal_path).desired_width(240.0).hint_text(crate::i18n::tr("Folder portal path")));
                changed |= r.changed();
                changed |= crate::app::textedit::context_menu(ui, &r, &mut c.folder_portal_path, false);
                let r = ui.add(egui::TextEdit::singleline(&mut c.title_font_family).desired_width(240.0).hint_text(crate::i18n::tr("Title font family")));
                changed |= r.changed();
                changed |= crate::app::textedit::context_menu(ui, &r, &mut c.title_font_family, false);
            }
            ui.separator();
            ui.label(crate::i18n::tr("Private Box"));
            if self.config.containers[i].password_hash.is_empty() {
                ui.add(egui::TextEdit::singleline(&mut self.lock_new_pw).password(true).desired_width(200.0).hint_text(crate::i18n::tr("New Password")));
                ui.add(egui::TextEdit::singleline(&mut self.lock_confirm_pw).password(true).desired_width(200.0).hint_text(crate::i18n::tr("Confirm Password")));
                if ui.button(crate::i18n::tr("Set Password")).clicked() {
                    if !self.lock_new_pw.is_empty() && self.lock_new_pw == self.lock_confirm_pw {
                        let c = &mut self.config.containers[i];
                        c.password_hash = crypto::hash_password(&self.lock_new_pw);
                        c.is_password_locked = true;
                        let json = serde_json::to_string(&c.shortcuts).unwrap_or_default();
                        let pw = self.lock_new_pw.clone();
                        c.encrypted_shortcuts = Some(crypto::encrypt_string(&json, &pw));
                        c.locked_path_hashes = c.current_path_hashes();
                        c.shortcuts.clear();
                        self.lock_new_pw.clear();
                        self.lock_confirm_pw.clear();
                        self.unlocked.remove(&c.id.clone());
                        self.unlocked_pw.remove(&c.id.clone());
                        self.unlocked_at.remove(&c.id.clone());
                        self.mark_dirty();
                    }
                }
            } else {
                ui.label(crate::i18n::tr("Password active (shortcuts are encrypted)."));
                ui.horizontal_wrapped(|ui| {
                    if ui.button(crate::i18n::tr("Lock now")).clicked() {
                        self.relock_container(i);
                    }
                    if ui.button(crate::i18n::tr("Delete password")).clicked() {
                        let c = &mut self.config.containers[i];
                        c.password_hash.clear();
                        c.is_password_locked = false;
                        c.encrypted_shortcuts = None;
                        c.locked_path_hashes.clear();
                        let cid = c.id.clone();
                        self.unlocked.insert(cid.clone());
                        self.unlocked_pw.remove(&cid);
                        self.unlocked_at.remove(&cid);
                        self.mark_dirty();
                    }
                });
                self.config.settings.private_box_auto_lock_seconds = self
                    .config
                    .settings
                    .private_box_auto_lock_seconds
                    .clamp(0, 3600);
                changed |= ui
                    .add(
                        egui::Slider::new(
                            &mut self.config.settings.private_box_auto_lock_seconds,
                            0..=3600,
                        )
                        .text("Auto-lock after (seconds, 0 = off)"),
                    )
                    .changed();
                changed |= arctic_switch(
                    ui,
                    &mut self.config.settings.private_box_auto_unlock,
                    "Unlock automatically when password is correct",
                );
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
            // Bornes de position/taille adaptées au bureau virtuel courant
            // (l'ancien 2560x1440 fixe bloquait les positions sur 4K/portrait).
            let (desk_w, desk_h) = (self.desk_size.0.max(640.0), self.desk_size.1.max(480.0));
            const SMALL: Color32 = Color32::from_rgb(0x52, 0x64, 0x75);
            ui.label(egui::RichText::new(crate::i18n::tr("Widget Customization")).size(16.0).strong().color(ACCENT));
            ui.add_space(10.0);
            let mut changed = false;
            {
                let g = &mut self.config.gadgets[gi];
                section_label(ui, "Basic Settings");
                ui.add_space(6.0);
                field_label(ui, "Widget Title");
                ui.scope(|ui| {
                    ui.visuals_mut().extreme_bg_color = Color32::from_rgb(0x1F, 0x27, 0x31);
                    ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x2D, 0x3A, 0x4B));
                    ui.visuals_mut().widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::WHITE);
                    ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
                    ui.visuals_mut().widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
                    let r = ui.add(egui::TextEdit::singleline(&mut g.title).desired_width(f32::INFINITY));
                    changed |= r.changed();
                    changed |= crate::app::textedit::context_menu(ui, &r, &mut g.title, false);
                });
                ui.add_space(8.0);
                let mut hide = g.custom.get("hide_header").and_then(|v| v.as_bool()).unwrap_or(false);
                if arctic_switch(ui, &mut hide, "Hide Header Bar") {
                    custom_set(g, "hide_header", serde_json::json!(hide));
                    changed = true;
                }
                ui.add_space(8.0);
                if arctic_switch(ui, &mut g.locked, "Lock widget (no drag)") {
                    changed = true;
                }
                {
                    let favs = self.football.favorites.clone();
                    let kind = g.kind;
                    changed |= Self::draw_widget_kind_settings(
                        ui,
                        &kind,
                        &mut g.custom,
                        Some(&mut g.opacity),
                        &mut self.config.settings,
                        &favs,
                    );
                }
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);
                section_label(ui, "Style & Theme Customization");
                ui.add_space(6.0);
                field_label(ui, "Background Color");
                let mut bg = custom_str(g, "bg_color");
                if hex_field(ui, "", &mut bg) {
                    custom_set(g, "bg_color", serde_json::json!(bg));
                    // Now Playing : une couleur de fond choisie avec une opacité
                    // à 0 ne s'affichait jamais ; on remet l'opacité à 100 %.
                    if g.kind == GadgetKind::NowPlaying && g.opacity <= 0.0 {
                        g.opacity = 100.0;
                    }
                    changed = true;
                }
                let mut op = g.opacity;
                if arctic_slider(ui, &mut op, 0.0, 100.0, "Bg Opacity") {
                    g.opacity = op;
                    changed = true;
                }
                field_label(ui, "Border Color");
                let mut bc = custom_str(g, "border_color");
                if hex_field(ui, "", &mut bc) {
                    custom_set(g, "border_color", serde_json::json!(bc));
                    changed = true;
                }
                let mut bw = g.custom.get("border_width").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                if arctic_slider(ui, &mut bw, 0.0, 4.0, "Border Width") {
                    custom_set(g, "border_width", serde_json::json!(bw));
                    changed = true;
                }
                let mut rad = g.custom.get("radius").and_then(|v| v.as_f64()).unwrap_or(10.0) as f32;
                if arctic_slider(ui, &mut rad, 0.0, 32.0, "Corner Radius") {
                    custom_set(g, "radius", serde_json::json!(rad));
                    changed = true;
                }
                field_label(ui, "Title Text Color");
                let mut tc = custom_str(g, "title_color");
                if hex_field(ui, "", &mut tc) {
                    custom_set(g, "title_color", serde_json::json!(tc));
                    changed = true;
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);
                section_label(ui, "Advanced Settings");
                ui.add_space(6.0);
                changed |= arctic_slider(ui, &mut g.width, 140.0, desk_w, "Width");
                changed |= arctic_slider(ui, &mut g.height, 60.0, desk_h, "Height");
                changed |= arctic_slider(ui, &mut g.x, 0.0, desk_w, "Position X");
                changed |= arctic_slider(ui, &mut g.y, 0.0, desk_h, "Position Y");
                // Marges et paddings du widget (spacing autour / dans le cadre).
                field_label(ui, "Widget Margins (Spacing around wrapper)");
                for (key, label) in [
                    ("margin_left", "Margin Left"),
                    ("margin_top", "Margin Top"),
                    ("margin_right", "Margin Right"),
                    ("margin_bottom", "Margin Bottom"),
                ] {
                    let mut v = g.custom.get(key).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32;
                    if arctic_slider(ui, &mut v, 0.0, 40.0, label) {
                        custom_set(g, key, serde_json::json!(v));
                        changed = true;
                    }
                }
                field_label(ui, "Widget Paddings (Spacing inside content)");
                for (key, label) in [
                    ("padding_left", "Padding Left"),
                    ("padding_top", "Padding Top"),
                    ("padding_right", "Padding Right"),
                    ("padding_bottom", "Padding Bottom"),
                ] {
                    let mut v = g.custom.get(key).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32;
                    if arctic_slider(ui, &mut v, 0.0, 40.0, label) {
                        custom_set(g, key, serde_json::json!(v));
                        changed = true;
                    }
                }
            }
            if changed {
                self.mark_dirty();
            }
            return;
        }
        ui.label(crate::i18n::tr("Select a container or a widget."));
    }

    /// Widget portail de conteneur dans l'Island : styles Grid / Compact / List /
    /// Details, taille d'icônes, colonnes, espacement, libellés, opacité du fond.
    fn draw_island_portal(&mut self, ui: &mut Ui, container_id: &str, fg: Color32, muted: Color32) {
        let cont = self
            .config
            .containers
            .iter()
            .find(|c| c.id.eq_ignore_ascii_case(container_id))
            .or_else(|| {
                if container_id.is_empty() {
                    self.config.containers.iter().find(|c| c.is_visible)
                } else {
                    None
                }
            })
            .cloned();
        let Some(c) = cont else {
            ui.label(egui::RichText::new(crate::i18n::tr("No visible container")).color(muted));
            return;
        };
        let s = self
            .config
            .settings
            .island_portals
            .get(&c.id.to_lowercase())
            .cloned()
            .unwrap_or_default();
        let items: Vec<Item> = c.filtered_items().into_iter().cloned().collect();
        let rect = ui.max_rect();
        let p = ui.painter().clone();
        if s.bg_opacity > 0.001 {
            p.rect_filled(
                rect,
                CornerRadius::same(8),
                Color32::from_rgba_unmultiplied(0, 0, 0, (s.bg_opacity.clamp(0.0, 1.0) * 255.0) as u8),
            );
        }
        if items.is_empty() {
            ui.label(egui::RichText::new(crate::i18n::tr("No shortcuts")).color(muted));
            return;
        }
        let style = s.style.to_lowercase();
        let compact = style == "compact";
        let vertical = style == "list" || style == "details";
        let details = style == "details";
        let icon = if compact {
            (s.icon_size * 0.7).max(16.0)
        } else {
            s.icon_size.max(16.0)
        };
        let gap = s.gap.max(2.0);
        if vertical {
            let mut y = rect.top() + 2.0;
            for (ii, it) in items.iter().enumerate() {
                if y + icon + 8.0 > rect.bottom() {
                    break;
                }
                let row = Rect::from_min_size(
                    Pos2::new(rect.left() + 2.0, y),
                    Vec2::new((rect.width() - 4.0).max(20.0), icon + 6.0),
                );
                let resp = ui.interact(
                    row,
                    ui.id().with(("island_portal_row", c.id.clone(), ii)),
                    Sense::click(),
                );
                if resp.hovered() {
                    p.rect_filled(row, CornerRadius::same(6), Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let ir = Rect::from_center_size(
                    Pos2::new(row.left() + 4.0 + icon * 0.5, row.center().y),
                    Vec2::new(icon, icon),
                );
                if let Some(t) = self.icons.get(ui.ctx(), &it.icon_source()) {
                    p.image(
                        t.id,
                        ir,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    let initials: String = it.display_name().chars().take(2).collect::<String>().to_uppercase();
                    p.text(ir.center(), Align2::CENTER_CENTER, initials, semibold(11.0), fg);
                }
                if s.show_labels || details {
                    let tx = ir.right() + 8.0;
                    let maxw = (row.right() - tx - 4.0).max(10.0);
                    let name = truncate_to_width(ui, &it.display_name(), FontId::proportional(11.0), maxw);
                    let ty = if details { row.center().y - 5.0 } else { row.center().y };
                    p.text(Pos2::new(tx, ty), Align2::LEFT_CENTER, name, FontId::proportional(11.0), fg);
                    if details {
                        let cat = truncate_to_width(ui, it.category(), FontId::proportional(9.0), maxw);
                        p.text(
                            Pos2::new(tx, row.center().y + 6.0),
                            Align2::LEFT_CENTER,
                            cat,
                            FontId::proportional(9.0),
                            muted,
                        );
                    }
                }
                if resp.clicked() {
                    shell::launch(&it.launch_path());
                }
                y += icon + gap;
            }
        } else {
            let cell_w = if s.columns > 0 {
                ((rect.width() - gap) / s.columns as f32).max(24.0)
            } else {
                (icon + 28.0).max(48.0)
            };
            let label_h = if s.show_labels && !compact { 18.0 } else { 4.0 };
            let cell_h = icon + label_h + 8.0;
            let cols = if s.columns > 0 {
                s.columns as usize
            } else {
                ((rect.width() / (cell_w + gap)).floor() as usize).max(1)
            };
            for (ii, it) in items.iter().enumerate() {
                let col = ii % cols;
                let rowi = ii / cols;
                let x = rect.left() + 2.0 + col as f32 * (cell_w + gap);
                let y = rect.top() + 2.0 + rowi as f32 * (cell_h + gap);
                if y + cell_h > rect.bottom() + 4.0 {
                    break;
                }
                let cell = Rect::from_min_size(Pos2::new(x, y), Vec2::new(cell_w, cell_h));
                let resp = ui.interact(
                    cell,
                    ui.id().with(("island_portal_cell", c.id.clone(), ii)),
                    Sense::click(),
                );
                if resp.hovered() {
                    p.rect_filled(cell, CornerRadius::same(6), Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let ir = Rect::from_center_size(
                    Pos2::new(cell.center().x, cell.top() + 4.0 + icon * 0.5),
                    Vec2::new(icon, icon),
                );
                if let Some(t) = self.icons.get(ui.ctx(), &it.icon_source()) {
                    p.image(
                        t.id,
                        ir,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    let initials: String = it.display_name().chars().take(2).collect::<String>().to_uppercase();
                    p.text(ir.center(), Align2::CENTER_CENTER, initials, semibold(11.0), fg);
                }
                if s.show_labels && !compact {
                    let name = truncate_to_width(ui, &it.display_name(), FontId::proportional(10.0), cell_w - 4.0);
                    p.text(
                        Pos2::new(cell.center().x, ir.bottom() + 4.0),
                        Align2::CENTER_TOP,
                        name,
                        FontId::proportional(10.0),
                        fg,
                    );
                }
                if resp.clicked() {
                    shell::launch(&it.launch_path());
                }
            }
        }
    }

    fn island_widget_glyph(key: &str) -> &'static str {
        if key.starts_with("ContainerPortal:") {
            return "▣";
        }
        match key {
            "Clock" => "◷",
            "System" | "SystemMonitor" | "Sysmon" => "▦",
            "NowPlaying" => "♪",
            "Radio" => "◉",
            "Football" => "⚽",
            "PostIt" => "✎",
            "Portal" => "▣",
            _ => "◈",
        }
    }

    fn island_widget_label(&self, key: &str) -> String {
        if let Some(id) = key.strip_prefix("ContainerPortal:") {
            return self
                .config
                .containers
                .iter()
                .find(|c| c.id.eq_ignore_ascii_case(id))
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "Container".to_string());
        }
        match key {
            "Clock" => "Clock".to_string(),
            "System" | "SystemMonitor" | "Sysmon" => "System Monitor".to_string(),
            "NowPlaying" => "Now Playing".to_string(),
            "Radio" => "Radio".to_string(),
            "Football" => "Football".to_string(),
            "PostIt" => "Post-it Note".to_string(),
            "Portal" => "Container Portal".to_string(),
            _ => "Widget".to_string(),
        }
    }

    /// Widgets disponibles pour l'Island : gadgets intégrés + un portail par
    /// conteneur (comme DynamicIslandViewModel.GetAllGadgetTypes du .NET).
    fn island_available_widgets(&self) -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = vec![
            ("NowPlaying".to_string(), "Now Playing".to_string()),
            ("Clock".to_string(), "Clock".to_string()),
            ("SystemMonitor".to_string(), "System Monitor".to_string()),
            ("Radio".to_string(), "Radio".to_string()),
            ("Football".to_string(), "Football".to_string()),
            ("PostIt".to_string(), "Post-it Note".to_string()),
        ];
        for c in &self.config.containers {
            let key = format!("ContainerPortal:{}", c.id);
            if !v.iter().any(|(k, _)| k.eq_ignore_ascii_case(&key)) {
                v.push((key, c.name.clone()));
            }
        }
        v
    }

    pub(super) fn draw_island(&mut self, ui: &mut Ui) {
        let th = theme::island_by_name(&self.config.settings.island_theme);
        let island_opacity = self.config.settings.island_opacity.clamp(20.0, 100.0) / 100.0;
        let bg = theme::parse_color(th.bg, island_opacity);
        let border = theme::parse_color(th.border, 1.0);
        let fg = theme::parse_color(th.fg, 1.0);
        let muted = theme::parse_color(th.muted, 1.0);
        let accent = theme::parse_color(th.accent, 1.0);
        let anim_t = self.island.anim_t().clamp(0.0, 1.0);
        let expanded = island::layout_is_expanded(anim_t);
        let expand_up = self.config.settings.island_pin_taskbar
            || self.config.settings.island_expand_up;
        let layout_up = expand_up || self.config.settings.island_placement.starts_with("Bottom");
        let fade_ms = self.config.settings.island_fade_ms.max(1) as f32;
        self.island
            .update_fade(self.island.expanded, Instant::now(), fade_ms);
        let fade_t = self.island.fade_t().clamp(0.0, 1.0);
        // Transition entre widgets (fade + slide latéral, sens du scroll) comme
        // le .NET : ms = ExpandDurationMs / 2 borné 120..260, ease-out.
        let switch_ms = ((self.config.settings.island_expand_duration_ms as f32) * 0.5)
            .clamp(120.0, 260.0);
        let switch_t = if crate::core::anim::disabled() {
            self.island_switch_start = None;
            1.0
        } else if let Some(t0) = self.island_switch_start {
            let t = (t0.elapsed().as_secs_f32() * 1000.0 / switch_ms).clamp(0.0, 1.0);
            if t >= 1.0 {
                self.island_switch_start = None;
            }
            t
        } else {
            1.0
        };
        let switch_ease = 1.0 - (1.0 - switch_t).powi(3);
        let switch_dx = self.island_switch_dir * 24.0 * (1.0 - switch_ease);
        if self.island_switch_start.is_some() {
            ui.ctx().request_repaint();
        }
        let widgets: Vec<String> = self.config.settings.island_widgets.clone();
        let n_widgets = widgets.len();
        let idx = if n_widgets > 0 { self.island.current(n_widgets) } else { 0 };
        let active_key = if n_widgets > 0 { widgets[idx].clone() } else { String::new() };
        if self.island_last_widget_idx != Some(idx) {
            if self.island_last_widget_idx.is_some() && expanded {
                let dir = if self
                    .island_last_widget_idx
                    .map(|p| idx >= p)
                    .unwrap_or(true)
                {
                    1.0
                } else {
                    -1.0
                };
                self.island_switch_start = Some(Instant::now());
                self.island_switch_dir = dir;
            }
            self.island_last_widget_idx = Some(idx);
        }
        let widget_labels: Vec<String> = widgets
            .iter()
            .map(|k| self.island_widget_label(k))
            .collect();
        let widget_glyphs: Vec<&'static str> = widgets
            .iter()
            .map(|k| Self::island_widget_glyph(k))
            .collect();
        let active_label = widget_labels.get(idx).cloned().unwrap_or_default();
        let active_glyph = widget_glyphs.get(idx).copied().unwrap_or("◈");
        let np_pinned = widgets.iter().any(|w| w.eq_ignore_ascii_case("NowPlaying"));
        let current_is_np = active_key.eq_ignore_ascii_case("NowPlaying");
        let np_summary = expanded && !current_is_np;
        let (ly, lmo, ld, lh, lmi, _ls, ldow) = clock::now_parts();
        let clock_text = format!("{:02}:{:02}", lh, lmi);
        const DAY_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
        const MONTH_SHORT: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let date_text = format!(
            "{} {} {}",
            DAY_SHORT.get(ldow as usize).copied().unwrap_or(""),
            ld,
            MONTH_SHORT.get(lmo.saturating_sub(1) as usize).copied().unwrap_or("")
        );
        let _ = ly;
        let ctx = ui.ctx().clone();
        let radius_root = self.config.settings.island_corner_radius.clamp(8.0, 32.0) as u8;
        let widget_height = self
            .config
            .settings
            .island_widget_heights
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(&active_key))
            .map(|(_, v)| (*v).clamp(120.0, 700.0))
            .unwrap_or(260.0);
        let media_playing = self.media.playing;
        let media_title = self.media.title.clone();
        let media_artist = self.media.artist.clone();
        let media_pos = self.media.position_s;
        let media_dur = self.media.duration_s;
        // Réglages du widget actif (gadget bureau du même type, sinon stockage
        // par type de l'îlot) : mêmes options que les widgets du bureau.
        let active_custom = self.island_widget_custom(&active_key);
        let mut host_rect_frame: Option<Rect> = None;

        egui::CentralPanel::default()
            .frame(Frame::new().fill(Color32::TRANSPARENT))
            .show(ui, |ui| {
                let full = ui.max_rect();
                // Le viewport a la taille exacte de la racine (44 px replié,
                // hauteur calculée étendu) : la racine occupe tout le viewport.
                let root = full;
                let mut p = ui.painter_at(root);
                p.rect_filled(root, CornerRadius::same(radius_root), bg);
                p.rect_stroke(
                    root,
                    CornerRadius::same(radius_root),
                    Stroke::new(1.0, border),
                    egui::StrokeKind::Inside,
                );                let inner = Rect::from_min_max(
                    Pos2::new(root.left() + 6.0, root.top() + 4.0),
                    Pos2::new(root.right() - 6.0, root.bottom() - 4.0),
                );
                let compact_y = if expanded && layout_up {
                    inner.bottom() - 34.0
                } else {
                    inner.top()
                };
                let compact = Rect::from_min_size(
                    Pos2::new(inner.left(), compact_y),
                    Vec2::new(inner.width(), 34.0),
                );
                let cy = compact.center().y;

                // ---------- CompactRow ----------
                // Indicateur + horloge (colonne 0 auto).
                let dot_c = Pos2::new(inner.left() + 4.0 + 4.0, cy);
                p.circle_filled(
                    dot_c,
                    4.0,
                    if media_playing {
                        accent
                    } else {
                        Color32::from_rgb(0x40, 0x40, 0x40)
                    },
                );
                let clock_x = inner.left() + 4.0 + 8.0 + 6.0;
                let clock_font = semibold(12.0);
                p.text(
                    Pos2::new(clock_x, cy),
                    Align2::LEFT_CENTER,
                    &clock_text,
                    clock_font.clone(),
                    fg,
                );
                let clock_w = p
                    .layout_no_wrap(clock_text.clone(), clock_font, fg)
                    .size()
                    .x;
                // Boutons de droite (seulement si Now Playing est épinglé).
                let mut chev_rect = Rect::NOTHING;
                let mut play_rect = Rect::NOTHING;
                if np_pinned {
                    chev_rect = Rect::from_center_size(
                        Pos2::new(inner.right() - 2.0 - 13.0, cy),
                        Vec2::new(26.0, 26.0),
                    );
                    play_rect = Rect::from_center_size(
                        Pos2::new(chev_rect.left() - 13.0, cy),
                        Vec2::new(26.0, 26.0),
                    );
                }
                // Centre : artiste (Now Playing épinglé) ou nom du widget courant.
                let center_x = clock_x + clock_w + 6.0;
                let center_right_limit = if np_pinned {
                    (play_rect.left() - 4.0 - 130.0 - 4.0 - 17.0).max(center_x + 10.0)
                } else {
                    inner.right() - 4.0
                };
                let center_txt = if np_pinned {
                    if media_artist.is_empty() {
                        media_title.clone()
                    } else {
                        media_artist.clone()
                    }
                } else {
                    active_label.clone()
                };
                let center_font = FontId::proportional(11.0);
                let center_txt = truncate_to_width(ui, &center_txt, center_font.clone(), (center_right_limit - center_x).max(10.0));
                p.text(
                    Pos2::new(center_x, cy),
                    Align2::LEFT_CENTER,
                    center_txt,
                    center_font,
                    muted,
                );
                // Clic sur la pilule (zone texte/fond) : toggle expand/collapse.
                let r_compact = ui.interact(compact, ui.id().with("island_compact"), Sense::click_and_drag());
                let mut toggled_compact = false;
                let mut toggle_play = false;
                let mut toggle_chev = false;
                if np_pinned {
                    let r_play = ui.interact(play_rect, ui.id().with("island_compact_play"), Sense::click());
                    let r_chev = ui.interact(chev_rect, ui.id().with("island_compact_chev"), Sense::click());
                    if r_play.hovered() {
                        p.circle_filled(play_rect.center(), 13.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if r_chev.hovered() {
                        p.circle_filled(chev_rect.center(), 13.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    // Égaliseur animé (3 barres accent 3 px) + titre 130 px.
                    if media_playing {
                        let t = if crate::core::anim::disabled() {
                            0.0
                        } else {
                            ui.input(|i| i.time) as f32
                        };
                        let bars = [5.0 + 4.0 * (t * 5.0).sin().abs(), 8.0 + 4.0 * (t * 4.1 + 1.0).sin().abs(), 6.0 + 4.0 * (t * 6.0 + 2.0).sin().abs()];
                        let mut bx = play_rect.left() - 4.0 - 130.0 - 4.0 - 15.0 + 1.0;
                        for h in bars {
                            let r = Rect::from_center_size(
                                Pos2::new(bx + 1.5, cy),
                                Vec2::new(3.0, h.clamp(4.0, 13.0)),
                            );
                            p.rect_filled(r, CornerRadius::same(2), accent);
                            bx += 5.0;
                        }
                    }
                    let title_x = play_rect.left() - 4.0 - 130.0;
                    let title = truncate_to_width(ui, &media_title, FontId::proportional(11.0), 130.0);
                    p.text(
                        Pos2::new(title_x, cy),
                        Align2::LEFT_CENTER,
                        title,
                        FontId::proportional(11.0),
                        muted,
                    );
                    // Glyphe play/pause (dessiné : triangle ou deux barres).
                    if media_playing {
                        let c = play_rect.center();
                        for dx in [-3.5f32, 1.5] {
                            p.rect_filled(
                                Rect::from_center_size(Pos2::new(c.x + dx, c.y), Vec2::new(3.0, 11.0)),
                                CornerRadius::same(1),
                                fg,
                            );
                        }
                    } else {
                        let c = play_rect.center();
                        p.add(egui::Shape::convex_polygon(
                            vec![
                                Pos2::new(c.x - 4.0, c.y - 6.0),
                                Pos2::new(c.x + 6.0, c.y),
                                Pos2::new(c.x - 4.0, c.y + 6.0),
                            ],
                            fg,
                            Stroke::NONE,
                        ));
                    }
                    // Chevron (vers le bas replié, vers le haut étendu).
                    let c = chev_rect.center();
                    let dir = if expanded { -1.0f32 } else { 1.0f32 };
                    let s = Stroke::new(1.4, muted);
                    p.line_segment([Pos2::new(c.x - 4.5, c.y - 2.5 * dir), Pos2::new(c.x, c.y + 2.5 * dir)], s);
                    p.line_segment([Pos2::new(c.x, c.y + 2.5 * dir), Pos2::new(c.x + 4.5, c.y - 2.5 * dir)], s);
                    if r_play.clicked() {
                        toggle_play = true;
                    }
                    if r_chev.clicked() {
                        toggle_chev = true;
                    }
                }
                if r_compact.clicked() && !toggle_play && !toggle_chev {
                    if let Some(pp) = r_compact.interact_pointer_pos() {
                        if !(np_pinned && (play_rect.contains(pp) || chev_rect.contains(pp))) {
                            toggled_compact = true;
                        }
                    }
                }
                if r_compact.hovered() && !(np_pinned && ui.rect_contains_pointer(play_rect)) {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if toggle_play {
                    let _ = self.media_cmd.send(nowplaying::MediaCmd::Toggle);
                }
                if toggled_compact || toggle_chev {
                    if expanded {
                        self.island.expanded = false;
                        self.island.pinned = false;
                    } else {
                        self.island.expanded = true;
                        self.island.pinned = true;
                    }
                    ui.ctx().request_repaint();
                }
                // Drag libre : glisser le fond de la pilule (ou ALT + glisser
                // depuis n'importe où) déplace l'îlot ; en mode épinglé il
                // déplace la barre (BarLeft/BarTop), sinon Placement = Custom.
                let ppp_now = ui.ctx().pixels_per_point().max(0.01);
                let (cur_px, cur_py) = crate::platform::dwm::cursor_pos();
                let cursor_screen = (
                    cur_px as f32 / ppp_now - self.desk_origin.0,
                    cur_py as f32 / ppp_now - self.desk_origin.1,
                );
                let alt_down = ui.ctx().input(|i| i.modifiers.alt);
                let primary_down = if self.island_drag.is_some() {
                    crate::platform::dwm::left_button_down()
                } else {
                    ui.ctx().input(|i| i.pointer.primary_down())
                };
                let pointer_here = ui
                    .ctx()
                    .input(|i| i.pointer.interact_pos())
                    .map(|p| root.contains(p))
                    .unwrap_or(false);
                let start_drag = |app: &mut PalisadesApp| {
                    app.island_drag = Some((
                        app.config.settings.island_pin_taskbar,
                        cursor_screen.0,
                        cursor_screen.1,
                        app.island_origin.0,
                        app.island_origin.1,
                    ));
                    app.island.expanded = false;
                    app.island.pinned = false;
                    app.island_hover_since = None;
                    app.island_leave_since = None;
                };
                if self.island_drag.is_none() {
                    let on_button = np_pinned
                        && ui
                            .ctx()
                            .input(|i| i.pointer.interact_pos())
                            .map(|p| play_rect.contains(p) || chev_rect.contains(p))
                            .unwrap_or(false);
                    if (r_compact.drag_started() && !on_button)
                        || (alt_down && ui.ctx().input(|i| i.pointer.primary_pressed()) && pointer_here)
                    {
                        start_drag(self);
                    }
                }
                if self.island_drag.is_some() {
                    if !primary_down {
                        self.island_drag = None;
                        self.mark_dirty();
                    } else if let Some((bar, sx, sy, ox, oy)) = self.island_drag {
                        let nx = (ox + cursor_screen.0 - sx).max(0.0);
                        let ny = (oy + cursor_screen.1 - sy).max(0.0);
                        if bar {
                            self.config.settings.island_bar_left = Some(nx);
                            self.config.settings.island_bar_top = Some(ny);
                        } else {
                            self.config.settings.island_custom_left =
                                nx - self.primary_rect.left();
                            self.config.settings.island_custom_top = ny - self.primary_rect.top();
                            self.config.settings.island_placement = "Custom".to_string();
                        }
                        self.mark_dirty();
                        ui.ctx().request_repaint();
                    }
                }

                // ---------- ExpandedPanel ----------
                if expanded {
                    let panel = if layout_up {
                        Rect::from_min_max(
                            Pos2::new(root.left() + 8.0, root.top() + 6.0),
                            Pos2::new(root.right() - 8.0, compact.top() - 4.0),
                        )
                    } else {
                        Rect::from_min_max(
                            Pos2::new(root.left() + 8.0, compact.bottom() + 4.0),
                            Pos2::new(root.right() - 8.0, root.bottom() - 6.0),
                        )
                    };
                    if panel.height() > 20.0 {
                        p.set_opacity(fade_t);
                        let mut p2 = ui.painter_at(panel);
                        p2.set_opacity(fade_t);
                        p2.rect_filled(panel, CornerRadius::same(16), Color32::from_rgba_unmultiplied(255, 255, 255, 0x0D));
                        let pin = panel.shrink(10.0);

                        // Ordre .NET : bas = [scroller, header, media, host, grip]
                        // donc en Expand upwards / Bottom*, on inverse tout :
                        // grip en haut, host, contrôles, header, sélecteur en bas.
                        let cards_h = 24.0f32;
                        let card_gap = 4.0f32;
                        // Toutes les têtes de widgets, sur plusieurs rangées si besoin
                        // (sinon les derniers widgets disparaissaient hors panneau).
                        let mut card_layout: Vec<(usize, f32, String, &'static str)> = Vec::new();
                        let mut card_rows = 1usize;
                        let mut row_w = 0.0f32;
                        for (i, _key) in widgets.iter().enumerate() {
                            let label = truncate_to_width(
                                ui,
                                widget_labels.get(i).map(|s| s.as_str()).unwrap_or(""),
                                FontId::proportional(12.0),
                                90.0,
                            );
                            let tw = p
                                .layout_no_wrap(label.clone(), FontId::proportional(12.0), fg)
                                .size()
                                .x;
                            let glyph_w = 19.0f32;
                            let cw = 8.0 + glyph_w + tw + 8.0;
                            if row_w + cw > (pin.width() - 3.0).max(20.0) && row_w > 0.0 {
                                card_rows += 1;
                                row_w = 0.0;
                            }
                            row_w += cw + 6.0;
                            card_layout.push((
                                i,
                                cw,
                                label,
                                widget_glyphs.get(i).copied().unwrap_or("?"),
                            ));
                        }
                        let cards_total_h = card_rows as f32 * cards_h
                            + card_rows.saturating_sub(1) as f32 * card_gap;
                        let np_ctrl_h = 18.0 + 6.0 + 32.0 + 6.0;
                        let grip_cy = if layout_up { pin.top() + 4.0 } else { panel.bottom() - 10.0 };
                        let cards_y = if layout_up {
                            pin.bottom() - cards_total_h
                        } else {
                            pin.top()
                        };
                        let header_y = if layout_up {
                            cards_y - 8.0 - 44.0
                        } else {
                            cards_y + cards_total_h + 8.0
                        };
                        let controls_y = if layout_up {
                            if np_summary {
                                header_y - 6.0 - np_ctrl_h
                            } else {
                                header_y
                            }
                        } else {
                            header_y + 44.0 + 6.0
                        };
                        let host_top = if layout_up {
                            pin.top() + 14.0
                        } else if np_summary {
                            controls_y + np_ctrl_h
                        } else {
                            header_y + 44.0 + 6.0
                        };
                        let host_bottom = if layout_up {
                            if np_summary {
                                controls_y - 6.0
                            } else {
                                header_y - 6.0
                            }
                        } else {
                            panel.bottom() - 10.0 - (12.0 + 4.0)
                        };

                        // 1) Sélecteur de widgets (cartes 24 px, retour à la ligne auto).
                        let mut cx = pin.left();
                        let mut cy = cards_y;
                        let mut pick_idx: Option<usize> = None;
                        let mut collapse_dbl = false;
                        for (i, cw, label, glyph) in card_layout.iter().cloned() {
                            if cx + cw > pin.right() && cx > pin.left() {
                                cx = pin.left();
                                cy += cards_h + card_gap;
                            }
                            let sel = i == idx;
                            let cr = Rect::from_min_size(Pos2::new(cx + 3.0, cy), Vec2::new(cw, cards_h));
                            let resp = ui.interact(
                                cr,
                                ui.id().with(("island_wcard", i)),
                                Sense::click(),
                            );
                            if sel {
                                p.rect_filled(cr, CornerRadius::same(14), Color32::from_rgba_unmultiplied(255, 255, 255, 0x26));
                                p.rect_stroke(
                                    cr,
                                    CornerRadius::same(14),
                                    Stroke::new(1.0, accent),
                                    egui::StrokeKind::Inside,
                                );
                            } else if resp.hovered() {
                                p.rect_filled(cr, CornerRadius::same(14), Color32::from_rgba_unmultiplied(255, 255, 255, 0x1A));
                            }
                            p.text(
                                Pos2::new(cr.left() + 8.0, cr.center().y),
                                Align2::LEFT_CENTER,
                                glyph,
                                FontId::proportional(13.0),
                                accent,
                            );
                            p.text(
                                Pos2::new(cr.left() + 8.0 + 19.0, cr.center().y),
                                Align2::LEFT_CENTER,
                                label,
                                FontId::proportional(12.0),
                                fg,
                            );
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() {
                                if resp.double_clicked() {
                                    collapse_dbl = true;
                                } else {
                                    pick_idx = Some(i);
                                }
                            }
                            cx += cw + 6.0;
                        }
                        if let Some(i) = pick_idx {
                            self.island.index = i;
                            self.config.settings.island_selected_index = i;
                            self.mark_dirty();
                            ui.ctx().request_repaint();
                        }
                        if collapse_dbl {
                            self.island.expanded = false;
                            self.island.pinned = false;
                        }
                        // 2) En-tête widget courant : pochette 44×44 | titre | nom+date.
                        let box_r = Rect::from_min_size(Pos2::new(pin.left(), header_y), Vec2::new(44.0, 44.0));
                        p.rect_filled(box_r, CornerRadius::same(10), Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
                        p.text(
                            box_r.center(),
                            Align2::CENTER_CENTER,
                            active_glyph,
                            FontId::proportional(22.0),
                            muted,
                        );
                        if np_summary {
                            let tx = box_r.right() + 10.0;
                            let maxw = (pin.right() - tx).max(20.0);
                            let f1 = semibold(13.0);
                            let title = if media_title.is_empty() {
                                "Now Playing".to_string()
                            } else {
                                media_title.clone()
                            };
                            let title = truncate_to_width(ui, &title, f1.clone(), maxw);
                            p.text(
                                Pos2::new(tx, box_r.center().y - 8.0),
                                Align2::LEFT_CENTER,
                                title,
                                f1,
                                fg,
                            );
                            let artist = truncate_to_width(ui, &media_artist, FontId::proportional(11.0), maxw);
                            p.text(
                                Pos2::new(tx, box_r.center().y + 8.0),
                                Align2::LEFT_CENTER,
                                artist,
                                FontId::proportional(11.0),
                                muted,
                            );
                        } else {
                            let name = truncate_to_width(ui, &active_label, semibold(13.0), 140.0);
                            p.text(
                                Pos2::new(pin.right(), box_r.center().y - 8.0),
                                Align2::RIGHT_CENTER,
                                name,
                                semibold(13.0),
                                fg,
                            );
                            p.text(
                                Pos2::new(pin.right(), box_r.center().y + 8.0),
                                Align2::RIGHT_CENTER,
                                &date_text,
                                FontId::proportional(11.0),
                                muted,
                            );
                        }
                        // 3) Contrôles média (si le widget courant n'est pas Now Playing).
                        if np_summary {
                            let row_h = 18.0f32;
                            let pos_t = fmt_secs(media_pos);
                            let dur_t = fmt_secs(media_dur);
                            let pos_w = p
                                .layout_no_wrap(pos_t.clone(), FontId::proportional(10.0), muted)
                                .size()
                                .x;
                            let dur_w = p
                                .layout_no_wrap(dur_t.clone(), FontId::proportional(10.0), muted)
                                .size()
                                .x;
                            let s_left = pin.left() + pos_w + 6.0;
                            let s_right = pin.right() - dur_w - 6.0;
                            let slide_r = Rect::from_min_max(
                                Pos2::new(s_left, controls_y),
                                Pos2::new(s_right.max(s_left + 20.0), controls_y + row_h),
                            );
                            p.text(
                                Pos2::new(pin.left(), controls_y + row_h * 0.5),
                                Align2::LEFT_CENTER,
                                &pos_t,
                                FontId::proportional(10.0),
                                muted,
                            );
                            p.text(
                                Pos2::new(pin.right(), controls_y + row_h * 0.5),
                                Align2::RIGHT_CENTER,
                                &dur_t,
                                FontId::proportional(10.0),
                                muted,
                            );
                            let r_slide = ui.interact(
                                slide_r,
                                ui.id().with("island_seek"),
                                Sense::click_and_drag(),
                            );
                            let track = Rect::from_center_size(
                                slide_r.center(),
                                Vec2::new(slide_r.width(), 4.0),
                            );
                            p.rect_filled(track, CornerRadius::same(2), Color32::from_rgba_unmultiplied(255, 255, 255, 0x30));
                            let frac = if media_dur > 0.0 {
                                (media_pos / media_dur).clamp(0.0, 1.0) as f32
                            } else {
                                0.0
                            };
                            let fx = track.left() + track.width() * frac;
                            p.rect_filled(
                                Rect::from_min_size(track.min, Vec2::new((fx - track.left()).max(0.0), 4.0)),
                                CornerRadius::same(2),
                                accent,
                            );
                            p.circle_filled(Pos2::new(fx, slide_r.center().y), 5.0, fg);
                            if r_slide.clicked() || r_slide.drag_stopped() {
                                if let Some(pp) = r_slide.interact_pointer_pos() {
                                    let nf = ((pp.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0);
                                    let _ = self
                                        .media_cmd
                                        .send(nowplaying::MediaCmd::Seek(nf as f64 * media_dur));
                                }
                            }
                            let ctrl_y = controls_y + row_h + 6.0;

                            // Précédent / Play / Suivant centrés.
                            let ctrl_h = 32.0f32;
                            let total_w = 34.0 + 8.0 + 40.0 + 8.0 + 34.0;
                            let start_x = pin.center().x - total_w * 0.5;
                            let prev_r = Rect::from_min_size(Pos2::new(start_x, ctrl_y), Vec2::new(34.0, ctrl_h));
                            let play_r = Rect::from_min_size(Pos2::new(start_x + 42.0, ctrl_y), Vec2::new(40.0, ctrl_h));
                            let next_r = Rect::from_min_size(Pos2::new(start_x + 90.0, ctrl_y), Vec2::new(34.0, ctrl_h));
                            let r_prev = ui.interact(prev_r, ui.id().with("island_prev"), Sense::click());
                            let r_play = ui.interact(play_r, ui.id().with("island_play"), Sense::click());
                            let r_next = ui.interact(next_r, ui.id().with("island_next"), Sense::click());
                            if r_prev.hovered() {
                                p.circle_filled(prev_r.center(), 13.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
                            }
                            if r_next.hovered() {
                                p.circle_filled(next_r.center(), 13.0, Color32::from_rgba_unmultiplied(255, 255, 255, 0x22));
                            }
                            // Glyphes précédent/suivant dessinés.
                            draw_skip_glyph(&p, prev_r.center(), true, muted);
                            draw_skip_glyph(&p, next_r.center(), false, muted);
                            p.rect_filled(
                                play_r,
                                CornerRadius::same(16),
                                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 230),
                            );
                            let pc = play_r.center();
                            if media_playing {
                                for dx in [-4.0f32, 1.0] {
                                    p.rect_filled(
                                        Rect::from_center_size(Pos2::new(pc.x + dx, pc.y), Vec2::new(3.0, 12.0)),
                                        CornerRadius::same(1),
                                        fg,
                                    );
                                }
                            } else {
                                p.add(egui::Shape::convex_polygon(
                                    vec![
                                        Pos2::new(pc.x - 4.5, pc.y - 7.0),
                                        Pos2::new(pc.x + 6.5, pc.y),
                                        Pos2::new(pc.x - 4.5, pc.y + 7.0),
                                    ],
                                    fg,
                                    Stroke::NONE,
                                ));
                            }
                            if r_prev.clicked() {
                                let _ = self.media_cmd.send(nowplaying::MediaCmd::Previous);
                            }
                            if r_play.clicked() {
                                let _ = self.media_cmd.send(nowplaying::MediaCmd::Toggle);
                            }
                            if r_next.clicked() {
                                let _ = self.media_cmd.send(nowplaying::MediaCmd::Next);
                            }
                            if r_prev.hovered() || r_play.hovered() || r_next.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                        }

                        // 4) Hôte du widget courant (MaxHeight = hauteur réglable).
                        let host_h = (host_bottom - host_top).min(widget_height).max(20.0);
                        let host = Rect::from_min_size(
                            Pos2::new(pin.left(), host_top),
                            Vec2::new(pin.width(), host_h),
                        );
                        if host.height() > 10.0 {
                            host_rect_frame = Some(host);
                            let host_draw = host.translate(Vec2::new(switch_dx, 0.0));
                            ui.scope_builder(egui::UiBuilder::new().max_rect(host_draw), |ui| {
                                ui.set_clip_rect(host.intersect(ui.clip_rect()));
                                ui.multiply_opacity(switch_ease);
                                match active_key.as_str() {
                                    "Clock" => {
                                        let show_s = active_custom
                                            .get("show_seconds")
                                            .and_then(|v| v.as_bool())
                                            .unwrap_or(true);
                                        let is24 = active_custom
                                            .get("is_24hour")
                                            .and_then(|v| v.as_bool())
                                            .unwrap_or(true);
                                        let fsize = active_custom
                                            .get("font_size")
                                            .and_then(|v| v.as_f64())
                                            .unwrap_or(36.0) as f32;
                                        let tcol = active_custom
                                            .get("text_color")
                                            .and_then(|v| v.as_str())
                                            .filter(|s| !s.trim().is_empty())
                                            .map(|h| theme::parse_color(h, 1.0))
                                            .unwrap_or_else(|| theme::parse_color("#7DD3FC", 1.0));
                                        clock::draw(ui, show_s, is24, fsize, tcol);
                                    }
                                    "System" | "SystemMonitor" => {
                                        let cpu = active_custom
                                            .get("show_cpu")
                                            .and_then(|v| v.as_bool())
                                            .unwrap_or(true);
                                        let mem = active_custom
                                            .get("show_mem")
                                            .and_then(|v| v.as_bool())
                                            .unwrap_or(true);
                                        self.sysmon.draw(ui, cpu, mem);
                                    }
                                    "NowPlaying" => {
                                        let mc = self.media_cmd.clone();
                                        let thumb = self.media_tex.clone();
                                        let mut bar = self.config.settings.now_playing_bar;
                                        let media_clone = self.media.clone();
                                        let np_app = nowplaying::NpAppearance::resolve(
                                            &active_custom,
                                            &self.config.settings,
                                        );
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
                                        let np_island_radius = active_custom
                                            .get("radius")
                                            .or_else(|| active_custom.get("corner_radius"))
                                            .and_then(|v| v.as_f64())
                                            .map(|v| v as f32)
                                            .unwrap_or(-1.0);
                                        let np_opts = np_app.apply_to_options(nowplaying::NpOptions {
                                            buttons: np_buttons_c,
                                            style: np_style,
                                            corner_radius: np_island_radius,
                                            opacity: 1.0,
                                            bg_override: None,
                                            border_override: None,
                                            palette: media_clone.palette,
                                            ..Default::default()
                                        });
                                        nowplaying::draw_styled(
                                            ui,
                                            &media_clone,
                                            &mc,
                                            thumb.as_ref(),
                                            &mut bar,
                                            &np_layout,
                                            np_bg_c,
                                            np_fg_c,
                                            np_accent_c,
                                            &np_opts,
                                        );
                                        if bar != self.config.settings.now_playing_bar {
                                            self.config.settings.now_playing_bar = bar;
                                            self.mark_dirty();
                                        }
                                    }
                                    "Radio" => {
                                        let card_opacity = active_custom
                                            .get("card_opacity")
                                            .or_else(|| active_custom.get("CardOpacity"))
                                            .and_then(|v| v.as_f64())
                                            .unwrap_or(1.0) as f32;
                                        let opts = radio_g::RadioOptions {
                                            accent_hex: self
                                                .config
                                                .settings
                                                .radio_accent_color
                                                .clone(),
                                            card_opacity,
                                        };
                                        let cmd = self.radio_cmd.clone();
                                        self.radio.draw(ui, &cmd, &opts);
                                        if (self.radio.volume - self.config.settings.radio_volume).abs()
                                            > 0.001
                                        {
                                            self.config.settings.radio_volume =
                                                self.radio.volume.clamp(0.0, 1.0);
                                            self.mark_dirty();
                                        }
                                        if self.radio.favorites
                                            != self.config.settings.radio_favorites
                                        {
                                            self.config.settings.radio_favorites =
                                                self.radio.favorites.clone();
                                            self.mark_dirty();
                                        }
                                    }
                                    "Football" => {
                                        let fb_cfg = football_g::config_from_custom(
                                            &active_custom,
                                            &self.config.settings.football_card_style,
                                            self.config.settings.football_show_crests,
                                            self.config.settings.football_refresh_minutes,
                                        );
                                        self.football.cfg = fb_cfg.clone();
                                        let cmd = self.foot_cmd.clone();
                                        self.football.draw(
                                            ui,
                                            &cmd,
                                            &mut self.crest_cache,
                                            &fb_cfg,
                                            true,
                                        );
                                        if self.football.favorites
                                            != self.config.settings.football_favorites
                                        {
                                            self.config.settings.football_favorites =
                                                self.football.favorites.clone();
                                            self.mark_dirty();
                                        }
                                        if self.football.favorite_leagues
                                            != self.config.settings.football_favorite_leagues
                                        {
                                            self.config.settings.football_favorite_leagues =
                                                self.football.favorite_leagues.clone();
                                            self.mark_dirty();
                                        }
                                    }
                                    "PostIt" => {
                                        let mut text = postit_plain_text(&active_custom);
                                        let mut font = active_custom
                                            .get("font_size")
                                            .and_then(|v| v.as_f64())
                                            .unwrap_or(16.0) as f32;
                                        let mut sizes: Vec<f32> = active_custom
                                            .get("char_sizes")
                                            .and_then(|v| v.as_array())
                                            .map(|a| {
                                                a.iter()
                                                    .filter_map(|x| x.as_f64().map(|f| f as f32))
                                                    .collect()
                                            })
                                            .unwrap_or_default();
                                        let mut bg_c = active_custom
                                            .get("bg_color")
                                            .and_then(|v| v.as_str())
                                            .filter(|s| !s.is_empty())
                                            .unwrap_or("#FFE39C")
                                            .to_string();
                                        let mut fg_c = active_custom
                                            .get("text_color")
                                            .and_then(|v| v.as_str())
                                            .filter(|s| !s.is_empty())
                                            .unwrap_or("#000000")
                                            .to_string();
                                        let mut menu: Option<u8> = None;
                                        let title = self
                                            .config
                                            .gadgets
                                            .iter()
                                            .find(|g| g.kind == GadgetKind::PostIt)
                                            .map(|g| g.title.clone())
                                            .unwrap_or_else(|| "Post-it".to_string());
                                        let changed_p = postit::draw(
                                            ui,
                                            postit::PostItView {
                                                title: &title,
                                                text: &mut text,
                                                font_size: &mut font,
                                                char_sizes: &mut sizes,
                                                bg_color: &mut bg_c,
                                                text_color: &mut fg_c,
                                                menu: &mut menu,
                                            },
                                        );
                                        if changed_p {
                                            let obj = serde_json::json!({
                                                "text": text,
                                                "font_size": font,
                                                "bg_color": bg_c,
                                                "text_color": fg_c,
                                                "char_sizes": sizes,
                                            });
                                            let has_desktop = self
                                                .config
                                                .gadgets
                                                .iter()
                                                .any(|g| g.kind == GadgetKind::PostIt);
                                            if has_desktop {
                                                if let Some(g) = self
                                                    .config
                                                    .gadgets
                                                    .iter_mut()
                                                    .find(|g| g.kind == GadgetKind::PostIt)
                                                {
                                                    if !g.custom.is_object() {
                                                        g.custom = serde_json::json!({});
                                                    }
                                                    if let (Some(dst), Some(src)) =
                                                        (g.custom.as_object_mut(), obj.as_object())
                                                    {
                                                        for (k, v) in src {
                                                            dst.insert(k.clone(), v.clone());
                                                        }
                                                    }
                                                }
                                            } else {
                                                self.config.settings.island_widget_custom
                                                    .insert("postit".to_string(), obj);
                                            }
                                            self.mark_dirty();
                                        }
                                    }
                                    "Portal" => {
                                        self.draw_island_portal(ui, "", fg, muted);
                                    }
                                    _ if active_key.starts_with("ContainerPortal:") => {
                                        let id = active_key
                                            .strip_prefix("ContainerPortal:")
                                            .unwrap_or("")
                                            .to_string();
                                        self.draw_island_portal(ui, &id, fg, muted);
                                    }                                    _ => {
                                        ui.label(
                                            egui::RichText::new(crate::i18n::tr("No widgets in the island (Dashboard > Dynamic Island)."))
                                                .color(muted),
                                        );
                                    }
                                }
                            });
                        }

                        // 5) Poignée de resize (44×4, opacité .5, centrée en bas).
                        let grip_r = Rect::from_center_size(
                            Pos2::new(panel.center().x, grip_cy),
                            Vec2::new(56.0, 14.0),
                        );
                        let r_grip = ui.interact(grip_r, ui.id().with("island_grip"), Sense::drag());
                        p.rect_filled(
                            Rect::from_center_size(grip_r.center(), Vec2::new(44.0, 4.0)),
                            CornerRadius::same(2),
                            Color32::from_rgba_unmultiplied(muted.r(), muted.g(), muted.b(), 128),
                        );
                        if r_grip.hovered() || r_grip.dragged() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                        }
                        if r_grip.dragged() {
                            let delta_y = r_grip.drag_delta().y;
                            let dy = if layout_up { -delta_y } else { delta_y };
                            let nh = (widget_height + dy).clamp(120.0, 700.0);
                            self.config
                                .settings
                                .island_widget_heights
                                .insert(active_key.clone(), nh);
                            self.mark_dirty();
                            ui.ctx().request_repaint();
                        }
                    }
                }
            });

        let mut scroll = ui.ctx().input(|i| {
            let mut y = 0.0f32;
            for e in &i.events {
                if let egui::Event::MouseWheel { delta, .. } = e {
                    y = delta.y;
                }
            }
            y
        });
        // Repli fiable : molette globale (hook souris) quand le curseur est sur
        // la fenêtre îlot mais que l'événement egui n'arrive pas (pas de focus).
        let gd = crate::platform::dwm::take_wheel_delta();
        if scroll.abs() < 0.01 && gd != 0 {
            let (cx, cy) = crate::platform::dwm::cursor_pos();
            let over_island = crate::platform::dwm::window_rect("Palisades Island")
                .map(|(x, y, w, h)| {
                    cx >= x as f32
                        && cx <= (x + w) as f32
                        && cy >= y as f32
                        && cy <= (y + h) as f32
                })
                .unwrap_or(false);
            if over_island {
                scroll = gd as f32 / 120.0;
            }
        }
        // Molette sur le contenu d'un widget défilant (portail conteneur/dossier,
        // liste Football) : elle fait défiler le widget au lieu de changer de widget.
        let over_scroll_host = ui
            .ctx()
            .input(|i| i.pointer.hover_pos())
            .and_then(|p| host_rect_frame.map(|r| (p, r)))
            .map(|(p, r)| r.contains(p))
            .unwrap_or(false)
            && (active_key == "Football"
                || active_key == "Portal"
                || active_key.starts_with("ContainerPortal:"));
        if over_scroll_host {
            scroll = 0.0;
        }
        if self.island_last_switch.elapsed() >= Duration::from_millis(120) && n_widgets > 0 {
            if scroll > 0.01 {
                self.island.prev(n_widgets);
                self.island_last_switch = Instant::now();
                self.config.settings.island_selected_index = self.island.current(n_widgets);
                self.mark_dirty();
                ui.ctx().request_repaint();
            } else if scroll < -0.01 {
                self.island.next(n_widgets);
                self.island_last_switch = Instant::now();
                self.config.settings.island_selected_index = self.island.current(n_widgets);
                self.mark_dirty();
                ui.ctx().request_repaint();
            }
        }
        // Clic droit sur l'Island (pilule ou widget déployé) : menu affiché dans l'overlay.
        if ctx.input(|i| i.pointer.secondary_pressed()) {
            let (cx, cy) = crate::platform::dwm::cursor_pos();
            let ppp = ctx.pixels_per_point().max(0.01);
            self.island_menu = Some((
                Pos2::new(
                    cx / ppp - self.desk_origin.0,
                    cy / ppp - self.desk_origin.1,
                ),
                expanded,
                active_key.clone(),
            ));
            self.menu_outside_since = None;
            if let Some(c) = &self.overlay_ctx {
                c.request_repaint();
            }
        }
        let hovered = ctx.input(|i| i.pointer.hover_pos().is_some()) && self.island_drag.is_none();
        let now = Instant::now();
        if self.island_drag.is_some() {
            self.island_hover_since = None;
            self.island_leave_since = None;
        } else if hovered {
            self.island_leave_since = None;
            if self.island_hover_since.is_none() {
                self.island_hover_since = Some(now);
            }
            if !self.island.expanded && self.config.settings.island_expand_on_hover {
                if let Some(since) = self.island_hover_since {
                    let wait = Duration::from_millis(self.config.settings.island_open_delay_ms);
                    if since.elapsed() >= wait {
                        self.island.expanded = true;
                        ui.ctx().request_repaint();
                    } else {
                        ui.ctx().request_repaint_after(wait.saturating_sub(since.elapsed()));
                    }
                }
            }
        } else {
            self.island_hover_since = None;
            if self.island.expanded && !self.island.pinned {
                if self.island_leave_since.is_none() {
                    self.island_leave_since = Some(now);
                }
                if let Some(ls) = self.island_leave_since {
                    let wait = Duration::from_millis(self.config.settings.island_close_delay_ms);
                    if ls.elapsed() >= wait {
                        self.island.expanded = false;
                        ui.ctx().request_repaint();
                    } else {
                        ui.ctx().request_repaint_after(wait.saturating_sub(ls.elapsed()));
                    }
                }
            }
        }
        if self.island.fade_animating() {
            ui.ctx().request_repaint();
        }
        let repaint = if active_key == "Clock" || active_key == "System" || active_key == "SystemMonitor" {
            1000
        } else if self.media.playing {
            500
        } else {
            2000
        };
        ui.ctx().request_repaint_after(Duration::from_millis(repaint));
    }

    pub(super) fn draw_nowplaying_bar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let media = self.media.clone();
        let cmd = self.media_cmd.clone();
        let tex = self.media_tex.clone();
        let st = &self.config.settings;
        // Apparence de la barre : `nowplaying_bar_custom` (mêmes clés que le
        // widget bureau) avec repli sur les réglages globaux nowplaying_*.
        let bar_app = nowplaying::NpAppearance::resolve(&st.nowplaying_bar_custom, st);
        let show_cover = bar_app.show_cover;
        let show_controls = bar_app.show_controls;
        let show_app = bar_app.show_app_label;
        let show_seek = bar_app.show_seek_bar;
        let show_resize = st.nowplaying_bar_show_resize_handle;
        let cfg_bar_radius = st.nowplaying_bar_corner_radius;
        let cfg_bar_scale = st.nowplaying_bar_scale;
        let (bar_style, bar_bg_raw, bar_fg_base, bar_accent_base, bar_buttons_base) = nowplaying::resolve_style(
            &bar_app.style,
            bar_app.neutral_colors,
            bar_app.dark_mode,
            &bar_app.bg_color,
            &bar_app.text_color,
            &bar_app.accent_color,
            &bar_app.buttons_color,
        );
        let bar_custom = self.config.settings.nowplaying_bar_custom.clone();
        let bar_bg_override = bar_custom
            .get("bg_color")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|h| theme::parse_color(h, 1.0));
        let bar_border_override = if bar_custom.get("border_width").is_some()
            || bar_custom
                .get("border_color")
                .and_then(|v| v.as_str())
                .is_some_and(|s| !s.trim().is_empty())
        {
            let bw = bar_custom
                .get("border_width")
                .and_then(|v| v.as_f64())
                .map(|v| v as f32)
                .unwrap_or(1.0);
            let bc = bar_custom
                .get("border_color")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .map(|h| theme::parse_color(h, 1.0))
                .unwrap_or_else(|| Color32::from_white_alpha(90));
            Some((bc, bw))
        } else {
            None
        };
        let bar_bg_opacity = bar_custom
            .get("bg_opacity")
            .and_then(|v| v.as_f64())
            .map(|v| (v / 100.0).clamp(0.0, 1.0) as f32)
            .unwrap_or(1.0);
        let bar_opts = bar_app.apply_to_options(nowplaying::NpOptions {
            show_seek_bar: show_seek,
            show_controls,
            show_app_label: show_app,
            show_cover,
            buttons: bar_buttons_base,
            style: bar_style,
            corner_radius: cfg_bar_radius,
            opacity: bar_bg_opacity,
            bg_override: bar_bg_override,
            border_override: bar_border_override,
            palette: self.media.palette,
            ..Default::default()
        });
        let adapted = nowplaying::adapt_colors(
            bar_bg_override.unwrap_or(bar_bg_raw),
            bar_fg_base,
            bar_accent_base,
            bar_opts.buttons,
            bar_opts.border_override,
            bar_opts.cover_glow_color.unwrap_or(bar_accent_base),
            &bar_opts,
            bar_style == nowplaying::NpStyle::Minimal,
        );
        let bar_bg = adapted.bg;
        let bar_fg = adapted.fg;
        let bar_accent = adapted.accent;
        let bar_buttons = adapted.buttons;
        let bar_custom_bg = adapted.custom_bg;
        let bar_border_override = adapted.border_override;
        let mut bar_cover_opts = nowplaying::CoverOpts::from_appearance(&bar_app, adapted.glow_color);
        if bar_opts.adaptive.enabled && bar_opts.adaptive.glow {
            bar_cover_opts.glow_color = adapted.glow_color;
        }
        let bar_text_scale = bar_opts.text_scale;
        let bar_seek_scale = bar_opts.seek_scale;
        let bar_btn_style = bar_opts.button_style;
        let bar_btn_scale = bar_opts.button_scale;
        let bar_play_between = bar_opts.play_between;
        let bar_show_prev = bar_opts.show_prev;
        let bar_show_play = bar_opts.show_play;
        let bar_show_next = bar_opts.show_next;
        let bar_cover_full = bar_opts.cover_full;
        let bar_cover_scale = bar_opts.cover_scale;
        let bar_cover_aspect = bar_opts.cover_aspect;
        let layout = bar_app.layout.to_lowercase();
        let slim = layout == "taskbarslim" || layout == "compact";
        let mut close_bar = false;
        let mut seek_to: Option<f64> = None;
        let ppp = ctx.pixels_per_point().max(0.01);
        let (ccx, _ccy) = crate::platform::dwm::cursor_pos();
        let cursor_overlay_x = ccx / ppp - self.desk_origin.0;
        let primary_down = ctx.input(|i| i.pointer.primary_down());
        egui::CentralPanel::default()
            .frame(Frame::new().fill(Color32::TRANSPARENT))
            .show(ui, |ui| {
                let full = ui.max_rect();
                // Collée à la barre des tâches : quasi aucun jour vertical.
                let vpad = if full.height() <= 56.0 { 1.0 } else { 3.0 };
                let area = full.shrink2(Vec2::new(4.0, vpad));
                let p = ui.painter().clone();

                // ----- Déplacement horizontal + poignée de resize -----
                let pr = self.primary_rect;
                let full_width = self.config.settings.nowplaying_bar_full_width;
                let (cur_w, cur_left_rel) = nowplaying::bar_layout(
                    pr.width(),
                    full_width,
                    self.config.settings.nowplaying_bar_width,
                    self.config.settings.nowplaying_bar_pos_x,
                );
                let max_left = (pr.width() - cur_w).max(0.0);

                if let Some((sx, sw)) = self.np_bar_resize {
                    if primary_down {
                        let new_w = (sw + (cursor_overlay_x - sx))
                            .clamp(240.0, pr.width().max(240.0))
                            .min(pr.width().max(240.0));
                        let ml = (pr.width() - new_w).max(0.0);
                        let left = self
                            .config
                            .settings
                            .nowplaying_bar_pos_x
                            .unwrap_or(ml * 0.5)
                            .clamp(0.0, ml);
                        self.config.settings.nowplaying_bar_width = new_w;
                        self.config.settings.nowplaying_bar_pos_x = Some(left);
                        self.config.settings.nowplaying_bar_full_width = false;
                        self.mark_dirty();
                        ui.ctx().request_repaint();
                    } else {
                        self.np_bar_resize = None;
                    }
                }
                if self.np_bar_resize.is_none() {
                    if let Some((sx, sl)) = self.np_bar_drag {
                        if primary_down {
                            let new_left = (sl + (cursor_overlay_x - sx)).clamp(0.0, max_left);
                            self.config.settings.nowplaying_bar_pos_x = Some(new_left);
                            self.mark_dirty();
                            ui.ctx().request_repaint();
                        } else {
                            self.np_bar_drag = None;
                        }
                    }
                }

                // Fond : glisser pour déplacer la barre dans la taskbar.
                let bg_resp = ui.interact(area, ui.id().with("npbar_bg"), Sense::click_and_drag());
                if bg_resp.double_clicked() && !full_width {
                    self.config.settings.nowplaying_bar_pos_x = None;
                    self.mark_dirty();
                    ui.ctx().request_repaint();
                }
                if bg_resp.drag_started() && self.np_bar_resize.is_none() && !full_width {
                    self.np_bar_drag = Some((cursor_overlay_x, cur_left_rel));
                }
                if bg_resp.hovered() {
                    ui.ctx().set_cursor_icon(if self.np_bar_drag.is_some() {
                        egui::CursorIcon::Grabbing
                    } else if full_width {
                        egui::CursorIcon::Default
                    } else {
                        egui::CursorIcon::Grab
                    });
                }

                // Rayon des coins réglable, borné à la moitié de la hauteur.
                let max_r = (area.height() * 0.5).min(area.width() * 0.5).max(0.0);
                let bar_r = cfg_bar_radius.clamp(0.0, 60.0).min(max_r).round() as u8;
                let rad = CornerRadius::same(bar_r);
                let bar_op = bar_bg_opacity.clamp(0.0, 1.0);
                let alpha_op = |a: f32| -> u8 { (a * bar_op).clamp(0.0, 255.0).round() as u8 };
                match bar_style {
                    nowplaying::NpStyle::Minimal => {}
                    nowplaying::NpStyle::Glass => {
                        p.rect_filled(area.translate(Vec2::new(0.0, 2.0)), rad, Color32::from_black_alpha(alpha_op(90.0)));
                        let fill = if bar_custom_bg {
                            Color32::from_rgba_unmultiplied(bar_bg.r(), bar_bg.g(), bar_bg.b(), (bar_bg.a() as f32 * bar_op).round() as u8)
                        } else {
                            Color32::from_rgba_unmultiplied(bar_bg.r(), bar_bg.g(), bar_bg.b(), alpha_op(238.0))
                        };
                        p.rect_filled(area, rad, fill);
                        let mut gloss = area;
                        gloss.set_height((area.height() * 0.5).max(1.0));
                        p.rect_filled(
                            gloss,
                            CornerRadius { nw: bar_r, ne: bar_r, sw: 0, se: 0 },
                            Color32::from_white_alpha(alpha_op(10.0)),
                        );
                        if bar_border_override.is_none() {
                            p.rect_stroke(
                                area,
                                rad,
                                Stroke::new(1.0, Color32::from_rgba_unmultiplied(bar_accent.r(), bar_accent.g(), bar_accent.b(), 120)),
                                egui::StrokeKind::Inside,
                            );
                        }
                        if bar_r >= 4 {
                            p.rect_filled(
                                Rect::from_min_size(
                                    Pos2::new(area.left() + 3.0, area.top() + 12.0),
                                    Vec2::new(2.0, (area.height() - 24.0).max(4.0)),
                                ),
                                CornerRadius::same(1),
                                Color32::from_rgba_unmultiplied(bar_accent.r(), bar_accent.g(), bar_accent.b(), alpha_op(200.0)),
                            );
                        }
                    }
                    nowplaying::NpStyle::Mica => {
                        p.rect_filled(area.translate(Vec2::new(0.0, 3.0)), rad, Color32::from_black_alpha(alpha_op(100.0)));
                        p.rect_filled(
                            area.expand(1.0),
                            CornerRadius::same(bar_r.saturating_add(1)),
                            Color32::from_black_alpha(alpha_op(75.0)),
                        );
                        let base = if bar_custom_bg {
                            bar_bg
                        } else {
                            let t = 0.20f32;
                            Color32::from_rgb(
                                (bar_bg.r() as f32 * (1.0 - t) + 36.0 * t) as u8,
                                (bar_bg.g() as f32 * (1.0 - t) + 39.0 * t) as u8,
                                (bar_bg.b() as f32 * (1.0 - t) + 46.0 * t) as u8,
                            )
                        };
                        let base_a = if bar_custom_bg {
                            (base.a() as f32 * bar_op).round() as u8
                        } else {
                            alpha_op(248.0)
                        };
                        p.rect_filled(
                            area,
                            rad,
                            Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), base_a),
                        );
                        let mut gloss = area;
                        gloss.set_height((area.height() * 0.5).max(1.0));
                        p.rect_filled(
                            gloss,
                            CornerRadius { nw: bar_r, ne: bar_r, sw: 0, se: 0 },
                            Color32::from_white_alpha(alpha_op(7.0)),
                        );
                        if bar_border_override.is_none() {
                            p.rect_stroke(area, rad, Stroke::new(1.0, Color32::from_white_alpha(alpha_op(28.0))), egui::StrokeKind::Inside);
                            p.rect_stroke(
                                area.shrink(1.0),
                                CornerRadius::same(bar_r.saturating_sub(1)),
                                Stroke::new(1.0, Color32::from_black_alpha(alpha_op(90.0))),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                    nowplaying::NpStyle::Transparent => {
                        p.rect_filled(area.translate(Vec2::new(0.0, 2.0)), rad, Color32::from_black_alpha(alpha_op(32.0)));
                        let veil = if bar_custom_bg {
                            Color32::from_rgba_unmultiplied(bar_bg.r(), bar_bg.g(), bar_bg.b(), (bar_bg.a() as f32 * bar_op).round() as u8)
                        } else {
                            Color32::from_rgba_unmultiplied(8, 10, 14, alpha_op(64.0))
                        };
                        p.rect_filled(area, rad, veil);
                        let mut gloss = area;
                        gloss.set_height((area.height() * 0.45).max(1.0));
                        p.rect_filled(
                            gloss,
                            CornerRadius { nw: bar_r, ne: bar_r, sw: 0, se: 0 },
                            Color32::from_white_alpha(alpha_op(6.0)),
                        );
                        if bar_border_override.is_none() {
                            p.rect_stroke(area, rad, Stroke::new(1.0, Color32::from_white_alpha(alpha_op(44.0))), egui::StrokeKind::Inside);
                        }
                    }
                }
                if let Some((bc, bw)) = bar_border_override {
                    if bw > 0.0 && bc.a() > 0 {
                        p.rect_stroke(area, rad, Stroke::new(bw.min(8.0), bc), egui::StrokeKind::Inside);
                    }
                }

                // Échelle du contenu selon la hauteur (la barre peut être étirée)
                // et le réglage utilisateur, plus un léger ajustement à la largeur
                // pour que les barres étroites restent lisibles.
                let h = area.height();
                let k = nowplaying::bar_content_k(h, cfg_bar_scale);
                let ck = k.min(1.7);
                let kw = (area.width() / 580.0).clamp(0.82, 1.0);
                let draw_cover_eff = show_cover && area.width() >= 250.0;
                let cover_base = if slim { 28.0 } else { 36.0 };
                let cover_aspect = bar_cover_aspect.clamp(0.4, 2.5);
                let (cover_w, cover_h) = if bar_cover_full {
                    let hh = (h - 4.0).max(16.0);
                    let ww = (hh * cover_aspect).min(area.width() * 0.55).max(16.0);
                    (ww, (ww / cover_aspect).max(16.0))
                } else {
                    let hh = (cover_base * k * bar_cover_scale)
                        .min(h - 8.0)
                        .clamp(16.0, (h - 6.0).max(16.0));
                    let ww = (hh * cover_aspect).min(area.width() * 0.55).max(16.0);
                    (ww, (ww / cover_aspect).max(16.0))
                };
                let cover_x = area.left() + 14.0 * ck.min(1.35);
                let cover_rect = Rect::from_min_size(
                    Pos2::new(cover_x, area.center().y - cover_h * 0.5),
                    Vec2::new(cover_w, cover_h),
                );
                let mut text_left = area.left() + (if draw_cover_eff { 20.0 } else { 14.0 }) * ck.min(1.2);
                if draw_cover_eff {
                    nowplaying::draw_cover_opts(
                        ui,
                        &media,
                        tex.as_ref(),
                        cover_rect,
                        bar_accent,
                        bar_fg,
                        1.0,
                        &bar_cover_opts,
                    );
                    text_left = cover_rect.right() + 12.0 * ck.min(1.3);
                }
                let right_pad = 16.0 * ck.min(1.25);
                let x_size = (22.0 * ck).clamp(18.0, 34.0);
                let xr = Rect::from_center_size(Pos2::new(area.right() - right_pad, area.center().y), Vec2::splat(x_size));
                let x_resp = ui.interact(xr, ui.id().with("npbar_close"), Sense::click());
                if x_resp.hovered() {
                    p.circle_filled(xr.center(), x_size * 0.5, Color32::from_rgba_unmultiplied(220, 70, 80, 200));
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let xc = if x_resp.hovered() { Color32::WHITE } else { Color32::from_white_alpha(150) };
                let xg = 4.0 * ck.min(1.3);
                let xw = (1.6 * ck.min(1.4)).max(1.2);
                p.line_segment([xr.center() + Vec2::new(-xg, -xg), xr.center() + Vec2::new(xg, xg)], Stroke::new(xw, xc));
                p.line_segment([xr.center() + Vec2::new(xg, -xg), xr.center() + Vec2::new(-xg, xg)], Stroke::new(xw, xc));
                if x_resp.clicked() {
                    close_bar = true;
                }
                let mut right_limit = xr.left() - 6.0 * ck.min(1.3);
                if show_resize {
                    let hr = Rect::from_center_size(
                        Pos2::new(right_limit - 7.0 * ck.min(1.3), area.center().y),
                        Vec2::new((12.0 * ck).clamp(12.0, 22.0), (area.height() - 10.0).max(18.0)),
                    );
                    let hr_resp = ui.interact(hr, ui.id().with("npbar_resize"), Sense::drag());
                    if hr_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                        p.rect_filled(hr, CornerRadius::same(5), Color32::from_white_alpha(22));
                    }
                    for i in 0..3 {
                        let y = hr.center().y - 6.0 * ck.min(1.3) + i as f32 * 6.0 * ck.min(1.3);
                        p.circle_filled(
                            Pos2::new(hr.center().x, y),
                            (1.4 * ck.min(1.5)).max(1.1),
                            Color32::from_rgba_unmultiplied(bar_accent.r(), bar_accent.g(), bar_accent.b(), 175),
                        );
                    }
                    if hr_resp.drag_started() {
                        self.config.settings.nowplaying_bar_full_width = false;
                        self.config.settings.nowplaying_bar_pos_x = Some(cur_left_rel);
                        self.np_bar_resize = Some((cursor_overlay_x, cur_w));
                        self.np_bar_drag = None;
                    }
                    right_limit = hr.left() - 4.0 * ck.min(1.2);
                }
                let mut controls_left = right_limit;
                if show_controls && !media.is_empty() {
                    let play_r = ((if slim { 14.0 * k } else { 15.0 * k }).min(h * 0.42)) * bar_btn_scale;
                    let side_r = (((if slim { 12.0 } else { 13.0 }) * k).min(h * 0.34)) * bar_btn_scale;
                    let gap = 4.0 * k * bar_btn_scale;
                    let cy = area.center().y;
                    // Barre étroite : ne garder que le bouton lecture pour
                    // laisser le titre respirer ; la largeur complète rend
                    // précédent/suivant.
                    let show_side = area.width() >= 360.0 || !bar_show_play;
                    let order: [(u8, f32, bool); 3] = if bar_play_between {
                        [
                            (0u8, side_r, bar_show_prev && show_side),
                            (1u8, play_r, bar_show_play),
                            (2u8, side_r, bar_show_next && show_side),
                        ]
                    } else {
                        [
                            (0u8, side_r, bar_show_prev && show_side),
                            (2u8, side_r, bar_show_next && show_side),
                            (1u8, play_r, bar_show_play),
                        ]
                    };
                    let visible = order.iter().filter(|(_, _, s)| *s).count();
                    let mut btns: Vec<(u8, Pos2, f32)> = Vec::new();
                    if visible > 0 {
                        let total_w: f32 = order
                            .iter()
                            .filter(|(_, _, s)| *s)
                            .map(|(_, r, _)| *r * 2.0)
                            .sum::<f32>()
                            + gap * (visible.saturating_sub(1)) as f32;
                        let mut bx = right_limit - total_w;
                        for (kind, radius, show) in order {
                            if !show {
                                continue;
                            }
                            let cx = bx + radius;
                            btns.push((kind, Pos2::new(cx, cy), if kind == 1 { radius + 1.0 } else { radius }));
                            bx = cx + radius + gap;
                        }
                        controls_left =
                            (right_limit - total_w - 8.0 * ck.min(1.3)).max(area.left());
                    }
                    for (kind, center, radius) in btns {
                        let r = Rect::from_center_size(center, Vec2::new(radius * 2.0, radius * 2.0));
                        let resp = ui.interact(r, ui.id().with(("npbar_ctrl", kind)), Sense::click());
                        let hovered = resp.hovered();
                        let ac = |a: u8| Color32::from_rgba_unmultiplied(bar_accent.r(), bar_accent.g(), bar_accent.b(), a);
                        if kind == 1 {
                            let u = radius / 16.0;
                            let ink = match bar_btn_style {
                                nowplaying::NpButtonStyle::Glass => {
                                    let play_col = if hovered {
                                        Color32::from_rgb(
                                            bar_accent.r().saturating_add(22),
                                            bar_accent.g().saturating_add(18),
                                            bar_accent.b().saturating_add(12),
                                        )
                                    } else {
                                        bar_accent
                                    };
                                    p.circle_filled(center + Vec2::new(0.0, 2.0), radius + 1.0, Color32::from_black_alpha(70));
                                    p.circle_filled(center, radius + 4.5 * k.min(1.4), ac(38));
                                    p.circle_filled(center, radius, play_col);
                                    p.circle_filled(center + Vec2::new(0.0, -radius * 0.30), radius * 0.68, Color32::from_white_alpha(26));
                                    nowplaying::ink_on(play_col)
                                }
                                nowplaying::NpButtonStyle::Solid => {
                                    let raw = if bar_buttons.a() == 0 { bar_accent } else { bar_buttons };
                                    let base = Color32::from_rgba_unmultiplied(raw.r(), raw.g(), raw.b(), if hovered { 250 } else { 215 });
                                    p.circle_filled(center + Vec2::new(0.0, 2.0), radius + 1.0, Color32::from_black_alpha(70));
                                    p.circle_filled(center, radius, base);
                                    p.circle_stroke(center, radius, Stroke::new(1.0, Color32::from_white_alpha(if hovered { 80 } else { 42 })));
                                    nowplaying::ink_on(base)
                                }
                                nowplaying::NpButtonStyle::Outline => {
                                    p.circle_filled(center, radius, if hovered { ac(60) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 40) });
                                    p.circle_stroke(center, radius, Stroke::new(if hovered { 2.0 } else { 1.5 }, bar_accent));
                                    if hovered { Color32::WHITE } else { bar_accent }
                                }
                                nowplaying::NpButtonStyle::Flat => {
                                    if hovered {
                                        p.circle_filled(center, radius, Color32::from_rgba_unmultiplied(bar_fg.r(), bar_fg.g(), bar_fg.b(), 30));
                                    }
                                    if hovered {
                                        bar_accent
                                    } else if bar_buttons.a() == 0 {
                                        bar_fg
                                    } else {
                                        bar_buttons
                                    }
                                }
                                nowplaying::NpButtonStyle::Neon => {
                                    p.circle_filled(center, radius + 4.0, ac(if hovered { 76 } else { 38 }));
                                    p.circle_filled(center, radius, Color32::from_rgb(8, 10, 14));
                                    p.circle_stroke(center, radius, Stroke::new(if hovered { 2.4 } else { 1.8 }, bar_accent));
                                    if hovered { Color32::WHITE } else { bar_accent }
                                }
                            };
                            if media.playing {
                                p.rect_filled(
                                    Rect::from_center_size(center + Vec2::new(-3.0 * u, 0.0), Vec2::new(2.8 * u, 10.5 * u)),
                                    CornerRadius::same(1),
                                    ink,
                                );
                                p.rect_filled(
                                    Rect::from_center_size(center + Vec2::new(3.0 * u, 0.0), Vec2::new(2.8 * u, 10.5 * u)),
                                    CornerRadius::same(1),
                                    ink,
                                );
                            } else {
                                p.add(egui::Shape::convex_polygon(
                                    vec![
                                        center + Vec2::new(-3.8 * u, -6.2 * u),
                                        center + Vec2::new(6.2 * u, 0.0),
                                        center + Vec2::new(-3.8 * u, 6.2 * u),
                                    ],
                                    ink,
                                    Stroke::NONE,
                                ));
                            }
                        } else {
                            let ic = if bar_buttons.a() == 0 {
                                bar_fg
                            } else {
                                Color32::from_rgba_unmultiplied(bar_buttons.r(), bar_buttons.g(), bar_buttons.b(), 235)
                            };
                            let ink = match bar_btn_style {
                                nowplaying::NpButtonStyle::Glass => {
                                    let bg_a = if hovered { 44 } else { 18 };
                                    p.circle_filled(center, radius, Color32::from_white_alpha(bg_a));
                                    ic
                                }
                                nowplaying::NpButtonStyle::Solid => {
                                    let base = Color32::from_rgba_unmultiplied(ic.r(), ic.g(), ic.b(), if hovered { 245 } else { 190 });
                                    p.circle_filled(center, radius, base);
                                    nowplaying::ink_on(base)
                                }
                                nowplaying::NpButtonStyle::Outline => {
                                    if hovered {
                                        p.circle_filled(center, radius, ac(56));
                                    }
                                    p.circle_stroke(center, radius, Stroke::new(1.2, bar_accent));
                                    if hovered { Color32::WHITE } else { ic }
                                }
                                nowplaying::NpButtonStyle::Flat => {
                                    if hovered { bar_accent } else { ic }
                                }
                                nowplaying::NpButtonStyle::Neon => {
                                    if hovered {
                                        p.circle_filled(center, radius + 3.0, ac(56));
                                    }
                                    p.circle_filled(center, radius, Color32::from_rgb(8, 10, 14));
                                    p.circle_stroke(center, radius, Stroke::new(1.2, bar_accent));
                                    if hovered { Color32::WHITE } else { bar_accent }
                                }
                            };
                            let u = radius / 13.0;
                            if kind == 0 {
                                p.add(egui::Shape::convex_polygon(
                                    vec![
                                        center + Vec2::new(-4.5 * u, 0.0),
                                        center + Vec2::new(1.5 * u, -5.0 * u),
                                        center + Vec2::new(1.5 * u, 5.0 * u),
                                    ],
                                    ink,
                                    Stroke::NONE,
                                ));
                                p.rect_filled(
                                    Rect::from_center_size(center + Vec2::new(-5.0 * u, 0.0), Vec2::new(1.8 * u, 9.5 * u)),
                                    CornerRadius::ZERO,
                                    ink,
                                );
                            } else {
                                p.add(egui::Shape::convex_polygon(
                                    vec![
                                        center + Vec2::new(4.5 * u, 0.0),
                                        center + Vec2::new(-1.5 * u, -5.0 * u),
                                        center + Vec2::new(-1.5 * u, 5.0 * u),
                                    ],
                                    ink,
                                    Stroke::NONE,
                                ));
                                p.rect_filled(
                                    Rect::from_center_size(center + Vec2::new(5.0 * u, 0.0), Vec2::new(1.8 * u, 9.5 * u)),
                                    CornerRadius::ZERO,
                                    ink,
                                );
                            }
                        }
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if resp.clicked() {
                            let _ = match kind {
                                0 => cmd.send(nowplaying::MediaCmd::Previous),
                                1 => cmd.send(nowplaying::MediaCmd::Toggle),
                                _ => cmd.send(nowplaying::MediaCmd::Next),
                            };
                        }
                    }
                }
                let info_right = controls_left.max(text_left + 16.0);
                let info_w = (info_right - text_left).max(16.0);
                let show_sub = !slim && info_w >= 64.0;
                if media.is_empty() {
                    p.text(
                        Pos2::new(text_left, area.center().y),
                        Align2::LEFT_CENTER,
                        &crate::i18n::tr("No media playing"),
                        semibold((12.0 * k * kw * bar_text_scale).min(32.0)),
                        Color32::from_white_alpha(150),
                    );
                } else {
                    let title_size = (if slim { 11.5 } else { 13.0 }) * k * kw * bar_text_scale;
                    let sub_size = 10.5 * k * kw * bar_text_scale;
                    let chars = ((info_w / (title_size * 0.52)) as usize).clamp(3, 60);
                    let title = truncate_name(&media.title, chars);
                    let show_bar = show_seek && media.duration_s > 0.0 && info_w >= 36.0;
                    let title_y = if show_bar {
                        area.center().y - (if show_sub { 7.0 } else { 3.0 }) * k
                    } else if show_sub {
                        area.center().y - 5.0 * k
                    } else {
                        area.center().y
                    };
                    p.text(Pos2::new(text_left, title_y), Align2::LEFT_CENTER, &title, semibold(title_size), bar_fg);
                    if show_sub {
                        let sub_y = title_y + 15.5 * k;
                        let sub_f = FontId::proportional(sub_size);
                        let artist_txt = truncate_name(&media.artist, chars);
                        p.text(
                            Pos2::new(text_left, sub_y),
                            Align2::LEFT_CENTER,
                            &artist_txt,
                            sub_f.clone(),
                            Color32::from_white_alpha(150),
                        );
                        if show_app && !media.app.is_empty() {
                            let aw = p.layout_no_wrap(artist_txt.clone(), sub_f.clone(), Color32::WHITE).size().x;
                            let app_name = nowplaying::pretty_app(&media.app);
                            if !app_name.is_empty() {
                                let sep = "  ·  ";
                                let sep_w = p.layout_no_wrap(sep.to_string(), sub_f.clone(), Color32::WHITE).size().x;
                                let avail = info_right - text_left - aw - sep_w - 2.0;
                                if avail > 22.0 {
                                    let app_max_chars = ((avail / (sub_size * 0.52)) as usize).clamp(3, 18);
                                    let app_txt = truncate_name(&app_name, app_max_chars);
                                    p.text(
                                        Pos2::new(text_left + aw, sub_y),
                                        Align2::LEFT_CENTER,
                                        sep,
                                        sub_f.clone(),
                                        Color32::from_white_alpha(85),
                                    );
                                    p.text(
                                        Pos2::new(text_left + aw + sep_w, sub_y),
                                        Align2::LEFT_CENTER,
                                        app_txt,
                                        sub_f,
                                        Color32::from_rgba_unmultiplied(bar_accent.r(), bar_accent.g(), bar_accent.b(), 190),
                                    );
                                }
                            }
                        }
                    }
                    if show_bar {
                        let frac = (media.position_s / media.duration_s).clamp(0.0, 1.0) as f32;
                        let bar_y = area.bottom() - (4.5 * k.max(1.0)).max(4.0);
                        let bh = (3.0 * k * bar_seek_scale).clamp(1.0, 12.0);
                        let bar = Rect::from_min_max(
                            Pos2::new(text_left, bar_y - bh * 0.5),
                            Pos2::new(info_right, bar_y + bh * 0.5),
                        );
                        let br = CornerRadius::same((bh * 0.5).ceil() as u8);
                        p.rect_filled(bar, br, Color32::from_white_alpha(38));
                        let mut fill = bar;
                        fill.set_width(bar.width() * frac);
                        p.rect_filled(fill, br, bar_accent);
                        let dot = Pos2::new(bar.left() + bar.width() * frac, bar_y);
                        let dr = (2.6 * k * bar_seek_scale).clamp(1.8, 9.0);
                        p.circle_filled(
                            dot,
                            dr * 1.9,
                            Color32::from_rgba_unmultiplied(bar_accent.r(), bar_accent.g(), bar_accent.b(), 70),
                        );
                        p.circle_filled(dot, dr, Color32::WHITE);
                        let hit_h = 8.0 * k.min(1.6);
                        let hit = Rect::from_min_max(
                            Pos2::new(bar.left(), bar_y - hit_h),
                            Pos2::new(bar.right(), bar_y + hit_h),
                        );
                        let resp = ui.interact(hit, ui.id().with("npbar_seek"), Sense::click_and_drag());
                        if resp.clicked() || resp.dragged() {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                let f = ((pos.x - bar.left()) / bar.width().max(1.0)).clamp(0.0, 1.0) as f64;
                                seek_to = Some(f * media.duration_s);
                            }
                        }
                    }
                }
            });
        if let Some(target) = seek_to {
            let _ = cmd.send(nowplaying::MediaCmd::Seek(target));
        }
        if close_bar {
            self.config.settings.now_playing_bar = false;
            self.mark_dirty();
        }
        // Clic droit : menu de la barre (popup always-on-top dédié).
        if ctx.input(|i| i.pointer.secondary_pressed()) {
            let (cx, cy) = crate::platform::dwm::cursor_pos();
            let ppp = ctx.pixels_per_point().max(0.01);
            self.np_bar_menu = Some(Pos2::new(
                cx / ppp - self.desk_origin.0,
                cy / ppp - self.desk_origin.1,
            ));
            self.menu_outside_since = None;
            self.menu_rect = None;
            ctx.request_repaint();
            if let Some(c) = &self.overlay_ctx {
                c.request_repaint();
            }
        }
        ctx.request_repaint_after(Duration::from_millis(if self.media.playing { 500 } else { 1000 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_apply_skips_curtain_containers() {
        let mut normal = crate::core::container::Container::default();
        normal.header_color = "#111111".into();
        let mut curtain = crate::core::container::Container::default();
        curtain.is_curtain_mode = true;
        curtain.header_color = "#222222".into();
        assert!(theme_targets_container(&normal));
        assert!(!theme_targets_container(&curtain));
        let style = ThemeStyle::from_preset(&crate::core::theme::by_name("Dark"));
        style.apply_to(&mut normal);
        assert_eq!(normal.header_color, style.header);
        // Le curtain n'est jamais cible par l'application de theme.
        let before = curtain.header_color.clone();
        assert_eq!(before, "#222222");
    }

    #[test]
    fn dashboard_search_filters_all_or_current_page() {
        let all = dash_search_results("football", true, DashPage::Island);
        assert!(all
            .iter()
            .any(|(p, sec, _)| *p == DashPage::Plugins && sec.contains("Football")));
        let current = dash_search_results("football", false, DashPage::Island);
        assert!(!current.is_empty());
        assert!(current.iter().all(|(p, _, _)| *p == DashPage::Island));
        let empty = dash_search_results("   ", true, DashPage::Island);
        assert!(empty.is_empty());
        let lines = dash_search_results("shortcut names max lines", true, DashPage::Defaults);
        assert!(lines
            .iter()
            .any(|(p, _, l)| *p == DashPage::Defaults && l.contains("Shortcut names")));
        let gaps = dash_search_results("row gap", true, DashPage::Island);
        assert!(gaps
            .iter()
            .any(|(p, sec, l)| *p == DashPage::Plugins
                && sec.contains("Football")
                && l.contains("Row gap")));
        let page = dash_matching_sections("panel width", DashPage::Containers);
        assert!(page.contains(&"Android Folder Settings"));
        assert!(!page.contains(&"Behavior"));
        let page_gaps = dash_matching_sections("row gap", DashPage::Plugins);
        assert!(page_gaps.contains(&"Football Settings"));
        assert!(dash_matching_sections("zzz-nothing", DashPage::Containers).is_empty());
        // Mode strict : chaque mot doit correspondre au titre/label (les
        // mots-clés seuls ne suffisent plus).
        let loose = dash_matching_sections_mode("timeout", DashPage::Containers, false);
        let strict = dash_matching_sections_mode("timeout", DashPage::Containers, true);
        assert!(loose.contains(&"Android Folder Settings"));
        assert!(strict.is_empty());
        let strict_idle = dash_matching_sections_mode("idle", DashPage::Containers, true);
        assert!(strict_idle.contains(&"Behavior"));
        assert!(strict_idle.contains(&"Android Folder Settings"));
    }

    #[test]
    fn dashboard_toc_groups_cards_and_labels_per_page() {
        let defaults = dash_toc_sections(DashPage::Defaults, false, false);
        assert_eq!(defaults.len(), 6);
        assert_eq!(defaults[0].0, "Default Options");
        assert!(defaults[0].1.contains(&"Default type"));
        assert!(defaults.iter().any(|(t, labels)| *t == "Colors" && labels.contains(&"Opacity")));
        let app = dash_toc_sections(DashPage::AppSettings, false, false);
        assert_eq!(app.len(), 9);
        assert!(app.iter().any(|(t, labels)| {
            *t == "Discord Rich Presence" && labels.contains(&"Private mode")
        }));
        // Cartes conditionnelles : masquees sans le type de conteneur adapte.
        let plain = dash_toc_sections(DashPage::Containers, false, false);
        assert!(!plain.iter().any(|(t, _)| t.contains("Android Folder")));
        assert!(!plain.iter().any(|(t, _)| t.contains("Configure SVG")));
        let full = dash_toc_sections(DashPage::Containers, true, true);
        assert!(full.iter().any(|(t, _)| *t == "Android Folder Settings"));
        assert!(full.iter().any(|(t, _)| *t == "Configure SVG Buttons"));
        assert_eq!(full[0].0, "Container Properties");
        // Page a une seule carte : pas de menu categories.
        assert_eq!(dash_toc_sections(DashPage::Themes, false, false).len(), 1);
        assert!(dash_toc_sections(DashPage::Dashboard, false, false).is_empty());
    }
}
