//! Menu contextuel natif de l'Explorateur Windows (équivalent .NET ShellContextMenu).
//! Le menu COM (IContextMenu/2/3) est créé et pompé sur un thread worker pour ne
//! jamais bloquer le thread UI d'egui ; le résultat revient par canal mpsc.
use std::cell::RefCell;
use std::mem::size_of;
use std::sync::mpsc::Sender;
use windows::core::{w, Interface, PCSTR, PCWSTR, PSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    IContextMenu, IContextMenu2, IContextMenu3, IShellFolder, SHBindToParent, SHParseDisplayName,
    CMF_NORMAL, CMINVOKECOMMANDINFO, CMINVOKECOMMANDINFOEX, GCS_VERBW,
};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Position du curseur en pixels écran (physiques).
pub fn cursor_pos() -> (i32, i32) {
    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    (pt.x, pt.y)
}

pub const SYS_CMD_DISPLAY: u32 = 0x8001;
pub const SYS_CMD_PERSONALIZE: u32 = 0x8002;

pub enum ShellMenuOutcome {
    None,
    Delete { path: String },
}

pub struct ShellMenuRequest {
    pub path: String,
    pub x: i32,
    pub y: i32,
    pub background: bool,
    pub intercept_delete: bool,
    pub sys_display: Option<String>,
    pub sys_personalize: Option<String>,
}

struct Handlers {
    ctx2: Option<IContextMenu2>,
    ctx3: Option<IContextMenu3>,
}

thread_local! {
    static HANDLERS: RefCell<Option<Handlers>> = const { RefCell::new(None) };
}

