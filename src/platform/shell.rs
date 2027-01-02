use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
    IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{CF_HDROP, CF_TEXT, CF_UNICODETEXT};
use windows::Win32::UI::Shell::{
    DragQueryFileW, IShellLinkW, SHObjectProperties, ShellExecuteW, ShellLink, DROPFILES,
    SHFILEOPSTRUCTW, SHFileOperationW, SHOP_FILEPATH, FOF_ALLOWUNDO, FOF_NOCONFIRMATION,
    FOF_NOCONFIRMMKDIR, FOF_NOERRORUI, FOF_SILENT, FO_COPY, FO_DELETE, FO_MOVE, HDROP,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn shell_execute(verb: &str, file: &str, params: &str) -> isize {
    let v = wide(verb);
    let f = wide(file);
    let p = wide(params);
    let empty = wide("");
    unsafe {
        ShellExecuteW(
            None,
            PCWSTR(v.as_ptr()),
            PCWSTR(f.as_ptr()),
            if params.is_empty() { PCWSTR(empty.as_ptr()) } else { PCWSTR(p.as_ptr()) },
            PCWSTR(empty.as_ptr()),
            SW_SHOWNORMAL,
        )
        .0 as isize
    }
}

/// Ouvre une URL dans le navigateur par defaut avec plusieurs chemins de
/// secours (ShellExecuteW, cmd start, rundll32) et journalise le resultat.
pub fn open_url(url: &str) {
    use std::os::windows::process::CommandExt;
    if url.is_empty() {
        return;
    }
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let rc = shell_execute("open", url, "");
    if rc > 32 {
        crate::platform::dwm::log_line(&format!("open url via ShellExecute ({})", rc));
        return;
    }
    let via_cmd = std::process::Command::new("cmd.exe")
        .arg("/C")
        .arg("start")
        .arg("")
        .arg(url)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    if via_cmd.is_ok() {
        crate::platform::dwm::log_line("open url via cmd start");
        return;
    }
    let via_dll = std::process::Command::new("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", url])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    match via_dll {
        Ok(_) => crate::platform::dwm::log_line("open url via rundll32"),
        Err(e) => crate::platform::dwm::log_line(&format!(
            "open url FAILED rc={} cmd={:?} dll={}",
            rc, via_cmd.err(), e
        )),
    }
}

pub fn launch(path: &str) {
    if path.is_empty() {
        return;
    }
    let lower = path.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        open_url(path);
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

/// Crée (ou copie) un raccourci sur le bureau pour un item déplacé hors d'un
/// conteneur : copie un `.lnk`/`.url` existant, écrit un `.url` pour les URLs,
/// sinon crée un `.lnk` via IShellLinkW. Retourne le chemin créé.
pub fn create_shortcut_on_desktop(
    desktop_dir: &std::path::Path,
    name: &str,
    target: &str,
    args: &str,
    workdir: &str,
    icon_path: &str,
    is_url: bool,
    source: &str,
) -> Option<String> {
    if !desktop_dir.is_dir() {
        let _ = std::fs::create_dir_all(desktop_dir);
    }
    let sanitize = |s: &str| -> String {
        let out: String = s
            .chars()
            .map(|c| {
                if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
                    || (c as u32) < 32
                {
                    '_'
                } else {
                    c
                }
            })
            .collect();
        let out = out.trim().trim_end_matches('.').to_string();
        if out.is_empty() {
            "Shortcut".to_string()
        } else {
            out
        }
    };
    let stem = sanitize(name);
    let unique = |ext: &str| -> std::path::PathBuf {
        for n in 0..1000u32 {
            let file = if n == 0 {
                format!("{}{}", stem, ext)
            } else {
                format!("{} ({}){}", stem, n + 1, ext)
            };
            let p = desktop_dir.join(&file);
            if !p.exists() {
                return p;
            }
        }
        desktop_dir.join(format!("{}{}", stem, ext))
    };
    let src_path = std::path::Path::new(source);
    if !source.is_empty() && src_path.is_file() {
        let ext = src_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext == "lnk" || ext == "url" {
            let dest = unique(&format!(".{}", ext));
            if std::fs::copy(src_path, &dest).is_ok() {
                return Some(dest.to_string_lossy().to_string());
            }
        }
    }
    if is_url
        && (target.starts_with("http://")
            || target.starts_with("https://")
            || target.starts_with("www."))
    {
        let dest = unique(".url");
        let body = format!("[InternetShortcut]\r\nURL={}\r\n", target);
        if std::fs::write(&dest, body).is_ok() {
            return Some(dest.to_string_lossy().to_string());
        }
    }
    if target.is_empty() {
        return None;
    }
    let dest = unique(".lnk");
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let should_uninit = init.is_ok();
        let res = (|| -> windows::core::Result<()> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let wt = wide(target);
            link.SetPath(PCWSTR(wt.as_ptr()))?;
            if !args.is_empty() {
                let wa = wide(args);
                let _ = link.SetArguments(PCWSTR(wa.as_ptr()));
            }
            let wd = if !workdir.is_empty() {
                workdir.to_string()
            } else {
                std::path::Path::new(target)
                    .parent()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_default()
            };
            if !wd.is_empty() {
                let ww = wide(&wd);
                let _ = link.SetWorkingDirectory(PCWSTR(ww.as_ptr()));
            }
            if !icon_path.is_empty() {
                let wi = wide(icon_path);
                let _ = link.SetIconLocation(PCWSTR(wi.as_ptr()), 0);
            }
            let persist: IPersistFile = link.cast()?;
            let wdest = wide(&dest.to_string_lossy());
            persist.Save(PCWSTR(wdest.as_ptr()), true)?;
            Ok(())
        })();
        if should_uninit {
            CoUninitialize();
        }
        res.ok()?;
    }
    Some(dest.to_string_lossy().to_string())
}

