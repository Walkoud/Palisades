//! Auto-organisation des raccourcis du bureau (équivalent .NET AutoSortManager +
//! ContainerManager.GetFileCategory / CollectDesktopItemsIntoContainer / SortAllShortcuts).
use crate::core::config::AppConfig;
use crate::core::container::{Container, Item};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::{
    FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification,
    GetFileAttributesW, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_SYSTEM, FILE_NOTIFY_CHANGE,
    FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME,
};
use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};

pub const CATEGORIES: [&str; 8] = [
    "Applications",
    "Documents",
    "Images",
    "Videos",
    "Music",
    "Archives",
    "Links",
    "Folders",
];

const PROGRAMS: &[&str] = &[
    "exe", "lnk", "url", "bat", "cmd", "ps1", "msi", "appref-ms", "vbs", "js", "wsf", "jar",
    "pyw", "com", "scr",
];
const DOCUMENTS: &[&str] = &[
    "doc", "docx", "pdf", "txt", "md", "rtf", "odt", "xls", "xlsx", "csv", "ppt", "pptx", "epub",
];
const IMAGES: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "bmp", "tiff", "tif", "webp", "svg", "ico", "raw", "psd", "ai",
    "eps", "heic", "avif",
];
const VIDEOS: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "m4v", "mpg", "mpeg", "3gp", "ogv", "ts",
    "mts",
];
const MUSIC: &[&str] = &[
    "mp3", "wav", "flac", "aac", "ogg", "wma", "m4a", "opus", "alac", "aiff", "dsf", "mid", "midi",
];
const ARCHIVES: &[&str] = &[
    "zip", "rar", "7z", "tar", "gz", "bz2", "xz", "zst", "iso", "cab", "arj", "lz", "lzma", "tgz",
];
const LINKS: &[&str] = &["url", "website", "desktop"];

fn has_ext(ext: &str, set: &[&str]) -> bool {
    set.iter().any(|e| e.eq_ignore_ascii_case(ext))
}

/// Catégorie d'un fichier/dossier du bureau (ordre de priorité identique au .NET).
pub fn file_category(path: &str) -> Option<&'static str> {
    let p = Path::new(path);
    if p.is_dir() {
        return Some("Folders");
    }
    let lower = path.to_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    if ext == "lnk" {
        if let Some(t) = crate::icons::extract::lnk_target(path) {
            if Path::new(&t).is_dir() {
                return Some("Folders");
            }
        }
    }
    if has_ext(ext, PROGRAMS) {
        Some("Applications")
    } else if has_ext(ext, DOCUMENTS) {
        Some("Documents")
    } else if has_ext(ext, IMAGES) {
        Some("Images")
    } else if has_ext(ext, VIDEOS) {
        Some("Videos")
    } else if has_ext(ext, MUSIC) {
        Some("Music")
    } else if has_ext(ext, ARCHIVES) {
        Some("Archives")
    } else if has_ext(ext, LINKS) {
        Some("Links")
    } else {
        None
    }
}

fn read_url(path: &str) -> String {
    if let Ok(t) = std::fs::read_to_string(path) {
        for line in t.lines() {
            if let Some(v) = line.trim().strip_prefix("URL=") {
                return v.trim().to_string();
            }
        }
    }
    String::new()
}

/// Construit l'Item correspondant à un fichier/dossier du bureau.
pub fn item_from_desktop(path: &str) -> Option<Item> {
    let p = Path::new(path);
    let name = p
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let parent = p
        .parent()
        .map(|d| d.to_string_lossy().to_string())
        .unwrap_or_default();
    if p.is_dir() {
        return Some(Item {
            name,
            target_path: path.to_string(),
            shortcut_path: path.to_string(),
            icon_path: path.to_string(),
            working_directory: parent,
            ..Default::default()
        });
    }
    let lower = path.to_lowercase();
    if lower.ends_with(".url") {
        return Some(Item {
            name,
            is_url: true,
            url_target: read_url(path),
            shortcut_path: path.to_string(),
            ..Default::default()
        });
    }
    if lower.ends_with(".lnk") {
        let target = crate::icons::extract::lnk_target(path).unwrap_or_default();
        return Some(Item {
            name,
            target_path: target,
            shortcut_path: path.to_string(),
            working_directory: parent,
            ..Default::default()
        });
    }
    Some(Item {
        name,
        target_path: path.to_string(),
        shortcut_path: path.to_string(),
        working_directory: parent,
        ..Default::default()
    })
}

pub fn desktop_dir() -> Option<PathBuf> {
    let ud = std::env::var("USERPROFILE").ok()?;
    let d = PathBuf::from(ud).join("Desktop");
    if d.is_dir() {
        Some(d)
    } else {
        None
    }
}

fn is_hidden_system(p: &Path) -> bool {
    let wide: Vec<u16> = p
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let a = GetFileAttributesW(PCWSTR(wide.as_ptr()));
        if a == u32::MAX {
            return false;
        }
        (a & (FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0)) != 0
    }
}

pub fn desktop_items() -> Vec<String> {
    let mut out = Vec::new();
    if let Some(dir) = desktop_dir() {
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let p = e.path();
                if is_hidden_system(&p) {
                    continue;
                }
                out.push(p.to_string_lossy().to_string());
            }
        }
    }
    out
}

fn accepts_category(c: &Container, category: &str) -> bool {
    if !c.is_visible {
        return false;
    }
    if c.auto_sort_categories
        .iter()
        .any(|x| x.eq_ignore_ascii_case(category))
    {
        return true;
    }
    c.filter_enabled && c.filter_type.eq_ignore_ascii_case(category)
}

