use windows::core::PCWSTR;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, GetClassNameW, GetForegroundWindow, GetSystemMetrics, GetWindowLongPtrW, GWL_STYLE, GetWindowRect, GetWindowThreadProcessId, SetParent, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE,
    WS_EX_TOOLWINDOW,
    SendMessageTimeoutW, ShowWindow, HWND_BOTTOM, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW,
    HWND_TOPMOST, SMTO_NORMAL, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOOWNERZORDER, SWP_SHOWWINDOW, SWP_NOZORDER,
};

pub fn cursor_pos() -> (f32, f32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x as f32, p.y as f32)
}

fn find_by_title(title: &str) -> Option<windows::Win32::Foundation::HWND> {
    let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let hwnd = unsafe { FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr())) }.ok()?;
    Some(hwnd)
}

pub fn raise_to_top(title: &str) {
    if let Some(hwnd) = find_by_title(title) {
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0, 0, 0, 0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn find_window_ex(parent: Option<HWND>, after: Option<HWND>, class: &str) -> Option<HWND> {
    let w = wide(class);
    unsafe { FindWindowExW(parent, after, PCWSTR(w.as_ptr()), PCWSTR::null()).ok() }
}

pub fn log_line(msg: &str) {
    embed_log(msg);
}

fn embed_log(msg: &str) {
    use std::io::Write;
    if let Ok(temp) = std::env::var("TEMP") {
        let p = std::path::Path::new(&temp).join("palisades_embed.log");
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
            let _ = writeln!(f, "{}", msg);
        }
    }
}

pub fn embed_into_desktop(title: &str) -> bool {
    fn rect_str(h: HWND) -> String {
        unsafe {
            let mut r = windows::Win32::Foundation::RECT::default();
            let _ = GetWindowRect(h, &mut r);
            format!("{},{} {}x{}", r.left, r.top, r.right - r.left, r.bottom - r.top)
        }
    }
    let Some(hwnd) = find_by_title(title) else {
        embed_log("embed: overlay hwnd NOT FOUND by title");
        return false;
    };
    unsafe {
        embed_log(&format!("embed: overlay rect before {}", rect_str(hwnd)));
        let Some(progman) = find_window_ex(None, None, "Progman") else {
            embed_log("embed: Progman NOT FOUND");
            return false;
        };
        let mut result: usize = 0;
        let _ = SendMessageTimeoutW(progman, 0x052C, WPARAM(0), LPARAM(0), SMTO_NORMAL, 1000, Some(&mut result));
        let mut with_def: Vec<HWND> = Vec::new();
        let mut after: Option<HWND> = None;
        for _ in 0..50 {
            let Some(w) = find_window_ex(None, after, "WorkerW") else { break };
            after = Some(w);
            if find_window_ex(Some(w), None, "SHELLDLL_DefView").is_some() {
                with_def.push(w);
            }
        }
        embed_log(&format!("embed: workerw_with_defview={} progman_rect={}", with_def.len(), rect_str(progman)));
        let cx = GetSystemMetrics(SM_CXSCREEN);
        let cy = GetSystemMetrics(SM_CYSCREEN);
        let force_above_def = |parent: HWND| {
            let insert_after = find_window_ex(Some(parent), None, "SHELLDLL_DefView");
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    insert_after,
                    0, 0, cx, cy,
                    SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
                let _ = SetWindowPos(hwnd, insert_after, 0, 0, (cx - 1).max(1), cy, SWP_NOACTIVATE | SWP_NOOWNERZORDER);
                let _ = SetWindowPos(hwnd, insert_after, 0, 0, cx, cy, SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW);
            }
        };
        if !with_def.is_empty() {
            let p = with_def[0];
            let res = SetParent(hwnd, Some(p));
            embed_log(&format!("embed: SetParent workerw_with_defview ok={} rect_after={} parent_rect={}", res.is_ok(), rect_str(hwnd), rect_str(p)));
            force_above_def(p);
            let _ = ShowWindow(hwnd, SW_SHOW);
            embed_log(&format!("embed: after force rect={}", rect_str(hwnd)));
            return true;
        }
        let res = SetParent(hwnd, Some(progman));
        embed_log(&format!("embed: SetParent progman ok={} rect_after={}", res.is_ok(), rect_str(hwnd)));
        force_above_def(progman);
        let _ = ShowWindow(hwnd, SW_SHOW);
        embed_log(&format!("embed: after force rect={}", rect_str(hwnd)));
        true
    }
}

pub fn apply_toolwindow(title: &str) {
    if let Some(hwnd) = find_by_title(title) {
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_TOOLWINDOW.0 as isize);
        }
    }
}

