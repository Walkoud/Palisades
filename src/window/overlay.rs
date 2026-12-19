use crate::core::container::Container;
use std::collections::HashSet;

pub fn container_rect(c: &Container, curtain_open: bool, screen_w: f32, screen_h: f32) -> (f32, f32, f32, f32) {
    if c.is_curtain_mode && !c.is_curtain_pinned {
        let dir = c.curtain_direction.to_lowercase();
        if !curtain_open {
            return if dir.contains("right") {
                (screen_w - 48.0, c.y, 48.0, c.height)
            } else if dir.contains("top") {
                (c.x, 0.0, c.width, 48.0)
            } else if dir.contains("bottom") {
                (c.x, screen_h - 48.0, c.width, 48.0)
            } else {
                (0.0, c.y, 48.0, c.height)
            };
        }
        // Un hôte 1x1 (overlay en viewport dédié) ou une taille pas encore connue peut
        // donner un écran plus petit que le minimum du clamp : on borne le max.
        let sw = screen_w.max(1.0);
        let sh = screen_h.max(1.0);
        let w = c.curtain_open_width.clamp(150.0f32.min(sw), sw);
        let h = c.curtain_open_height.max(c.height).min(sh);
        return if dir.contains("right") {
            (sw - w, c.y.min(sh - h), w, h)
        } else if dir.contains("top") {
            (c.x, 0.0, c.width.max(w), h.clamp(48.0f32.min(sh), sh))
        } else if dir.contains("bottom") {
            (c.x, sh - h, c.width.max(w), h.clamp(48.0f32.min(sh), sh))
        } else {
            (0.0, c.y.min(screen_h - h), w, h)
        };
    }
    let h = if c.is_expanded { c.height } else { c.collapsed_height.max(36.0) };
    (c.x, c.y, c.width, h)
}

pub fn point_in_rect(px: f32, py: f32, rect: (f32, f32, f32, f32)) -> bool {
    px >= rect.0 && px <= rect.0 + rect.2 && py >= rect.1 && py <= rect.1 + rect.3
}

pub fn any_hit(
    px: f32,
    py: f32,
    containers: &[Container],
    open_curtains: &HashSet<String>,
    screen_w: f32,
    screen_h: f32,
) -> bool {
    containers
        .iter()
        .filter(|c| c.is_visible)
        .any(|c| {
            let open = open_curtains.contains(&c.id);
            point_in_rect(px, py, container_rect(c, open, screen_w, screen_h))
        })
}

/// Seuil d'aimantation et hystérésis du .NET (`ContainerControl.xaml.cs`).
pub const SNAP_THRESHOLD: f32 = 25.0;
pub const SNAP_HYSTERESIS: f32 = 35.0;

/// Port fidèle de `ApplySnap` (.NET) : aimante les bords ET les centres du
/// container aux bords/centres de l'écran et des autres containers visibles.
/// `threshold` vaut 25 px, ou 35 px une fois accroché (hystérésis).
/// Retourne (x, y, guide vertical, guide horizontal).
pub fn snap_position(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    others: &[(f32, f32, f32, f32)],
    screen_w: f32,
    screen_h: f32,
    threshold: f32,
) -> (f32, f32, Option<f32>, Option<f32>) {
    let mut snap_x = x;
    let mut snap_y = y;
    let mut guide_x = None;
    let mut guide_y = None;
    let mut best_dx = threshold;
    let mut best_dy = threshold;

    let r = x + w;
    let b = y + h;
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;

    // Bords/centre de l'écran.
    if y < screen_h && b > 0.0 {
        check(&mut snap_x, x, 0.0, &mut best_dx, &mut guide_x, 0.0);
        check(&mut snap_x, r, screen_w, &mut best_dx, &mut guide_x, w);
        check(&mut snap_x, x, screen_w, &mut best_dx, &mut guide_x, 0.0);
        check(&mut snap_x, r, 0.0, &mut best_dx, &mut guide_x, w);
        check(&mut snap_x, cx, screen_w / 2.0, &mut best_dx, &mut guide_x, w / 2.0);
    }
    if x < screen_w && r > 0.0 {
        check(&mut snap_y, y, 0.0, &mut best_dy, &mut guide_y, 0.0);
        check(&mut snap_y, b, screen_h, &mut best_dy, &mut guide_y, h);
        check(&mut snap_y, y, screen_h, &mut best_dy, &mut guide_y, 0.0);
        check(&mut snap_y, b, 0.0, &mut best_dy, &mut guide_y, h);
        check(&mut snap_y, cy, screen_h / 2.0, &mut best_dy, &mut guide_y, h / 2.0);
    }

    // Autres containers.
    for &(ox, oy, ow, oh) in others {
        let orr = ox + ow;
        let ob = oy + oh;
        let ocx = ox + ow / 2.0;
        let ocy = oy + oh / 2.0;
        if y < ob && b > oy {
            check(&mut snap_x, x, ox, &mut best_dx, &mut guide_x, 0.0);
            check(&mut snap_x, x, orr, &mut best_dx, &mut guide_x, 0.0);
            check(&mut snap_x, r, ox, &mut best_dx, &mut guide_x, w);
            check(&mut snap_x, r, orr, &mut best_dx, &mut guide_x, w);
            check(&mut snap_x, cx, ocx, &mut best_dx, &mut guide_x, w / 2.0);
        }
        if x < orr && r > ox {
            check(&mut snap_y, y, oy, &mut best_dy, &mut guide_y, 0.0);
            check(&mut snap_y, y, ob, &mut best_dy, &mut guide_y, 0.0);
            check(&mut snap_y, b, oy, &mut best_dy, &mut guide_y, h);
            check(&mut snap_y, b, ob, &mut best_dy, &mut guide_y, h);
            check(&mut snap_y, cy, ocy, &mut best_dy, &mut guide_y, h / 2.0);
        }
    }

    (snap_x, snap_y, guide_x, guide_y)
}

