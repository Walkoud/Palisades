//! Rendu logiciel basse resolution de la scene Ambient, redessine dans une
//! petite fenetre GDI que le DWM etire en plein ecran via un thumbnail.
//! Aucun contexte OpenGL n'est cree ni presente pour cette source : le GPU
//! de Palisades n'est plus sollicite par l'animation du fond.

use crate::core::config::Settings;
use crate::gadgets::nowplaying::MediaState;
use egui::epaint::{Mesh, Primitive};
use egui::{Rect, Vec2};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub struct SoftFrame {
    pub screen: Rect,
    pub settings: Settings,
    pub prev: Option<(Settings, f32)>,
    pub opacity: f32,
    pub frame_us: u64,
}

pub type SoftFrameSlot = Arc<Mutex<Option<Arc<SoftFrame>>>>;

/// Thread de rendu logiciel + envoi GDI vers la fenetre source.
pub struct SoftWorker {
    wake: Arc<(Mutex<u64>, Condvar)>,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl SoftWorker {
    pub fn notify(&self) {
        let (lock, cv) = &*self.wake;
        if let Ok(mut g) = lock.lock() {
            *g = g.wrapping_add(1);
        }
        cv.notify_all();
    }
}

impl Drop for SoftWorker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.notify();
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

pub fn spawn_worker(hwnd: isize, slot: SoftFrameSlot) -> Option<SoftWorker> {
    let wake = Arc::new((Mutex::new(0u64), Condvar::new()));
    let stop = Arc::new(AtomicBool::new(false));
    let wake_t = wake.clone();
    let stop_t = stop.clone();
    let join = std::thread::Builder::new()
        .name("palisades-ambient-soft".to_string())
        .spawn(move || worker_loop(hwnd, slot, wake_t, stop_t))
        .ok()?;
    Some(SoftWorker {
        wake,
        stop,
        join: Some(join),
    })
}

fn worker_loop(
    hwnd: isize,
    slot: SoftFrameSlot,
    wake: Arc<(Mutex<u64>, Condvar)>,
    stop: Arc<AtomicBool>,
) {
    let mut rend = SoftRenderer::new();
    let mut next = Instant::now();
    let mut last_us = 0u64;
    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let frame = slot.lock().ok().and_then(|s| s.clone());
        let frame_us = frame.as_ref().map(|f| f.frame_us).unwrap_or(100_000);
        if last_us != 0 && frame_us != last_us {
            // Cadence changee (retour d'activite, fondu...) : ne pas attendre
            // l'ancien intervalle plus long.
            if frame_us < last_us {
                next = Instant::now();
            }
            last_us = frame_us;
        } else if last_us == 0 {
            last_us = frame_us;
        }
        let now = Instant::now();
        if now >= next {
            if let Some(fr) = frame.as_ref() {
                let (w, h) = rend.render(fr);
                if w > 0 && h > 0 {
                    present(hwnd, rend.buffer(), w, h);
                }
            }
            next += Duration::from_micros(frame_us);
            if next <= Instant::now() {
                next = Instant::now() + Duration::from_micros(frame_us);
            }
        }
        let wait = next.saturating_duration_since(Instant::now());
        if stop.load(Ordering::Relaxed) {
            break;
        }
        if !wait.is_zero() {
            let (lock, cv) = &*wake;
            if let Ok(g) = lock.lock() {
                let _ = cv.wait_timeout(g, wait).unwrap();
            }
        }
    }
}

struct SoftRenderer {
    ctx: egui::Context,
    start: Instant,
    media: MediaState,
    fb: Vec<u32>,
    w: usize,
    h: usize,
}

impl SoftRenderer {
    fn new() -> Self {
        SoftRenderer {
            ctx: egui::Context::default(),
            start: Instant::now(),
            media: MediaState::default(),
            fb: Vec::new(),
            w: 0,
            h: 0,
        }
    }

    fn buffer(&self) -> &[u32] {
        &self.fb
    }

