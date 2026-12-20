//! Port CPU du shader Liquid Glass de Wacisland (src/gfx/liquid_glass.hlsl,
//! lui-même dérivé de liquid-rust) + acrylique dépoli.
//! Même optique : SDF rounded/squircle, biseau (bevel_slope), réfraction de
//! Snell, dispersion chromatique, teinte de fond, spéculaire vertical haut/bas,
//! rim interne double face et hairline. Rendu dans une texture egui à partir
//! d'une capture du bureau derrière la fenêtre.

const ETA: f32 = 1.56;
const KIT_OFFSET: f32 = 40.0;

fn erf_approx(x: f32) -> f32 {
    let c = x.clamp(-4.0, 4.0);
    (c * (1.1283792 + 0.1003 * c * c)).tanh()
}

fn phi(x: f32, sigma: f32) -> f32 {
    0.5 + 0.5 * erf_approx(x / (sigma.max(1e-3) * 1.4142135))
}

/// SDF rounded-rect avec coin squircle (n = 2 dans Wacisland). Retourne
/// (distance, gradient x, gradient y).
fn sdg_rrect(px: f32, py: f32, hw: f32, hh: f32, r: f32, n: f32, soft: f32) -> (f32, f32, f32) {
    let sgx = if px >= 0.0 { 1.0 } else { -1.0 };
    let sgy = if py >= 0.0 { 1.0 } else { -1.0 };
    let wx = px.abs() - (hw - r);
    let wy = py.abs() - (hh - r);
    let g = wx.max(wy);
    if g > 0.0 {
        let qx = wx.max(1e-7);
        let qy = wy.max(1e-7);
        if n <= 2.001 {
            let l = (qx * qx + qy * qy).sqrt();
            (l - r, sgx * qx / l, sgy * qy / l)
        } else {
            let l = (qx.powf(n) + qy.powf(n)).powf(1.0 / n);
            let gx = (qx / l).powf(n - 1.0);
            let gy = (qy / l).powf(n - 1.0);
            let gl = (gx * gx + gy * gy).sqrt().max(1e-6);
            ((l - r) / gl, sgx * gx / gl, sgy * gy / gl)
        }
    } else {
        let ex = ((wx - g) / soft.max(1e-3)).exp();
        let ey = ((wy - g) / soft.max(1e-3)).exp();
        let l = (ex * ex + ey * ey).sqrt().max(1e-6);
        (g - r, sgx * ex / l, sgy * ey / l)
    }
}

fn bevel_slope(t: f32) -> f32 {
    let u = 1.0 - t;
    let u3 = u * u * u;
    u3 * (1.0 - u3 * u).max(1e-5).powf(-0.75)
}

fn refract_offset(slope: f32, eta: f32) -> f32 {
    let theta = slope.atan();
    let s = (theta.sin() / eta).clamp(-1.0, 1.0);
    (theta - s.asin()).tan()
}

fn inner_shadow_rrect(
    rx: f32,
    ry: f32,
    hw: f32,
    hh: f32,
    r: f32,
    n: f32,
    soft: f32,
    ox: f32,
    oy: f32,
    grow: f32,
    sigma: f32,
) -> f32 {
    let hole = sdg_rrect(rx - ox, ry - oy, hw, hh, r, n, soft).0 - grow;
    phi(hole, sigma)
}

fn blend_lum(r: f32, g: f32, b: f32) -> f32 {
    0.3 * r + 0.59 * g + 0.11 * b
}

