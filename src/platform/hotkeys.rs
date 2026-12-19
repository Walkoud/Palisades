//! Hotkeys globaux par raccourci / bouton SVG.
//! Parsing texte ("Ctrl+Alt+K", "Win+Shift+1", "Ctrl+F5") + enregistrement
//! Win32 `RegisterHotKey` sur la fenêtre overlay (les `WM_HOTKEY` sont captés
//! par le sous-classement WndProc de `dwm.rs`).

use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Handle brut de la fenêtre overlay (pour détecter une recréation de viewport).
pub fn overlay_hwnd_raw() -> Option<isize> {
    let w = wide("Palisades Overlay");
    unsafe { FindWindowW(PCWSTR::null(), PCWSTR(w.as_ptr())).ok() }
        .map(|h| h.0 as isize)
}

/// Parse un raccourci texte en (modificateurs Win32, code virtuel).
/// Retourne `None` si la chaîne est vide ou contient une touche inconnue.
pub fn parse_hotkey(s: &str) -> Option<(u32, u32)> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut mods = 0u32;
    let mut vk: Option<u32> = None;
    for raw in trimmed.split('+') {
        let part = raw.trim();
        if part.is_empty() {
            continue;
        }
        let lower = part.to_lowercase();
        match lower.as_str() {
            "ctrl" | "control" | "ctl" => {
                mods |= MOD_CONTROL.0;
                continue;
            }
            "alt" => {
                mods |= MOD_ALT.0;
                continue;
            }
            "shift" => {
                mods |= MOD_SHIFT.0;
                continue;
            }
            "win" | "windows" | "meta" | "super" => {
                mods |= MOD_WIN.0;
                continue;
            }
            _ => {}
        }
        if vk.is_some() {
            return None;
        }
        vk = parse_key(&lower);
        if vk.is_none() {
            return None;
        }
    }
    vk.map(|v| (mods, v))
}

fn parse_key(lower: &str) -> Option<u32> {
    if lower.len() == 1 {
        let ch = lower.chars().next()?;
        if ch.is_ascii_alphanumeric() {
            return Some(ch.to_ascii_uppercase() as u32);
        }
        return match lower {
            "-" => Some(0xBD),
            "=" => Some(0xBB),
            "," => Some(0xBC),
            "." => Some(0xBE),
            "/" => Some(0xBF),
            ";" => Some(0xBA),
            "'" => Some(0xDE),
            "[" => Some(0xDB),
            "]" => Some(0xDD),
            "\\" => Some(0xDC),
            "`" => Some(0xC0),
            _ => None,
        };
    }
    if let Some(rest) = lower.strip_prefix('f') {
        if let Ok(n) = rest.parse::<u32>() {
            if (1..=24).contains(&n) {
                return Some(0x70 + (n - 1));
            }
        }
    }
    Some(match lower {
        "space" | "spacebar" => 0x20,
        "enter" | "return" => 0x0D,
        "tab" => 0x09,
        "esc" | "escape" => 0x1B,
        "backspace" | "back" => 0x08,
        "delete" | "del" => 0x2E,
        "insert" | "ins" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" | "pgup" => 0x21,
        "pagedown" | "pgdn" => 0x22,
        "left" | "leftarrow" => 0x25,
        "up" | "uparrow" => 0x26,
        "right" | "rightarrow" => 0x27,
        "down" | "downarrow" => 0x28,
        "printscreen" | "prtsc" => 0x2C,
        "pause" => 0x13,
        "plus" => 0xBB,
        "minus" => 0xBD,
        "comma" => 0xBC,
        "period" => 0xBE,
        _ => return None,
    })
}

pub fn register(hwnd_raw: isize, id: i32, mods: u32, vk: u32) -> bool {
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    unsafe {
        RegisterHotKey(
            Some(hwnd),
            id,
            HOT_KEY_MODIFIERS(mods | MOD_NOREPEAT.0),
            vk,
        )
        .is_ok()
    }
}

pub fn unregister(hwnd_raw: isize, id: i32) {
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    unsafe {
        let _ = UnregisterHotKey(Some(hwnd), id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_hotkeys() {
        assert_eq!(parse_hotkey("Ctrl+Alt+K"), Some((MOD_CONTROL.0 | MOD_ALT.0, 'K' as u32)));
        assert_eq!(parse_hotkey("shift+win+1"), Some((MOD_SHIFT.0 | MOD_WIN.0, '1' as u32)));
        assert_eq!(parse_hotkey("Ctrl+F5"), Some((MOD_CONTROL.0, 0x74)));
        assert_eq!(parse_hotkey("Ctrl+PageDown"), Some((MOD_CONTROL.0, 0x22)));
        assert_eq!(parse_hotkey(""), None);
        assert_eq!(parse_hotkey("Ctrl+Nope"), None);
    }
}
