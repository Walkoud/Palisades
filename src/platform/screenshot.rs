//! Capture d'ecran du bureau (GDI BitBlt) pour les snapshots.

use std::path::{Path, PathBuf};

/// Dossier des captures de snapshots, partage avec l'ancien .NET
/// (`%LOCALAPPDATA%\Palisades\snapshots`).
pub fn snapshots_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Palisades").join("snapshots")
}

/// Capture l'ecran principal (bureau + fenetres visibles) en PNG.
pub fn capture_screen_png(path: &Path) -> Result<(), String> {
    use windows::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
        GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT,
        DIB_RGB_COLORS, HGDIOBJ, ROP_CODE, SRCCOPY,
    };
    let (w, h) = crate::platform::dwm::screen_size();
    if w <= 0 || h <= 0 {
        return Err("no screen".to_string());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let pixels: Vec<u8>;
    unsafe {
        let screen = GetDC(None);
        if screen.0.is_null() {
            return Err("GetDC failed".to_string());
        }
        let mem = CreateCompatibleDC(Some(screen));
        if mem.0.is_null() {
            ReleaseDC(None, screen);
            return Err("CreateCompatibleDC failed".to_string());
        }
        let bmp = CreateCompatibleBitmap(screen, w, h);
        if bmp.0.is_null() {
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            return Err("CreateCompatibleBitmap failed".to_string());
        }
        let old = SelectObject(mem, HGDIOBJ(bmp.0));
        let rop = ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0);
        let blt = BitBlt(mem, 0, 0, w, h, Some(screen), 0, 0, rop);
        let _ = SelectObject(mem, old);
        if blt.is_err() {
            let _ = DeleteObject(HGDIOBJ(bmp.0));
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            return Err("BitBlt failed".to_string());
        }
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = w;
        bmi.bmiHeader.biHeight = -h;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;
        let mut buf = vec![0u8; (w as usize) * (h as usize) * 4];
        let lines = GetDIBits(
            mem,
            bmp,
            0,
            h as u32,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        let _ = DeleteObject(HGDIOBJ(bmp.0));
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        if lines <= 0 {
            return Err("GetDIBits failed".to_string());
        }
        pixels = buf;
    }
    let mut rgba = vec![0u8; (w as usize) * (h as usize) * 4];
    for (i, px) in pixels.chunks_exact(4).enumerate() {
        rgba[i * 4] = px[2];
        rgba[i * 4 + 1] = px[1];
        rgba[i * 4 + 2] = px[0];
        rgba[i * 4 + 3] = 255;
    }
    let img = image::RgbaImage::from_raw(w as u32, h as u32, rgba)
        .ok_or_else(|| "bad image buffer".to_string())?;
    image::DynamicImage::ImageRgba8(img)
        .save_with_format(path, image::ImageFormat::Png)
        .map_err(|e| e.to_string())
}

/// Capture le bureau dans `snapshots/<id>.png` ; retourne le chemin si succes.
pub fn capture_snapshot(id: &str) -> Option<String> {
    let path = snapshots_dir().join(format!("{id}.png"));
    capture_screen_png(&path)
        .ok()
        .map(|_| path.to_string_lossy().to_string())
}

pub fn remove_snapshot_file(path: Option<&str>) {
    if let Some(p) = path {
        if !p.is_empty() {
            let _ = std::fs::remove_file(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_desktop_png_to_temp() {
        let p = std::env::temp_dir().join(format!(
            "palisades_screen_capture_test_{}.png",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&p);
        match capture_screen_png(&p) {
            Ok(()) => {
                let bytes = std::fs::read(&p).expect("png ecrit");
                assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']));
                let img = image::load_from_memory(&bytes).expect("png valide");
                assert!(img.width() > 0 && img.height() > 0);
                let _ = std::fs::remove_file(&p);
            }
            Err(e) => {
                // Contexte headless / sans bureau : on ne fait pas echouer la CI.
                eprintln!("capture ecran indisponible dans ce contexte: {e}");
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}
