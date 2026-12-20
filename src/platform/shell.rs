use windows::core::PCWSTR;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{CF_HDROP, CF_TEXT, CF_UNICODETEXT};
use windows::Win32::UI::Shell::{
    DragQueryFileW, ShellExecuteW, DROPFILES, SHFileOperationW, SHFILEOPSTRUCTW, FOF_ALLOWUNDO,
    FOF_NOCONFIRMATION, FOF_NOCONFIRMMKDIR, FOF_NOERRORUI, FOF_SILENT, FO_COPY, FO_DELETE,
    FO_MOVE, HDROP,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn shell_execute(verb: &str, file: &str, params: &str) {
    let v = wide(verb);
    let f = wide(file);
    let p = wide(params);
    let empty = wide("");
    unsafe {
        let _ = ShellExecuteW(
            None,
            PCWSTR(v.as_ptr()),
            PCWSTR(f.as_ptr()),
            if params.is_empty() { PCWSTR(empty.as_ptr()) } else { PCWSTR(p.as_ptr()) },
            PCWSTR(empty.as_ptr()),
            SW_SHOWNORMAL,
        );
    }
}

pub fn launch(path: &str) {
    if path.is_empty() {
        return;
    }
    let lower = path.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        shell_execute("open", path, "");
        return;
    }
    if lower.ends_with(".exe") {
        if std::process::Command::new(path).spawn().is_err() {
            shell_execute("open", path, "");
        }
    } else if std::path::Path::new(path).is_dir() {
        // Dossier : lancer explorer.exe directement (plus fiable que "open" selon
        // l'association/le shell appelant), fallback ShellExecuteW.
        if std::process::Command::new("explorer.exe").arg(path).spawn().is_err() {
            shell_execute("open", path, "");
        }
    } else {
        shell_execute("open", path, "");
    }
}

/// Crée un élément "Nouveau" (folder / txt / zip) dans `dir` avec un nom unique
/// à la Windows : "Nouveau dossier", "Nouveau dossier (2)", etc.
/// Retourne le chemin créé.
pub fn create_new_item(dir: &str, kind: &str) -> Option<String> {
    if dir.is_empty() {
        return None;
    }
    let base = std::path::Path::new(dir);
    if !base.is_dir() {
        return None;
    }
    let (stem, ext) = match kind {
        "folder" => ("New folder", ""),
        "zip" => ("New compressed folder", ".zip"),
        _ => ("New text document", ".txt"),
    };
    for n in 0..500u32 {
        let name = if n == 0 {
            format!("{}{}", stem, ext)
        } else {
            format!("{} ({}){}", stem, n + 1, ext)
        };
        let path = base.join(&name);
        if path.exists() {
            continue;
        }
        let ok = match kind {
            "folder" => std::fs::create_dir(&path).is_ok(),
            "zip" => {
                // Archive ZIP vide valide (End of Central Directory).
                let mut eocd = vec![0x50u8, 0x4B, 0x05, 0x06];
                eocd.extend_from_slice(&[0u8; 18]);
                std::fs::write(&path, eocd).is_ok()
            }
            _ => std::fs::write(&path, b"").is_ok(),
        };
        if ok {
            return Some(path.to_string_lossy().to_string());
        }
        return None;
    }
    None
}

pub fn launch_admin(path: &str) {
    if path.is_empty() {
        return;
    }
    shell_execute("runas", path, "");
}

pub fn open_containing_folder(path: &str) {
    if path.is_empty() {
        return;
    }
    let p = std::path::Path::new(path);
    if p.is_dir() {
        shell_execute("open", path, "");
    } else if let Some(parent) = p.parent() {
        shell_execute("open", "explorer.exe", &format!("/select,{}", path));
        let _ = parent;
    }
}

/// Ouvre la boîte de dialogue Propriétés de Windows pour un fichier/dossier.
pub fn show_properties(path: &str) {
    if path.is_empty() {
        return;
    }
    shell_execute("properties", path, "");
}

/// « Ouvrir avec… » : dialogue Windows de choix d'application.
pub fn open_with(path: &str) {
    if path.is_empty() {
        return;
    }
    shell_execute("openas", path, "");
}

fn wide_double(paths: &[String]) -> Vec<u16> {
    let mut out = Vec::new();
    for p in paths {
        out.extend(p.encode_utf16());
        out.push(0);
    }
    out.push(0);
    out
}

