use crate::core::container::Container;
use std::collections::HashSet;

/// Côté d'ancrage d'un conteneur curtain :
/// "left" (LeftToRight, bande à gauche), "right" (RightToLeft),
/// "bottom" (BottomToTop), "top" (TopToBottom).
pub fn curtain_side(dir: &str) -> &'static str {
    match dir.to_lowercase().as_str() {
        "lefttoright" => "left",
        "righttoleft" => "right",
        "bottomtotop" => "bottom",
        "toptobottom" => "top",
        _ => {
            let d = dir.to_lowercase();
            if d.contains("bottom") {
                "bottom"
            } else if d.contains("top") {
                "top"
            } else if d.contains("right") && !d.contains("left") {
                "right"
            } else {
                "left"
            }
        }
    }
}

/// Épaisseur du viewport fermé d'un curtain (bande 34 px + marges 7 px).
pub const CURTAIN_STRIP: f32 = 48.0;

pub fn container_rect(
    c: &Container,
    curtain_open: bool,
    screen_w: f32,
    screen_h: f32,
    work_bottom: f32,
) -> (f32, f32, f32, f32) {
    if c.is_curtain_mode {
        let sw = screen_w.max(1.0);
        let sh = screen_h.max(1.0);
        // Bas de la zone de travail (hors barre des tâches) : les curtains
        // BottomToTop s'y ancrent comme le .NET (Screen.WorkingArea.Bottom).
        let wb = work_bottom.max(1.0).min(sh);
        let open = curtain_open || c.is_curtain_pinned;
        let side = curtain_side(&c.curtain_direction);
        match side {
            "left" | "right" => {
                let h = c.height.max(150.0).min(sh);
                if !open {
                    let x = if side == "right" { sw - CURTAIN_STRIP } else { 0.0 };
                    return (x, c.y.clamp(0.0, (sh - h).max(0.0)), CURTAIN_STRIP, h);
                }
                let w = (CURTAIN_STRIP + c.curtain_open_width.max(100.0)).clamp(CURTAIN_STRIP, sw);
                let x = if side == "right" { sw - w } else { 0.0 };
                return (x, c.y.clamp(0.0, (sh - h).max(0.0)), w, h);
            }
            "bottom" | "top" => {
                let closed_h = c.collapsed_height.max(52.0).min(wb);
                let w = c.width.max(200.0).min(sw);
                let x = c.x.clamp(0.0, (sw - w).max(0.0));
                if !open {
                    let y = if side == "bottom" { wb - closed_h } else { 0.0 };
                    return (x, y, w, closed_h);
                }
                let h = (closed_h + c.curtain_open_height.max(100.0)).min(wb);
                let y = if side == "bottom" { wb - h } else { 0.0 };
                return (x, y, w, h);
            }
            _ => {}
        }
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
    work_bottom: f32,
) -> bool {
    containers
        .iter()
        .filter(|c| c.is_visible)
        .any(|c| {
            let open = open_curtains.contains(&c.id);
            point_in_rect(px, py, container_rect(c, open, screen_w, screen_h, work_bottom))
        })
}

/// Seuil d'aimantation : petit (12 px), sans hystérésis ni accroche au centre
/// de l'écran. Dès que le curseur s'éloigne de plus de 12 px, le container se
/// décolle immédiatement (un aimant trop fort bloquait le drag).
pub const SNAP_THRESHOLD: f32 = 12.0;

/// Aimante les BORDS du container (gauche/droite/haut/bas) aux bords de l'écran
/// et des autres containers visibles, uniquement si le container les chevauche
/// sur l'autre axe. Pas d'aimant au centre : rien ne bloque au milieu de l'écran.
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
    snap_position_monitors(x, y, w, h, others, screen_w, screen_h, &[], threshold)
}

/// Variante multi-ecrans : aimante aussi aux bords des moniteurs (rectangles
/// locaux x, y, w, h), uniquement quand le conteneur chevauche le moniteur sur
/// l'autre axe (evite les aimants fantomes entre ecrans de hauteurs differentes).
pub fn snap_position_monitors(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    others: &[(f32, f32, f32, f32)],
    screen_w: f32,
    screen_h: f32,
    monitors: &[(f32, f32, f32, f32)],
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

    // Bords du bureau virtuel.
    if y < screen_h && b > 0.0 {
        check(&mut snap_x, x, 0.0, &mut best_dx, &mut guide_x, 0.0);
        check(&mut snap_x, r, screen_w, &mut best_dx, &mut guide_x, w);
    }
    if x < screen_w && r > 0.0 {
        check(&mut snap_y, y, 0.0, &mut best_dy, &mut guide_y, 0.0);
        check(&mut snap_y, b, screen_h, &mut best_dy, &mut guide_y, h);
    }
    // Bords internes/des moniteurs (ecrans adjacents).
    for &(mx, my, mw, mh) in monitors {
        let mr = mx + mw;
        let mb = my + mh;
        if y < mb && b > my {
            check(&mut snap_x, x, mx, &mut best_dx, &mut guide_x, 0.0);
            check(&mut snap_x, x, mr, &mut best_dx, &mut guide_x, 0.0);
            check(&mut snap_x, r, mx, &mut best_dx, &mut guide_x, w);
            check(&mut snap_x, r, mr, &mut best_dx, &mut guide_x, w);
        }
        if x < mr && r > mx {
            check(&mut snap_y, y, my, &mut best_dy, &mut guide_y, 0.0);
            check(&mut snap_y, y, mb, &mut best_dy, &mut guide_y, 0.0);
            check(&mut snap_y, b, my, &mut best_dy, &mut guide_y, h);
            check(&mut snap_y, b, mb, &mut best_dy, &mut guide_y, h);
        }
    }

    // Bords des autres containers (accostage côte à côte / empilé).
    for &(ox, oy, ow, oh) in others {
        let orr = ox + ow;
        let ob = oy + oh;
        if y < ob && b > oy {
            check(&mut snap_x, x, ox, &mut best_dx, &mut guide_x, 0.0);
            check(&mut snap_x, x, orr, &mut best_dx, &mut guide_x, 0.0);
            check(&mut snap_x, r, ox, &mut best_dx, &mut guide_x, w);
            check(&mut snap_x, r, orr, &mut best_dx, &mut guide_x, w);
        }
        if x < orr && r > ox {
            check(&mut snap_y, y, oy, &mut best_dy, &mut guide_y, 0.0);
            check(&mut snap_y, y, ob, &mut best_dy, &mut guide_y, 0.0);
            check(&mut snap_y, b, oy, &mut best_dy, &mut guide_y, h);
            check(&mut snap_y, b, ob, &mut best_dy, &mut guide_y, h);
        }
    }

    (snap_x, snap_y, guide_x, guide_y)
}

