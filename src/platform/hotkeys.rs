//! Raccourcis globaux (plugin Macro, raccourcis de conteneurs).
//! Hook clavier bas niveau WH_KEYBOARD_LL sur un thread dedie : capture
//! n'importe quelle combinaison (Ctrl/Alt/Shift/Win/AltGr + plusieurs touches,
//! ou une touche seule), jusqu'a ce que l'utilisateur relache tout.
//! Le hook observe les evenements sans les avaler et reveille l'UI.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[derive(Default)]
struct RecordState {
    active: bool,
    /// Toutes les touches vues depuis le debut de la capture.
    tokens: HashSet<String>,
    /// Touches de la capture encore enfoncees (independant du HELD global,
    /// pour ne jamais rester bloque par une touche dont le keyup a ete perdu).
    down_tokens: HashSet<String>,
    result: Option<Result<String, ()>>,
}

static BINDINGS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static TRIGGERS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static RECORD: Mutex<Option<RecordState>> = Mutex::new(None);
/// Touches actuellement enfoncees, indexees par jeton canonique (et non par
/// code VK : Windows peut envoyer un keydown specifique VK_LCONTROL et un
/// keyup generique VK_CONTROL, ce qui laissait une touche fantome bloquee).
static HELD: Mutex<Option<HashSet<String>>> = Mutex::new(None);
static INSTALLED: AtomicBool = AtomicBool::new(false);
static FIRST_EVENT_LOGGED: AtomicBool = AtomicBool::new(false);

fn parse_lower_alias(lower: &str) -> Option<String> {
    if let Some(rest) = lower.strip_prefix('f') {
        if let Ok(n) = rest.parse::<u32>() {
            if (1..=24).contains(&n) {
                return Some(format!("F{}", n));
            }
        }
    }
    let token = match lower {
        "space" | "spacebar" => "Space",
        "enter" | "return" => "Enter",
        "tab" => "Tab",
        "esc" | "escape" => "Esc",
        "backspace" | "back" => "Backspace",
        "delete" | "del" => "Delete",
        "insert" | "ins" => "Insert",
        "home" => "Home",
        "end" => "End",
        "pageup" | "pgup" => "PageUp",
        "pagedown" | "pgdn" => "PageDown",
        "left" | "leftarrow" => "Left",
        "up" | "uparrow" => "Up",
        "right" | "rightarrow" => "Right",
        "down" | "downarrow" => "Down",
        "printscreen" | "prtsc" => "PrintScreen",
        "pause" => "Pause",
        "capslock" => "CapsLock",
        "numlock" => "NumLock",
        "scrolllock" => "ScrollLock",
        "menu" | "apps" => "Menu",
        "minus" => "-",
        "plus" => "=",
        "comma" => ",",
        "period" => ".",
        "slash" => "/",
        "semicolon" => ";",
        "quote" | "apostrophe" => "'",
        "backtick" | "grave" => "`",
        "openbracket" => "[",
        "closebracket" => "]",
        "backslash" => "\\",
        "multiply" => "Multiply",
        "add" => "Add",
        "subtract" => "Subtract",
        "decimal" => "Decimal",
        "divide" => "Divide",
        _ => {
            if let Some(rest) = lower.strip_prefix("num") {
                if rest.len() == 1 && rest.chars().all(|c| c.is_ascii_digit()) {
                    return Some(format!("Num{}", rest));
                }
            }
            if let Some(rest) = lower.strip_prefix("numpad") {
                if rest.len() == 1 && rest.chars().all(|c| c.is_ascii_digit()) {
                    return Some(format!("Num{}", rest));
                }
            }
            if lower.len() == 1 {
                let ch = lower.chars().next()?;
                if ch.is_ascii_alphanumeric() {
                    return Some(ch.to_ascii_uppercase().to_string());
                }
                if ";=,-./`[\\]'".contains(ch) {
                    return Some(ch.to_string());
                }
            }
            return None;
        }
    };
    Some(token.to_string())
}

