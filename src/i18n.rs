//! Traductions EN/FR de l'interface.
//! Base : dictionnaires du .NET (`translations.en.json` / `translations.fr.json`,
//! mappés par valeur anglaise) + compléments Rust dans `extra_fr.json`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

const EN_JSON: &str = include_str!("../assets/localization/translations.en.json");
const FR_JSON: &str = include_str!("../assets/localization/translations.fr.json");
const EXTRA_FR_JSON: &str = include_str!("../assets/localization/extra_fr.json");

static FR_ACTIVE: AtomicBool = AtomicBool::new(false);
static FR_MAP: OnceLock<HashMap<String, String>> = OnceLock::new();

fn map() -> &'static HashMap<String, String> {
    FR_MAP.get_or_init(|| {
        let mut map: HashMap<String, String> = HashMap::new();
        if let (Ok(en), Ok(fr)) = (
            serde_json::from_str::<serde_json::Value>(EN_JSON),
            serde_json::from_str::<serde_json::Value>(FR_JSON),
        ) {
            if let (Some(en_o), Some(fr_o)) = (en.as_object(), fr.as_object()) {
                for (k, ev) in en_o {
                    if let (Some(es), Some(fs)) = (
                        ev.as_str(),
                        fr_o.get(k).and_then(|v| v.as_str()),
                    ) {
                        if !es.trim().is_empty() {
                            map.entry(es.to_string()).or_insert_with(|| fs.to_string());
                        }
                    }
                }
            }
        }
        if let Ok(serde_json::Value::Object(extra)) =
            serde_json::from_str::<serde_json::Value>(EXTRA_FR_JSON)
        {
            for (k, v) in extra {
                if let Some(s) = v.as_str() {
                    map.insert(k, s.to_string());
                }
            }
        }
        map
    })
}

pub fn set_language(lang: &str) {
    FR_ACTIVE.store(lang.trim().eq_ignore_ascii_case("fr"), Ordering::Relaxed);
}

pub fn is_french() -> bool {
    FR_ACTIVE.load(Ordering::Relaxed)
}

/// Traduit un texte anglais affiché (retombe sur l'anglais si absent).
pub fn tr(en: &str) -> String {
    if !is_french() {
        return en.to_string();
    }
    map().get(en).cloned().unwrap_or_else(|| en.to_string())
}

/// Traduit un gabarit `format!` avec des `{}` puis remplace les arguments.
pub fn tr_fmt(template: &str, args: &[String]) -> String {
    let mut out = tr(template);
    for a in args {
        if let Some(pos) = out.find("{}") {
            out.replace_range(pos..pos + 2, a);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_map_covers_ui_strings() {
        let m = map();
        assert_eq!(m.get("Check all").map(String::as_str), Some("Tout cocher"));
        assert_eq!(m.get("Add {} to Desktop").map(String::as_str), Some("Ajouter {} au bureau"));
        assert_eq!(m.get("{} items").map(String::as_str), Some("{} éléments"));
        assert!(m.get("New +").is_some());
        assert!(m.get("Click anywhere or press Esc to close").is_some());
    }
}
