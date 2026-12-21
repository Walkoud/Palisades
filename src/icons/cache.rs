use crate::icons::extract;
use std::collections::HashMap;

pub struct IconCache {
    map: HashMap<String, (egui::TextureHandle, egui::load::SizedTexture)>,
    /// Chemins dont l'extraction a échoué : sans ce cache négatif, chaque frame
    /// (dashboard, overlay) retentait l'extraction shell/COM du même chemin
    /// (plusieurs ms par frame). Vidé par `IconCache::default()` (RefreshIcons).
    failed: std::collections::HashSet<String>,
}

impl Default for IconCache {
    fn default() -> Self {
        IconCache { map: HashMap::new(), failed: std::collections::HashSet::new() }
    }
}

impl IconCache {
    pub fn get(&mut self, ctx: &egui::Context, source_path: &str) -> Option<egui::load::SizedTexture> {
        if source_path.is_empty() {
            return None;
        }
        if let Some((_, sized)) = self.map.get(source_path) {
            return Some(*sized);
        }
        if self.failed.contains(source_path) {
            return None;
        }
        let Some(img) = extract::extract(source_path) else {
            if self.failed.len() > 2048 {
                self.failed.clear();
            }
            self.failed.insert(source_path.to_string());
            return None;
        };
        let color = egui::ColorImage::from_rgba_unmultiplied(
            [img.width as usize, img.height as usize],
            &img.rgba,
        );
        let tex = ctx.load_texture(
            format!("icon-{}", sanitize(source_path)),
            color,
            egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear)),
        );
        let sized = egui::load::SizedTexture::from_handle(&tex);
        if self.map.len() > 512 {
            self.map.clear();
        }
        self.map.insert(source_path.to_string(), (tex, sized));
        Some(sized)
    }
}

pub fn texture_from_bytes(ctx: &egui::Context, key: &str, bytes: &[u8], cache: &mut HashMap<String, egui::TextureHandle>) -> Option<egui::TextureHandle> {
    texture_from_bytes_capped(ctx, key, bytes, cache, 128)
}

/// Variante avec dimension maximale choisie (aperçus de snapshots en 1280 px).
pub fn texture_from_bytes_capped(
    ctx: &egui::Context,
    key: &str,
    bytes: &[u8],
    cache: &mut HashMap<String, egui::TextureHandle>,
    max_size: u32,
) -> Option<egui::TextureHandle> {
    if let Some(t) = cache.get(key) {
        return Some(t.clone());
    }
    let mut img = image::load_from_memory(bytes).ok()?.to_rgba8();
    // Les logos ESPN font 500x500 et sont dessinés à 12-24 px : sans
    // préréduction ni mipmaps, la minification linéaire échantillonne 4 texels
    // et donne des armoiries pixelisées. On plafonne à 128 px puis on active
    // les mipmaps (egui_glow les génère).
    let max_dim = img.width().max(img.height());
    if max_dim > max_size {
        let scale = max_size as f32 / max_dim as f32;
        let nw = ((img.width() as f32 * scale).round() as u32).max(1);
        let nh = ((img.height() as f32 * scale).round() as u32).max(1);
        img = image::imageops::resize(&img, nw, nh, image::imageops::FilterType::Triangle);
    }
    let (w, h) = (img.width() as usize, img.height() as usize);
    let color = egui::ColorImage::from_rgba_unmultiplied([w, h], img.as_raw());
    let opts = egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
    let tex = ctx.load_texture(format!("bytes-{}", sanitize(key)), color, opts);
    if cache.len() > 256 {
        cache.clear();
    }
    cache.insert(key.to_string(), tex.clone());
    Some(tex)
}

fn sanitize(s: &str) -> String {
    s.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_remote_image_is_downscaled_before_texture() {
        let ctx = egui::Context::default();
        let img = image::RgbaImage::from_pixel(500, 500, image::Rgba([200, 30, 40, 255]));
        let mut bytes = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .unwrap();
        let mut cache = HashMap::new();
        let tex = texture_from_bytes(&ctx, "crest-test", &bytes, &mut cache).unwrap();
        let [w, h] = tex.resolution();
        assert_eq!((w, h), (128, 128), "logo 500px réduit à 128px");
    }
}