fn saturate(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[derive(Clone, Copy, Debug)]
pub struct LiquidParams {
    pub canvas_w: f32,
    pub canvas_h: f32,
    /// Rayon des coins en pixels physiques.
    pub corner_r: f32,
    /// Épaisseur du biseau (26 * scale comme Wacisland).
    pub depth: f32,
    /// Échelle DPI (scale).
    pub pt: f32,
    pub refraction: f32,
    pub dispersion: f32,
    pub bg_overlay_alpha: f32,
    pub specular: f32,
    pub magnify: f32,
    pub is_dark: bool,
    /// Position de la fenêtre et de la capture en pixels écran.
    pub win_x: i32,
    pub win_y: i32,
    pub cap_x: i32,
    pub cap_y: i32,
    pub cap_w: i32,
    pub cap_h: i32,
}

fn sample_bg(cap: &[u8], p: &LiquidParams, cx: f32, cy: f32) -> [f32; 3] {
    let lx = (cx + (p.win_x - p.cap_x) as f32).clamp(0.5, (p.cap_w as f32 - 0.5).max(0.5));
    let ly = (cy + (p.win_y - p.cap_y) as f32).clamp(0.5, (p.cap_h as f32 - 0.5).max(0.5));
    let ix = (lx as i32).clamp(0, p.cap_w - 1);
    let iy = (ly as i32).clamp(0, p.cap_h - 1);
    let o = ((iy * p.cap_w + ix) * 4) as usize;
    // Capture BGRA -> RGB
    [
        cap[o + 2] as f32 / 255.0,
        cap[o + 1] as f32 / 255.0,
        cap[o] as f32 / 255.0,
    ]
}

/// Rend le verre liquide : retourne RGBA droit (non prémultiplié), largeur
/// canvas_w, hauteur canvas_h.
pub fn render_liquid_glass(cap: &[u8], p: &LiquidParams) -> Vec<u8> {
    let w = p.canvas_w.max(1.0) as usize;
    let h = p.canvas_h.max(1.0) as usize;
    let mut out = vec![0u8; w * h * 4];
    let hw = p.canvas_w * 0.5;
    let hh = p.canvas_h * 0.5;
    let depth = p.depth.max(1.0);
    let pt = p.pt.max(0.5);
    let soft = depth * 0.35;
    let refraction = p.refraction;
    let dispersion = p.dispersion;
    let overlay_a = saturate(p.bg_overlay_alpha);
    let spec_strength = p.specular.max(0.0);
    let rim_strength = spec_strength * 0.20;
    let hair_strength = spec_strength * 0.22;
    let mag = p.magnify.max(1.0);
    let overlay = if p.is_dark {
        [0.035f32, 0.038, 0.048]
    } else {
        [0.985f32, 0.990, 1.000]
    };
    let disp = dispersion * 0.25;
    for y in 0..h {
        let py = y as f32 + 0.5;
        let rel_y = py - hh;
        for x in 0..w {
            let px = x as f32 + 0.5;
            let rel_x = px - hw;
            let (d0, nx0, ny0) = sdg_rrect(rel_x, rel_y, hw, hh, p.corner_r, 2.0, soft);
            let glen = (nx0 * nx0 + ny0 * ny0).sqrt().max(1e-3);
            let d = d0 / glen;
            let nx = nx0 / glen;
            let ny = ny0 / glen;
            let cov = saturate(0.5 - d);
            if cov <= 0.0001 {
                continue;
            }
            // 1. Magnification convexe + réfraction Snell du biseau + dispersion.
            let base_x = hw + rel_x / mag;
            let base_y = hh + rel_y / mag;
            let t = saturate(-d / depth);
            let mut col;
            if t < 1.0 && refraction > 0.0 {
                let slope = bevel_slope(t);
                let reach = refraction * depth;
                let off_g = reach * refract_offset(slope, ETA);
                if disp > 0.0 {
                    let off_r = reach * refract_offset(slope, ETA - disp);
                    let off_b = reach * refract_offset(slope, ETA + disp);
                    let cr = sample_bg(cap, p, base_x - nx * off_r, base_y - ny * off_r);
                    let cg = sample_bg(cap, p, base_x - nx * off_g, base_y - ny * off_g);
                    let cb = sample_bg(cap, p, base_x - nx * off_b, base_y - ny * off_b);
                    col = [cr[0], cg[1], cb[2]];
                } else {
                    col = sample_bg(cap, p, base_x - nx * off_g, base_y - ny * off_g);
                }
            } else {
                col = sample_bg(cap, p, base_x, base_y);
            }
            // 2. Teinte de fond (obsidienne sombre ou blanc selon thème).
            if overlay_a > 0.0001 {
                for i in 0..3 {
                    col[i] = col[i] + (overlay[i] - col[i]) * overlay_a;
                }
            }
            // 3. Spéculaire vertical (haut vif, bas plus doux, zéro sur les côtés).
            if spec_strength > 0.0001 {
                let top_w = (-ny).max(0.0).powf(2.4);
                let bot_w = ny.max(0.0).powf(2.4);
                let dir = top_w + bot_w * 0.42;
                if dir > 0.0005 {
                    let line_w = (d / (1.15 * pt)).exp();
                    let lum = blend_lum(col[0], col[1], col[2]);
                    let mut hi = [0.0f32; 3];
                    for i in 0..3 {
                        let vivid = lum + (col[i] - lum) * 1.8;
                        let base = match i {
                            0 => 0.32,
                            1 => 0.34,
                            _ => 0.38,
                        };
                        let lit = saturate(vivid * 1.35 + base);
                        hi[i] = saturate(lit + (1.0 - lit) * 0.56);
                    }
                    let k = saturate(line_w * dir * spec_strength * 1.15);
                    for i in 0..3 {
                        col[i] += (hi[i] - col[i]) * k;
                    }
                    // 4. Rim interne double face + hairline 1.25 pt.
                    if -d < 45.0 * pt {
                        let o = (KIT_OFFSET * pt).min(hw.min(hh) * 1.6);
                        if rim_strength > 0.0 {
                            let sigma = 4.2 * pt;
                            let rim_top = inner_shadow_rrect(
                                rel_x, rel_y, hw, hh, p.corner_r, 2.0, soft, 0.0, o, o, sigma,
                            ) * top_w;
                            let rim_bot = inner_shadow_rrect(
                                rel_x, rel_y, hw, hh, p.corner_r, 2.0, soft, 0.0, -o, o, sigma,
                            ) * bot_w
                                * 0.40;
                            let add = rim_strength * (rim_top + rim_bot);
                            for c in col.iter_mut() {
                                *c += add;
                            }
                        }
                        if hair_strength > 0.0 {
                            let hh_px = 1.25 * pt;
                            let sigma = 0.24 * pt;
                            let line_top = inner_shadow_rrect(
                                rel_x, rel_y, hw, hh, p.corner_r, 2.0, soft, 0.0, hh_px, 0.0,
                                sigma,
                            ) * top_w;
                            let line_bot = inner_shadow_rrect(
                                rel_x, rel_y, hw, hh, p.corner_r, 2.0, soft, 0.0, -hh_px, 0.0,
                                sigma,
                            ) * bot_w
                                * 0.40;
                            let add = hair_strength * (line_top + line_bot);
                            for c in col.iter_mut() {
                                *c += add;
                            }
                        }
                    }
                }
            }
            let out_a = cov; // has_backdrop = 1
            let idx = (y * w + x) * 4;
            out[idx] = (saturate(col[0]) * 255.0).round() as u8;
            out[idx + 1] = (saturate(col[1]) * 255.0).round() as u8;
            out[idx + 2] = (saturate(col[2]) * 255.0).round() as u8;
            out[idx + 3] = (out_a * 255.0).round() as u8;
        }
    }
    out
}

/// Acrylique dépoli : flou gaussien approché (2 passes box) de la capture +
/// teinte unie + coins arrondis (alpha SDF).
#[allow(clippy::too_many_arguments)]
pub fn render_acrylic(
    cap: &[u8],
    cap_w: usize,
    cap_h: usize,
    canvas_w: usize,
    canvas_h: usize,
    corner_r: f32,
    win_x: i32,
    win_y: i32,
    cap_x: i32,
    cap_y: i32,
    tint: [u8; 3],
    tint_alpha: f32,
    blur_radius: f32,
) -> Vec<u8> {
    let mut out = vec![0u8; canvas_w * canvas_h * 4];
    let ox = (win_x - cap_x) as i32;
    let oy = (win_y - cap_y) as i32;
    // Flou box séparable sur la capture (RGBA).
    let r = (blur_radius.round() as i32).clamp(0, 48) as usize;
    let mut tmp = vec![0u8; cap_w * cap_h * 4];
    let mut blurred = cap.to_vec();
    if r > 0 {
        let count = (2 * r + 1) as i32;
        for _pass in 0..2 {
            // Horizontal
            for y in 0..cap_h {
                let mut sum = [0i32; 3];
                for k in 0..=(2 * r) {
                    let xx = (k as i32 - r as i32).clamp(0, cap_w as i32 - 1) as usize;
                    let o = (y * cap_w + xx) * 4;
                    sum[0] += blurred[o + 2] as i32;
                    sum[1] += blurred[o + 1] as i32;
                    sum[2] += blurred[o] as i32;
                }
                for x in 0..cap_w {
                    let o = (y * cap_w + x) * 4;
                    tmp[o] = (sum[2] / count) as u8;
                    tmp[o + 1] = (sum[1] / count) as u8;
                    tmp[o + 2] = (sum[0] / count) as u8;
                    tmp[o + 3] = 255;
                    let xin = (x + r + 1).min(cap_w - 1);
                    let xout = x.saturating_sub(r);
                    let oi = (y * cap_w + xin) * 4;
                    let oo = (y * cap_w + xout) * 4;
                    sum[0] += blurred[oi + 2] as i32 - blurred[oo + 2] as i32;
                    sum[1] += blurred[oi + 1] as i32 - blurred[oo + 1] as i32;
                    sum[2] += blurred[oi] as i32 - blurred[oo] as i32;
                }
            }
            // Vertical
            for x in 0..cap_w {
                let mut sum = [0i32; 3];
                for k in 0..=(2 * r) {
                    let yy = (k as i32 - r as i32).clamp(0, cap_h as i32 - 1) as usize;
                    let o = (yy * cap_w + x) * 4;
                    sum[0] += tmp[o] as i32;
                    sum[1] += tmp[o + 1] as i32;
                    sum[2] += tmp[o + 2] as i32;
                }
                for y in 0..cap_h {
                    let o = (y * cap_w + x) * 4;
                    blurred[o] = (sum[0] / count) as u8;
                    blurred[o + 1] = (sum[1] / count) as u8;
                    blurred[o + 2] = (sum[2] / count) as u8;
                    blurred[o + 3] = 255;
                    let yin = (y + r + 1).min(cap_h - 1);
                    let yout = y.saturating_sub(r);
                    let oi = (yin * cap_w + x) * 4;
                    let oo = (yout * cap_w + x) * 4;
                    sum[0] += tmp[oi] as i32 - tmp[oo] as i32;
                    sum[1] += tmp[oi + 1] as i32 - tmp[oo + 1] as i32;
                    sum[2] += tmp[oi + 2] as i32 - tmp[oo + 2] as i32;
                }
            }
        }
    }
    let ta = saturate(tint_alpha);
    let hw = canvas_w as f32 * 0.5;
    let hh = canvas_h as f32 * 0.5;
    for y in 0..canvas_h {
        for x in 0..canvas_w {
            let cx = (x as i32 + ox).clamp(0, cap_w as i32 - 1) as usize;
            let cy = (y as i32 + oy).clamp(0, cap_h as i32 - 1) as usize;
            let o = (cy * cap_w + cx) * 4;
            let br = blurred[o + 2] as f32;
            let bg = blurred[o + 1] as f32;
            let bb = blurred[o] as f32;
            let fr = br + (tint[0] as f32 - br) * ta;
            let fg = bg + (tint[1] as f32 - bg) * ta;
            let fb = bb + (tint[2] as f32 - bb) * ta;
            // Coins arrondis (SDF simple, coins seulement).
            let px = x as f32 + 0.5 - hw;
            let py = y as f32 + 0.5 - hh;
            let qx = px.abs() - (hw - corner_r);
            let qy = py.abs() - (hh - corner_r);
            let dist = if qx > 0.0 && qy > 0.0 {
                (qx * qx + qy * qy).sqrt() - corner_r
            } else {
                qx.max(qy) - corner_r
            };
            let cov = saturate(0.5 - dist);
            let idx = (y * canvas_w + x) * 4;
            out[idx] = fr.round().clamp(0.0, 255.0) as u8;
            out[idx + 1] = fg.round().clamp(0.0, 255.0) as u8;
            out[idx + 2] = fb.round().clamp(0.0, 255.0) as u8;
            out[idx + 3] = (cov * 255.0).round() as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_capture(w: i32, h: i32, rgb: [u8; 3]) -> Vec<u8> {
        let mut v = vec![0u8; (w * h * 4) as usize];
        for px in v.chunks_exact_mut(4) {
            px[0] = rgb[2];
            px[1] = rgb[1];
            px[2] = rgb[0];
            px[3] = 255;
        }
        v
    }

    #[test]
    fn liquid_glass_shape_alpha_and_center_visible() {
        let w = 60i32;
        let h = 30i32;
        let cap = flat_capture(w, h, [40, 80, 160]);
        let p = LiquidParams {
            canvas_w: w as f32,
            canvas_h: h as f32,
            corner_r: 12.0,
            depth: 14.0,
            pt: 1.0,
            refraction: 0.8 * 1.45,
            dispersion: 0.8 * 0.28,
            bg_overlay_alpha: 0.15,
            specular: 0.7,
            magnify: 1.12,
            is_dark: true,
            win_x: 0,
            win_y: 0,
            cap_x: 0,
            cap_y: 0,
            cap_w: w,
            cap_h: h,
        };
        let out = render_liquid_glass(&cap, &p);
        // Coin (0,0) transparent (hors coins arrondis).
        assert_eq!(out[3], 0);
        // Centre opaque et teinté (bleu dominant).
        let c = ((h / 2) as usize * w as usize + (w / 2) as usize) * 4;
        assert_eq!(out[c + 3], 255);
        assert!(out[c + 2] > out[c], "bleu dominant attendu");
    }

    #[test]
    fn liquid_glass_top_edge_gets_specular_highlight() {
        let w = 80i32;
        let h = 40i32;
        let cap = flat_capture(w, h, [30, 30, 30]);
        let base = LiquidParams {
            canvas_w: w as f32,
            canvas_h: h as f32,
            corner_r: 8.0,
            depth: 18.0,
            pt: 1.0,
            refraction: 0.8 * 1.45,
            dispersion: 0.8 * 0.28,
            bg_overlay_alpha: 0.0,
            specular: 0.9,
            magnify: 1.12,
            is_dark: true,
            win_x: 0,
            win_y: 0,
            cap_x: 0,
            cap_y: 0,
            cap_w: w,
            cap_h: h,
        };
        let with_spec = render_liquid_glass(&cap, &base);
        let mut no_spec = base;
        no_spec.specular = 0.0;
        let plain = render_liquid_glass(&cap, &no_spec);
        // Bande haute au centre : plus lumineuse avec spéculaire.
        let top = (2 * w + w / 2) as usize * 4;
        let bottom = ((h - 3) * w + w / 2) as usize * 4;
        let sum = |v: &[u8], i: usize| v[i] as u32 + v[i + 1] as u32 + v[i + 2] as u32;
        assert!(sum(&with_spec, top) > sum(&plain, top) + 40);
        // Le haut est plus éclairé que le bas (spéculaire vertical).
        assert!(sum(&with_spec, top) > sum(&with_spec, bottom));
    }

    #[test]
    fn acrylic_blur_smooths_contrast_and_rounds_corners() {
        let w = 40usize;
        let h = 24usize;
        // Damier noir/blanc -> flou doit réduire le contraste.
        let mut cap = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let v = if (x + y) % 2 == 0 { 255 } else { 0 };
                let o = (y * w + x) * 4;
                cap[o] = v;
                cap[o + 1] = v;
                cap[o + 2] = v;
                cap[o + 3] = 255;
            }
        }
        let out = render_acrylic(
            &cap, w, h, w, h, 6.0, 0, 0, 0, 0, [20, 30, 40], 0.5, 4.0,
        );
        assert_eq!(out[3], 0, "coin arrondi transparent");
        let c = ((h / 2) * w + w / 2) * 4;
        assert_eq!(out[c + 3], 255);
        assert!(out[c] > 10 && out[c] < 160, "flou + teinte attendus: {}", out[c]);
    }
}
