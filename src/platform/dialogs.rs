//! Dialogues Windows natifs "Open" / "Save" (comdlg32 GetOpenFileNameW /
//! GetSaveFileNameW), équivalents des OpenFileDialog / SaveFileDialog WPF.

use std::path::PathBuf;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OPENFILENAMEW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR,
    OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
};
use windows::Win32::UI::Shell::{
    SHBrowseForFolderW, SHGetPathFromIDListW, BIF_EDITBOX, BIF_NEWDIALOGSTYLE,
    BIF_RETURNONLYFSDIRS, BROWSEINFOW,
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn file_dialog(title: &str, default_name: &str, save: bool) -> Option<PathBuf> {
    file_dialog_filtered(
        title,
        default_name,
        save,
        "JSON files (*.json)\0*.json\0All files (*.*)\0*.*\0\0",
        "json",
    )
}

fn file_dialog_filtered(
    title: &str,
    default_name: &str,
    save: bool,
    filter_str: &str,
    def_ext_str: &str,
) -> Option<PathBuf> {
    let mut buf = vec![0u16; 1024];
    for (i, ch) in default_name.encode_utf16().enumerate() {
        if i + 1 < buf.len() {
            buf[i] = ch;
        }
    }
    // Filtre double-NUL : "JSON files (*.json)" / "*.json" / "All files (*.*)" / "*.*".
    let filter: Vec<u16> = filter_str.encode_utf16().collect();
    let title_w = wide(title);
    let def_ext = wide(def_ext_str);
    let mut ofn = OPENFILENAMEW::default();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = HWND::default();
    ofn.lpstrFilter = PCWSTR(filter.as_ptr());
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = PWSTR(buf.as_mut_ptr());
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrTitle = PCWSTR(title_w.as_ptr());
    ofn.lpstrDefExt = PCWSTR(def_ext.as_ptr());
    ofn.Flags = OFN_PATHMUSTEXIST
        | OFN_NOCHANGEDIR
        | if save {
            OFN_OVERWRITEPROMPT
        } else {
            OFN_FILEMUSTEXIST
        };
    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut ofn)
        } else {
            GetOpenFileNameW(&mut ofn)
        }
    };
    if !ok.as_bool() {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
    if len == 0 {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
}

pub fn open_file(title: &str) -> Option<PathBuf> {
    file_dialog(title, "", false)
}

/// Dialogue "Ouvrir" sans filtre (applications, raccourcis, fichiers).
pub fn open_file_any(title: &str) -> Option<PathBuf> {
    file_dialog_filtered(
        title,
        "",
        false,
        "All files (*.*)\0*.*\0Programs (*.exe;*.lnk;*.url)\0*.exe;*.lnk;*.url\0\0",
        "",
    )
}

/// Dialogue de selection de dossier (shell Windows).
pub fn browse_folder(title: &str) -> Option<PathBuf> {
    let title_w = wide(title);
    let mut display = [0u16; 260];
    let bi = BROWSEINFOW {
        hwndOwner: HWND::default(),
        pidlRoot: std::ptr::null_mut(),
        pszDisplayName: PWSTR(display.as_mut_ptr()),
        lpszTitle: PCWSTR(title_w.as_ptr()),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_EDITBOX | BIF_NEWDIALOGSTYLE,
        lpfn: None,
        lParam: LPARAM(0),
        iImage: 0,
    };
    let pidl = unsafe { SHBrowseForFolderW(&bi) };
    if pidl.is_null() {
        return None;
    }
    let mut path = [0u16; 260];
    let ok = unsafe { SHGetPathFromIDListW(pidl, &mut path) };
    unsafe {
        CoTaskMemFree(Some(pidl as *const _));
    }
    if !ok.as_bool() {
        return None;
    }
    let len = path.iter().position(|&c| c == 0).unwrap_or(0);
    if len == 0 {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(&path[..len])))
}

pub fn save_file(title: &str, default_name: &str) -> Option<PathBuf> {
    file_dialog(title, default_name, true)
}
