use windows::core::PCWSTR;
use windows::Win32::UI::Shell::ShellExecuteW;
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
    } else {
        shell_execute("open", path, "");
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
pub fn show_properties(path: &str) {
    if path.is_empty() {
        return;
    }
    shell_execute("properties", path, "");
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