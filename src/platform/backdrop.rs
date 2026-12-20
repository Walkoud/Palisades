//! Capture de l'écran derrière l'îlot (GDI BitBlt) pour le vrai rendu verre
//! liquide / acrylique, façon Wacisland (DXGI OutputDuplication côté Wacisland).
//! La fenêtre îlot est exclue de la capture via SetWindowDisplayAffinity
//! (WDA_EXCLUDEFROMCAPTURE) pour que le verre refracte le bureau, pas lui-même.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS,
    SRCCOPY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetWindowRect, SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE,
};
use windows::core::PCWSTR;

fn hwnd_by_title(title: &str) -> Option<HWND> {
    let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let h = unsafe { FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr())) }.ok()?;
    if h.0.is_null() {
        None
    } else {
        Some(h)
    }
}

/// Rectangle physique (x, y, w, h) d'une fenêtre par titre.
pub fn window_rect(title: &str) -> Option<(i32, i32, i32, i32)> {
    let h = hwnd_by_title(title)?;
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r) }.ok()?;
    Some((r.left, r.top, r.right - r.left, r.bottom - r.top))
}

/// Exclut la fenêtre des captures d'écran (le verre voit le bureau derrière).
pub fn exclude_from_capture(title: &str) -> bool {
    let Some(h) = hwnd_by_title(title) else {
        return false;
    };
    unsafe { SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE).is_ok() }
}

pub struct Capture {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// BGRA, lignes du haut vers le bas.
    pub bgra: Vec<u8>,
}

/// Capture une région de l'écran en pixels physiques.
pub fn capture_rect(x: i32, y: i32, w: i32, h: i32) -> Option<Capture> {
    if w <= 0 || h <= 0 || w > 8192 || h > 8192 {
        return None;
    }
    unsafe {
        let screen = GetDC(None);
        if screen.0.is_null() {
            return None;
        }
        let mem = CreateCompatibleDC(Some(screen));
        if mem.0.is_null() {
            ReleaseDC(None, screen);
            return None;
        }
        let bmp = CreateCompatibleBitmap(screen, w, h);
        if bmp.0.is_null() {
            DeleteDC(mem);
            ReleaseDC(None, screen);
            return None;
        }
        let old = SelectObject(mem, bmp.into());
        let _ = BitBlt(mem, 0, 0, w, h, Some(screen), x, y, SRCCOPY | CAPTUREBLT);
        let mut bi = BITMAPINFO::default();
        bi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };
        let mut buf = vec![0u8; (w as usize) * (h as usize) * 4];
        let lines = GetDIBits(
            mem,
            bmp,
            0,
            h as u32,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            &mut bi,
            DIB_RGB_COLORS,
        );
        let _ = SelectObject(mem, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        if lines == 0 {
            return None;
        }
        Some(Capture { x, y, w, h, bgra: buf })
    }
}
