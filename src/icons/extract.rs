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
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GetIconInfo, PrivateExtractIconsW, HICON, ICONINFO,
};

pub struct IconImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

// 96 px couvre les icones affichees jusqu'a 72 px (52 px en config) meme a
// 125 % de mise a l'echelle, avec ~44 % de pixels en moins que 128 px.
const MAX_ICON_DIM: u32 = 96;

pub fn extract(path: &str) -> Option<IconImage> {
    if path.is_empty() {
        return None;
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let lower = path.to_lowercase();
    if lower.ends_with(".lnk") {
        let info = lnk_info(path);
        // 1) IconLocation explicite du raccourci (ex. profils TcNo, dll indexé).
        if !info.icon_path.is_empty() {
            if let Some(img) = extract_private_icon(&info.icon_path, info.icon_index) {
                return Some(img);
            }
        }
        // 2) Ressource icône de l'exe/dll cible : PrivateExtractIconsW donne
        //    l'icône pleine taille (IShellItemImageFactory renvoie parfois une
        //    minuscule icône 32 px centrée dans un canevas 256 transparent).
        if !info.target.is_empty() {
            if let Some(img) = extract_private_icon(&info.target, 0) {
                return Some(img);
            }
        }
        // 3) Shell sur le .lnk, puis sur la cible.
        if let Some(img) = extract_highres(path) {
            return Some(img);
        }
        if !info.target.is_empty() {
            if let Some(img) = extract_highres(&info.target) {
                return Some(img);
            }
        }
        return extract_fallback(path).or_else(|| {
            if info.target.is_empty() {
                None
            } else {
                extract_fallback(&info.target)
            }
        });
    }
    // Exe/dll/ico : ressource native d'abord, puis shell.
    if lower.ends_with(".exe") || lower.ends_with(".dll") || lower.ends_with(".ico") {
        if let Some(img) = extract_private_icon(path, 0) {
            return Some(img);
        }
    }
    if let Some(img) = extract_highres(path) {
        return Some(img);
    }
    extract_fallback(path)
}

struct LnkInfo {
    target: String,
    icon_path: String,
    icon_index: i32,
}

fn lnk_info(path: &str) -> LnkInfo {
    let mut info = LnkInfo {
        target: String::new(),
        icon_path: String::new(),
        icon_index: 0,
    };
    unsafe {
        let clsid = GUID::from_u128(0x00021401_0000_0000_c000_000000000046);
        let Ok(link) = CoCreateInstance::<_, IShellLinkW>(&clsid, None, CLSCTX_INPROC_SERVER) else {
            return info;
        };
        let Ok(persist) = link.cast::<IPersistFile>() else {
            return info;
        };
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        if persist
            .Load(PCWSTR(wide.as_ptr()), windows::Win32::System::Com::STGM(0))
            .is_err()
        {
            return info;
        }
        let mut buf = [0u16; 1024];
        let mut find = WIN32_FIND_DATAW::default();
        if link.GetPath(&mut buf, &mut find, 0).is_ok() {
            let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
            info.target = String::from_utf16_lossy(&buf[..end]);
        }
        let mut ibuf = [0u16; 260];
        let mut idx = 0i32;
        if link.GetIconLocation(&mut ibuf, &mut idx).is_ok() {
            let end = ibuf.iter().position(|c| *c == 0).unwrap_or(ibuf.len());
            info.icon_path = String::from_utf16_lossy(&ibuf[..end]);
            info.icon_index = idx;
        }
    }
    info
}

/// Cible résolue d'un raccourci .lnk (IShellLinkW).
pub fn lnk_target(path: &str) -> Option<String> {
    resolve_lnk(path)
}

fn resolve_lnk(path: &str) -> Option<String> {
    if !path.to_lowercase().ends_with(".lnk") {
        return None;
    }
    let info = lnk_info(path);
    if info.target.is_empty() {
        None
    } else {
        Some(info.target)
    }
}

/// Remplace les `%VAR%` d'un chemin d'icône (les variables inconnues restent).
fn expand_env(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(a) = rest.find('%') {
        out.push_str(&rest[..a]);
        let after = &rest[a + 1..];
        if let Some(b) = after.find('%') {
            let name = &after[..b];
            if !name.is_empty() {
                if let Ok(v) = std::env::var(name) {
                    out.push_str(&v);
                    rest = &after[b + 1..];
                    continue;
                }
            }
        }
        out.push('%');
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Icône d'un exe/dll/ico via PrivateExtractIconsW, à la plus grande taille
/// disponible (MAX_ICON_DIM), sans canevas transparent autour.
fn extract_private_icon(file: &str, index: i32) -> Option<IconImage> {
    if file.is_empty() {
        return None;
    }
    let path = expand_env(file);
    if !std::path::Path::new(&path).exists() {
        return None;
    }
    let mut arr = [0u16; 260];
    for (i, c) in path.encode_utf16().enumerate() {
        if i < 259 {
            arr[i] = c;
        }
    }
    unsafe {
        for sz in [MAX_ICON_DIM as i32, 64, 48, 32, 16] {
            let mut hicon = HICON::default();
            let n = PrivateExtractIconsW(
                &arr,
                index,
                sz,
                sz,
                Some(std::slice::from_mut(&mut hicon)),
                None,
                0,
            );
            if n > 0 && !hicon.is_invalid() {
                let img = extract_from_hicon(hicon);
                let _ = DestroyIcon(hicon);
                if img.is_some() {
                    return img;
                }
            }
        }
    }
    None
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