fn check(result: &mut f32, edge: f32, target: f32, best: &mut f32, guide: &mut Option<f32>, offset: f32) {
    let d = (edge - target).abs();
    if d < *best {
        *best = d;
        *result = target - offset;
        // Le repère visuel est la ligne cible (bord ou centre) touchée.
        *guide = Some(target);
    }
}

/// Anti-collision : si le rectangle déplacé chevauche un autre rectangle, le
/// pousse sur le côté demandant le plus petit déplacement (itératif, 8 passes).
pub fn resolve_collision(
    mut x: f32,
    mut y: f32,
    w: f32,
    h: f32,
    others: &[(f32, f32, f32, f32)],
    gap: f32,
) -> (f32, f32) {
    for _ in 0..8 {
        let mut moved = false;
        for &(ox, oy, ow, oh) in others {
            let overlap_x = (x + w).min(ox + ow) - x.max(ox);
            let overlap_y = (y + h).min(oy + oh) - y.max(oy);
            if overlap_x > 0.0 && overlap_y > 0.0 {
                if overlap_x <= overlap_y {
                    let cx = x + w * 0.5;
                    let ocx = ox + ow * 0.5;
                    x = if cx < ocx { ox - w - gap } else { ox + ow + gap };
                } else {
                    let cy = y + h * 0.5;
                    let ocy = oy + oh * 0.5;
                    y = if cy < ocy { oy - h - gap } else { oy + oh + gap };
                }
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    (x, y)
}

/// Arrondit une dimension au multiple de cellule d'icônes le plus proche
/// (resize sur la grille d'icônes), borné par [min, max].
pub fn snap_to_icon_grid(value: f32, icon_size: f32, min: f32, max: f32) -> f32 {
    let cell = (icon_size + 16.0).max(16.0);
    let snapped = (value / cell).round() * cell;
    snapped.max(min).min(max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_aligns_left_edge_to_screen_and_neighbor() {
        let (x, _, gx, _) = snap_position(12.0, 300.0, 100.0, 100.0, &[], 1920.0, 1080.0, 25.0);
        assert_eq!(x, 0.0);
        assert_eq!(gx, Some(0.0));
        let (x2, _, _, _) = snap_position(94.0, 0.0, 100.0, 100.0, &[(200.0, 0.0, 50.0, 50.0)], 1920.0, 1080.0, 25.0);
        assert_eq!(x2, 100.0); // right edge 200 aligned to neighbor left
        // Sans recouvrement vertical, pas d'aimant horizontal (comme le .NET).
        let (x3, _, gx3, _) = snap_position(94.0, 300.0, 100.0, 100.0, &[(200.0, 0.0, 50.0, 50.0)], 1920.0, 1080.0, 25.0);
        assert_eq!(x3, 94.0);
        assert_eq!(gx3, None);
    }

    #[test]
    fn snap_centers_and_hysteresis() {
        // Centre du container aligné sur le centre de l'écran.
        let (x, _, _, _) = snap_position(912.0, 300.0, 100.0, 100.0, &[], 1920.0, 1080.0, 25.0);
        assert_eq!(x, 910.0);
        // À 30 px d'un bord : rien avec 25 px, accroche avec l'hystérésis 35 px.
        let (a, _, _, _) = snap_position(30.0, 300.0, 100.0, 100.0, &[], 1920.0, 1080.0, 25.0);
        assert_eq!(a, 30.0);
        let (b, _, _, _) = snap_position(30.0, 300.0, 100.0, 100.0, &[], 1920.0, 1080.0, 35.0);
        assert_eq!(b, 0.0);
    }

    #[test]
    fn collision_pushes_out_minimally() {
        let (x, y) = resolve_collision(90.0, 0.0, 100.0, 100.0, &[(100.0, 0.0, 100.0, 100.0)], 0.0);
        assert!((x - 0.0).abs() < 0.01);
        assert_eq!(y, 0.0);
    }

    #[test]
    fn icon_grid_rounds_to_cell() {
        assert_eq!(snap_to_icon_grid(197.0, 36.0, 160.0, 1920.0), 208.0);
        assert_eq!(snap_to_icon_grid(10.0, 36.0, 160.0, 1920.0), 160.0);
    }
}