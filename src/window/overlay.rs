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

/// Aimante (x, y) aux bords de l'écran et des autres containers visibles.
/// Retourne la position ajustée et les guides (ligne verticale, ligne horizontale)
/// à dessiner pendant le drag. `threshold` en points (25 px dans le .NET).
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
    let mut x_targets: Vec<f32> = vec![0.0, screen_w];
    let mut y_targets: Vec<f32> = vec![0.0, screen_h];
    for &(ox, oy, ow, oh) in others {
        x_targets.push(ox);
        x_targets.push(ox + ow);
        y_targets.push(oy);
        y_targets.push(oy + oh);
    }
    let mut out_x = x;
    let mut guide_x = None;
    let mut best_dx = threshold + 1.0;
    for &t in &x_targets {
        for edge in [x, x + w] {
            let d = t - edge;
            if d.abs() <= threshold && d.abs() < best_dx {
                best_dx = d.abs();
                out_x = x + d;
                guide_x = Some(t);
            }
        }
    }
    let mut out_y = y;
    let mut guide_y = None;
    let mut best_dy = threshold + 1.0;
    for &t in &y_targets {
        for edge in [y, y + h] {
            let d = t - edge;
            if d.abs() <= threshold && d.abs() < best_dy {
                best_dy = d.abs();
                out_y = y + d;
                guide_y = Some(t);
            }
        }
    }
    (out_x, out_y, guide_x, guide_y)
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
        let (x2, _, _, _) = snap_position(94.0, 300.0, 100.0, 100.0, &[(200.0, 0.0, 50.0, 50.0)], 1920.0, 1080.0, 25.0);
        assert_eq!(x2, 100.0); // right edge 200 aligned to neighbor left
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