fn parse_input_token(raw: &str) -> Option<(String, bool)> {
    let lower = raw.trim().to_lowercase();
    match lower.as_str() {
        "ctrl" | "control" | "ctl" => Some(("Ctrl".to_string(), true)),
        "alt" => Some(("Alt".to_string(), true)),
        "altgr" | "alt-gr" | "ralt" => Some(("AltGr".to_string(), true)),
        "shift" => Some(("Shift".to_string(), true)),
        "win" | "windows" | "meta" | "super" => Some(("Win".to_string(), true)),
        _ => parse_lower_alias(&lower).map(|k| (k, false)),
    }
}

fn format_chord(mods: &HashSet<String>, keys: &HashSet<String>) -> Option<String> {
    if keys.is_empty() {
        return None;
    }
    let mut out: Vec<String> = Vec::new();
    for m in ["Ctrl", "Alt", "AltGr", "Shift", "Win"] {
        if mods.contains(m) {
            out.push(m.to_string());
        }
    }
    let mut ks: Vec<String> = keys.iter().cloned().collect();
    ks.sort();
    out.extend(ks);
    Some(out.join("+"))
}

/// Normalise un raccourci texte ("ctrl+alt+k" -> "Ctrl+Alt+K", "AltGr+E",
/// "A+B" pour deux touches sans modificateur, "F9" pour une touche seule).
/// Retourne None si vide, inconnu, ou s'il ne contient aucune touche finale.
pub fn normalize_chord(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut mods: HashSet<String> = HashSet::new();
    let mut keys: HashSet<String> = HashSet::new();
    for part in trimmed.split('+') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (tok, is_mod) = parse_input_token(part)?;
        if is_mod {
            mods.insert(tok);
        } else {
            keys.insert(tok);
        }
    }
    if mods.len() + keys.len() > 8 {
        return None;
    }
    format_chord(&mods, &keys)
}

fn canonical_from_tokens<'a>(tokens: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let mut lctrl = false;
    let mut rctrl = false;
    let mut lalt = false;
    let mut ralt = false;
    let mut shift = false;
    let mut win = false;
    let mut keys: HashSet<String> = HashSet::new();
    for t in tokens {
        match t {
            "LCtrl" => lctrl = true,
            "RCtrl" => rctrl = true,
            "LAlt" => lalt = true,
            "RAlt" => ralt = true,
            "LShift" | "RShift" => shift = true,
            "LWin" | "RWin" => win = true,
            _ => {
                keys.insert(t.to_string());
            }
        }
    }
    let mut mods: HashSet<String> = HashSet::new();
    if ralt {
        // AltGr = Ctrl gauche + Alt droite implicites : on n'affiche que AltGr.
        mods.insert("AltGr".to_string());
        if rctrl {
            mods.insert("Ctrl".to_string());
        }
        let _ = lalt;
    } else {
        if lctrl || rctrl {
            mods.insert("Ctrl".to_string());
        }
        if lalt {
            mods.insert("Alt".to_string());
        }
    }
    let _ = lctrl;
    if shift {
        mods.insert("Shift".to_string());
    }
    if win {
        mods.insert("Win".to_string());
    }
    format_chord(&mods, &keys)
}

fn modifier_internal(vk: u32, extended: bool, scan: u32) -> Option<&'static str> {
    match vk {
        0xA2 => Some("LCtrl"),
        0xA3 => Some("RCtrl"),
        0x11 => Some(if extended { "RCtrl" } else { "LCtrl" }),
        0xA4 => Some("LAlt"),
        0xA5 => Some("RAlt"),
        0x12 => Some(if extended { "RAlt" } else { "LAlt" }),
        0xA0 => Some("LShift"),
        0xA1 => Some("RShift"),
        0x10 => Some(if scan == 0x36 { "RShift" } else { "LShift" }),
        0x5B => Some("LWin"),
        0x5C => Some("RWin"),
        _ => None,
    }
}

