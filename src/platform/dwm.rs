use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicUsize, Ordering};
use std::sync::Mutex;
use windows::core::PCWSTR;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClassNameW, GetForegroundWindow, GetSystemMetrics, GetWindowLongPtrW, GWL_STYLE, GetWindowRect, GetWindowThreadProcessId, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE,
    WS_EX_TOOLWINDOW,
    SM_CXSCREEN, SM_CYSCREEN,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOOWNERZORDER, SWP_SHOWWINDOW, SWP_NOZORDER,
};

pub fn cursor_pos() -> (f32, f32) {
    #[cfg(test)]
    if let Some(p) = TEST_CURSOR_OVERRIDE.with(|c| c.get()) {
        return p;
    }
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x as f32, p.y as f32)
}

/// Surcharge de curseur pour les tests headless qui dependent du survol
/// (evite qu'un vrai curseur pose sur un onglet de curtain fausse le test).
#[cfg(test)]
thread_local! {
    static TEST_CURSOR_OVERRIDE: std::cell::Cell<Option<(f32, f32)>> =
        const { std::cell::Cell::new(None) };
}
#[cfg(test)]
pub fn set_test_cursor(pos: Option<(f32, f32)>) {
    TEST_CURSOR_OVERRIDE.with(|c| c.set(pos));
}

/// Temps ecoule (ms) depuis la derniere entree clavier/souris de la session.
pub fn last_input_idle_ms() -> u64 {
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe {
        if !GetLastInputInfo(&mut info).as_bool() {
            return 0;
        }
        GetTickCount().wrapping_sub(info.dwTime) as u64
    }
}
/// Rectangle écran (x, y, w, h) d'une fenêtre par titre.
pub fn window_rect(title: &str) -> Option<(i32, i32, i32, i32)> {
    let h = find_by_title(title)?;
    let mut r = windows::Win32::Foundation::RECT::default();
    if unsafe { GetWindowRect(h, &mut r) }.is_err() {
        return None;
    }
    Some((r.left, r.top, r.right - r.left, r.bottom - r.top))
}

/// Bouton gauche de la souris enfoncé (état global Win32, fiable pendant un
/// drag même si le viewport de l'Island bouge sous le curseur).
pub fn left_button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 }
}

fn find_by_title(title: &str) -> Option<windows::Win32::Foundation::HWND> {
    let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let hwnd = unsafe { FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr())) }.ok()?;
    Some(hwnd)
}