/// Retire le chrome Windows (caption, bord redimensionnable, menu système) et
/// l'entrée barre des tâches : l'overlay devient un vrai calque de bureau (pas
/// d'Alt+Tab, pas de barre des tâches, pas d'ombre, non activable).
pub fn enforce_desktop_window(title: &str) {
    const STRIP: isize = 0x00C0_0000   // WS_CAPTION (BORDER | DLGFRAME)
        | 0x0004_0000                  // WS_THICKFRAME
        | 0x0008_0000                  // WS_SYSMENU
        | 0x0002_0000                  // WS_MINIMIZEBOX
        | 0x0001_0000;                 // WS_MAXIMIZEBOX
    const WS_POPUP: isize = 0x8000_0000u32 as isize;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    const WS_EX_APPWINDOW: isize = 0x0004_0000;
    if let Some(hwnd) = find_by_title(title) {
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let new_style = (style & !STRIP) | WS_POPUP;
            let mut changed = false;
            if new_style != style {
                let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, new_style);
                changed = true;
            }
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let new_ex = (ex | WS_EX_TOOLWINDOW.0 as isize | WS_EX_NOACTIVATE) & !WS_EX_APPWINDOW;
            if new_ex != ex {
                let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex);
                changed = true;
            }
            if changed {
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    0, 0, 0, 0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
        }
    }
}

/// Même chose pour une fenêtre secondaire (île, barre Now Playing) : style
/// outil, donc absente de la barre des tâches et d'Alt+Tab.
pub fn enforce_tool_window(title: &str) {
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    const WS_EX_APPWINDOW: isize = 0x0004_0000;
    const STRIP: isize = 0x00C0_0000 | 0x0004_0000 | 0x0008_0000;
    const WS_POPUP: isize = 0x8000_0000u32 as isize;
    if let Some(hwnd) = find_by_title(title) {
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let new_style = (style & !STRIP) | WS_POPUP;
            if new_style != style {
                let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, new_style);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    0, 0, 0, 0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let new_ex = (ex | WS_EX_TOOLWINDOW.0 as isize | WS_EX_NOACTIVATE) & !WS_EX_APPWINDOW;
            if new_ex != ex {
                let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex);
            }
        }
    }
}

pub fn foreground_is_ours() -> bool {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() {
            return false;
        }
        let mut pid: u32 = 0;
        let _ = GetWindowThreadProcessId(h, Some(&mut pid));
        pid == windows::Win32::System::Threading::GetCurrentProcessId()
    }
}

fn window_rect_str(h: HWND) -> String {
    unsafe {
        let mut r = windows::Win32::Foundation::RECT::default();
        let _ = GetWindowRect(h, &mut r);
        format!("{},{} {}x{}", r.left, r.top, r.right - r.left, r.bottom - r.top)
    }
}

pub fn is_minimized(title: &str) -> bool {
    match find_by_title(title) {
        Some(h) => {
            unsafe { windows::Win32::UI::WindowsAndMessaging::IsIconic(h).as_bool() }
        }
        None => false,
    }
}

pub fn restore_window(title: &str) {
    if let Some(h) = find_by_title(title) {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(
                h,
                windows::Win32::UI::WindowsAndMessaging::SW_RESTORE,
            );
        }
    }
}

pub fn restore_and_bottom(title: &str) {
    restore_window(title);
    send_to_bottom(title);
    if let Some(h) = find_by_title(title) {
        unsafe {
            let cx = GetSystemMetrics(SM_CXSCREEN);
            let cy = GetSystemMetrics(SM_CYSCREEN);
            let _ = SetWindowPos(h, find_window_ex(None, None, "Progman"), 0, 0, (cx - 1).max(1), cy, SWP_NOACTIVATE | SWP_NOOWNERZORDER);
            let _ = SetWindowPos(h, find_window_ex(None, None, "Progman"), 0, 0, cx, cy, SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW);
        }
    } else {
        embed_log(&format!("restore_and_bottom {} NOT FOUND by title", title));
    }
}

pub fn screen_size() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

/// Vrai si l'application au premier plan est en plein écran (couvre l'écran
/// principal) et n'est ni le bureau ni une de nos fenêtres. Sert à masquer la
/// barre Now Playing en jeu/vidéo plein écran.
pub fn foreground_is_fullscreen() -> bool {
    use windows::Win32::Foundation::RECT;
    unsafe {
        if foreground_is_ours() {
            return false;
        }
        let h = GetForegroundWindow();
        if h.0.is_null() {
            return false;
        }
        let mut cls = [0u16; 64];
        let n = GetClassNameW(h, &mut cls);
        if n > 0 {
            let name = String::from_utf16_lossy(&cls[..n as usize]);
            if name == "Progman" || name == "WorkerW" || name == "Shell_TrayWnd" {
                return false;
            }
        }
        let mut r = RECT::default();
        if GetWindowRect(h, &mut r).is_err() {
            return false;
        }
        let (sw, sh) = screen_size();
        r.left <= 0 && r.top <= 0 && r.right >= sw && r.bottom >= sh
    }
}