fn key_from_vk(vk: u32) -> Option<String> {
    let tok = match vk {
        0x08 => "Backspace".to_string(),
        0x09 => "Tab".to_string(),
        0x0D => "Enter".to_string(),
        0x13 => "Pause".to_string(),
        0x14 => "CapsLock".to_string(),
        0x1B => "Esc".to_string(),
        0x20 => "Space".to_string(),
        0x21 => "PageUp".to_string(),
        0x22 => "PageDown".to_string(),
        0x23 => "End".to_string(),
        0x24 => "Home".to_string(),
        0x25 => "Left".to_string(),
        0x26 => "Up".to_string(),
        0x27 => "Right".to_string(),
        0x28 => "Down".to_string(),
        0x2C => "PrintScreen".to_string(),
        0x2D => "Insert".to_string(),
        0x2E => "Delete".to_string(),
        0x30..=0x39 => ((b'0' + (vk - 0x30) as u8) as char).to_string(),
        0x41..=0x5A => ((b'A' + (vk - 0x41) as u8) as char).to_string(),
        0x5D => "Menu".to_string(),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0x6A => "Multiply".to_string(),
        0x6B => "Add".to_string(),
        0x6C => "Separator".to_string(),
        0x6D => "Subtract".to_string(),
        0x6E => "Decimal".to_string(),
        0x6F => "Divide".to_string(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x90 => "NumLock".to_string(),
        0x91 => "ScrollLock".to_string(),
        0xBA => ";".to_string(),
        0xBB => "=".to_string(),
        0xBC => ",".to_string(),
        0xBD => "-".to_string(),
        0xBE => ".".to_string(),
        0xBF => "/".to_string(),
        0xC0 => "`".to_string(),
        0xDB => "[".to_string(),
        0xDC => "\\".to_string(),
        0xDD => "]".to_string(),
        0xDE => "'".to_string(),
        _ => return None,
    };
    Some(tok)
}

/// Installe le hook clavier global (idempotent) sur un thread dedie.
pub fn install_keyboard_hook() {
    if INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("palisades-keyboard-hook".to_string())
        .spawn(|| unsafe {
            use windows::Win32::System::LibraryLoader::GetModuleHandleW;
            use windows::Win32::UI::WindowsAndMessaging::{
                GetMessageW, SetWindowsHookExW, MSG, WH_KEYBOARD_LL,
            };
            let hmod = GetModuleHandleW(None).ok().map(|m| {
                windows::Win32::Foundation::HINSTANCE(m.0)
            });
            match SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_ll_proc), hmod, 0) {
                Ok(_h) => {
                    crate::platform::dwm::log_line("keyboard hotkey hook installed");
                }
                Err(_) => {
                    INSTALLED.store(false, Ordering::SeqCst);
                    crate::platform::dwm::log_line("keyboard hotkey hook FAILED");
                    return;
                }
            }
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
        });
}