    fn render(&mut self, frame: &SoftFrame) -> (usize, usize) {
        let w = frame.screen.width().round().max(1.0) as usize;
        let h = frame.screen.height().round().max(1.0) as usize;
        if self.w != w || self.h != h {
            self.fb.resize(w * h, 0xFF00_0000);
            self.w = w;
            self.h = h;
        }
        self.fb.fill(0xFF00_0000);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(w as f32, h as f32))),
            time: Some(self.start.elapsed().as_secs_f64()),
            ..Default::default()
        };
        let media = &self.media;
        let out = self.ctx.run_ui(input, |ui| {
            crate::window::ambient::draw_ambient(
                ui,
                frame.screen,
                &frame.settings,
                frame.prev.as_ref().map(|(s, o)| (s, *o)),
                media,
                None,
                None,
                frame.opacity,
                false,
            );
        });
        let shapes = out.shapes;
        let prims = self.ctx.tessellate(shapes, 1.0);
        for cp in &prims {
            if let Primitive::Mesh(mesh) = &cp.primitive {
                raster_mesh(&mut self.fb, w, h, mesh, cp.clip_rect);
            }
        }
        (w, h)
    }
}

fn raster_mesh(fb: &mut [u32], w: usize, h: usize, mesh: &Mesh, clip: Rect) {
    let (mut cl, mut cr, mut ct, mut cb) = (0.0f32, w as f32, 0.0f32, h as f32);
    if clip.min.x.is_finite() && clip.min.y.is_finite() && clip.max.x.is_finite() && clip.max.y.is_finite() {
        cl = cl.max(clip.min.x);
        cr = cr.min(clip.max.x);
        ct = ct.max(clip.min.y);
        cb = cb.min(clip.max.y);
    }
    if cr <= cl || cb <= ct {
        return;
    }
    for idx in mesh.indices.chunks_exact(3) {
        let v0 = &mesh.vertices[idx[0] as usize];
        let v1 = &mesh.vertices[idx[1] as usize];
        let v2 = &mesh.vertices[idx[2] as usize];
        if v0.color.a() == 0 && v1.color.a() == 0 && v2.color.a() == 0 {
            continue;
        }
        raster_tri(fb, w, h, v0, v1, v2, cl, cr, ct, cb);
    }
}

#[inline]
fn edge(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
    (bx - ax) * (py - ay) - (by - ay) * (px - ax)
}