/// Donne la barre des taches (Shell_TrayWnd) comme proprietaire a une fenetre
/// flottante : Windows place ainsi la fenetre dans la meme bande de z-order que
/// la taskbar et elle reste visible quand le menu Demarrer / la recherche
/// active la taskbar (un simple HWND_TOPMOST ne suffit pas face a cette bande).
pub fn adopt_taskbar_owner(title: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{GWLP_HWNDPARENT, HWND_TOPMOST};
    let Some(h) = find_by_title(title) else {
        return;
    };
    let cls: Vec<u16> = "Shell_TrayWnd".encode_utf16().chain(std::iter::once(0)).collect();
    let Ok(tray) = (unsafe { FindWindowW(PCWSTR(cls.as_ptr()), PCWSTR::null()) }) else {
        return;
    };
    if tray.0.is_null() {
        return;
    }
    unsafe {
        let cur = GetWindowLongPtrW(h, GWLP_HWNDPARENT);
        if cur != tray.0 as isize {
            let _ = SetWindowLongPtrW(h, GWLP_HWNDPARENT, tray.0 as isize);
            let _ = SetWindowPos(
                h,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
    }
}

pub fn log_line(msg: &str) {
    embed_log(msg);
}

pub fn has_window(title: &str) -> bool {
    find_by_title(title).is_some()
}

/// Place la fenetre hote 1x1 dans le coin bas-droit, sous la barre des taches.
pub fn park_host(title: &str) {
    if let Some(h) = find_by_title(title) {
        let (sw, sh) = screen_size();
        unsafe {
            let _ = SetWindowPos(
                h,
                None,
                (sw - 1).max(0),
                (sh - 1).max(0),
                1,
                1,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

fn embed_log(msg: &str) {
    use std::io::Write;
    let p = std::env::temp_dir().join("palisades_embed.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
        let _ = writeln!(f, "{}", msg);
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
    const WS_MINIMIZE: isize = 0x2000_0000u32 as isize;
    const WS_MAXIMIZE: isize = 0x0100_0000;
    const WS_EX_LAYERED: isize = 0x0008_0000;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    const WS_EX_APPWINDOW: isize = 0x0004_0000;
    if let Some(hwnd) = find_by_title(title) {
        unsafe {
            if title == "Palisades Overlay" {
                OVERLAY_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
            }
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let new_style = (style & !STRIP & !WS_MINIMIZE & !WS_MAXIMIZE) | WS_POPUP;
            let mut changed = false;
            if new_style != style {
                let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, new_style);
                changed = true;
            }
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            // WS_EX_LAYERED (sans WS_EX_TRANSPARENT) : sur AMD le driver peut
            // presenter OpenGL via une swapchain DXGI qui ignore l'alpha (fond
            // noir opaque) ; le style layered force le chemin bitblt compatible
            // DWM (SetLayeredWindowAttributes alpha 255 = pas de voile uniforme,
            // l'alpha par pixel de la surface reste utilise).
            // Pas de WS_EX_NOACTIVATE sur l'overlay : au clic on lui donne
            // explicitement le focus clavier (SetForegroundWindow) pour que la
            // saisie (renommage, raccourcis) ne parte pas dans une autre appli.
            let new_ex = (ex | WS_EX_LAYERED | WS_EX_TOOLWINDOW.0 as isize)
                & !WS_EX_NOACTIVATE
                & !WS_EX_APPWINDOW
                & !0x0000_0020isize;
            if new_ex != ex {
                let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex);
                changed = true;
            }
            let _ = windows::Win32::UI::WindowsAndMessaging::SetLayeredWindowAttributes(
                hwnd,
                windows::Win32::Foundation::COLORREF(0),
                255,
                windows::Win32::UI::WindowsAndMessaging::LWA_ALPHA,
            );
            // Windows 11 dessine une bordure DWM de 1 px (couleur d'accent) sur les
            // fenetres : sur l'overlay plein ecran elle apparait comme un tiret blanc
            // en haut de l'ecran. DWMWA_BORDER_COLOR = 34, DWMWA_COLOR_NONE = 0xFFFFFFFE.
            let no_border: u32 = 0xFFFF_FFFE;
            let _ = windows::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                hwnd,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(34),
                (&no_border as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            let no_round: u32 = 1; // DWMWCP_DONOTROUND
            let _ = windows::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                hwnd,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(33),
                (&no_round as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            // Sur cet overlay layered, une ligne blanche de 1 px reste dessinee tout
            // en haut de la fenetre (bordure/artefact DWM que DWMWA_BORDER_COLOR ne
            // retire pas). On decoupe la region Windows 1 px sous le bord haut : la
            // ligne disparait et on ne perd qu'une rangee de pixels invisible.
            if title == "Palisades Overlay" {
                let mut wr = windows::Win32::Foundation::RECT::default();
                if GetWindowRect(hwnd, &mut wr).is_ok() {
                    let w = wr.right - wr.left;
                    let h = wr.bottom - wr.top;
                    if w > 0 && h > 1 {
                        let rgn = windows::Win32::Graphics::Gdi::CreateRectRgn(0, 1, w, h);
                        if !rgn.0.is_null() {
                            let _ = windows::Win32::Graphics::Gdi::SetWindowRgn(
                                hwnd,
                                Some(rgn),
                                true,
                            );
                        }
                    }
                }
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
/// Retire la fenêtre de la barre des tâches (et donc son info-bulle de survol
/// « Palisades ... »). Windows peut la réinscrire brièvement quand un viewport
/// est réaffiché en sortant d'une appli plein écran.
fn delete_taskbar_tab(hwnd: HWND) {
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::{ITaskbarList, TaskbarList};
    unsafe {
        if let Ok(tb) = CoCreateInstance::<_, ITaskbarList>(&TaskbarList, None, CLSCTX_INPROC_SERVER) {
            let _ = tb.HrInit();
            let _ = tb.DeleteTab(hwnd);
        }
    }
}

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
            delete_taskbar_tab(hwnd);
            // Même artefact que l'overlay : Windows 11 dessine une ligne blanche
            // de 1 px en haut des fenêtres transparentes (bordure DWM/accent).
            let no_border: u32 = 0xFFFF_FFFE;
            let _ = windows::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                hwnd,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(34),
                (&no_border as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            let no_round: u32 = 1; // DWMWCP_DONOTROUND
            let _ = windows::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                hwnd,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(33),
                (&no_round as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
        }
        cut_top_line(title);
    }
}

static TOOL_RGN_W: [AtomicI32; 4] = [AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0)];
static TOOL_RGN_H: [AtomicI32; 4] = [AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0)];

#[repr(C)]
struct RgnBox {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetWindowRgn(hwnd: isize, hrgn: isize) -> i32;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateRectRgn(left: i32, top: i32, right: i32, bottom: i32) -> isize;
    fn GetRgnBox(hrgn: isize, rect: *mut RgnBox) -> i32;
    fn DeleteObject(obj: isize) -> i32;
}

/// Vérifie que la région courante de la fenêtre est bien celle qui découpe la
/// 1re rangée (0, 1, w, h). Windows peut perdre la région lors d'un
/// ShowWindow/SetWindowPos (Win+D, restack topmost, retour plein écran) : la
/// ligne blanche DWM réapparaissait alors malgré le mémo de taille.
fn window_rgn_cuts_top(hwnd: isize, w: i32, h: i32) -> bool {
    unsafe {
        let rgn = CreateRectRgn(0, 0, 0, 0);
        if rgn == 0 {
            return false;
        }
        let kind = GetWindowRgn(hwnd, rgn);
        let mut rc = RgnBox { left: 0, top: 0, right: 0, bottom: 0 };
        let ok = kind != 0
            && GetRgnBox(rgn, &mut rc) != 0
            && rc.left == 0
            && rc.top == 1
            && rc.right == w
            && rc.bottom == h;
        let _ = DeleteObject(rgn);
        ok
    }
}

/// Découpe la 1re rangée de pixels du haut de la fenêtre (Island, barre Now
/// Playing, menus popup) pour supprimer la ligne blanche DWM. Réapplique la
/// région dès que Windows l'a perdue ou que la taille change.
pub fn cut_top_line(title: &str) {
    let slot = match title {
        "Palisades Island" => 0,
        "Palisades Now Playing" => 1,
        "Palisades Island Menu" => 2,
        "Palisades Now Playing Menu" => 3,
        _ => return,
    };
    let Some(hwnd) = find_by_title(title) else {
        return;
    };
    unsafe {
        let mut wr = windows::Win32::Foundation::RECT::default();
        if GetWindowRect(hwnd, &mut wr).is_err() {
            return;
        }
        let w = wr.right - wr.left;
        let h = wr.bottom - wr.top;
        if w <= 0 || h <= 1 {
            return;
        }
        if TOOL_RGN_W[slot].load(Ordering::Relaxed) == w
            && TOOL_RGN_H[slot].load(Ordering::Relaxed) == h
            && window_rgn_cuts_top(hwnd.0 as isize, w, h)
        {
            return;
        }
        let rgn = windows::Win32::Graphics::Gdi::CreateRectRgn(0, 1, w, h);
        if !rgn.0.is_null() {
            let _ = windows::Win32::Graphics::Gdi::SetWindowRgn(hwnd, Some(rgn), true);
            TOOL_RGN_W[slot].store(w, Ordering::Relaxed);
            TOOL_RGN_H[slot].store(h, Ordering::Relaxed);
        }
    }
}

/// Donne le focus clavier à l'overlay sans le laisser remonter devant les
/// fenêtres : SetForegroundWindow (avec AttachThreadInput au thread au premier
/// plan, nécessaire depuis un clic sur une fenêtre non activée) puis remise au
/// fond du z-order (Progman) en gardant l'activation.
pub fn focus_keyboard() {
    use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
    let Some(hwnd) = find_by_title("Palisades Overlay") else {
        return;
    };
    unsafe {
        let fg = GetForegroundWindow();
        let our_thread = GetCurrentThreadId();
        let fg_thread = if fg.0.is_null() {
            0
        } else {
            GetWindowThreadProcessId(fg, None)
        };
        let attached = fg_thread != 0
            && fg_thread != our_thread
            && AttachThreadInput(our_thread, fg_thread, true).as_bool();
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(hwnd));
        if attached {
            let _ = AttachThreadInput(our_thread, fg_thread, false);
        }
        // Replacer l'overlay juste au-dessus du bureau (Progman/WorkerW) et
        // l'Ambient juste derriere lui. HWND_BOTTOM le passait sous Progman
        // quand Win+D remonte le bureau (Show Desktop) : overlay masque.
        stack_overlay_above_desktop();
    }
}

/// Fenetre hote des icones du bureau : Progman (Win11 24H2+) ou le WorkerW
/// visible qui contient SHELLDLL_DefView (Win10 / Win11 plus ancien).
fn desktop_icons_host_window() -> Option<HWND> {
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW};
    let wide = |s: &str| {
        s.encode_utf16()
            .chain(std::iter::once(0))
            .collect::<Vec<u16>>()
    };
    let progman_cls = wide("Progman");
    let defview_cls = wide("SHELLDLL_DefView");
    let worker_cls = wide("WorkerW");
    unsafe {
        let progman = FindWindowW(PCWSTR(progman_cls.as_ptr()), PCWSTR::null())
            .ok()
            .filter(|h| !h.0.is_null());
        if let Some(p) = progman {
            if let Ok(dv) = FindWindowExW(
                Some(p),
                None,
                PCWSTR(defview_cls.as_ptr()),
                PCWSTR::null(),
            ) {
                if !dv.0.is_null() {
                    return Some(p);
                }
            }
        }
        let mut worker = HWND::default();
        for _ in 0..64 {
            match FindWindowExW(
                None,
                Some(worker),
                PCWSTR(worker_cls.as_ptr()),
                PCWSTR::null(),
            ) {
                Ok(next) if !next.0.is_null() => {
                    worker = next;
                    if let Ok(dv) = FindWindowExW(
                        Some(worker),
                        None,
                        PCWSTR(defview_cls.as_ptr()),
                        PCWSTR::null(),
                    ) {
                        if !dv.0.is_null() {
                            return Some(worker);
                        }
                    }
                }
                _ => break,
            }
        }
        progman
    }
}

/// Place `Palisades Overlay` juste au-dessus de la fenetre du bureau et
/// `Palisades Ambient Overlay` juste derriere l'overlay, sous toutes les
/// autres fenetres. Contrairement a HWND_BOTTOM, reste visible quand Win+D
/// (Show Desktop) remonte Progman/WorkerW au-dessus des fenetres normales.
pub fn stack_overlay_above_desktop() {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindow, GW_HWNDNEXT, GW_HWNDPREV};
    let Some(ov) = find_by_title("Palisades Overlay") else {
        return;
    };
    let Some(host) = desktop_icons_host_window() else {
        // Repli : comportement precedent si le bureau n'est pas identifiable.
        unsafe {
            let _ = SetWindowPos(
                ov,
                Some(windows::Win32::UI::WindowsAndMessaging::HWND_BOTTOM),
                0, 0, 0, 0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
        keep_ambient_behind_overlay();
        return;
    };
    let amb = find_by_title("Palisades Ambient Overlay");
    unsafe {
        let above_host = GetWindow(host, GW_HWNDPREV)
            .ok()
            .filter(|h| !h.0.is_null());
        let mut moved = false;
        // Deja en place avec l'Ambient intercale (overlay > ambient > bureau) ?
        let ambient_interleaved = match (amb, above_host) {
            (Some(a), Some(above)) if above == a => GetWindow(a, GW_HWNDPREV)
                .ok()
                .filter(|h| !h.0.is_null())
                == Some(ov),
            (None, Some(above)) if above == ov => true,
            _ => false,
        };
        // Toujours coller l'overlay juste au-dessus du bureau, que le bureau
        // soit au fond (fenetres normales par-dessus) ou remonte par Win+D
        // (bureau en haut de la bande normale, sous les fenetres topmost).
        // SetWindowPos(ov, above_host) insere ov derriere above_host, donc
        // entre above_host et le bureau ; above_host topmost (barre des taches)
        // => ov en haut de la bande non-topmost, au-dessus du bureau remonte.
        if !ambient_interleaved && above_host != Some(ov) {
            let insert = above_host.unwrap_or(
                windows::Win32::UI::WindowsAndMessaging::HWND_TOP,
            );
            let _ = SetWindowPos(
                ov,
                Some(insert),
                0, 0, 0, 0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
            moved = true;
        }
        if let Some(a) = amb {
            let below_ov = GetWindow(ov, GW_HWNDNEXT)
                .ok()
                .filter(|h| !h.0.is_null());
            if below_ov != Some(a) {
                let _ = SetWindowPos(
                    a,
                    Some(ov),
                    0, 0, 0, 0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                );
                moved = true;
            }
        }
        if moved {
            embed_log(&format!(
                "stack_overlay_above_desktop: overlay replace au-dessus du bureau (host=0x{:X}, above_host={:?})",
                host.0 as usize,
                above_host.map(|h| h.0 as usize)
            ));
        }
    }
}

/// Remet nos fenetres flottantes always-on-top (barre Now Playing, menu,
/// Island) au-dessus de la taskbar apres Win+D : Show Desktop remonte la
/// taskbar dans la bande topmost, au-dessus de nos viewports.
pub fn raise_floating_windows() {
    use windows::Win32::UI::WindowsAndMessaging::{IsWindowVisible, HWND_TOPMOST};
    const TITLES: [&str; 4] = [
        "Palisades Now Playing",
        "Palisades Now Playing Menu",
        "Palisades Island",
        "Palisades Island Menu",
    ];
    for title in TITLES {
        if let Some(h) = find_by_title(title) {
            unsafe {
                if IsWindowVisible(h).as_bool() {
                    let _ = SetWindowPos(
                        h,
                        Some(HWND_TOPMOST),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                    );
                }
            }
        }
    }
}

/// Reinsere la fenetre Ambient opaque dediee juste derriere l'overlay
/// (`Palisades Ambient Overlay` apres `Palisades Overlay` dans le z-order).
/// A appeler apres tout envoi de l'overlay au fond (focus, Win+D, resize).
pub fn keep_ambient_behind_overlay() {
    let Some(ov) = find_by_title("Palisades Overlay") else {
        return;
    };
    let Some(amb) = find_by_title("Palisades Ambient Overlay") else {
        return;
    };
    unsafe {
        let _ = SetWindowPos(
            amb,
            Some(ov),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
}

/// Ramène une fenêtre au premier plan et lui donne le focus clavier (dashboard
/// ouvert depuis « Edit Properties » sur l'overlay/menus). Restaure si minimisée.
pub fn focus_window(title: &str) {
    use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows::Win32::UI::WindowsAndMessaging::{
        IsIconic, SetForegroundWindow, ShowWindowAsync, SW_RESTORE,
    };
    let Some(hwnd) = find_by_title(title) else {
        return;
    };
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindowAsync(hwnd, SW_RESTORE);
        }
        let fg = GetForegroundWindow();
        let our_thread = GetCurrentThreadId();
        let fg_thread = if fg.0.is_null() {
            0
        } else {
            GetWindowThreadProcessId(fg, None)
        };
        let attached = fg_thread != 0
            && fg_thread != our_thread
            && AttachThreadInput(our_thread, fg_thread, true).as_bool();
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(hwnd));
        if attached {
            let _ = AttachThreadInput(our_thread, fg_thread, false);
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
    if title == "Palisades Overlay" {
        if let Some(h) = find_by_title(title) {
            unsafe {
                let cx = GetSystemMetrics(SM_CXSCREEN);
                let cy = (GetSystemMetrics(SM_CYSCREEN) - 1).max(1);
                let _ = SetWindowPos(
                    h, None, 0, 0, (cx - 1).max(1), cy,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
                );
                let _ = SetWindowPos(
                    h, None, 0, 0, cx, cy,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
                );
            }
        } else {
            embed_log(&format!("restore_and_bottom {} NOT FOUND by title", title));
        }
        stack_overlay_above_desktop();
        return;
    }
    send_to_bottom(title);
    if let Some(h) = find_by_title(title) {
        unsafe {
            let cx = GetSystemMetrics(SM_CXSCREEN);
            let cy = (GetSystemMetrics(SM_CYSCREEN) - 1).max(1);
            let _ = SetWindowPos(
                h, None, 0, 0, (cx - 1).max(1), cy,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
            );
            let _ = SetWindowPos(
                h, None, 0, 0, cx, cy,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
            );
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
/// Nom de l'exécutable (minuscule, sans chemin) propriétaire d'une fenêtre.
fn window_process_exe(hwnd: HWND) -> String {
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    unsafe {
        let mut pid = 0u32;
        let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return String::new();
        }
        let Ok(proc) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            proc,
            PROCESS_NAME_FORMAT(0),
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = windows::Win32::Foundation::CloseHandle(proc);
        if !ok {
            return String::new();
        }
        let s = String::from_utf16_lossy(&buf[..len as usize]);
        s.rsplit(['\\', '/'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
    }
}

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
        if unsafe { windows::Win32::UI::WindowsAndMessaging::IsIconic(h).as_bool() } {
            return false;
        }
        let mut cls = [0u16; 64];
        let n = GetClassNameW(h, &mut cls);
        if n > 0 {
            let name = String::from_utf16_lossy(&cls[..n as usize]);
            if name == "Progman"
                || name == "WorkerW"
                || name == "Shell_TrayWnd"
                || name == "Shell_SecondaryTrayWnd"
                || name == "XamlExplorerHostIslandWindow"
            {
                return false;
            }
        }
        // Le menu Démarrer / la recherche / le centre de notifications sont
        // des fenêtres plein écran du shell : ne pas les confondre avec une
        // appli plein écran (sinon la barre Now Playing disparaît à l'ouverture
        // du menu Démarrer).
        let exe = window_process_exe(h);
        if matches!(
            exe.as_str(),
            "startmenuexperiencehost.exe"
                | "searchhost.exe"
                | "shellexperiencehost.exe"
                | "startui.exe"
                | "textinputhost.exe"
        ) {
            return false;
        }
        let mut r = RECT::default();
        if GetWindowRect(h, &mut r).is_err() {
            return false;
        }
        let (sw, sh) = screen_size();
        r.left <= 0 && r.top <= 0 && r.right >= sw && r.bottom >= sh
    }
}

/// Bas de la zone de travail du moniteur principal (hors barre des tâches),
/// en pixels physiques. Comme `Screen.WorkingArea.Bottom` du .NET, utilisé pour
/// ancrer les curtains `BottomToTop` au-dessus de la barre des tâches.
pub fn work_area_bottom() -> i32 {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    let mut r = RECT::default();
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut r as *mut RECT as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    if r.bottom > 0 {
        r.bottom
    } else {
        screen_size().1
    }
}

/// Signature écran au format legacy .NET (`WxH+L+T` par moniteur séparés par `|`),
/// identique aux clés `ResolutionPositions` du JSON importé (ex. "2560x1440+0+0").
/// Hauteur (px physiques) de la barre des taches en bas du moniteur principal,
/// deduite de la zone de travail et des bornes du moniteur principal : fiable
/// en multi-ecrans et a tout taux DPI. 0 si barre absente / masquee.
pub fn taskbar_height_px() -> i32 {
    let (_, py, _, ph) = primary_bounds();
    let wb = work_area_bottom();
    let h = (py + ph - wb).max(0);
    if h < ph / 3 { h } else { 0 }
}

/// Liste des moniteurs (x, y, largeur, hauteur en pixels physiques).
/// Rectangles des moniteurs (x, y, w, h, primary) en pixels physiques.
pub fn monitors_with_primary() -> Vec<(i32, i32, i32, i32, bool)> {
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
        let out = &mut *(lparam.0 as *mut Vec<(i32, i32, i32, i32, bool)>);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let r = mi.rcMonitor;
            out.push((
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                (mi.dwFlags & 1) != 0, // MONITORINFOF_PRIMARY
            ));
        }
        BOOL(1)
    }
    let mut out: Vec<(i32, i32, i32, i32, bool)> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(cb), LPARAM(&mut out as *mut _ as isize));
    }
    if out.is_empty() {
        let (w, h) = screen_size();
        out.push((0, 0, w, h, true));
    }
    out
}

pub fn monitors() -> Vec<(i32, i32, i32, i32)> {
    monitors_with_primary()
        .into_iter()
        .map(|(x, y, w, h, _)| (x, y, w, h))
        .collect()
}

/// Plus grand rectangle couvrant tous les moniteurs (pixels physiques).
/// Fonction pure (testable sans Win32).
pub fn union_bounds(mons: &[(i32, i32, i32, i32, bool)]) -> (i32, i32, i32, i32) {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for &(x, y, w, h, _) in mons {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + w);
        max_y = max_y.max(y + h);
    }
    if min_x == i32::MAX {
        let (w, h) = screen_size();
        return (0, 0, w, h);
    }
    (min_x, min_y, max_x - min_x, max_y - min_y)
}

/// Bureau virtuel multi-ecrans : (left, top, width, height) physiques.
pub fn virtual_desktop() -> (i32, i32, i32, i32) {
    union_bounds(&monitors_with_primary())
}

/// Rectangle du moniteur principal (pixels physiques).
pub fn primary_bounds() -> (i32, i32, i32, i32) {
    let mons = monitors_with_primary();
    if let Some((x, y, w, h, _)) = mons.iter().find(|m| m.4).copied() {
        return (x, y, w, h);
    }
    if let Some((x, y, w, h, _)) = mons.first().copied() {
        return (x, y, w, h);
    }
    let (w, h) = screen_size();
    (0, 0, w, h)
}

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

#[cfg(test)]
mod tests {
    use super::union_bounds;

    #[test]
    fn union_of_monitors_covers_virtual_desktop() {
        let mons = [
            (0, 0, 2560, 1440, true),
            (2560, 0, 1920, 1080, false),
        ];
        assert_eq!(union_bounds(&mons), (0, 0, 4480, 1440));

        // Moniteur secondaire a gauche / plus haut : l'origine devient negative.
        let mons = [
            (-1920, -200, 1920, 1080, false),
            (0, 0, 2560, 1440, true),
        ];
        assert_eq!(union_bounds(&mons), (-1920, -200, 4480, 1640));
    }

    #[test]
    fn virtual_monitors_include_primary_flag() {
        let mons = super::monitors_with_primary();
        assert!(!mons.is_empty());
        assert!(mons.iter().any(|m| m.4), "au moins un moniteur principal");
        let (l, t, w, h) = super::virtual_desktop();
        assert!(w > 0 && h > 0);
        for (x, y, mw, mh, _) in mons {
            assert!(x >= l && y >= t && x + mw <= l + w && y + mh <= t + h);
        }
    }
}

pub fn resize_window(title: &str, w: i32, h: i32) {
    set_window_rect(title, 0, 0, w, h);
}

pub fn set_window_rect(title: &str, x: i32, y: i32, w: i32, h: i32) {
    if let Some(hw) = find_by_title(title) {
        unsafe {
            let flags = if title == "Palisades Overlay" {
                // Le z-order est pose ensuite (juste au-dessus du bureau) pour
                // rester visible meme quand Win+D a remonte Progman.
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW
            } else {
                SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW
            };
            let insert = if title == "Palisades Overlay" {
                None
            } else {
                Some(windows::Win32::UI::WindowsAndMessaging::HWND_BOTTOM)
            };
            let _ = SetWindowPos(hw, insert, x, y, w.max(1), h.max(1), flags);
        }
        if title == "Palisades Overlay" {
            stack_overlay_above_desktop();
        }
    }
}

pub fn send_to_bottom(title: &str) {
    if title == "Palisades Overlay" {
        stack_overlay_above_desktop();
        return;
    }
    if let Some(hwnd) = find_by_title(title) {
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(windows::Win32::UI::WindowsAndMessaging::HWND_BOTTOM),
                0, 0, 0, 0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
    }
}

// ---------- Détection de minimisation + clic-traversant sans WS_EX_LAYERED ----------

static MINIMIZE_EVENT: AtomicBool = AtomicBool::new(false);
static MOUSE_PASSTHROUGH: AtomicBool = AtomicBool::new(false);
static HOTKEY_EVENTS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Identifiants des hotkeys globaux reçus (WM_HOTKEY) depuis le dernier appel.
pub fn take_hotkey_events() -> Vec<u32> {
    match HOTKEY_EVENTS.lock() {
        Ok(mut v) => std::mem::take(&mut *v),
        Err(_) => Vec::new(),
    }
}

/// Vrai si Win+D/Win+M a minimisé une de nos fenêtres (consommé par la boucle UI).
pub fn take_minimize_event() -> bool {
    MINIMIZE_EVENT.swap(false, Ordering::Relaxed)
}

/// Vrai si la fenetre au premier plan a change (Win+D / Show Desktop remonte
/// Progman sans envoyer de message a l'overlay : il faut replacer l'overlay
/// au-dessus du bureau tout de suite, pas au prochain tick de 2 s).
static FOREGROUND_EVENT: AtomicBool = AtomicBool::new(false);
static FOREGROUND_HOOK: AtomicIsize = AtomicIsize::new(0);
/// Le shell (menu Demarrer, recherche, barre des taches) a affiche/masque une
/// fenetre : il a pu repasser au-dessus de nos viewports topmost.
static SHELL_ZORDER_EVENT: AtomicBool = AtomicBool::new(false);
static SHELL_ZORDER_HOOK: AtomicIsize = AtomicIsize::new(0);

pub fn take_foreground_event() -> bool {
    FOREGROUND_EVENT.swap(false, Ordering::Relaxed)
}

pub fn take_shell_zorder_event() -> bool {
    SHELL_ZORDER_EVENT.swap(false, Ordering::Relaxed)
}

unsafe extern "system" fn shell_zorder_proc(
    _hook: windows::Win32::UI::Accessibility::HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    use windows::Win32::UI::WindowsAndMessaging::{EVENT_OBJECT_HIDE, EVENT_OBJECT_SHOW};
    if event != EVENT_OBJECT_SHOW && event != EVENT_OBJECT_HIDE {
        return;
    }
    if id_object != 0 || id_child != 0 || hwnd.0.is_null() {
        return;
    }
    let mut cls = [0u16; 64];
    let n = GetClassNameW(hwnd, &mut cls);
    if n <= 0 {
        return;
    }
    let name = String::from_utf16_lossy(&cls[..n as usize]);
    if matches!(
        name.as_str(),
        "Windows.UI.Core.CoreWindow"
            | "XamlExplorerHostIslandWindow"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "MultitaskingViewFrame"
    ) {
        SHELL_ZORDER_EVENT.store(true, Ordering::Relaxed);
        wake_ui();
    }
}

unsafe extern "system" fn foreground_event_proc(
    _hook: windows::Win32::UI::Accessibility::HWINEVENTHOOK,
    event: u32,
    _hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if event == windows::Win32::UI::WindowsAndMessaging::EVENT_SYSTEM_FOREGROUND {
        FOREGROUND_EVENT.store(true, Ordering::Relaxed);
        // Poste le message de reveil (pas d'appel egui depuis ce callback).
        wake_ui();
    }
}

/// Installe l'ecoute des changements de fenetre au premier plan (idempotent).
pub fn install_foreground_hook() {
    use windows::Win32::UI::Accessibility::SetWinEventHook;
    use windows::Win32::UI::WindowsAndMessaging::{
        EVENT_OBJECT_HIDE, EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND, WINEVENT_OUTOFCONTEXT,
    };
    unsafe {
        if FOREGROUND_HOOK.load(Ordering::Relaxed) == 0 {
            let hook = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(foreground_event_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            );
            if !hook.0.is_null() {
                FOREGROUND_HOOK.store(hook.0 as isize, Ordering::Relaxed);
            }
        }
        if SHELL_ZORDER_HOOK.load(Ordering::Relaxed) == 0 {
            let hook = SetWinEventHook(
                EVENT_OBJECT_SHOW,
                EVENT_OBJECT_HIDE,
                None,
                Some(shell_zorder_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            );
            if !hook.0.is_null() {
                SHELL_ZORDER_HOOK.store(hook.0 as isize, Ordering::Relaxed);
            }
        }
    }
}

/// Active/désactive le clic-traversant via WM_NCHITTEST (HTTRANSPARENT).
/// Le style WS_EX_LAYERED de l'overlay n'est pas retire : il est necessaire a
/// la transparence OpenGL (chemin DXGI AMD) et n'empeche pas HTTRANSPARENT.
pub fn set_mouse_passthrough(v: bool) {
    MOUSE_PASSTHROUGH.store(v, Ordering::Relaxed);
}

const NHOOK: usize = 16;
static HOOK_HWND: [AtomicIsize; NHOOK] = [const { AtomicIsize::new(0) }; NHOOK];
static HOOK_PROC: [AtomicIsize; NHOOK] = [const { AtomicIsize::new(0) }; NHOOK];
static HOOK_RECT: [[AtomicI32; 4]; NHOOK] =
    [const { [AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0)] }; NHOOK];
/// HWND de l'overlay : seul lui recoit HTTRANSPARENT (l'ile et la barre restent cliquables).
static OVERLAY_HWND: AtomicIsize = AtomicIsize::new(0);
/// HWND de la fenetre hote (toujours vivante, meme en mode Performance).
static HOST_HWND: AtomicIsize = AtomicIsize::new(0);

/// Sous-classement : bloque la minimisation (Win+D/Win+M) sans detruire la
/// surface GL, et renvoie HTTRANSPARENT sur l'overlay en mode passe-through.
unsafe extern "system" fn minimize_watch_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, ShowWindowAsync, GWLP_WNDPROC, GWL_STYLE, SET_WINDOW_POS_FLAGS,
        SWP_HIDEWINDOW, SW_SHOWNOACTIVATE, WINDOWPOS,
    };
    const WM_NCHITTEST: u32 = 0x0084;
    const WM_HOTKEY: u32 = 0x0312;
    const WM_SYSCOMMAND: u32 = 0x0112;
    const MOUSE_WAKE_MSG: u32 = 0x8000 + 0x51;
    const WM_SIZE: u32 = 0x0005;
    const WM_WINDOWPOSCHANGING: u32 = 0x0046;
    const SC_MINIMIZE: usize = 0xF020;
    const WS_MINIMIZE: isize = 0x2000_0000;

    if msg == WM_NCHITTEST
        && MOUSE_PASSTHROUGH.load(Ordering::Relaxed)
        && hwnd.0 as isize == OVERLAY_HWND.load(Ordering::Relaxed)
    {
        return LRESULT(-1);
    }
    // L'overlay est clique sur tout le bureau : ne jamais l'activer ni le faire
    // remonter dans le z-order au clic (il doit rester derriere les fenetres).
    if msg == 0x0021 && hwnd.0 as isize == OVERLAY_HWND.load(Ordering::Relaxed) {
        return LRESULT(3); // MA_NOACTIVATE
    }
    if msg == WM_HOTKEY {
        if let Ok(mut v) = HOTKEY_EVENTS.lock() {
            v.push(wp.0 as u32);
        }
        if let Some(ctx) = MOUSE_WAKE_CTX.get() {
            ctx.request_repaint();
        }
        return LRESULT(0);
    }
    if msg == MOUSE_WAKE_MSG {
        MOUSE_WAKE_PENDING.store(false, Ordering::Relaxed);
        if let Some(ctx) = MOUSE_WAKE_CTX.get() {
            ctx.request_repaint();
        }
        return LRESULT(0);
    }
    if msg == WM_SYSCOMMAND && (wp.0 & 0xFFF0) == SC_MINIMIZE {
        MINIMIZE_EVENT.store(true, Ordering::Relaxed);
        embed_log("minimize hook: WM_SYSCOMMAND SC_MINIMIZE annule");
        return LRESULT(0);
    }
    if msg == WM_SIZE && wp.0 == 1 {
        // SIZE_MINIMIZED : on annule et on ne transmet pas a winit.
        MINIMIZE_EVENT.store(true, Ordering::Relaxed);
        embed_log("minimize hook: WM_SIZE(SIZE_MINIMIZED) annule");
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        if style & WS_MINIMIZE != 0 {
            let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, style & !WS_MINIMIZE);
        }
        let _ = ShowWindowAsync(hwnd, SW_SHOWNOACTIVATE);
        return LRESULT(0);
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
            MINIMIZE_EVENT.store(true, Ordering::Relaxed);
            embed_log("minimize hook: WINDOWPOS -32000 redirige vers le rect normal");
        } else if let Some(i) = slot {
            if p.cx > 0 && p.cy > 0 && (p.flags.0 & windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE.0) == 0 {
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
        ) -> LRESULT = std::mem::transmute(orig);
        return f(hwnd, msg, wp, lp);
    }
    let _ = GWLP_WNDPROC;
    DefWindowProcW(hwnd, msg, wp, lp)
}

/// Installe le sous-classement anti-minimisation + clic-traversant sur une fenêtre.
pub fn install_no_minimize(title: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, GWLP_WNDPROC};
    let Some(hwnd) = find_by_title(title) else {
        return;
    };
    unsafe {
        if (0..NHOOK).any(|i| HOOK_HWND[i].load(Ordering::Relaxed) == hwnd.0 as isize) {
            return;
        }
        // Reutilise un slot libre ou dont la fenetre n'existe plus (viewport recree).
        let Some(i) = (0..NHOOK).find(|&i| {
            let h = HOOK_HWND[i].load(Ordering::Relaxed);
            h == 0
                || !windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(HWND(
                    h as *mut core::ffi::c_void,
                )))
                .as_bool()
        }) else {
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
        if title == "Palisades Overlay" {
            OVERLAY_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
        }
        if title == "Palisades Host" {
            HOST_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
        }
        let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, minimize_watch_proc as *const () as isize);
    }
}

// ---------- Reveil evenementiel sur survol des zones interactives ----------
// Remplace le polling 100 ms en passthrough : un hook souris bas niveau (execute
// sur le thread UI pendant la pompe a messages, cout nul au repos) compare le
// curseur aux rectangles interactifs publies par l'overlay et ne demande un
// repaint que lorsque le mode clic-traversant doit basculer (entree/sortie d'un
// container, gadget, onglet curtain ou menu).

const MAX_HIT_RECTS: usize = 64;
static HIT_RECTS: [[AtomicI32; 4]; MAX_HIT_RECTS] =
    [const { [AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0)] }; MAX_HIT_RECTS];
