//! Masquage / affichage des icônes du bureau (équivalent .NET DesktopService).
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

static HIDDEN: AtomicBool = AtomicBool::new(false);
static LISTVIEW: AtomicIsize = AtomicIsize::new(0);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn find_desktop_listview() -> HWND {
    let progman_cls = wide("Progman");
    let defview_cls = wide("SHELLDLL_DefView");
    let list_cls = wide("SysListView32");
    let worker_cls = wide("WorkerW");

    if let Ok(progman) = FindWindowW(PCWSTR(progman_cls.as_ptr()), PCWSTR::null()) {
        if !progman.0.is_null() {
            if let Ok(def_view) =
                FindWindowExW(Some(progman), None, PCWSTR(defview_cls.as_ptr()), PCWSTR::null())
            {
                if let Ok(lv) =
                    FindWindowExW(Some(def_view), None, PCWSTR(list_cls.as_ptr()), PCWSTR::null())
                {
                    if !lv.0.is_null() {
                        return lv;
                    }
                }
            }
            let _ = SendMessageTimeoutW(
                progman,
                0x052C,
                WPARAM(0),
                LPARAM(0),
                SEND_MESSAGE_TIMEOUT_FLAGS(0x0002),
                1000,
                None,
            );
        }
    }
    let mut worker = HWND::default();
    for _ in 0..50 {
        match FindWindowExW(None, Some(worker), PCWSTR(worker_cls.as_ptr()), PCWSTR::null()) {
            Ok(w) if !w.0.is_null() => {
                worker = w;
                if let Ok(def_view) =
                    FindWindowExW(Some(worker), None, PCWSTR(defview_cls.as_ptr()), PCWSTR::null())
                {
                    if let Ok(lv) = FindWindowExW(
                        Some(def_view),
                        None,
                        PCWSTR(list_cls.as_ptr()),
                        PCWSTR::null(),
                    ) {
                        if !lv.0.is_null() {
                            return lv;
                        }
                    }
                }
            }
            _ => break,
        }
    }
    HWND::default()
}

pub fn are_hidden() -> bool {
    HIDDEN.load(Ordering::Relaxed)
}

pub fn hide_icons() -> bool {
    if HIDDEN.load(Ordering::Relaxed) {
        return true;
    }
    unsafe {
        let lv = find_desktop_listview();
        if !lv.0.is_null() {
            let _ = ShowWindow(lv, SW_HIDE);
            LISTVIEW.store(lv.0 as isize, Ordering::Relaxed);
            HIDDEN.store(true, Ordering::Relaxed);
            return true;
        }
        let progman_cls = wide("Progman");
        if let Ok(progman) = FindWindowW(PCWSTR(progman_cls.as_ptr()), PCWSTR::null()) {
            if !progman.0.is_null() {
                let _ = SendMessageTimeoutW(
                    progman,
                    0x7402,
                    WPARAM(0),
                    LPARAM(0),
                    SEND_MESSAGE_TIMEOUT_FLAGS(0x0002),
                    1000,
                    None,
                );
                HIDDEN.store(true, Ordering::Relaxed);
                return true;
            }
        }
    }
    false
}

pub fn show_icons() -> bool {
    if !HIDDEN.load(Ordering::Relaxed) {
        return true;
    }
    unsafe {
        let stored = HWND(LISTVIEW.load(Ordering::Relaxed) as *mut _);
        let lv = if !stored.0.is_null() && IsWindow(Some(stored)).as_bool() {
            stored
        } else {
            find_desktop_listview()
        };
        if !lv.0.is_null() {
            let _ = ShowWindow(lv, SW_SHOW);
        }
        HIDDEN.store(false, Ordering::Relaxed);
        LISTVIEW.store(0, Ordering::Relaxed);
        true
    }
}

pub fn toggle_icons() -> bool {
    if HIDDEN.load(Ordering::Relaxed) {
        show_icons()
    } else {
        hide_icons()
    }
}