fn check(result: &mut f32, edge: f32, target: f32, best: &mut f32, guide: &mut Option<f32>, offset: f32) {
    let d = (edge - target).abs();
    if d < *best {
        *best = d;
        *result = target - offset;
        // Le repère visuel est la ligne cible (bord) touchée.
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
    fn snap_edges_only_and_releases_past_threshold() {
        // Aucun aimant au centre de l'écran (avant : cx -> 960 bloquait au milieu).
        let (x, _, gx, _) = snap_position(912.0, 300.0, 100.0, 100.0, &[], 1920.0, 1080.0, SNAP_THRESHOLD);
        assert_eq!(x, 912.0);
        assert_eq!(gx, None);
        // Aimant uniquement à <= 12 px du bord ; à 13 px ça décolle tout de suite.
        let (a, _, _, _) = snap_position(5.0, 300.0, 100.0, 100.0, &[], 1920.0, 1080.0, SNAP_THRESHOLD);
        assert_eq!(a, 0.0);
        let (b, _, _, _) = snap_position(13.0, 300.0, 100.0, 100.0, &[], 1920.0, 1080.0, SNAP_THRESHOLD);
        assert_eq!(b, 13.0);
        // Empilement : bas du container aligné sur le haut du voisin (bords).
        let (_, y, _, gy) = snap_position(100.0, 105.0, 100.0, 100.0, &[(100.0, 200.0, 100.0, 100.0)], 1920.0, 1080.0, SNAP_THRESHOLD);
        assert_eq!(y, 100.0);
        assert_eq!(gy, Some(200.0));
    }

    #[test]
    fn collision_pushes_out_minimally() {
        let (x, y) = resolve_collision(90.0, 0.0, 100.0, 100.0, &[(100.0, 0.0, 100.0, 100.0)], 0.0);
        assert!((x - 0.0).abs() < 0.01);
        assert_eq!(y, 0.0);
    }

    #[test]
    fn bottom_curtain_docks_above_taskbar() {
        let mut c = Container::default();
        c.is_curtain_mode = true;
        c.curtain_direction = "BottomToTop".into();
        c.collapsed_height = 40.0;
        c.curtain_open_height = 300.0;
        c.width = 300.0;
        c.x = 500.0;
        // Écran 1920x1080 avec barre des tâches de 48 px : zone de travail jusqu'à 1032.
        let (_, y, _, h) = container_rect(&c, false, 1920.0, 1080.0, 1032.0);
        assert_eq!(h, 52.0);
        assert!((y + h - 1032.0).abs() < 0.01, "fermé au-dessus de la taskbar : y={y} h={h}");
        let (_, y2, _, h2) = container_rect(&c, true, 1920.0, 1080.0, 1032.0);
        assert!((y2 + h2 - 1032.0).abs() < 0.01, "ouvert ancré au-dessus de la taskbar : y={y2} h={h2}");
    }

    #[test]
    fn icon_grid_rounds_to_cell() {
        assert_eq!(snap_to_icon_grid(197.0, 36.0, 160.0, 1920.0), 208.0);
        assert_eq!(snap_to_icon_grid(10.0, 36.0, 160.0, 1920.0), 160.0);
    }

    #[test]
    fn snap_across_adjacent_monitors() {
        let mons = [(0.0, 0.0, 2560.0, 1440.0), (2560.0, 0.0, 1920.0, 1080.0)];
        // Container sur le bord droit du moniteur principal : aimante au bord
        // gauche du second ecran (bord interne x=2560).
        let (x, _, gx, _) = snap_position_monitors(
            2554.0,
            100.0,
            300.0,
            200.0,
            &[],
            4480.0,
            1440.0,
            &mons,
            SNAP_THRESHOLD,
        );
        assert_eq!(x, 2560.0);
        assert_eq!(gx, Some(2560.0));
        // Container sur le moniteur principal loin du second (x=100) : le bord
        // bas du second ecran (y=1080) ne doit pas l'aimanter.
        let (_, y, _, gy) = snap_position_monitors(
            100.0,
            1075.0,
            300.0,
            50.0,
            &[],
            4480.0,
            1440.0,
            &mons,
            SNAP_THRESHOLD,
        );
        assert_eq!(y, 1075.0);
        assert_eq!(gy, None);
        // Sur le second ecran, le bord bas y=1080 aimante bien.
        let (_, y2, _, gy2) = snap_position_monitors(
            2700.0,
            1035.0,
            300.0,
            40.0,
            &[],
            4480.0,
            1440.0,
            &mons,
            SNAP_THRESHOLD,
        );
        assert_eq!(y2, 1040.0);
        assert_eq!(gy2, Some(1080.0));
    }
}