static HIT_COUNT: AtomicUsize = AtomicUsize::new(0);
static MOUSE_WAKE_CTX: std::sync::OnceLock<egui::Context> = std::sync::OnceLock::new();
static MOUSE_WAKE_PENDING: AtomicBool = AtomicBool::new(false);
static WHEEL_DELTA_ACCUM: AtomicI32 = AtomicI32::new(0);
const MOUSE_WAKE_MSG: u32 = 0x8000 + 0x51;

/// Récupère et remet à zéro la molette accumulée par le hook souris global
/// (fonctionne même quand la fenêtre îlot n'a pas le focus clavier).
pub fn take_wheel_delta() -> i32 {
    WHEEL_DELTA_ACCUM.swap(0, Ordering::Relaxed)
}

/// Publie les rectangles interactifs ecran (pixels physiques, x1/y1/x2/y2)
/// pour le hook souris. Appele a chaque frame overlay (quelques stores atomiques).
pub fn set_interactive_rects(rects: &[(i32, i32, i32, i32)]) {
    let n = rects.len().min(MAX_HIT_RECTS);
    for (i, r) in rects.iter().take(n).enumerate() {
        HIT_RECTS[i][0].store(r.0, Ordering::Relaxed);
        HIT_RECTS[i][1].store(r.1, Ordering::Relaxed);
        HIT_RECTS[i][2].store(r.2, Ordering::Relaxed);
        HIT_RECTS[i][3].store(r.3, Ordering::Relaxed);
    }
    HIT_COUNT.store(n, Ordering::Release);
}

