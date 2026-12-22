//! Saisie de texte (action macro "text") via SendInput Unicode.
//! Worker dedie sur canal mpsc : l'UI n'est jamais bloquee et le
//! presse-papiers n'est pas modifie.

use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;

static TX: OnceLock<Sender<String>> = OnceLock::new();

pub fn type_text_async(text: &str) {
    if text.is_empty() {
        return;
    }
    let tx = TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<String>();
        let _ = std::thread::Builder::new()
            .name("palisades-type".to_string())
            .spawn(move || worker(rx));
        tx
    });
    let _ = tx.send(text.to_string());
}

fn worker(rx: mpsc::Receiver<String>) {
    let mut logged_fail = false;
    for text in rx {
        if !type_text_sync(&text) && !logged_fail {
            logged_fail = true;
            crate::platform::dwm::log_line("macro text: SendInput failed");
        }
    }
}

fn type_text_sync(text: &str) -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        VIRTUAL_KEY,
    };
    fn ev(unit: u16, up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: unit,
                    dwFlags: if up {
                        KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
                    } else {
                        KEYEVENTF_UNICODE
                    },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }
    // Normalise les fins de ligne Windows en un seul \r (Entree).
    let mut units: Vec<u16> = Vec::new();
    let mut prev_cr = false;
    for ch in text.chars() {
        match ch {
            '\r' => {
                units.push(0x000D);
                prev_cr = true;
            }
            '\n' => {
                if !prev_cr {
                    units.push(0x000D);
                }
                prev_cr = false;
            }
            '\t' => {
                units.push(0x0009);
                prev_cr = false;
            }
            _ => {
                let mut buf = [0u16; 2];
                for u in ch.encode_utf16(&mut buf) {
                    units.push(*u);
                }
                prev_cr = false;
            }
        }
    }
    if units.is_empty() {
        return true;
    }
    let mut ok_all = true;
    for chunk in units.chunks(48) {
        let mut events: Vec<INPUT> = Vec::with_capacity(chunk.len() * 2);
        for &u in chunk {
            events.push(ev(u, false));
            events.push(ev(u, true));
        }
        let sent = unsafe { SendInput(&events, std::mem::size_of::<INPUT>() as i32) };
        if sent == 0 {
            ok_all = false;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(4));
    }
    ok_all
}
