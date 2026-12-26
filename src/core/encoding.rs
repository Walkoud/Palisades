//! Reparation du mojibake UTF-8 <-> Windows-1252 dans les noms et chemins
//! importes (anciennes configs .NET, raccourcis ecrits par des outils tiers).
//! Ne touche jamais une chaine deja propre : chaque etape doit produire un
//! UTF-8 valide strictement plus court.

use std::path::Path;

/// Octet Windows-1252 correspondant a un caractere Unicode, si representable.
/// Les octets non definis de CP1252 (0x81, 0x8D, 0x8F, 0x90, 0x9D) sont
/// preserves par Windows sous forme de controles C1 (U+0081...) : ils
/// reviennent au meme octet, indispensable pour l'UTF-8 chinois/japonais.
fn cp1252_byte(ch: char) -> Option<u8> {
    let c = ch as u32;
    if c <= 0xFF {
        return Some(c as u8);
    }
    let b = match ch {
        '\u{20AC}' => 0x80,
        '\u{201A}' => 0x82,
        '\u{0192}' => 0x83,
        '\u{201E}' => 0x84,
        '\u{2026}' => 0x85,
        '\u{2020}' => 0x86,
        '\u{2021}' => 0x87,
        '\u{02C6}' => 0x88,
        '\u{2030}' => 0x89,
        '\u{0160}' => 0x8A,
        '\u{2039}' => 0x8B,
        '\u{0152}' => 0x8C,
        '\u{017D}' => 0x8E,
        '\u{2018}' => 0x91,
        '\u{2019}' => 0x92,
        '\u{201C}' => 0x93,
        '\u{201D}' => 0x94,
        '\u{2022}' => 0x95,
        '\u{2013}' => 0x96,
        '\u{2014}' => 0x97,
        '\u{02DC}' => 0x98,
        '\u{2122}' => 0x99,
        '\u{0161}' => 0x9A,
        '\u{203A}' => 0x9B,
        '\u{0153}' => 0x9C,
        '\u{017E}' => 0x9E,
        '\u{0178}' => 0x9F,
        _ => return None,
    };
    Some(b)
}

/// Tente une couche de decodage : interprete la chaine comme des octets
/// Windows-1252 qui forment de l'UTF-8 valide. Renvoie `None` si ce n'est pas
/// le cas ou si le resultat n'est pas strictement plus court.
fn decode_layer(s: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(s.len());
    for ch in s.chars() {
        bytes.push(cp1252_byte(ch)?);
    }
    let decoded = std::str::from_utf8(&bytes).ok()?;
    if decoded.chars().count() >= s.chars().count() {
        return None;
    }
    Some(decoded.to_string())
}

/// Repare un nom ou un texte ayant subi une ou plusieurs conversions
/// UTF-8 -> Windows-1252 (ex. `cafÃ©` -> `café`, `[HÃŽâ€ºP]` -> `[HλP]`).
/// Une chaine deja correcte (accents, grec, emoji...) est renvoyee telle quelle.
pub fn repair_mojibake(s: &str) -> String {
    let mut cur = s.to_string();
    for _ in 0..6 {
        let Some(next) = decode_layer(&cur) else {
            break;
        };
        cur = next;
    }
    cur
}