fn point_in_interactive(x: i32, y: i32) -> bool {
    let n = HIT_COUNT.load(Ordering::Acquire).min(MAX_HIT_RECTS);
    for i in 0..n {
        let x1 = HIT_RECTS[i][0].load(Ordering::Relaxed);
        let y1 = HIT_RECTS[i][1].load(Ordering::Relaxed);
        let x2 = HIT_RECTS[i][2].load(Ordering::Relaxed);
        let y2 = HIT_RECTS[i][3].load(Ordering::Relaxed);
        if x >= x1 && x <= x2 && y >= y1 && y <= y2 {
            return true;
        }
    }
    false
}

unsafe extern "system" fn mouse_ll_proc(
    code: i32,
    wp: WPARAM,
    lp: LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, MSLLHOOKSTRUCT};
    const WM_MOUSEMOVE: usize = 0x0200;
    const WM_MOUSEWHEEL: usize = 0x020A;
    const WM_LBUTTONDOWN: usize = 0x0201;
    const WM_LBUTTONUP: usize = 0x0202;
    const WM_RBUTTONDOWN: usize = 0x0204;
    const WM_RBUTTONUP: usize = 0x0205;
    const WM_MBUTTONDOWN: usize = 0x0207;
    const WM_MBUTTONUP: usize = 0x0208;
    const WM_XBUTTONDOWN: usize = 0x020B;
    const WM_XBUTTONUP: usize = 0x020C;
    if code >= 0 && lp.0 != 0 {
        let msg = wp.0;
        match msg {
            WM_LBUTTONDOWN | WM_LBUTTONUP => {
                crate::platform::hotkeys::mouse_button_event(
                    "MouseLeft",
                    msg == WM_LBUTTONDOWN,
                );
            }
            WM_RBUTTONDOWN | WM_RBUTTONUP => {
                crate::platform::hotkeys::mouse_button_event(
                    "MouseRight",
                    msg == WM_RBUTTONDOWN,
                );
            }
            WM_MBUTTONDOWN | WM_MBUTTONUP => {
                crate::platform::hotkeys::mouse_button_event(
                    "MouseMiddle",
                    msg == WM_MBUTTONDOWN,
                );
            }
            WM_XBUTTONDOWN | WM_XBUTTONUP => {
                let info = &*(lp.0 as *const MSLLHOOKSTRUCT);
                let xbtn = (info.mouseData >> 16) & 0xFFFF;
                let token = if xbtn == 1 { "Mouse4" } else { "Mouse5" };
                crate::platform::hotkeys::mouse_button_event(token, msg == WM_XBUTTONDOWN);
            }
            _ => {}
        }
    }
    if code >= 0 && wp.0 == WM_MOUSEWHEEL && lp.0 != 0 {
        let info = &*(lp.0 as *const MSLLHOOKSTRUCT);
        let delta = ((info.mouseData >> 16) as i16) as i32;
        WHEEL_DELTA_ACCUM.fetch_add(delta, Ordering::Relaxed);
        // Réveille l'overlay pour consommer la molette tout de suite (sinon la
        // frame suivante peut arriver jusqu'à 2 s plus tard).
        let ov = OVERLAY_HWND.load(Ordering::Relaxed);
        if ov != 0 {
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                Some(HWND(ov as *mut core::ffi::c_void)),
                MOUSE_WAKE_MSG,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }
    if code >= 0 && wp.0 == WM_MOUSEMOVE && lp.0 != 0 {
        let info = &*(lp.0 as *const MSLLHOOKSTRUCT);
        let inside = point_in_interactive(info.pt.x, info.pt.y);
        let passthrough = MOUSE_PASSTHROUGH.load(Ordering::Relaxed);
        // L'overlay est interactif sur tout l'ecran (couche bureau : trace de
        // rectangle + icones) : plus aucune bascule passthrough a reveiller.
        // On ne reveille que si un passthrough actif doit etre leve en entrant
        // dans une zone interactive.
        if passthrough && inside && !foreground_is_fullscreen() {
            // Ne jamais toucher au Context egui depuis ce hook (lock possible
            // pendant un rendu) : on poste un message non bloquant a l'overlay.
            if !MOUSE_WAKE_PENDING.swap(true, Ordering::Relaxed) {
                let ov = OVERLAY_HWND.load(Ordering::Relaxed);
                if ov != 0 {
                    let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                        Some(HWND(ov as *mut core::ffi::c_void)),
                        MOUSE_WAKE_MSG,
                        WPARAM(0),
                        LPARAM(0),
                    );
                } else {
                    MOUSE_WAKE_PENDING.store(false, Ordering::Relaxed);
                }
            }
        }
    }
    CallNextHookEx(None, code, wp, lp)
}

