//! Instance unique (mutex global nommé) et journal `crash.log`.

use std::io::Write;
use std::sync::OnceLock;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;

static INSTANCE_MUTEX: OnceLock<isize> = OnceLock::new();

/// Prend le mutex global `Global\Palisades_SingleInstance`. Retourne false si
/// une autre instance tourne déjà. Avec `restart = true` (relance depuis le
/// dashboard), attend jusqu'à ~6 s que l'ancienne instance libère le mutex.
pub fn acquire_single_instance(restart: bool) -> bool {
    let name: Vec<u16> = "Global\\Palisades_SingleInstance"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let attempts = if restart { 40 } else { 1 };
    for attempt in 0..attempts {
        let acquired = unsafe {
            match CreateMutexW(None, true, PCWSTR(name.as_ptr())) {
                Ok(h) => {
                    let err = GetLastError();
                    let _ = INSTANCE_MUTEX.set(h.0 as isize);
                    err != ERROR_ALREADY_EXISTS
                }
                Err(_) => true,
            }
        };
        if acquired {
            return true;
        }
        if attempt + 1 < attempts {
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
    }
    false
}

fn log_path() -> std::path::PathBuf {
    let dir = std::env::var("APPDATA")
        .map(|a| std::path::PathBuf::from(a).join("Palisades"))
        .unwrap_or_else(|_| std::path::PathBuf::from("."));
    let _ = std::fs::create_dir_all(&dir);
    dir.join("crash.log")
}

/// Installe un hook de panique qui écrit date, message, localisation et
/// backtrace dans `%APPDATA%\Palisades\crash.log` puis laisse le hook par défaut.
pub fn install_crash_log() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let backtrace = std::backtrace::Backtrace::force_capture();
        let text = format!(
            "[{}] panic: {}\n{}\n\n",
            stamp, info, backtrace
        );
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path())
        {
            let _ = f.write_all(text.as_bytes());
        }
        default_hook(info);
    }));
}
