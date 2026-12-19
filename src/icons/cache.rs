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
            egui::TextureOptions::default(),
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
    if let Some(t) = cache.get(key) {
        return Some(t.clone());
    }
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let color = egui::ColorImage::from_rgba_unmultiplied([w, h], img.as_raw());
    let tex = ctx.load_texture(format!("bytes-{}", sanitize(key)), color, egui::TextureOptions::default());
    if cache.len() > 256 {
        cache.clear();
    }
    cache.insert(key.to_string(), tex.clone());
    Some(tex)
}

fn sanitize(s: &str) -> String {
    s.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect()
}