/// Pour un chemin existant sur disque : si le chemin brut existe, il est
/// conserve ; sinon on essaie les couches de decodage successives et on retient
/// la premiere qui correspond a un fichier/dossier reel. Sinon le chemin brut
/// est renvoye inchange (on ne casse pas une cible introuvable).
pub fn repair_existing_path(s: &str) -> String {
    if s.is_empty() || Path::new(s).exists() {
        return s.to_string();
    }
    let mut cur = s.to_string();
    for _ in 0..6 {
        let Some(next) = decode_layer(&cur) else {
            break;
        };
        if Path::new(&next).exists() {
            return next;
        }
        cur = next;
    }
    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_double_encoded_accents_and_symbols() {
        assert_eq!(repair_mojibake("cafÃ©"), "café");
        assert_eq!(repair_mojibake("Ã‰tÃ© Ã\u{A0} Paris"), "Été à Paris");
        assert_eq!(repair_mojibake("lâ€™Ã©tÃ©"), "l’été");
        assert_eq!(
            repair_mojibake("Switch to [HÃŽâ€ºP] vausca  [Steam]"),
            "Switch to [HΛP] vausca  [Steam]"
        );
        // Beaucoup de couches empilees (ancienne config) : on converge vers
        // le nom d'origine sans jamais planter.
        let mut deep = "Switch to [HΛP] vausca".to_string();
        for _ in 0..4 {
            let bytes = deep.as_bytes();
            let mangled: String = bytes
                .iter()
                .map(|&b| match b {
                    0x80 => '\u{20AC}',
                    0x82 => '\u{201A}',
                    0x83 => '\u{0192}',
                    0x84 => '\u{201E}',
                    0x85 => '\u{2026}',
                    0x86 => '\u{2020}',
                    0x87 => '\u{2021}',
                    0x88 => '\u{02C6}',
                    0x89 => '\u{2030}',
                    0x8A => '\u{0160}',
                    0x8B => '\u{2039}',
                    0x8C => '\u{0152}',
                    0x8E => '\u{017D}',
                    0x91 => '\u{2018}',
                    0x92 => '\u{2019}',
                    0x93 => '\u{201C}',
                    0x94 => '\u{201D}',
                    0x95 => '\u{2022}',
                    0x96 => '\u{2013}',
                    0x97 => '\u{2014}',
                    0x98 => '\u{02DC}',
                    0x99 => '\u{2122}',
                    0x9A => '\u{0161}',
                    0x9B => '\u{203A}',
                    0x9C => '\u{0153}',
                    0x9E => '\u{017E}',
                    0x9F => '\u{0178}',
                    other => other as char,
                })
                .collect();
            deep = mangled;
        }
        assert_eq!(
            repair_mojibake(&deep),
            "Switch to [HΛP] vausca"
        );
    }

    fn cp1252_char(b: u8) -> char {
        match b {
            0x80 => '\u{20AC}',
            0x82 => '\u{201A}',
            0x83 => '\u{0192}',
            0x84 => '\u{201E}',
            0x85 => '\u{2026}',
            0x86 => '\u{2020}',
            0x87 => '\u{2021}',
            0x88 => '\u{02C6}',
            0x89 => '\u{2030}',
            0x8A => '\u{0160}',
            0x8B => '\u{2039}',
            0x8C => '\u{0152}',
            0x8E => '\u{017D}',
            0x91 => '\u{2018}',
            0x92 => '\u{2019}',
            0x93 => '\u{201C}',
            0x94 => '\u{201D}',
            0x95 => '\u{2022}',
            0x96 => '\u{2013}',
            0x97 => '\u{2014}',
            0x98 => '\u{02DC}',
            0x99 => '\u{2122}',
            0x9A => '\u{0161}',
            0x9B => '\u{203A}',
            0x9C => '\u{0153}',
            0x9E => '\u{017E}',
            0x9F => '\u{0178}',
            other => other as char,
        }
    }

    fn mangle_utf8_as_cp1252(s: &str) -> String {
        s.as_bytes().iter().map(|&b| cp1252_char(b)).collect()
    }

    #[test]
    fn keeps_clean_unicode_untouched() {
        for s in [
            "café",
            "Été à Paris",
            "Switch to [HΛP] vausca  [Steam]",
            "emoji 😀 œuf €10",
        ] {
            assert_eq!(repair_mojibake(s), s);
        }
    }

    #[test]
    fn repairs_chinese_utf8_mojibake_and_keeps_clean_chinese() {
        let clean = "小米驹龘8E5一键解锁BL";
        // Le chinois propre traverse le decodeur sans etre modifie.
        assert_eq!(repair_mojibake(clean), clean);
        // UTF-8 relu en Windows-1252 (octets 0x8F etc. en controles C1).
        let mangled = mangle_utf8_as_cp1252(clean);
        assert_ne!(mangled, clean);
        assert_eq!(repair_mojibake(&mangled), clean);
        // Double couche : le chinois revient aussi.
        let twice = mangle_utf8_as_cp1252(&mangled);
        assert_eq!(repair_mojibake(&twice), clean);
        // Melange francais + chinois.
        assert_eq!(
            repair_mojibake(&mangle_utf8_as_cp1252("café 小米 一键")),
            "café 小米 一键"
        );
    }

    #[test]
    fn repairs_existing_path_with_special_chars() {
        let dir = std::env::temp_dir().join(format!(
            "palisades_encoding_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let clean = dir.join("café [HΛP] 😀.lnk");
        std::fs::write(&clean, b"x").unwrap();
        let clean_s = clean.to_string_lossy().to_string();
        let mangled = mangle_utf8_as_cp1252(&clean_s);
        assert_ne!(mangled, clean_s);
        // Chemin brut inexistant -> la couche decodee qui existe est retenue.
        assert_eq!(repair_existing_path(&mangled), clean_s);
        assert_eq!(repair_mojibake(&mangled), clean_s);
        // Chemin deja valide : conserve tel quel.
        assert_eq!(repair_existing_path(&clean_s), clean_s);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