unsafe extern "system" fn keyboard_ll_proc(
    code: i32,
    wp: windows::Win32::Foundation::WPARAM,
    lp: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, KBDLLHOOKSTRUCT, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };
    if code >= 0 && lp.0 != 0 {
        let info = &*(lp.0 as *const KBDLLHOOKSTRUCT);
        let down = matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let up = matches!(wp.0 as u32, WM_KEYUP | WM_SYSKEYUP);
        if down || up {
            if !FIRST_EVENT_LOGGED.swap(true, Ordering::Relaxed) {
                crate::platform::dwm::log_line(&format!(
                    "keyboard hook first event vk={:#x} wp={:#x}",
                    info.vkCode, wp.0
                ));
            }
            handle_key_event(info.vkCode, info.scanCode, (info.flags.0 & 1) != 0, down);
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

fn wake() {
    crate::platform::dwm::wake_ui();
}

fn handle_key_event(vk: u32, scan: u32, extended: bool, down: bool) {
    let internal = modifier_internal(vk, extended, scan)
        .map(|s| (s.to_string(), true))
        .or_else(|| key_from_vk(vk).map(|s| (s, false)));
    let Some((token, is_mod)) = internal else {
        return;
    };
    let up = !down;
    let mut held_guard = match HELD.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    let held = held_guard.get_or_insert_with(HashSet::new);
    if down {
        // Auto-repeat : deja tenu, rien de nouveau a traiter.
        if !held.insert(token.clone()) {
            return;
        }
    } else if !held.remove(&token) {
        // Keyup d'une touche non tenue : peut quand meme terminer une capture.
        let mut rec_guard = match RECORD.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        if let Some(rec) = rec_guard.as_mut() {
            if rec.active {
                rec.down_tokens.remove(&token);
                if rec.down_tokens.is_empty() && !rec.tokens.is_empty() {
                    let tokens: Vec<String> = rec.tokens.iter().cloned().collect();
                    if let Some(chord) = canonical_from_tokens(tokens.iter().map(|s| s.as_str())) {
                        rec.active = false;
                        if chord == "Esc" {
                            rec.result = Some(Err(()));
                        } else {
                            crate::platform::dwm::log_line(&format!("hotkey recorded: {}", chord));
                            rec.result = Some(Ok(chord));
                        }
                        drop(rec_guard);
                        drop(held_guard);
                        wake();
                        return;
                    }
                    rec.tokens.clear();
                }
                drop(rec_guard);
                drop(held_guard);
                wake();
                return;
            }
        }
        return;
    }

    // Enregistrement en cours : on accumule toutes les touches jusqu'au
    // relachement complet des seules touches de la capture.
    let mut rec_guard = match RECORD.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    if let Some(rec) = rec_guard.as_mut() {
        if rec.active {
            if down {
                rec.tokens.insert(token.clone());
                rec.down_tokens.insert(token.clone());
            } else {
                rec.down_tokens.remove(&token);
            }
            if !down && rec.down_tokens.is_empty() && !rec.tokens.is_empty() {
                let tokens: Vec<String> = rec.tokens.iter().cloned().collect();
                let chord = canonical_from_tokens(tokens.iter().map(|s| s.as_str()));
                if let Some(chord) = chord {
                    rec.active = false;
                    if chord == "Esc" {
                        rec.result = Some(Err(()));
                    } else {
                        crate::platform::dwm::log_line(&format!("hotkey recorded: {}", chord));
                        rec.result = Some(Ok(chord));
                    }
                    drop(rec_guard);
                    drop(held_guard);
                    wake();
                    return;
                }
                // Modificateurs seuls relaches : on repart de zero sans
                // annuler, pour ne pas garder Ctrl dans la combinaison finale.
                rec.tokens.clear();
            }
            drop(rec_guard);
            drop(held_guard);
            wake();
            return;
        }
    }
    drop(rec_guard);

    // Declenchement : combinaison exacte des touches actuellement tenues.
    if down {
        let tokens: Vec<&str> = held.iter().map(|s| s.as_str()).collect();
        if let Some(chord) = canonical_from_tokens(tokens) {
            let matched = BINDINGS
                .lock()
                .map(|b| b.iter().any(|x| x == &chord))
                .unwrap_or(false);
            if matched {
                crate::platform::dwm::log_line(&format!("hotkey triggered: {}", chord));
                if let Ok(mut trig) = TRIGGERS.lock() {
                    // Le HELD empeche deja les repeats : un nouveau
                    // declenchement n'arrive qu'apres un vrai relachement.
                    trig.push(chord);
                }
                drop(held_guard);
                wake();
                return;
            }
        }
    }
    let _ = is_mod;
}

/// Verifie qu'une combinaison est exploitable (au moins une touche finale).
pub fn is_valid_chord(input: &str) -> bool {
    normalize_chord(input).is_some()
}

/// Remplace la liste des raccourcis actifs (chords normalisés).
pub fn set_bindings(chords: Vec<String>) {
    let mut norm: Vec<String> = Vec::new();
    for c in chords {
        if let Some(n) = normalize_chord(&c) {
            if !norm.contains(&n) {
                norm.push(n);
            }
        }
    }
    if let Ok(mut b) = BINDINGS.lock() {
        *b = norm;
    }
}

/// Raccourcis déclenchés depuis le dernier appel (chords normalisés).
pub fn take_triggers() -> Vec<String> {
    if let Ok(mut t) = TRIGGERS.lock() {
        std::mem::take(&mut *t)
    } else {
        Vec::new()
    }
}

/// Démarre la capture d'un raccourci (jusqu'au relâchement de toutes les touches).
pub fn begin_record() {
    crate::platform::dwm::log_line("hotkey record started");
    if let Ok(mut rec) = RECORD.lock() {
        *rec = Some(RecordState {
            active: true,
            tokens: HashSet::new(),
            down_tokens: HashSet::new(),
            result: None,
        });
    }
}

pub fn cancel_record() {
    if let Ok(mut rec) = RECORD.lock() {
        *rec = None;
    }
}

pub fn record_active() -> bool {
    RECORD
        .lock()
        .ok()
        .and_then(|r| r.as_ref().map(|r| r.active))
        .unwrap_or(false)
}

/// Résultat de capture (Ok(chord) ou Err(annulé avec Échap)).
pub fn take_record_result() -> Option<Result<String, ()>> {
    if let Ok(mut rec) = RECORD.lock() {
        if let Some(r) = rec.as_mut() {
            if let Some(res) = r.result.take() {
                *rec = None;
                return Some(res);
            }
        }
    }
    None
}

// Compatibilité : anciens appels (aucun usage runtime restant).
#[allow(dead_code)]
pub fn overlay_hwnd_raw() -> Option<isize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_all_chords() {
        assert_eq!(normalize_chord("Ctrl+Alt+K").as_deref(), Some("Ctrl+Alt+K"));
        assert_eq!(normalize_chord("shift+win+1").as_deref(), Some("Shift+Win+1"));
        assert_eq!(normalize_chord("Ctrl+F5").as_deref(), Some("Ctrl+F5"));
        assert_eq!(normalize_chord("Ctrl+PageDown").as_deref(), Some("Ctrl+PageDown"));
        assert_eq!(normalize_chord("f9").as_deref(), Some("F9"));
        assert_eq!(normalize_chord("J+K").as_deref(), Some("J+K"));
        assert_eq!(normalize_chord("k+j").as_deref(), Some("J+K"));
        assert_eq!(normalize_chord("Shift+J+K").as_deref(), Some("Shift+J+K"));
        assert_eq!(normalize_chord("AltGr+E").as_deref(), Some("AltGr+E"));
        assert_eq!(normalize_chord("Ctrl+Alt+Delete").as_deref(), Some("Ctrl+Alt+Delete"));
        assert_eq!(normalize_chord(""), None);
        assert_eq!(normalize_chord("Ctrl+Nope"), None);
        assert_eq!(normalize_chord("Ctrl"), None);
    }

    #[test]
    #[ignore]
    fn real_keyboard_hook_captures_f24() {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
            VK_F24,
        };
        install_keyboard_hook();
        std::thread::sleep(std::time::Duration::from_millis(200));
        begin_record();
        let mk = |up: bool| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_F24,
                    wScan: 0,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let sent = unsafe { SendInput(&[mk(false), mk(true)], std::mem::size_of::<INPUT>() as i32) };
        let mut res = None;
        for _ in 0..80 {
            if let Some(r) = take_record_result() {
                res = Some(r);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        cancel_record();
        assert!(sent >= 2, "SendInput failed: {}", sent);
        assert_eq!(res.and_then(|r| r.ok()).as_deref(), Some("F24"));
    }

    #[test]
    fn modifier_keyup_mismatch_does_not_wedge_recording() {
        let key = |vk: u32, scan: u32, ext: bool, down: bool| {
            handle_key_event(vk, scan, ext, down);
        };
        // Keydown specifique VK_LCONTROL, keyup generique VK_CONTROL : ne doit
        // pas laisser de touche fantome bloquee.
        key(0xA2, 0x1D, false, true);
        key(0x11, 0x1D, false, false);
        // Touche restee "tenue" avant la capture (keyup perdu) : la capture
        // doit quand meme se terminer sur les seules touches de la session.
        key(0x4A, 0x24, false, true);
        begin_record();
        key(0x78, 0x43, false, true);
        key(0x78, 0x43, false, false);
        let rec = take_record_result();
        assert_eq!(rec.and_then(|r| r.ok()).as_deref(), Some("F9"));
        key(0x4A, 0x24, false, false);
    }

    #[test]
    fn hook_records_and_triggers_chords() {
        let key = |vk: u32, scan: u32, ext: bool, down: bool| {
            handle_key_event(vk, scan, ext, down);
        };
        // La touche seule F9 : press + release -> F9.
        begin_record();
        assert!(record_active());
        key(0x78, 0x43, false, true);
        key(0x78, 0x43, false, false);
        let rec = take_record_result();
        assert_eq!(rec.and_then(|r| r.ok()).as_deref(), Some("F9"));

        // Deux touches sans modificateur : J puis K maintenues ensemble.
        begin_record();
        key(0x4A, 0x24, false, true);
        key(0x4B, 0x25, false, true);
        key(0x4A, 0x24, false, false);
        key(0x4B, 0x25, false, false);
        let rec = take_record_result();
        assert_eq!(rec.and_then(|r| r.ok()).as_deref(), Some("J+K"));

        // AltGr = Ctrl gauche + Alt droite implicites.
        begin_record();
        key(0xA2, 0x1D, false, true);
        key(0xA5, 0x38, true, true);
        key(0x45, 0x12, false, true);
        key(0x45, 0x12, false, false);
        key(0xA2, 0x1D, false, false);
        key(0xA5, 0x38, true, false);
        let rec = take_record_result();
        assert_eq!(rec.and_then(|r| r.ok()).as_deref(), Some("AltGr+E"));

        // Echap annule la capture.
        begin_record();
        key(0x1B, 0x01, false, true);
        key(0x1B, 0x01, false, false);
        let rec = take_record_result();
        assert!(matches!(rec, Some(Err(()))));

        // Declenchement d'une combinaison active, sans repetition tant que
        // les touches restent tenues, et nouveau declenchement apres relache.
        set_bindings(vec!["j+k".to_string()]);
        let _ = take_triggers();
        key(0x4A, 0x24, false, true);
        key(0x4B, 0x25, false, true);
        key(0x4B, 0x25, false, true);
        let t = take_triggers();
        assert_eq!(t, vec!["J+K".to_string()]);
        key(0x4A, 0x24, false, false);
        key(0x4B, 0x25, false, false);
        key(0x4A, 0x24, false, true);
        key(0x4B, 0x25, false, true);
        key(0x4A, 0x24, false, false);
        key(0x4B, 0x25, false, false);
        let t = take_triggers();
        assert_eq!(t, vec!["J+K".to_string()]);
        set_bindings(Vec::new());
        let _ = take_triggers();
    }

    #[test]
    fn canonical_from_held_maps_altgr_and_multi_keys() {
        let chord = canonical_from_tokens(["LCtrl", "RAlt", "E"]).unwrap();
        assert_eq!(chord, "AltGr+E");
        let chord = canonical_from_tokens(["LCtrl", "LAlt", "K"]).unwrap();
        assert_eq!(chord, "Ctrl+Alt+K");
        let chord = canonical_from_tokens(["J", "K"]).unwrap();
        assert_eq!(chord, "J+K");
        let chord = canonical_from_tokens(["LShift", "J", "K"]).unwrap();
        assert_eq!(chord, "Shift+J+K");
        assert_eq!(canonical_from_tokens(["LCtrl"]), None);
    }
}
