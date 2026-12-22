//! Raccourcis globaux (plugin Macro, raccourcis de conteneurs).
//! Hook clavier bas niveau WH_KEYBOARD_LL sur un thread dedie : capture
//! n'importe quelle combinaison (Ctrl/Alt/Shift/Win/AltGr + plusieurs touches,
//! ou une touche seule), jusqu'a ce que l'utilisateur relache tout.
//! Le hook observe les evenements sans les avaler et reveille l'UI.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VkKeyScanW};

/// Jetons de base des touches OEM/ponctuation selon la disposition clavier
/// active (AZERTY, QWERTY...). Construit une seule fois via VkKeyScanW :
/// chaque VK recoit le caractere non-Shift qu'il produit (ex. VK 0xBE -> ";" et
/// VK 0xBF -> ":" en AZERTY, 0xDF -> "!"). Les lettres/chiffres gardent leurs
/// jetons lisibles (A..Z, 0..9) pour rester stables entre dispositions.
fn layout_vk_tokens() -> &'static HashMap<u32, String> {
    static MAP: OnceLock<HashMap<u32, String>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut map: HashMap<u32, String> = HashMap::new();
        // Plage ASCII imprimable + Latin-1 (accents francais, §, £...).
        for cp in 0x20u32..=0xFFu32 {
            let Some(ch) = char::from_u32(cp) else {
                continue;
            };
            let r = unsafe { VkKeyScanW(ch as u16) };
            if r == -1 {
                continue;
            }
            let vk = (r as u16 & 0xFF) as u32;
            let shift = ((r as u16) >> 8) & 1 != 0;
            // Les lettres/chiffres gardent le jeton fixe (A..Z / 0..9).
            if (0x30..=0x39).contains(&vk) || (0x41..=0x5A).contains(&vk) {
                continue;
            }
            if !shift {
                map.insert(vk, ch.to_string());
            } else {
                map.entry(vk).or_insert_with(|| ch.to_string());
            }
        }
        map
    })
}

/// Jeton canonique d'une touche physique a partir de son VK. Les VK inconnus
/// recoivent un jeton stable "KeyXX" pour ne jamais perdre une touche.
fn key_token_from_vk(vk: u32) -> String {
    if let Some(tok) = key_from_vk(vk) {
        // 0xBA..0xC0, 0xDB..0xDE et 0xDF dependent de la disposition : le
        // caractere produit par le clavier est prioritaire sur le nom US.
        if matches!(vk, 0xBA..=0xC0 | 0xDB..=0xDF) {
            if let Some(layout_tok) = layout_vk_tokens().get(&vk) {
                return layout_tok.clone();
            }
        }
        return tok;
    }
    if let Some(layout_tok) = layout_vk_tokens().get(&vk) {
        return layout_tok.clone();
    }
    if matches!(vk, 0xBA..=0xC0 | 0xDB..=0xDF) {
        return format!("Key{:02X}", vk);
    }
    format!("Key{:02X}", vk)
}

/// Traduit un caractere saisi dans un champ (":", "!", etc.) vers le jeton
/// de la touche physique correspondante + Shift implicite si le caractere
/// exige Shift sur la disposition active.
fn char_to_key_token(ch: char) -> Option<(String, bool)> {
    if ch.is_ascii_alphabetic() {
        return Some((ch.to_ascii_uppercase().to_string(), false));
    }
    let r = unsafe { VkKeyScanW(ch as u16) };
    if r == -1 {
        return None;
    }
    let vk = (r as u16 & 0xFF) as u32;
    let shift = ((r as u16) >> 8) & 1 != 0;
    Some((key_token_from_vk(vk), shift))
}

#[derive(Default)]
struct RecordState {
    active: bool,
    /// Toutes les touches vues depuis le debut de la capture.
    tokens: HashSet<String>,
    /// Touches de la capture encore enfoncees, indexees par identite physique
    /// (scan code + etendu, ou VK si scan absent) -> jeton canonique.
    down: HashMap<u64, String>,
    result: Option<Result<String, ()>>,
}

/// Touche physiquement enfoncee : identite stable entre keydown et keyup
/// (Windows peut rapporter VK_LCONTROL au down et VK_CONTROL au up).
#[derive(Clone)]
struct HeldKey {
    token: String,
    is_mod: bool,
    vk: u32,
}