#[allow(clippy::too_many_arguments)]
fn raster_tri(
    fb: &mut [u32],
    w: usize,
    h: usize,
    va: &egui::epaint::Vertex,
    vb: &egui::epaint::Vertex,
    vc: &egui::epaint::Vertex,
    cl: f32,
    cr: f32,
    ct: f32,
    cb: f32,
) {
    let mut a = va;
    let mut b = vb;
    let mut c = vc;
    let mut area = edge(a.pos.x, a.pos.y, b.pos.x, b.pos.y, c.pos.x, c.pos.y);
    if area == 0.0 {
        return;
    }
    if area < 0.0 {
        std::mem::swap(&mut b, &mut c);
        area = -area;
    }
    let min_x = a.pos.x.min(b.pos.x).min(c.pos.x).max(cl);
    let max_x = a.pos.x.max(b.pos.x).max(c.pos.x).min(cr);
    let min_y = a.pos.y.min(b.pos.y).min(c.pos.y).max(ct);
    let max_y = a.pos.y.max(b.pos.y).max(c.pos.y).min(cb);
    let x0 = min_x.floor() as i32;
    let x1 = max_x.ceil() as i32;
    let y0 = min_y.floor() as i32;
    let y1 = max_y.ceil() as i32;
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let x0 = x0.max(0);
    let y0 = y0.max(0);
    let x1 = x1.min(w as i32);
    let y1 = y1.min(h as i32);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    // Aretes orientees a->b, b->c, c->a (aire positive = interieur a gauche
    // dans notre convention y vers le bas). Top-left pour eviter les coutures.
    let (adx0, ady0) = (b.pos.x - a.pos.x, b.pos.y - a.pos.y);
    let (adx1, ady1) = (c.pos.x - b.pos.x, c.pos.y - b.pos.y);
    let (adx2, ady2) = (a.pos.x - c.pos.x, a.pos.y - c.pos.y);
    let tl0 = ady0 < 0.0 || (ady0 == 0.0 && adx0 > 0.0);
    let tl1 = ady1 < 0.0 || (ady1 == 0.0 && adx1 > 0.0);
    let tl2 = ady2 < 0.0 || (ady2 == 0.0 && adx2 > 0.0);
    let ca = [
        a.color.r() as f32,
        a.color.g() as f32,
        a.color.b() as f32,
        a.color.a() as f32,
    ];
    let cb2 = [
        b.color.r() as f32,
        b.color.g() as f32,
        b.color.b() as f32,
        b.color.a() as f32,
    ];
    let cc = [
        c.color.r() as f32,
        c.color.g() as f32,
        c.color.b() as f32,
        c.color.a() as f32,
    ];
    let inv_area = 1.0 / area;
    let px0 = x0 as f32 + 0.5;
    let py0 = y0 as f32 + 0.5;
    // e(a,b,p) = adx*(p.y-a.y) - ady*(p.x-a.x)
    let mut e_ab_row = adx0 * (py0 - a.pos.y) - ady0 * (px0 - a.pos.x);
    let mut e_bc_row = adx1 * (py0 - b.pos.y) - ady1 * (px0 - b.pos.x);
    let mut e_ca_row = adx2 * (py0 - c.pos.y) - ady2 * (px0 - c.pos.x);
    // Poids barycentriques lineaires : couleurs interpolees par pas de 1 px.
    let wa0 = e_bc_row * inv_area;
    let wb0 = e_ca_row * inv_area;
    let wc0 = e_ab_row * inv_area;
    let dwa_dx = -ady1 * inv_area;
    let dwb_dx = -ady2 * inv_area;
    let dwc_dx = -ady0 * inv_area;
    let dwa_dy = adx1 * inv_area;
    let dwb_dy = adx2 * inv_area;
    let dwc_dy = adx0 * inv_area;
    let mut c_row = [0.0f32; 4];
    let mut d_dx = [0.0f32; 4];
    let mut d_dy = [0.0f32; 4];
    for k in 0..4 {
        c_row[k] = ca[k] * wa0 + cb2[k] * wb0 + cc[k] * wc0;
        d_dx[k] = ca[k] * dwa_dx + cb2[k] * dwb_dx + cc[k] * dwc_dx;
        d_dy[k] = ca[k] * dwa_dy + cb2[k] * dwb_dy + cc[k] * dwc_dy;
    }
    let opaque = ca[3] >= 254.5 && cb2[3] >= 254.5 && cc[3] >= 254.5;
    for y in y0..y1 {
        let mut e_ab = e_ab_row;
        let mut e_bc = e_bc_row;
        let mut e_ca = e_ca_row;
        let mut col = c_row;
        let row = y as usize * w;
        for x in x0..x1 {
            let in_ab = e_ab > 0.0 || (e_ab == 0.0 && tl0);
            let in_bc = e_bc > 0.0 || (e_bc == 0.0 && tl1);
            let in_ca = e_ca > 0.0 || (e_ca == 0.0 && tl2);
            if in_ab && in_bc && in_ca {
                let i = row + x as usize;
                if opaque {
                    let ob = col[2].min(255.0) as u32;
                    let og = col[1].min(255.0) as u32;
                    let or = col[0].min(255.0) as u32;
                    fb[i] = 0xFF00_0000 | (or << 16) | (og << 8) | ob;
                } else {
                    let sa = col[3] * (1.0 / 255.0);
                    let inv_a = 1.0 - sa;
                    let dst = fb[i];
                    let db = (dst & 0xFF) as f32;
                    let dg = ((dst >> 8) & 0xFF) as f32;
                    let dr = ((dst >> 16) & 0xFF) as f32;
                    let ob = (col[2] + db * inv_a).min(255.0) as u32;
                    let og = (col[1] + dg * inv_a).min(255.0) as u32;
                    let or = (col[0] + dr * inv_a).min(255.0) as u32;
                    fb[i] = 0xFF00_0000 | (or << 16) | (og << 8) | ob;
                }
            }
            e_ab -= ady0;
            e_bc -= ady1;
            e_ca -= ady2;
            col[0] += d_dx[0];
            col[1] += d_dx[1];
            col[2] += d_dx[2];
            col[3] += d_dx[3];
        }
        e_ab_row += adx0;
        e_bc_row += adx1;
        e_ca_row += adx2;
        for k in 0..4 {
            c_row[k] += d_dy[k];
        }
    }
}

fn present(hwnd: isize, buf: &[u32], w: usize, h: usize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        GetDC, ReleaseDC, SetDIBitsToDevice, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    unsafe {
        let hw = HWND(hwnd as *mut c_void);
        let hdc = GetDC(Some(hw));
        if hdc.0.is_null() {
            return;
        }
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = w as i32;
        bmi.bmiHeader.biHeight = -(h as i32);
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;
        SetDIBitsToDevice(
            hdc,
            0,
            0,
            w as u32,
            h as u32,
            0,
            0,
            0,
            h as u32,
            buf.as_ptr() as *const c_void,
            &bmi,
            DIB_RGB_COLORS,
        );
        ReleaseDC(Some(hw), hdc);
    }
}