fn existing_paths(cfg: &AppConfig) -> HashSet<String> {
    let mut set = HashSet::new();
    for c in &cfg.containers {
        for s in &c.shortcuts {
            if !s.shortcut_path.is_empty() {
                set.insert(s.shortcut_path.to_lowercase());
            } else if !s.target_path.is_empty() {
                set.insert(s.target_path.to_lowercase());
            }
        }
    }
    set
}

/// « Import matching » : ajoute au container ciblé les éléments du bureau des catégories acceptées.
pub fn collect_into_container(cfg: &mut AppConfig, ci: usize) -> usize {
    if ci >= cfg.containers.len() || !cfg.containers[ci].is_visible {
        return 0;
    }
    let existing = existing_paths(cfg);
    let items = desktop_items();
    let mut added = 0usize;
    for path in items {
        if existing.contains(&path.to_lowercase()) {
            continue;
        }
        let Some(cat) = file_category(&path) else {
            continue;
        };
        if !accepts_category(&cfg.containers[ci], cat) {
            continue;
        }
        let Some(item) = item_from_desktop(&path) else {
            continue;
        };
        let target = &mut cfg.containers[ci];
        if target
            .shortcuts
            .iter()
            .any(|s| s.name.eq_ignore_ascii_case(&item.name))
        {
            continue;
        }
        target.shortcuts.push(item);
        added += 1;
    }
    added
}

/// « Sort all » : trie les raccourcis de chaque container par catégorie puis par nom.
pub fn sort_all_shortcuts(cfg: &mut AppConfig) -> bool {
    let mut changed = false;
    for c in cfg.containers.iter_mut() {
        if !c.is_visible || c.shortcuts.len() < 2 {
            continue;
        }
        let mut sorted = c.shortcuts.clone();
        sorted.sort_by(|a, b| {
            a.category()
                .cmp(b.category())
                .then_with(|| a.display_name().to_lowercase().cmp(&b.display_name().to_lowercase()))
        });
        let same = sorted
            .iter()
            .zip(c.shortcuts.iter())
            .all(|(a, b)| a.shortcut_path == b.shortcut_path && a.name == b.name && a.target_path == b.target_path);
        if !same {
            c.shortcuts = sorted;
            changed = true;
        }
    }
    changed
}

/// Auto-sort d'un nouveau fichier du bureau : renvoie le message « Item → Container ».
pub fn sort_new_file(cfg: &mut AppConfig, path: &str) -> Option<String> {
    if !cfg.defaults.is_auto_sort_enabled {
        return None;
    }
    let p = Path::new(path);
    if !p.exists() {
        return None;
    }
    let lower = path.to_lowercase();
    if !p.is_dir() && !lower.ends_with(".lnk") && !lower.ends_with(".url") {
        return None;
    }
    let item = item_from_desktop(path)?;
    let target_id = cfg.defaults.auto_sort_target_identifier.clone();
    let cat = file_category(path).unwrap_or("Other").to_string();
    let target_idx = if !target_id.is_empty() {
        cfg.containers.iter().position(|c| c.id == target_id)?
    } else {
        cfg.containers.iter().position(|c| accepts_category(c, &cat))?
    };
    let c = &mut cfg.containers[target_idx];
    let already = c.shortcuts.iter().any(|s| {
        (!s.shortcut_path.is_empty() && s.shortcut_path.eq_ignore_ascii_case(&item.shortcut_path))
            || (s.name.eq_ignore_ascii_case(&item.name)
                && s.target_path.eq_ignore_ascii_case(&item.target_path))
    });
    if already {
        return None;
    }
    let cname = c.name.clone();
    let shown = item.display_name();
    c.shortcuts.push(item);
    Some(format!("{} → {}", shown, cname))
}

/// Worker de surveillance du bureau (notification Win32, aucun polling CPU).
pub fn spawn_watcher(tx: Sender<String>) {
    std::thread::spawn(move || {
        let Some(dir) = desktop_dir() else {
            return;
        };
        let wide: Vec<u16> = dir
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            let Ok(h) = FindFirstChangeNotificationW(
                PCWSTR(wide.as_ptr()),
                false,
                FILE_NOTIFY_CHANGE(
                    FILE_NOTIFY_CHANGE_FILE_NAME.0 | FILE_NOTIFY_CHANGE_DIR_NAME.0,
                ),
            ) else {
                return;
            };
            let mut known: HashSet<String> = HashSet::new();
            if let Ok(rd) = dir.read_dir() {
                for e in rd.flatten() {
                    known.insert(e.path().to_string_lossy().to_lowercase());
                }
            }
            loop {
                if WaitForSingleObject(h, INFINITE).0 != 0 {
                    break;
                }
                let _ = FindNextChangeNotification(h);
                std::thread::sleep(std::time::Duration::from_millis(1200));
                while WaitForSingleObject(h, 0).0 == 0 {
                    let _ = FindNextChangeNotification(h);
                }
                let mut now: HashSet<String> = HashSet::new();
                if let Ok(rd) = dir.read_dir() {
                    for e in rd.flatten() {
                        let p = e.path();
                        let s = p.to_string_lossy().to_string();
                        let low = s.to_lowercase();
                        now.insert(low.clone());
                        if !known.contains(&low) {
                            let _ = tx.send(s);
                        }
                    }
                }
                known = now;
            }
            let _ = FindCloseChangeNotification(h);
        }
    });
}