/// Deux jetons designent-ils la meme touche logique ? Tolere les variantes
/// gauche/droite qu'un keyup peut rapporter differemment (AltGr relache en
/// VK_MENU non etendu, Ctrl generique, etc.).
fn same_key_family(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let fam = |t: &str| match t {
        "LCtrl" | "RCtrl" => Some("Ctrl"),
        "LAlt" | "RAlt" => Some("Alt"),
        "LShift" | "RShift" => Some("Shift"),
        "LWin" | "RWin" => Some("Win"),
        _ => None,
    };
    matches!((fam(a), fam(b)), (Some(x), Some(y)) if x == y)
}

fn clear_held() {
    if let Ok(mut g) = HELD.lock() {
        if let Some(h) = g.as_mut() {
            h.clear();
        }
    }
}

static BINDINGS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static TRIGGERS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static RECORD: Mutex<Option<RecordState>> = Mutex::new(None);
static HELD: Mutex<Option<HashMap<u64, HeldKey>>> = Mutex::new(None);
static INSTALLED: AtomicBool = AtomicBool::new(false);

/// Les etats HELD/RECORD/TRIGGERS sont globaux : serialiser les tests
/// (y compris ceux de app.rs qui pilotent la capture).
#[cfg(test)]
pub(crate) static TEST_LOCK: Mutex<()> = Mutex::new(());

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