fn sh_file_op(func: u32, from: &[String], to: Option<&str>) -> bool {
    if from.is_empty() {
        return false;
    }
    unsafe {
        let from_w = wide_double(from);
        let to_w = to.map(|t| {
            let mut v: Vec<u16> = t.encode_utf16().collect();
            v.push(0);
            v.push(0);
            v
        });
        let mut op = SHFILEOPSTRUCTW::default();
        op.wFunc = func;
        op.pFrom = PCWSTR(from_w.as_ptr());
        op.pTo = match &to_w {
            Some(v) => PCWSTR(v.as_ptr()),
            None => PCWSTR::null(),
        };
        op.fFlags = (FOF_ALLOWUNDO.0
            | FOF_NOCONFIRMATION.0
            | FOF_NOCONFIRMMKDIR.0
            | FOF_NOERRORUI.0
            | FOF_SILENT.0) as u16;
        SHFileOperationW(&mut op) == 0
    }
}

/// Supprime un fichier/dossier en le mettant dans la corbeille.
pub fn recycle_path(path: &str) -> bool {
    if path.is_empty() {
        return false;
    }
    sh_file_op(FO_DELETE, &[path.to_string()], None)
}

fn preferred_drop_effect_format() -> u32 {
    unsafe { RegisterClipboardFormatW(windows::core::w!("Preferred DropEffect")) }
}

/// Met des fichiers dans le presse-papiers Windows (CF_HDROP), en copie ou en coupe.
pub fn copy_files_to_clipboard(paths: &[String], cut: bool) -> bool {
    if paths.is_empty() {
        return false;
    }
    unsafe {
        if OpenClipboard(None).is_err() {
            return false;
        }
        let ok = (|| -> bool {
            let _ = EmptyClipboard();
            let list = wide_double(paths);
            let header = std::mem::size_of::<DROPFILES>();
            let bytes = header + list.len() * 2;
            let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, bytes) else {
                return false;
            };
            let ptr = GlobalLock(h);
            if ptr.is_null() {
                return false;
            }
            let df = ptr as *mut DROPFILES;
            *df = DROPFILES {
                pFiles: header as u32,
                pt: Default::default(),
                fNC: windows::core::BOOL(0),
                fWide: windows::core::BOOL(1),
            };
            std::ptr::copy_nonoverlapping(
                list.as_ptr(),
                (ptr as *mut u8).add(header) as *mut u16,
                list.len(),
            );
            let _ = GlobalUnlock(h);
            if SetClipboardData(CF_HDROP.0 as u32, Some(HANDLE(h.0))).is_err() {
                return false;
            }
            let fmt = preferred_drop_effect_format();
            if fmt != 0 {
                if let Ok(eh) = GlobalAlloc(GMEM_MOVEABLE, 4) {
                    let ep = GlobalLock(eh);
                    if !ep.is_null() {
                        *(ep as *mut u32) = if cut { 2 } else { 1 };
                        let _ = GlobalUnlock(eh);
                        let _ = SetClipboardData(fmt, Some(HANDLE(eh.0)));
                    }
                }
            }
            true
        })();
        let _ = CloseClipboard();
        ok
    }
}

/// Vrai si le presse-papiers contient au moins un fichier (CF_HDROP).
pub fn clipboard_has_files() -> bool {
    unsafe { IsClipboardFormatAvailable(CF_HDROP.0 as u32).is_ok() }
}

/// Lit le texte du presse-papiers Windows : CF_UNICODETEXT, sinon CF_TEXT,
/// sinon le premier chemin d'un CF_HDROP (fichier copié dans l'Explorateur).
pub fn clipboard_get_text() -> Option<String> {
    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let res = (|| -> Option<String> {
            if IsClipboardFormatAvailable(CF_UNICODETEXT.0 as u32).is_ok() {
                let handle = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?;
                let hg = windows::Win32::Foundation::HGLOBAL(handle.0);
                let ptr = GlobalLock(hg);
                if ptr.is_null() {
                    return None;
                }
                let p = ptr as *const u16;
                let mut len = 0usize;
                while *p.add(len) != 0 {
                    len += 1;
                }
                let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
                let _ = GlobalUnlock(hg);
                return Some(s);
            }
            if IsClipboardFormatAvailable(CF_TEXT.0 as u32).is_ok() {
                let handle = GetClipboardData(CF_TEXT.0 as u32).ok()?;
                let hg = windows::Win32::Foundation::HGLOBAL(handle.0);
                let ptr = GlobalLock(hg);
                if ptr.is_null() {
                    return None;
                }
                let bytes = std::ffi::CStr::from_ptr(ptr as *const i8).to_bytes();
                let s = String::from_utf8_lossy(bytes).to_string();
                let _ = GlobalUnlock(hg);
                if !s.is_empty() {
                    return Some(s);
                }
            }
            if IsClipboardFormatAvailable(CF_HDROP.0 as u32).is_ok() {
                let handle = GetClipboardData(CF_HDROP.0 as u32).ok()?;
                let hdrop = HDROP(handle.0);
                let count = DragQueryFileW(hdrop, u32::MAX, None);
                if count > 0 {
                    let len = DragQueryFileW(hdrop, 0, None) as usize;
                    if len > 0 {
                        let mut buf = vec![0u16; len + 1];
                        let n = DragQueryFileW(hdrop, 0, Some(&mut buf)) as usize;
                        if n > 0 {
                            return Some(String::from_utf16_lossy(&buf[..n]));
                        }
                    }
                }
            }
            None
        })();
        let _ = CloseClipboard();
        res
    }
}