/// Reveille la boucle UI (depuis le hook clavier global ou un worker) sans
/// toucher au Context egui : poste le meme message que le hook souris.
pub fn wake_ui() {
    unsafe {
        let valid = |h: isize| {
            h != 0
                && windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(HWND(
                    h as *mut core::ffi::c_void,
                )))
                .as_bool()
        };
        let mut target = OVERLAY_HWND.load(Ordering::Relaxed);
        if !valid(target) {
            target = HOST_HWND.load(Ordering::Relaxed);
        }
        if !valid(target) {
            target = find_by_title("Palisades Host").map(|h| h.0 as isize).unwrap_or(0);
        }
        if valid(target) {
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                Some(HWND(target as *mut core::ffi::c_void)),
                MOUSE_WAKE_MSG,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }
}

/// Fenetre cible pour les notifications bulles (icone tray de l'application).
pub fn notify_hwnd() -> Option<HWND> {
    unsafe {
        let valid = |h: isize| {
            h != 0
                && windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(HWND(
                    h as *mut core::ffi::c_void,
                )))
                .as_bool()
        };
        for slot in [&OVERLAY_HWND, &HOST_HWND] {
            let h = slot.load(Ordering::Relaxed);
            if valid(h) {
                return Some(HWND(h as *mut core::ffi::c_void));
            }
        }
        find_by_title("Palisades Host").or_else(|| find_by_title("Palisades Overlay"))
    }
}