fn parse_input_token(raw: &str) -> Option<(String, bool, bool)> {
    let trimmed = raw.trim();
    let lower = trimmed.to_lowercase();
    match lower.as_str() {
        "ctrl" | "control" | "ctl" => return Some(("Ctrl".to_string(), true, false)),
        "alt" => return Some(("Alt".to_string(), true, false)),
        "altgr" | "alt-gr" | "ralt" => return Some(("AltGr".to_string(), true, false)),
        "shift" => return Some(("Shift".to_string(), true, false)),
        "win" | "windows" | "lwin" | "rwin" | "meta" | "super" | "os" | "cmd" => {
            return Some(("Win".to_string(), true, false))
        }
        "mouseleft" | "leftmouse" | "mouse1" | "lmb" => {
            return Some(("MouseLeft".to_string(), false, false))
        }
        "mouseright" | "rightmouse" | "mouse2" | "rmb" => {
            return Some(("MouseRight".to_string(), false, false))
        }
        "mousemiddle" | "middlemouse" | "mouse3" | "mmb" | "wheel" => {
            return Some(("MouseMiddle".to_string(), false, false))
        }
        "mouse4" | "xbutton1" | "x1" | "mouseback" | "back" => {
            return Some(("Mouse4".to_string(), false, false))
        }
        "mouse5" | "xbutton2" | "x2" | "mouseforward" | "forward" => {
            return Some(("Mouse5".to_string(), false, false))
        }
        "fn" | "fnlock" | "function" | "globe" => {
            return Some(("Fn".to_string(), false, false))
        }
        "menu" | "apps" | "contextmenu" | "appskey" => {
            return Some(("Menu".to_string(), false, false))
        }
        _ => {}
    }
    // Caractere unique (lettre, chiffre, ponctuation, symbole) : on resout
    // via la disposition clavier active pour que ":", "!", etc. correspondent
    // a la touche physique que le hook rapporte.
    let mut chars = trimmed.chars();
    if let (Some(ch), None) = (chars.next(), chars.next()) {
        if let Some((tok, shift)) = char_to_key_token(ch) {
            return Some((tok, false, shift));
        }
        return None;
    }
    parse_lower_alias(&lower).map(|k| (k, false, false))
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
    let mut implicit_shift = false;
    for part in trimmed.split('+') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (tok, is_mod, shift) = parse_input_token(part)?;
        if shift {
            implicit_shift = true;
        }
        if is_mod {
            mods.insert(tok);
        } else {
            keys.insert(tok);
        }
    }
    if implicit_shift {
        mods.insert("Shift".to_string());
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
        // Certains claviers exposent la touche Fn via un VK non standard.
        0xFF | 0xE8 => "Fn".to_string(),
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
            // Aucune I/O ni log ici : un callback WH_KEYBOARD_LL trop lent
            // est retire silencieusement par Windows (LowLevelHooksTimeout).
            handle_key_event_full(
                info.vkCode,
                info.scanCode,
                (info.flags.0 & 1) != 0,
                down,
                true,
            );
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

fn wake() {
    crate::platform::dwm::wake_ui();
}

fn key_identity(vk: u32, scan: u32, extended: bool) -> u64 {
    if scan != 0 {
        0x8000_0000_0000_0000 | ((scan as u64) << 9) | ((extended as u64) << 8)
    } else {
        0x4000_0000_0000_0000 | vk as u64
    }
}

fn derived_token(vk: u32, extended: bool, scan: u32) -> Option<(String, bool)> {
    if let Some(m) = modifier_internal(vk, extended, scan) {
        return Some((m.to_string(), true));
    }
    // Fn materielle : aucun VK standard, certains claviers emettent 0xFF/0xE8
    // ou un scan 0x56 sans VK.
    if matches!(vk, 0xFF | 0xE8) || (vk == 0 && scan == 0x56) {
        return Some(("Fn".to_string(), false));
    }
    Some((key_token_from_vk(vk), false))
}

fn finish_record(rec: &mut RecordState, chord: String) {
    rec.active = false;
    rec.tokens.clear();
    rec.down.clear();
    if chord == "Esc" {
        rec.result = Some(Err(()));
    } else {
        rec.result = Some(Ok(chord));
    }
}

fn is_modifier_token(t: &str) -> bool {
    matches!(
        t,
        "LCtrl" | "RCtrl" | "LAlt" | "RAlt" | "LShift" | "RShift" | "LWin" | "RWin"
    )
}

fn try_complete_record(rec: &mut RecordState) -> bool {
    // On termine des que toutes les touches finales (hors modificateurs) sont
    // relachees : un relachement de modificateur synthetique manquant (AltGr
    // notamment) ne bloque plus la capture, et la combinaison reste complete.
    let non_mod_down = rec
        .down
        .values()
        .any(|t| !is_modifier_token(t));
    if !non_mod_down && !rec.tokens.is_empty() {
        let tokens: Vec<String> = rec.tokens.iter().cloned().collect();
        if let Some(chord) = canonical_from_tokens(tokens.iter().map(|s| s.as_str())) {
            finish_record(rec, chord);
            return true;
        }
        // Modificateurs seuls relaches : on repart de zero sans annuler.
        if rec.down.is_empty() {
            rec.tokens.clear();
        }
    }
    false
}

fn handle_key_event(vk: u32, scan: u32, extended: bool, down: bool) {
    handle_key_event_full(vk, scan, extended, down, false);
}

/// Boutons de souris (hook WH_MOUSE_LL) : memes captures/declenchements que
/// le clavier (touches seules, avec modificateurs ou combines a des touches).
pub fn mouse_button_event(token: &str, down: bool) {
    let (idx, vk) = match token {
        "MouseLeft" => (1u64, 0x01u32),
        "MouseRight" => (2, 0x02),
        "MouseMiddle" => (3, 0x04),
        "Mouse4" => (4, 0x05),
        "Mouse5" => (5, 0x06),
        _ => return,
    };
    let id = 0x2000_0000_0000_0000 | idx;
    handle_token_event_full(id, token.to_string(), false, vk, down, true);
}

fn handle_key_event_full(vk: u32, scan: u32, extended: bool, down: bool, prune_stale: bool) {
    let id = key_identity(vk, scan, extended);
    let Some((token, is_mod)) = derived_token(vk, extended, scan) else {
        return;
    };
    handle_token_event_full(id, token, is_mod, vk, down, prune_stale);
}

fn handle_token_event_full(
    id: u64,
    token: String,
    is_mod: bool,
    vk: u32,
    down: bool,
    prune_stale: bool,
) {
    let mut held_guard = match HELD.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    let held = held_guard.get_or_insert_with(HashMap::new);

    if down {
        // Auto-repeat : touche deja tenue, rien de nouveau a traiter. Si le
        // keyup precedent a ete perdu (touche plus physiquement enfoncee),
        // on considere ce keydown comme un nouvel appui.
        if held.contains_key(&id) {
            let still_down = prune_stale
                && unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 };
            if prune_stale && !still_down {
                held.remove(&id);
            } else {
                return;
            }
        }
        // Echap annule immediatement une capture, meme si une autre touche
        // reste bloquee enfoncee (keyup perdu).
        if token == "Esc" {
            let mut cancelled = false;
            if let Ok(mut rec_guard) = RECORD.lock() {
                if let Some(rec) = rec_guard.as_mut() {
                    if rec.active {
                        finish_record(rec, "Esc".to_string());
                        cancelled = true;
                    }
                }
            }
            if cancelled {
                drop(held_guard);
                clear_held();
                wake();
                return;
            }
        }
        held.insert(
            id,
            HeldKey {
                token: token.clone(),
                is_mod,
                vk,
            },
        );
        let mut recording = false;
        if let Ok(mut rec_guard) = RECORD.lock() {
            if let Some(rec) = rec_guard.as_mut() {
                if rec.active {
                    rec.tokens.insert(token.clone());
                    rec.down.insert(id, token);
                    recording = true;
                }
            }
        }
        if recording {
            drop(held_guard);
            wake();
            return;
        }
        // Declenchement : combinaison exacte des touches actuellement tenues.
        let mut matched = {
            let tokens: Vec<&str> = held.values().map(|k| k.token.as_str()).collect();
            canonical_from_tokens(tokens)
                .map(|chord| {
                    BINDINGS
                        .lock()
                        .map(|b| b.iter().any(|x| x == &chord))
                        .unwrap_or(false)
                })
                .unwrap_or(false)
        };
        if !matched && prune_stale {
            // Recuperation apres keyup perdu (AltGr, changement de focus,
            // bureau virtuel...) : les touches qui ne sont plus physiquement
            // enfoncees sont retirees, puis on reevalue la combinaison.
            let before = held.len();
            held.retain(|hid, k| {
                *hid == id
                    || unsafe {
                        (GetAsyncKeyState(k.vk as i32) as u16 & 0x8000) != 0
                    }
            });
            if held.len() != before {
                let tokens: Vec<&str> = held.values().map(|k| k.token.as_str()).collect();
                matched = canonical_from_tokens(tokens)
                    .map(|chord| {
                        BINDINGS
                            .lock()
                            .map(|b| b.iter().any(|x| x == &chord))
                            .unwrap_or(false)
                    })
                    .unwrap_or(false);
            }
        }
        if matched {
            // On recalcule le chord apres nettoyage eventuel pour pousser le
            // jeton exact attendu par sync_hotkeys.
            let tokens: Vec<&str> = held.values().map(|k| k.token.as_str()).collect();
            if let Some(chord) = canonical_from_tokens(tokens) {
                let known = BINDINGS
                    .lock()
                    .map(|b| b.iter().any(|x| x == &chord))
                    .unwrap_or(false);
                if known {
                    if let Ok(mut trig) = TRIGGERS.lock() {
                        trig.push(chord);
                    }
                    drop(held_guard);
                    wake();
                    return;
                }
            }
        }
        return;
    }

    // Keyup : on retrouve la touche par son identite physique, puis en
    // secours par son jeton (scan/VK divergent entre down et up) ou sa
    // famille de modificateur (AltGr relache en VK_MENU non etendu...).
    let entry = held.remove(&id).or_else(|| {
        let key = held
            .iter()
            .find(|(_, v)| same_key_family(&v.token, &token))
            .map(|(k, _)| *k)?;
        held.remove(&key)
    });
    let token_for_down = entry.map(|k| k.token).or_else(|| Some(token));
    drop(held_guard);

    let mut wake_now = false;
    let mut completed = false;
    if let Ok(mut rec_guard) = RECORD.lock() {
        if let Some(rec) = rec_guard.as_mut() {
            if rec.active {
                rec.down.remove(&id);
                if let Some(tok) = token_for_down.as_deref() {
                    rec.down.retain(|_, v| !same_key_family(v, tok));
                }
                if try_complete_record(rec) {
                    completed = true;
                    wake_now = true;
                } else {
                    wake_now = true;
                }
            }
        }
    }
    if completed {
        clear_held();
    }
    if wake_now {
        wake();
    }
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
    clear_held();
    if let Ok(mut rec) = RECORD.lock() {
        *rec = Some(RecordState {
            active: true,
            tokens: HashSet::new(),
            down: HashMap::new(),
            result: None,
        });
    }
}