unsafe extern "system" fn host_wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wp.0 == 1 => {
            let _ = EndMenu();
            return LRESULT(0);
        }
        WM_MENUCHAR => {
            let mut handled = false;
            let mut res = LRESULT(0);
            HANDLERS.with(|h| {
                if let Some(hs) = h.borrow().as_ref() {
                    if let Some(c3) = &hs.ctx3 {
                        if c3.HandleMenuMsg2(msg, wp, lp, Some(&mut res)).is_ok() {
                            handled = true;
                        }
                    }
                }
            });
            if handled {
                return res;
            }
        }
        WM_INITMENUPOPUP | WM_DRAWITEM | WM_MEASUREITEM => {
            let mut handled = false;
            HANDLERS.with(|h| {
                if let Some(hs) = h.borrow().as_ref() {
                    if let Some(c2) = &hs.ctx2 {
                        if c2.HandleMenuMsg(msg, wp, lp).is_ok() {
                            handled = true;
                        }
                    }
                }
            });
            if handled {
                return LRESULT(0);
            }
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn dark_mode_menu(hwnd: HWND) {
    if let Ok(ux) = LoadLibraryW(w!("uxtheme.dll")) {
        if let Some(f) = GetProcAddress(ux, PCSTR(135usize as *const u8)) {
            let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
            let _ = set_mode(2);
        }
        if let Some(f) = GetProcAddress(ux, PCSTR(136usize as *const u8)) {
            let flush: unsafe extern "system" fn() = std::mem::transmute(f);
            flush();
        }
    }
    let on: i32 = 1;
    let _ = windows::Win32::Graphics::Dwm::DwmSetWindowAttribute(
        hwnd,
        windows::Win32::Graphics::Dwm::DWMWA_USE_IMMERSIVE_DARK_MODE,
        &on as *const i32 as *const core::ffi::c_void,
        size_of::<i32>() as u32,
    );
}

/// Lance le menu natif sur un thread worker ; le résultat arrive sur `tx`.
pub fn show_async(req: ShellMenuRequest, tx: Sender<ShellMenuOutcome>) {
    std::thread::spawn(move || {
        let outcome = unsafe { run_menu(&req) };
        let _ = tx.send(outcome.unwrap_or(ShellMenuOutcome::None));
    });
}

unsafe fn run_menu(req: &ShellMenuRequest) -> Option<ShellMenuOutcome> {
    let hr_init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    let initialized = hr_init.is_ok();
    let result = run_menu_inner(req);
    if initialized {
        CoUninitialize();
    }
    result
}

unsafe fn run_menu_inner(req: &ShellMenuRequest) -> Option<ShellMenuOutcome> {
    let mut x = req.x;
    let mut y = req.y;
    let hmon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(hmon, &mut mi).as_bool() {
        let wa = mi.rcWork;
        x = x.clamp(wa.left + 2, (wa.right - 48).max(wa.left + 2));
        y = y.clamp(wa.top + 2, (wa.bottom - 48).max(wa.top + 2));
    }

    let path_w = wide(&req.path);
    let mut pidl: *mut ITEMIDLIST = std::ptr::null_mut();
    if SHParseDisplayName(PCWSTR(path_w.as_ptr()), None, &mut pidl, 0, None).is_err()
        || pidl.is_null()
    {
        return None;
    }
    let outcome = run_with_pidl(req, pidl, x, y);
    CoTaskMemFree(Some(pidl as *const core::ffi::c_void));
    outcome
}

unsafe fn run_with_pidl(
    req: &ShellMenuRequest,
    pidl: *const ITEMIDLIST,
    x: i32,
    y: i32,
) -> Option<ShellMenuOutcome> {
    let mut rel: *mut ITEMIDLIST = std::ptr::null_mut();
    let parent: IShellFolder = SHBindToParent(pidl, Some(&mut rel)).ok()?;

    let folder: IShellFolder = if req.background {
        parent.BindToObject(rel, None).ok()?
    } else {
        parent.clone()
    };

    // Fenêtre hôte cachée pour le popup et les messages IContextMenu2/3.
    let hinst: HINSTANCE = HINSTANCE(GetModuleHandleW(None).ok()?.0);
    let cls_name = w!("PalisadesShellMenuHost");
    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        style: WNDCLASS_STYLES(0),
        lpfnWndProc: Some(host_wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: HICON::default(),
        hCursor: HCURSOR::default(),
        hbrBackground: windows::Win32::Graphics::Gdi::HBRUSH::default(),
        lpszMenuName: PCWSTR::null(),
        lpszClassName: cls_name,
        hIconSm: HICON::default(),
    };
    let _ = RegisterClassExW(&wc);
    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        cls_name,
        w!("PalisadesMenuHost"),
        WS_POPUP,
        0,
        0,
        0,
        0,
        None,
        None,
        Some(hinst),
        None,
    )
    .ok()?;

    let ctx: IContextMenu = if req.background {
        folder.CreateViewObject(hwnd).ok()?
    } else {
        folder.GetUIObjectOf(hwnd, &[rel], None).ok()?
    };

    let handlers = Handlers {
        ctx2: ctx.cast::<IContextMenu2>().ok(),
        ctx3: ctx.cast::<IContextMenu3>().ok(),
    };
    HANDLERS.with(|h| *h.borrow_mut() = Some(handlers));

    let outcome = (|| -> Option<ShellMenuOutcome> {
        let hmenu = CreatePopupMenu().ok()?;
        ctx.QueryContextMenu(hmenu, 0, 1, 0x7FFF, CMF_NORMAL);

        let mut sys_pos: u32 = 0;
        if let Some(label) = &req.sys_display {
            let lw = wide(label);
            let _ = InsertMenuW(
                hmenu,
                sys_pos,
                MENU_ITEM_FLAGS(MF_BYPOSITION.0 | MF_STRING.0),
                SYS_CMD_DISPLAY as usize,
                PCWSTR(lw.as_ptr()),
            );
            sys_pos += 1;
        }
        if let Some(label) = &req.sys_personalize {
            let lw = wide(label);
            let _ = InsertMenuW(
                hmenu,
                sys_pos,
                MENU_ITEM_FLAGS(MF_BYPOSITION.0 | MF_STRING.0),
                SYS_CMD_PERSONALIZE as usize,
                PCWSTR(lw.as_ptr()),
            );
            sys_pos += 1;
        }
        if sys_pos > 0 {
            let _ = InsertMenuW(
                hmenu,
                sys_pos,
                MENU_ITEM_FLAGS(MF_BYPOSITION.0 | MF_SEPARATOR.0),
                0,
                PCWSTR::null(),
            );
        }

        dark_mode_menu(hwnd);
        let _ = SetTimer(Some(hwnd), 1, 5000, None);
        let _ = SetForegroundWindow(hwnd);
        let r = TrackPopupMenuEx(hmenu, TPM_RETURNCMD.0 | TPM_RIGHTBUTTON.0, x, y, hwnd, None);
        let cmd = (r.0 & 0xFFFF) as u32;
        let _ = KillTimer(Some(hwnd), 1);
        let _ = PostMessageW(Some(hwnd), 0, WPARAM(0), LPARAM(0));

        let out = if cmd == SYS_CMD_DISPLAY {
            let _ = windows::Win32::UI::Shell::ShellExecuteW(
                Some(hwnd),
                w!("open"),
                w!("ms-settings:display"),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
            None
        } else if cmd == SYS_CMD_PERSONALIZE {
            let _ = windows::Win32::UI::Shell::ShellExecuteW(
                Some(hwnd),
                w!("open"),
                w!("ms-settings:personalization"),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
            None
        } else if cmd >= 1 {
            let cmd_id = (cmd - 1) as usize;
            let verb = get_verb(&ctx, cmd_id);
            let is_delete = verb
                .as_deref()
                .map(|v| v.eq_ignore_ascii_case("delete"))
                .unwrap_or(false);
            if req.intercept_delete && is_delete {
                Some(ShellMenuOutcome::Delete {
                    path: req.path.clone(),
                })
            } else {
                let dir_w = wide(
                    &if req.background {
                        req.path.clone()
                    } else {
                        std::path::Path::new(&req.path)
                            .parent()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_default()
                    },
                );
                let mut info: CMINVOKECOMMANDINFOEX = std::mem::zeroed();
                info.cbSize = size_of::<CMINVOKECOMMANDINFOEX>() as u32;
                info.fMask = 0x4000; // CMIC_MASK_UNICODE
                info.hwnd = hwnd;
                info.lpVerb = PCSTR(cmd_id as *const u8);
                info.lpVerbW = PCWSTR(cmd_id as *const u16);
                info.lpDirectoryW = PCWSTR(dir_w.as_ptr());
                info.nShow = SW_SHOWNORMAL.0;
                info.ptInvoke = POINT { x, y };
                let _ = ctx.InvokeCommand(&info as *const _ as *const CMINVOKECOMMANDINFO);
                None
            }
        } else {
            None
        };
        let _ = DestroyMenu(hmenu);
        out
    })();

    HANDLERS.with(|h| *h.borrow_mut() = None);
    let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
    outcome
}

unsafe fn get_verb(ctx: &IContextMenu, cmd_id: usize) -> Option<String> {
    let mut buf = [0u16; 260];
    if ctx
        .GetCommandString(
            cmd_id,
            GCS_VERBW,
            None,
            PSTR(buf.as_mut_ptr() as *mut u8),
            (buf.len() * 2) as u32,
        )
        .is_ok()
    {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        return Some(String::from_utf16_lossy(&buf[..len]));
    }
    None
}