pub fn install_mouse_hook(ctx: egui::Context) {
    use windows::Win32::Foundation::HINSTANCE;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowsHookExW, WH_MOUSE_LL};
    let _ = MOUSE_WAKE_CTX.set(ctx);
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    // Thread dédié : un hook WH_MOUSE_LL s'exécute sur le thread qui l'installe.
    // Sur le thread UI, chaque mouvement souris du système attendait la fin du
    // rendu egui/GL (curseur qui saccade, ~15 fps ressentis). Ici le hook répond
    // tout de suite et ne fait que poster un message à l'overlay.
    let _ = std::thread::Builder::new()
        .name("palisades-mouse-hook".to_string())
        .spawn(|| unsafe {
            let hmod = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
            match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_ll_proc), hmod, 0) {
                Ok(h) => {
                    HOOK_MOUSE_HANDLE.store(h.0 as isize, Ordering::Relaxed);
                    log_line("mouse wake hook installed");
                }
                Err(_) => {
                    log_line("mouse wake hook FAILED");
                    return;
                }
            }
            let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
            while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, None, 0, 0).as_bool() {}
        });
}
static HOOK_MOUSE_HANDLE: AtomicIsize = AtomicIsize::new(0);

/// Fenetre Ambient overlay dediee : opaque (pas de WS_EX_LAYERED, pas de
/// composition alpha plein ecran a chaque frame), sans decoration, hors
/// Alt+Tab/barre des taches, non activable, placee juste DERRIERE la fenetre
/// overlay (au-dessus du fond d'ecran Windows) pour que les conteneurs,
/// gadgets et icones de l'overlay restent visibles par-dessus.
pub fn enforce_ambient_bottom_window(title: &str, overlay_title: &str) -> bool {
    const STRIP: isize = 0x00C0_0000
        | 0x0004_0000
        | 0x0008_0000
        | 0x0002_0000
        | 0x0001_0000;
    const WS_POPUP: isize = 0x8000_0000u32 as isize;
    const WS_EX_LAYERED: isize = 0x0008_0000;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    const WS_EX_APPWINDOW: isize = 0x0004_0000;
    const WS_EX_TRANSPARENT: isize = 0x0000_0020;
    use windows::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, GWL_STYLE};
    let Some(hwnd) = find_by_title(title) else {
        return false;
    };
    let Some(overlay) = find_by_title(overlay_title) else {
        return false;
    };
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        let new_style = (style & !STRIP) | WS_POPUP;
        if new_style != style {
            let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, new_style);
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let new_ex = (ex | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW.0 as isize)
            & !WS_EX_APPWINDOW
            & !WS_EX_LAYERED
            & !WS_EX_TRANSPARENT;
        if new_ex != ex {
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex);
        }
        let no_border: u32 = 0xFFFF_FFFE;
        let _ = windows::Win32::Graphics::Dwm::DwmSetWindowAttribute(
            hwnd,
            windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(34),
            (&no_border as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        let no_round: u32 = 1;
        let _ = windows::Win32::Graphics::Dwm::DwmSetWindowAttribute(
            hwnd,
            windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(33),
            (&no_round as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        // Insere la fenetre Ambient juste derriere l'overlay (et donc au-dessus
        // de Progman/du fond d'ecran). Sous Windows, le client d'une fenetre
        // winit sans decoration commence 1 px sous son bord haut : sans
        // correction, la rangee 0 (non peinte, fond clair du systeme) reste
        // visible comme une barre blanche de 1 px en haut de l'ecran. On
        // remonte donc le bord haut d'1 px (meme bord bas) pour que le client
        // couvre la rangee 0.
        let ov = window_rect(overlay_title);
        let amb = window_rect(title);
        let mut flags = windows::Win32::UI::WindowsAndMessaging::SWP_NOACTIVATE
            | windows::Win32::UI::WindowsAndMessaging::SWP_NOOWNERZORDER
            | windows::Win32::UI::WindowsAndMessaging::SWP_FRAMECHANGED;
        let (mut nx, mut ny, mut nw, mut nh) = (0, 0, 0, 0);
        if let (Some(ov), Some(amb)) = (ov, amb) {
            // window_rect renvoie (x, y, largeur, hauteur) : on garde la meme
            // largeur et le meme bord bas, en remontant le bord haut d'1 px.
            let want = (ov.0, ov.1 - 1, ov.2, ov.3 + 1);
            if amb != want {
                nx = want.0;
                ny = want.1;
                nw = want.2.max(1);
                nh = want.3.max(1);
            } else {
                flags |= windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE
                    | windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE;
            }
        } else {
            flags |= windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE
                | windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE;
        }
        let _ = SetWindowPos(hwnd, Some(overlay), nx, ny, nw, nh, flags);
    }
    true
}