/// Écrit du texte Unicode dans le presse-papiers Windows (CF_UNICODETEXT).
pub fn clipboard_set_text(text: &str) -> bool {
    unsafe {
        if OpenClipboard(None).is_err() {
            return false;
        }
        let ok = (|| -> bool {
            let _ = EmptyClipboard();
            let mut units: Vec<u16> = text.encode_utf16().collect();
            units.push(0);
            let bytes = units.len() * 2;
            let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, bytes) else {
                return false;
            };
            let ptr = GlobalLock(h);
            if ptr.is_null() {
                return false;
            }
            std::ptr::copy_nonoverlapping(units.as_ptr(), ptr as *mut u16, units.len());
            let _ = GlobalUnlock(h);
            SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(h.0))).is_ok()
        })();
        let _ = CloseClipboard();
        ok
    }
}

fn read_clipboard_files() -> (Vec<String>, bool) {
    unsafe {
        if OpenClipboard(None).is_err() {
            return (Vec::new(), false);
        }
        let mut paths = Vec::new();
        let mut cut = false;
        if let Ok(handle) = GetClipboardData(CF_HDROP.0 as u32) {
            let hdrop = HDROP(handle.0);
            let count = DragQueryFileW(hdrop, u32::MAX, None);
            for i in 0..count {
                let len = DragQueryFileW(hdrop, i, None) as usize;
                if len == 0 {
                    continue;
                }
                let mut buf = vec![0u16; len + 1];
                let got = DragQueryFileW(hdrop, i, Some(&mut buf)) as usize;
                if got > 0 {
                    paths.push(String::from_utf16_lossy(&buf[..got]));
                }
            }
        }
        let fmt = preferred_drop_effect_format();
        if fmt != 0 {
            if let Ok(eh) = GetClipboardData(fmt) {
                let ep = GlobalLock(windows::Win32::Foundation::HGLOBAL(eh.0));
                if !ep.is_null() {
                    let effect = *(ep as *const u32);
                    cut = effect & 2 != 0;
                    let _ = GlobalUnlock(windows::Win32::Foundation::HGLOBAL(eh.0));
                }
            }
        }
        let _ = CloseClipboard();
        (paths, cut)
    }
}

/// Colle les fichiers du presse-papiers dans `target_dir` (copie ou déplacement).
pub fn paste_files_into(target_dir: &str) -> bool {
    let (paths, cut) = read_clipboard_files();
    if paths.is_empty() || target_dir.is_empty() {
        return false;
    }
    let ok = sh_file_op(if cut { FO_MOVE } else { FO_COPY }, &paths, Some(target_dir));
    if ok && cut && clipboard_has_files() {
        unsafe {
            if OpenClipboard(None).is_ok() {
                let _ = EmptyClipboard();
                let _ = CloseClipboard();
            }
        }
    }
    ok
}

pub fn set_autostart(enable: bool) -> Result<(), String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let run_key_path = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if enable {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let (key, _) = hkcu.create_subkey(run_key_path).map_err(|e| e.to_string())?;
        key.set_value("Palisades", &format!("\"{}\" --autostart", exe.display()))
            .map_err(|e| e.to_string())?;
    } else if let Ok(key) = hkcu.open_subkey_with_flags(run_key_path, winreg::enums::KEY_SET_VALUE) {
        let _ = key.delete_value("Palisades");
    }
    Ok(())
}