pub fn run_command(command: &str, admin: bool) {
    run_command_shell(command, admin, "cmd");
}

/// Execute une commande via `cmd.exe /C` ou PowerShell (`-EncodedCommand`
/// UTF-16LE base64 pour ne jamais casser les guillemets/espaces).
pub fn run_command_shell(command: &str, admin: bool, shell_kind: &str) {
    let command = command.trim();
    if command.is_empty() {
        return;
    }
    if shell_kind.eq_ignore_ascii_case("powershell") || shell_kind.eq_ignore_ascii_case("pwsh") {
        use base64::{engine::general_purpose::STANDARD, Engine as _};
        let utf16: Vec<u8> = command
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let encoded = STANDARD.encode(utf16);
        let args = format!("-NoProfile -ExecutionPolicy Bypass -EncodedCommand {}", encoded);
        if admin {
            shell_execute("runas", "powershell.exe", &args);
        } else {
            let _ = std::process::Command::new("powershell.exe")
                .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &encoded])
                .spawn();
        }
    } else if admin {
        shell_execute("runas", "cmd.exe", &format!("/C {}", command));
    } else {
        let _ = std::process::Command::new("cmd")
            .args(["/C", command])
            .spawn();
    }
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
/// SHObjectProperties est l'API prévue pour les feuilles de propriétés ; en
/// secours, ShellExecuteW avec le verbe "properties".
pub fn show_properties(path: &str) {
    if path.is_empty() {
        return;
    }
    let p = wide(path);
    unsafe {
        if SHObjectProperties(None, SHOP_FILEPATH, PCWSTR(p.as_ptr()), PCWSTR::null()).as_bool() {
            return;
        }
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

/// Déplace des fichiers/dossiers dans le dossier `dir` (glisser-déposer).
pub fn move_paths_into(dir: &str, paths: &[String]) -> bool {
    if dir.is_empty() || paths.is_empty() {
        return false;
    }
    sh_file_op(FO_MOVE, paths, Some(dir))
}

/// Copie des fichiers/dossiers dans le dossier `dir` (drop externe sur un Folder Portal).
pub fn copy_paths_into(dir: &str, paths: &[String]) -> bool {
    if dir.is_empty() || paths.is_empty() {
        return false;
    }
    sh_file_op(FO_COPY, paths, Some(dir))
}

/// Supprime un fichier/dossier en le mettant dans la corbeille.
pub fn recycle_path(path: &str) -> bool {
    if path.is_empty() {
        return false;
    }
    let p = std::path::Path::new(path);
    if !p.exists() {
        return false;
    }
    let ok = sh_file_op(FO_DELETE, &[path.to_string()], None);
    if ok && !p.exists() {
        return true;
    }
    // Repli si SHFileOperation refuse (ex. dossier verrouillé par l'explorateur).
    if p.is_dir() {
        std::fs::remove_dir_all(p).is_ok()
    } else {
        std::fs::remove_file(p).is_ok()
    }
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

/// Vrai si le presse-papiers contient du texte exploitable (texte ou fichier).
pub fn clipboard_has_text() -> bool {
    unsafe {
        IsClipboardFormatAvailable(CF_UNICODETEXT.0 as u32).is_ok()
            || IsClipboardFormatAvailable(CF_TEXT.0 as u32).is_ok()
            || IsClipboardFormatAvailable(CF_HDROP.0 as u32).is_ok()
    }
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

/// Numero de sequence du presse-papiers Windows (change a chaque copie/coupe,
/// y compris depuis une autre application).
pub fn clipboard_sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

/// Chemins fichiers actuellement dans le presse-papiers Windows (CF_HDROP).
pub fn clipboard_file_paths() -> Vec<String> {
    read_clipboard_files().0
}

/// Nom de destination unique dans `target_dir` : `nom.ext`, puis
/// `nom (1).ext`, `nom (2).ext`, ... comme Windows en cas de collision.
fn unique_dest_name(
    target_dir: &str,
    src: &std::path::Path,
    reserved: &mut std::collections::HashSet<String>,
) -> String {
    let original = src
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let is_dir = src.is_dir();
    let dir_path = std::path::Path::new(target_dir);
    let is_free = |name: &str| -> bool {
        let key = name.to_lowercase();
        !reserved.contains(&key) && !dir_path.join(name).exists()
    };
    if is_free(&original) {
        reserved.insert(original.to_lowercase());
        return original;
    }
    let p = std::path::Path::new(&original);
    let (stem, ext) = if !is_dir && p.extension().is_some() {
        (
            p.file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| original.clone()),
            format!(
                ".{}",
                p.extension().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
            ),
        )
    } else {
        (original.clone(), String::new())
    };
    for n in 1..10000u32 {
        let cand = format!("{} ({}){}", stem, n, ext);
        if is_free(&cand) {
            reserved.insert(cand.to_lowercase());
            return cand;
        }
    }
    let key = original.to_lowercase();
    reserved.insert(key);
    original
}

/// Colle les fichiers du presse-papiers dans `target_dir` (copie ou déplacement).
/// En cas de collision de nom, renomme en `nom (1).ext`, `nom (2).ext`, ...
pub fn paste_files_into(target_dir: &str) -> bool {
    let (paths, cut) = read_clipboard_files();
    if paths.is_empty() || target_dir.is_empty() {
        return false;
    }
    let func = if cut { FO_MOVE } else { FO_COPY };
    let mut reserved: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut ok = true;
    for p in &paths {
        let src = std::path::Path::new(p);
        let dest_name = unique_dest_name(target_dir, src, &mut reserved);
        if dest_name.is_empty() {
            ok = false;
            continue;
        }
        let dest = std::path::Path::new(target_dir).join(&dest_name);
        let dest_s = dest.to_string_lossy().to_string();
        if !sh_file_op(func, std::slice::from_ref(p), Some(dest_s.as_str())) {
            ok = false;
        }
    }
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

/// La cle HKCU Run "Palisades" existe-t-elle (autostart enregistre) ?
pub fn autostart_registered() -> bool {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
        .ok()
        .and_then(|k| k.get_value::<String, _>("Palisades").ok())
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_shortcut_writes_lnk_and_url_in_target_dir() {
        let dir = std::env::temp_dir().join(format!(
            "palisades_shortcut_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let lnk = create_shortcut_on_desktop(
            &dir,
            "Notepad Test",
            "C:\\Windows\\notepad.exe",
            "",
            "",
            "",
            false,
            "",
        )
        .expect("lnk créé");
        assert!(std::path::Path::new(&lnk).is_file(), "fichier lnk: {}", lnk);
        assert!(std::fs::metadata(&lnk).map(|m| m.len() > 0).unwrap_or(false));
        let url = create_shortcut_on_desktop(
            &dir,
            "Example",
            "https://example.com/",
            "",
            "",
            "",
            true,
            "",
        )
        .expect("url créée");
        assert!(std::path::Path::new(&url).is_file(), "fichier url: {}", url);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn paste_collision_names_are_numbered_like_windows() {
        let base = std::env::temp_dir().join(format!(
            "palisades_paste_name_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let src_dir = base.join("src");
        let dst_dir = base.join("dst");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::create_dir_all(&dst_dir).unwrap();
        let src_file = src_dir.join("doc.txt");
        std::fs::write(&src_file, "new").unwrap();
        std::fs::write(dst_dir.join("doc.txt"), "old").unwrap();
        let mut reserved = std::collections::HashSet::new();
        let n1 = unique_dest_name(dst_dir.to_str().unwrap(), &src_file, &mut reserved);
        assert_eq!(n1, "doc (1).txt");
        let dest1 = dst_dir.join(&n1);
        assert!(sh_file_op(
            FO_COPY,
            &[src_file.to_string_lossy().to_string()],
            Some(dest1.to_string_lossy().as_ref()),
        ));
        assert_eq!(std::fs::read_to_string(&dest1).unwrap(), "new");
        let n2 = unique_dest_name(dst_dir.to_str().unwrap(), &src_file, &mut reserved);
        assert_eq!(n2, "doc (2).txt");
        let src_folder = src_dir.join("folder");
        std::fs::create_dir_all(&src_folder).unwrap();
        std::fs::write(src_folder.join("inner.txt"), "x").unwrap();
        std::fs::create_dir_all(dst_dir.join("folder")).unwrap();
        let n3 = unique_dest_name(dst_dir.to_str().unwrap(), &src_folder, &mut reserved);
        assert_eq!(n3, "folder (1)");
        let dest3 = dst_dir.join(&n3);
        assert!(sh_file_op(
            FO_COPY,
            &[src_folder.to_string_lossy().to_string()],
            Some(dest3.to_string_lossy().as_ref()),
        ));
        assert_eq!(std::fs::read_to_string(dest3.join("inner.txt")).unwrap(), "x");
        let _ = std::fs::remove_dir_all(&base);
    }
}