/// Signature écran au format legacy .NET (`WxH+L+T` par moniteur séparés par `|`),
/// identique aux clés `ResolutionPositions` du JSON importé (ex. "2560x1440+0+0").
pub fn screen_signature() -> String {
    use windows::core::BOOL;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
    };
    unsafe extern "system" fn cb(
        hmon: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        let parts = &mut *(lparam.0 as *mut Vec<String>);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let r = mi.rcMonitor;
            // Même format que le .NET : $"{Width}x{Height}+{Left}+{Top}".
            parts.push(format!(
                "{}x{}+{}+{}",
                r.right - r.left,
                r.bottom - r.top,
                r.left,
                r.top
            ));
        }
        BOOL(1)
    }
    let mut parts: Vec<String> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(cb),
            LPARAM(&mut parts as *mut _ as isize),
        );
    }
    if parts.is_empty() {
        let (w, h) = screen_size();
        parts.push(format!("{}x{}+0+0", w, h));
    }
    parts.join("|")
}

pub fn resize_window(title: &str, w: i32, h: i32) {
    if let Some(hw) = find_by_title(title) {
        unsafe {
            let _ = SetWindowPos(hw, find_window_ex(None, None, "Progman"), 0, 0, w.max(1), h.max(1), SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW);
        }
    }
}

pub fn describe_window(title: &str) -> String {
    match find_by_title(title) {
        Some(h) => {
            let mut cloaked: u32 = 0;
            unsafe {
                let _ = windows::Win32::Graphics::Dwm::DwmGetWindowAttribute(
                    h,
                    windows::Win32::Graphics::Dwm::DWMWA_CLOAKED,
                    &mut cloaked as *mut u32 as *mut std::ffi::c_void,
                    4,
                );
            }
            format!(
                "{} vis={} icon={} cloak={} rect={}",
                title,
                unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(h).as_bool() },
                unsafe { windows::Win32::UI::WindowsAndMessaging::IsIconic(h).as_bool() },
                cloaked,
                window_rect_str(h)
            )
        }
        None => format!("{} NOT FOUND", title),
    }
}

pub fn apply_no_minimize(title: &str) {
    if let Some(h) = find_by_title(title) {
        unsafe {
            let style = GetWindowLongPtrW(h, GWL_EXSTYLE);
            let _ = style;
            let cur = GetWindowLongPtrW(h, windows::Win32::UI::WindowsAndMessaging::GWL_STYLE);
            const WS_MINIMIZE: isize = 0x2000_0000;
            if cur & WS_MINIMIZE != 0 {
                let _ = SetWindowLongPtrW(h, windows::Win32::UI::WindowsAndMessaging::GWL_STYLE, cur & !WS_MINIMIZE);
            }
        }
    }
}

pub fn send_to_bottom(title: &str) {
    if let Some(hwnd) = find_by_title(title) {
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                find_window_ex(None, None, "Progman"),
                0, 0, 0, 0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
    }
}
// ---------- Immunité à Win+D / Win+M : sous-classement du WndProc ----------
// Win+D minimise toutes les fenêtres top-level via ShowWindow(SW_MINIMIZE).
// Le sous-classement bloque la minimisation (WM_SYSCOMMAND SC_MINIMIZE), réécrit
// le WINDOWPOS de minimisation (-32000,-32000) vers le dernier rect normal et
// avale WM_SIZE(SIZE_MINIMIZED), donc winit/eframe ne détruit jamais la surface.
use std::sync::atomic::{AtomicI32, AtomicIsize, Ordering};

const NHOOK: usize = 8;
static HOOK_HWND: [AtomicIsize; NHOOK] = [const { AtomicIsize::new(0) }; NHOOK];
static HOOK_PROC: [AtomicIsize; NHOOK] = [const { AtomicIsize::new(0) }; NHOOK];
static HOOK_RECT: [[AtomicI32; 4]; NHOOK] =
    [const { [AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0)] }; NHOOK];

