use std::ffi::c_void;
use windows::core::{GUID, Interface, PCWSTR};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC,
    SelectObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, HBITMAP, HGDIOBJ,
};
use windows::Win32::Storage::FileSystem::{FILE_FLAGS_AND_ATTRIBUTES, WIN32_FIND_DATAW};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::UI::Shell::{
    IShellItem, IShellItemImageFactory, IShellLinkW, SHCreateItemFromParsingName,
    SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SIIGBF_BIGGERSIZEOK,
    SIIGBF_ICONONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

pub struct IconImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

const MAX_ICON_DIM: u32 = 128;

pub fn extract(path: &str) -> Option<IconImage> {
    if path.is_empty() {
        return None;
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    // Le shell sur le chemin d'origine d'abord : pour un .lnk, il applique
    // l'IconLocation personnalisé du raccourci (ex. profils TcNo) et l'overlay
    // de raccourci, comme le PathToImageConverter du .NET. Résoudre la cible
    // d'abord perdait ces icônes (tous les raccourcis d'un même exe finissaient
    // avec l'icône générique de l'exe).
    if let Some(img) = extract_highres(path) {
        return Some(img);
    }
    if let Some(target) = resolve_lnk(path) {
        if let Some(img) = extract_highres(&target) {
            return Some(img);
        }
    }
    extract_fallback(path)
}

/// Cible résolue d'un raccourci .lnk (IShellLinkW).
pub fn lnk_target(path: &str) -> Option<String> {
    resolve_lnk(path)
}

fn resolve_lnk(path: &str) -> Option<String> {
    if !path.to_lowercase().ends_with(".lnk") {
        return None;
    }
    unsafe {
        let clsid = GUID::from_u128(0x00021401_0000_0000_c000_000000000046);
        let link: IShellLinkW = CoCreateInstance(&clsid, None, CLSCTX_INPROC_SERVER).ok()?;
        let persist: IPersistFile = link.cast().ok()?;
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        persist.Load(PCWSTR(wide.as_ptr()), windows::Win32::System::Com::STGM(0)).ok()?;
        let mut buf = [0u16; 1024];
        let mut find = WIN32_FIND_DATAW::default();
        link.GetPath(&mut buf, &mut find, 0)
        .ok()?;
        let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        let s = String::from_utf16_lossy(&buf[..end]);
        if s.is_empty() { None } else { Some(s) }
    }
}

fn extract_highres(path: &str) -> Option<IconImage> {
    unsafe {
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let item: IShellItem = SHCreateItemFromParsingName(
            PCWSTR(wide.as_ptr()),
            None::<&windows::Win32::System::Com::IBindCtx>,
        )
        .ok()?;
        let factory: IShellItemImageFactory = item.cast().ok()?;
        let hbm = factory
            .GetImage(
                SIZE { cx: 256, cy: 256 },
                SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            )
            .ok()?;
        let img = bitmap_to_rgba(hbm);
        let _ = DeleteObject(HGDIOBJ(hbm.0));
        img
    }
}

fn downscale(img: IconImage) -> IconImage {
    let (w, h) = (img.width, img.height);
    if w <= MAX_ICON_DIM && h <= MAX_ICON_DIM {
        return img;
    }
    let scale = MAX_ICON_DIM as f32 / w.max(h) as f32;
    let nw = ((w as f32 * scale) as u32).max(1);
    let nh = ((h as f32 * scale) as u32).max(1);
    let mut out = vec![0u8; (nw * nh * 4) as usize];
    for y in 0..nh {
        let sy = ((y as f32 / scale) as u32).min(h - 1);
        for x in 0..nw {
            let sx = ((x as f32 / scale) as u32).min(w - 1);
            let si = ((sy * w + sx) * 4) as usize;
            let di = ((y * nw + x) * 4) as usize;
            out[di..di + 4].copy_from_slice(&img.rgba[si..si + 4]);
        }
    }
    IconImage { width: nw, height: nh, rgba: out }
}

fn bitmap_to_rgba(hbm_color: HBITMAP) -> Option<IconImage> {
    unsafe {
        if hbm_color.is_invalid() {
            return None;
        }
        let mut bitmap = BITMAP::default();
        let got = GetObjectW(
            HGDIOBJ(hbm_color.0),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bitmap as *mut BITMAP as *mut c_void),
        );
        if got == 0 {
            return None;
        }
        let w = bitmap.bmWidth.max(0) as u32;
        let h = bitmap.bmHeight.max(0) as u32;
        if w == 0 || h == 0 || w > 1024 || h > 1024 {
            return None;
        }
        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let old = SelectObject(mem_dc, HGDIOBJ(hbm_color.0));
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: 0,
            biSizeImage: w * h * 4,
            ..Default::default()
        };
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        let lines = GetDIBits(
            mem_dc,
            hbm_color,
            0,
            h,
            Some(bgra.as_mut_ptr() as *mut c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        SelectObject(mem_dc, old);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
        if lines == 0 {
            return None;
        }
        let mut rgba = vec![0u8; bgra.len()];
        for i in (0..bgra.len()).step_by(4) {
            rgba[i] = bgra[i + 2];
            rgba[i + 1] = bgra[i + 1];
            rgba[i + 2] = bgra[i];
            rgba[i + 3] = bgra[i + 3];
        }
        if rgba.iter().skip(3).step_by(4).all(|&a| a == 0) {
            for i in (3..rgba.len()).step_by(4) {
                rgba[i] = 255;
            }
        }
        Some(downscale(IconImage { width: w, height: h, rgba }))
    }
}

fn extract_fallback(path: &str) -> Option<IconImage> {
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut info = SHFILEINFOW::default();
    let res = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if res == 0 || info.hIcon.is_invalid() {
        return None;
    }
    let hicon = info.hIcon;
    let result = extract_from_hicon(hicon);
    unsafe {
        let _ = DestroyIcon(hicon);
    }
    result
}

fn extract_from_hicon(hicon: windows::Win32::UI::WindowsAndMessaging::HICON) -> Option<IconImage> {
    unsafe {
        let mut icon_info = ICONINFO::default();
        GetIconInfo(hicon, &mut icon_info).ok()?;
        let hbm_color = icon_info.hbmColor;
        let hbm_mask = icon_info.hbmMask;
        let result = bitmap_to_rgba(hbm_color);
        if !hbm_color.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(hbm_color.0));
        }
        if !hbm_mask.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(hbm_mask.0));
        }
        result
    }
}