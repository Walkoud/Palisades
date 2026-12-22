//! Notifications de macros (bulle tray Windows) et son de declenchement.
//! Tout passe par un thread worker unique : l'UI n'est jamais bloquee.

use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;

enum Msg {
    Notify { title: String, body: String },
    Sound,
}

static TX: OnceLock<Sender<Msg>> = OnceLock::new();

fn sender() -> &'static Sender<Msg> {
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Msg>();
        let _ = std::thread::Builder::new()
            .name("palisades-notify".to_string())
            .spawn(move || worker(rx));
        tx
    })
}

pub fn notify_macro(title: &str, body: &str) {
    let _ = sender().send(Msg::Notify {
        title: title.to_string(),
        body: body.to_string(),
    });
}

pub fn play_macro_sound() {
    let _ = sender().send(Msg::Sound);
}

fn worker(rx: mpsc::Receiver<Msg>) {
    let mut added = false;
    let mut logged_fail = false;
    for msg in rx {
        match msg {
            Msg::Sound => play_sound(),
            Msg::Notify { title, body } => {
                if let Some(hwnd) = crate::platform::dwm::notify_hwnd() {
                    if !added {
                        added = true;
                        unsafe {
                            shell_add_icon(hwnd);
                        }
                    }
                    if !unsafe { shell_show_balloon(hwnd, &title, &body) } && !logged_fail {
                        logged_fail = true;
                        crate::platform::dwm::log_line("macro notification failed");
                    }
                } else if !logged_fail {
                    logged_fail = true;
                    crate::platform::dwm::log_line("macro notification skipped: no hwnd");
                }
            }
        }
    }
}

fn play_sound() {
    use windows::core::PCWSTR;
    use windows::Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC, SND_NODEFAULT};
    let alias: Vec<u16> = "SystemAsterisk"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let _ = PlaySoundW(
            PCWSTR(alias.as_ptr()),
            None,
            SND_ALIAS | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

fn put_wide(dst: &mut [u16], s: &str) {
    dst.fill(0);
    if dst.is_empty() {
        return;
    }
    for (i, ch) in s.encode_utf16().take(dst.len() - 1).enumerate() {
        dst[i] = ch;
    }
}

unsafe fn base_nid(hwnd: windows::Win32::Foundation::HWND) -> windows::Win32::UI::Shell::NOTIFYICONDATAW {
    use windows::Win32::UI::Shell::NOTIFYICONDATAW;
    use windows::Win32::UI::WindowsAndMessaging::{LoadIconW, IDI_APPLICATION};
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 0x5041_4C49; // "PALI"
    nid.hIcon = LoadIconW(None, IDI_APPLICATION).unwrap_or_default();
    put_wide(&mut nid.szTip, "Palisades");
    nid
}

unsafe fn shell_add_icon(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIF_ICON, NIF_TIP, NIM_ADD};
    let mut nid = base_nid(hwnd);
    nid.uFlags = NIF_ICON | NIF_TIP;
    let _ = Shell_NotifyIconW(NIM_ADD, &nid);
}

unsafe fn shell_show_balloon(
    hwnd: windows::Win32::Foundation::HWND,
    title: &str,
    body: &str,
) -> bool {
    use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIF_INFO, NIIF_INFO, NIM_MODIFY};
    let mut nid = base_nid(hwnd);
    nid.uFlags = NIF_INFO;
    nid.dwInfoFlags = NIIF_INFO;
    put_wide(&mut nid.szInfoTitle, title);
    put_wide(&mut nid.szInfo, body);
    nid.Anonymous.uTimeout = 5000;
    Shell_NotifyIconW(NIM_MODIFY, &nid).as_bool()
}