unsafe extern "system" fn no_minimize_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, SetWindowPos, ShowWindowAsync, GWLP_WNDPROC, GWL_STYLE,
        SET_WINDOW_POS_FLAGS, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
        SWP_SHOWWINDOW, SW_SHOWNOACTIVATE, WINDOWPOS,
    };
    const WM_SYSCOMMAND: u32 = 0x0112;
    const WM_SIZE: u32 = 0x0005;
    const WM_WINDOWPOSCHANGING: u32 = 0x0046;
    const SC_MINIMIZE: usize = 0xF020;
    const WS_MINIMIZE: isize = 0x2000_0000;

    if msg == WM_SYSCOMMAND && (wp.0 & 0xFFF0) == SC_MINIMIZE {
        return windows::Win32::Foundation::LRESULT(0);
    }
    if msg == WM_SIZE && wp.0 == 1 {
        // SIZE_MINIMIZED : on annule et on ne transmet pas à winit.
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        if style & WS_MINIMIZE != 0 {
            let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, style & !WS_MINIMIZE);
        }
        let _ = ShowWindowAsync(hwnd, SW_SHOWNOACTIVATE);
        return windows::Win32::Foundation::LRESULT(0);
    }
    let mut slot: Option<usize> = None;
    for i in 0..NHOOK {
        if HOOK_HWND[i].load(Ordering::Relaxed) == hwnd.0 as isize {
            slot = Some(i);
            break;
        }
    }
    if msg == WM_WINDOWPOSCHANGING && lp.0 != 0 {
        let p = &mut *(lp.0 as *mut WINDOWPOS);
        let minimizing = p.x <= -30000 || p.y <= -30000;
        if minimizing {
            if let Some(i) = slot {
                let l = HOOK_RECT[i][0].load(Ordering::Relaxed);
                let t = HOOK_RECT[i][1].load(Ordering::Relaxed);
                let w = HOOK_RECT[i][2].load(Ordering::Relaxed);
                let h = HOOK_RECT[i][3].load(Ordering::Relaxed);
                if w > 0 && h > 0 {
                    p.x = l;
                    p.y = t;
                    p.cx = w;
                    p.cy = h;
                }
            }
            p.flags = SET_WINDOW_POS_FLAGS(p.flags.0 & !SWP_HIDEWINDOW.0);
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            if style & WS_MINIMIZE != 0 {
                let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, style & !WS_MINIMIZE);
            }
            if let Some(i) = slot {
                let l = HOOK_RECT[i][0].load(Ordering::Relaxed);
                let t = HOOK_RECT[i][1].load(Ordering::Relaxed);
                let w = HOOK_RECT[i][2].load(Ordering::Relaxed);
                let h = HOOK_RECT[i][3].load(Ordering::Relaxed);
                if w > 0 && h > 0 {
                    let _ = SetWindowPos(hwnd, None, l, t, w, h, SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW);
                }
            }
        } else if let Some(i) = slot {
            if p.cx > 0 && p.cy > 0 && (p.flags.0 & SWP_NOSIZE.0) == 0 {
                HOOK_RECT[i][0].store(p.x, Ordering::Relaxed);
                HOOK_RECT[i][1].store(p.y, Ordering::Relaxed);
                HOOK_RECT[i][2].store(p.cx, Ordering::Relaxed);
                HOOK_RECT[i][3].store(p.cy, Ordering::Relaxed);
            }
        }
    }
    let mut orig: isize = 0;
    if let Some(i) = slot {
        orig = HOOK_PROC[i].load(Ordering::Relaxed);
    }
    if orig != 0 {
        let f: unsafe extern "system" fn(
            HWND,
            u32,
            WPARAM,
            LPARAM,
        ) -> windows::Win32::Foundation::LRESULT = std::mem::transmute(orig);
        return f(hwnd, msg, wp, lp);
    }
    let _ = GWLP_WNDPROC;
    DefWindowProcW(hwnd, msg, wp, lp)
}

/// Installe le sous-classement anti-minimisation (Win+D / Win+M) sur une fenêtre.
pub fn install_no_minimize(title: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, GWLP_WNDPROC};
    let Some(hwnd) = find_by_title(title) else {
        return;
    };
    unsafe {
        if (0..NHOOK).any(|i| HOOK_HWND[i].load(Ordering::Relaxed) == hwnd.0 as isize) {
            return;
        }
        let Some(i) = (0..NHOOK).find(|&i| HOOK_HWND[i].load(Ordering::Relaxed) == 0) else {
            return;
        };
        let cur = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
        let mut r = windows::Win32::Foundation::RECT::default();
        if GetWindowRect(hwnd, &mut r).is_ok() && r.right > r.left && r.bottom > r.top {
            HOOK_RECT[i][0].store(r.left, Ordering::Relaxed);
            HOOK_RECT[i][1].store(r.top, Ordering::Relaxed);
            HOOK_RECT[i][2].store(r.right - r.left, Ordering::Relaxed);
            HOOK_RECT[i][3].store(r.bottom - r.top, Ordering::Relaxed);
        }
        HOOK_PROC[i].store(cur, Ordering::Relaxed);
        HOOK_HWND[i].store(hwnd.0 as isize, Ordering::Relaxed);
        let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, no_minimize_proc as *const () as isize);
    }
}