pub fn cancel_record() {
    clear_held();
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
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(normalize_chord("Ctrl+Alt+K").as_deref(), Some("Ctrl+Alt+K"));
        assert_eq!(normalize_chord("shift+win+1").as_deref(), Some("Shift+Win+1"));
        assert_eq!(normalize_chord("Ctrl+F5").as_deref(), Some("Ctrl+F5"));
        assert_eq!(normalize_chord("Ctrl+PageDown").as_deref(), Some("Ctrl+PageDown"));
        assert_eq!(normalize_chord("f9").as_deref(), Some("F9"));
        assert_eq!(normalize_chord("J+K").as_deref(), Some("J+K"));
        assert_eq!(normalize_chord("k+j").as_deref(), Some("J+K"));
        assert_eq!(normalize_chord("Shift+J+K").as_deref(), Some("Shift+J+K"));
        assert_eq!(normalize_chord("AltGr+E").as_deref(), Some("AltGr+E"));
        assert_eq!(normalize_chord("LWin+K").as_deref(), Some("Win+K"));
        assert_eq!(normalize_chord("win+k").as_deref(), Some("Win+K"));
        assert_eq!(normalize_chord("Win+Shift+S").as_deref(), Some("Shift+Win+S"));
        assert_eq!(normalize_chord("Ctrl+Alt+Delete").as_deref(), Some("Ctrl+Alt+Delete"));
        assert_eq!(normalize_chord(""), None);
        assert_eq!(normalize_chord("Ctrl+Nope"), None);
        assert_eq!(normalize_chord("Ctrl"), None);
    }

    #[test]
    #[ignore]
    fn real_keyboard_hook_captures_f24() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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

        // Touche Windows : Win+K capture, Win seul ne termine/annule pas.
        begin_record();
        key(0x5B, 0x5B, true, true);
        key(0x4B, 0x25, false, true);
        key(0x4B, 0x25, false, false);
        let rec = take_record_result();
        assert_eq!(rec.and_then(|r| r.ok()).as_deref(), Some("Win+K"));
        key(0x5B, 0x5B, true, false);
        begin_record();
        key(0x5C, 0x5C, true, true);
        key(0x5C, 0x5C, true, false);
        assert!(record_active(), "Win seul ne doit pas terminer la capture");
        key(0x78, 0x43, false, true);
        key(0x78, 0x43, false, false);
        let rec = take_record_result();
        assert_eq!(rec.and_then(|r| r.ok()).as_deref(), Some("F9"));
        // Declenchement Win+K.
        set_bindings(vec!["win+k".to_string()]);
        let _ = take_triggers();
        key(0x5B, 0x5B, true, true);
        key(0x4B, 0x25, false, true);
        assert_eq!(take_triggers(), vec!["Win+K".to_string()]);
        key(0x4B, 0x25, false, false);
        key(0x5B, 0x5B, true, false);
        set_bindings(Vec::new());
        let _ = take_triggers();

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
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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

    #[test]
    fn single_key_f8_and_space_trigger() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let key = |vk: u32, scan: u32, down: bool| {
            handle_key_event(vk, scan, false, down);
        };
        for (vk, scan, chord) in [(0x77u32, 0x42u32, "F8"), (0x20, 0x39, "Space")] {
            set_bindings(vec![chord.to_string()]);
            let _ = take_triggers();
            key(vk, scan, true);
            assert_eq!(take_triggers(), vec![chord.to_string()], "trigger {}", chord);
            key(vk, scan, false);
            // Nouveau declenchement apres relachement.
            key(vk, scan, true);
            assert_eq!(take_triggers(), vec![chord.to_string()], "retrigger {}", chord);
            key(vk, scan, false);
        }
        set_bindings(Vec::new());
        let _ = take_triggers();
    }

    #[test]
    fn altgr_records_despite_generic_modifier_keyups() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let key = |vk: u32, scan: u32, ext: bool, down: bool| {
            handle_key_event(vk, scan, ext, down);
        };
        begin_record();
        // AltGr : Ctrl gauche + Alt droit (extended) + E.
        key(0xA2, 0x1D, false, true);
        key(0xA5, 0x38, true, true);
        key(0x45, 0x12, false, true);
        key(0x45, 0x12, false, false);
        // Relachements rapportes avec les VK generiques/non etendus.
        key(0x12, 0x38, false, false);
        key(0x11, 0x1D, false, false);
        let rec = take_record_result();
        assert_eq!(rec.and_then(|r| r.ok()).as_deref(), Some("AltGr+E"));
        // Plus aucune touche fantome : une capture suivante est propre.
        begin_record();
        key(0x77, 0x42, false, true);
        key(0x77, 0x42, false, false);
        let rec = take_record_result();
        assert_eq!(rec.and_then(|r| r.ok()).as_deref(), Some("F8"));
    }

    #[test]
    fn fn_menu_and_mouse_buttons_record_and_trigger() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(normalize_chord("Fn").as_deref(), Some("Fn"));
        assert_eq!(normalize_chord("Menu").as_deref(), Some("Menu"));
        assert_eq!(normalize_chord("Mouse4").as_deref(), Some("Mouse4"));
        assert_eq!(normalize_chord("mouseleft").as_deref(), Some("MouseLeft"));
        assert_eq!(normalize_chord("xbutton2").as_deref(), Some("Mouse5"));
        assert_eq!(normalize_chord("Ctrl+Mouse4").as_deref(), Some("Ctrl+Mouse4"));
        // Fn (VK non standard 0xFF) + Menu (VK_APPS 0x5D) + boutons souris.
        for (vk, scan, ext, expected) in [
            (0xFFu32, 0u32, false, "Fn"),
            (0x5Du32, 0x5Du32, true, "Menu"),
        ] {
            begin_record();
            handle_key_event(vk, scan, ext, true);
            handle_key_event(vk, scan, ext, false);
            let rec = take_record_result().and_then(|r| r.ok());
            assert_eq!(rec.as_deref(), Some(expected), "capture {}", expected);
        }
        for (btn, expected) in [
            ("MouseLeft", "MouseLeft"),
            ("MouseRight", "MouseRight"),
            ("MouseMiddle", "MouseMiddle"),
            ("Mouse4", "Mouse4"),
            ("Mouse5", "Mouse5"),
        ] {
            begin_record();
            mouse_button_event(btn, true);
            mouse_button_event(btn, false);
            let rec = take_record_result().and_then(|r| r.ok());
            assert_eq!(rec.as_deref(), Some(expected), "capture {}", expected);
        }
        // Declenchement souris + combinaison modificateur + souris.
        set_bindings(vec!["Mouse4".into(), "Ctrl+Mouse5".into(), "Menu".into()]);
        let _ = take_triggers();
        mouse_button_event("Mouse4", true);
        assert_eq!(take_triggers(), vec!["Mouse4".to_string()]);
        mouse_button_event("Mouse4", false);
        handle_key_event(0xA2, 0x1D, false, true); // Ctrl gauche
        mouse_button_event("Mouse5", true);
        assert_eq!(take_triggers(), vec!["Ctrl+Mouse5".to_string()]);
        mouse_button_event("Mouse5", false);
        handle_key_event(0xA2, 0x1D, false, false);
        handle_key_event(0x5D, 0x5D, true, true);
        assert_eq!(take_triggers(), vec!["Menu".to_string()]);
        handle_key_event(0x5D, 0x5D, true, false);
        set_bindings(Vec::new());
        let _ = take_triggers();
    }

    #[test]
    fn punctuation_and_shifted_symbols_record_and_trigger() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let key = |vk: u32, scan: u32, down: bool| {
            handle_key_event(vk, scan, false, down);
        };
        for ch in [':', '!', ';'] {
            let r = unsafe { VkKeyScanW(ch as u16) };
            assert_ne!(r, -1, "caractere absent de la disposition: {}", ch);
            let vk = (r as u16 & 0xFF) as u32;
            let shift = ((r as u16) >> 8) & 1 != 0;
            let expected = normalize_chord(&ch.to_string())
                .unwrap_or_else(|| panic!("caractere non normalisable: {}", ch));

            begin_record();
            if shift {
                key(0xA0, 0x2A, true);
            }
            key(vk, 0x33, true);
            key(vk, 0x33, false);
            if shift {
                key(0xA0, 0x2A, false);
            }
            let rec = take_record_result().and_then(|r| r.ok());
            assert_eq!(rec.as_deref(), Some(expected.as_str()), "capture de {:?}", ch);

            set_bindings(vec![expected.clone()]);
            let _ = take_triggers();
            if shift {
                key(0xA0, 0x2A, true);
            }
            key(vk, 0x33, true);
            assert_eq!(take_triggers(), vec![expected.clone()], "declenchement de {:?}", ch);
            key(vk, 0x33, false);
            if shift {
                key(0xA0, 0x2A, false);
            }
            set_bindings(Vec::new());
            let _ = take_triggers();
        }
    }
}
