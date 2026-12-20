use crate::core::anim::ExpandAnimator;
use std::time::Instant;

pub const COLLAPSED_SIZE: (f32, f32) = (340.0, 56.0);
pub const EXPANDED_SIZE: (f32, f32) = (380.0, 300.0);
/// Position verticale du viewport Island (haut d'écran).
pub const VIEW_Y: f32 = 6.0;
/// Le panneau étendu n'est affiché que lorsque la progression approche de 1 :
/// la fenêtre 380×300 est alors presque à sa taille finale (pas de contenu clippé).
pub const EXPANDED_LAYOUT_THRESHOLD: f32 = 0.9;

/// Taille du viewport Island pour une progression `t` (0 = repliée, 1 = étendue).
pub fn view_size(t: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    (
        COLLAPSED_SIZE.0 + (EXPANDED_SIZE.0 - COLLAPSED_SIZE.0) * t,
        COLLAPSED_SIZE.1 + (EXPANDED_SIZE.1 - COLLAPSED_SIZE.1) * t,
    )
}

/// Vrai si le contenu étendu doit être dessiné pour la progression `t`.
pub fn layout_is_expanded(t: f32) -> bool {
    t > EXPANDED_LAYOUT_THRESHOLD
}

/// Coin supérieur gauche du viewport Island selon le placement choisi
/// (7 placements du .NET + offsets), borné pour rester visible à l'écran.
pub fn placement_xy(
    placement: &str,
    screen_w: f32,
    screen_h: f32,
    size: (f32, f32),
    off_x: f32,
    off_y: f32,
) -> (f32, f32) {
    let (w, h) = size;
    let (bx, by) = match placement {
        "TopLeft" => (VIEW_Y, VIEW_Y),
        "TopRight" => ((screen_w - w - VIEW_Y).max(0.0), VIEW_Y),
        "BottomCenter" => (((screen_w - w) * 0.5).max(0.0), (screen_h - h - VIEW_Y).max(0.0)),
        "BottomLeft" => (VIEW_Y, (screen_h - h - VIEW_Y).max(0.0)),
        "BottomRight" => (
            (screen_w - w - VIEW_Y).max(0.0),
            (screen_h - h - VIEW_Y).max(0.0),
        ),
        "Custom" => (((screen_w - w) * 0.5).max(0.0), VIEW_Y),
        // TopCenter (défaut)
        _ => (((screen_w - w) * 0.5).max(0.0), VIEW_Y),
    };
    let x = (bx + off_x).clamp(0.0, (screen_w - w).max(0.0));
    let y = (by + off_y).clamp(0.0, (screen_h - h).max(0.0));
    (x, y)
}

/// Taille du viewport pour une progression `t` et une taille étendue donnée
/// (hauteur par widget dans le Dynamic Island).
pub fn view_size_for(t: f32, expanded: (f32, f32)) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    (
        COLLAPSED_SIZE.0 + (expanded.0 - COLLAPSED_SIZE.0) * t,
        COLLAPSED_SIZE.1 + (expanded.1 - COLLAPSED_SIZE.1) * t,
    )
}

/// Position du contrôle Îlot (racine repliée) pour un placement du .NET :
/// marges 12 px sur les bords gauche/droite, 12 px en bas, offsets signés
/// (+X vers la droite, +Y vers le bas), position libre pour Custom.
pub fn placement_xy_custom(
    placement: &str,
    screen_w: f32,
    screen_h: f32,
    size: (f32, f32),
    off_x: f32,
    off_y: f32,
    custom_left: f32,
    custom_top: f32,
) -> (f32, f32) {
    let (w, h) = size;
    let (bx, by) = match placement {
        "TopLeft" => (12.0 + off_x, off_y),
        "TopRight" => (screen_w - w - 12.0 + off_x, off_y),
        "BottomCenter" => (((screen_w - w) * 0.5).max(0.0), screen_h - h - 12.0 + off_y),
        "BottomLeft" => (12.0 + off_x, screen_h - h - 12.0 + off_y),
        "BottomRight" => (screen_w - w - 12.0 + off_x, screen_h - h - 12.0 + off_y),
        "Custom" => (custom_left, custom_top),
        // TopCenter (défaut)
        _ => (((screen_w - w) * 0.5).max(0.0), off_y),
    };
    (
        bx.clamp(0.0, (screen_w - w).max(0.0)),
        by.clamp(0.0, (screen_h - h).max(0.0)),
    )
}

#[derive(Debug)]
pub struct IslandState {
    pub index: usize,
    pub expanded: bool,
    pub pinned: bool,
    anim: ExpandAnimator,
    fade: ExpandAnimator,
    spring_stiffness: f32,
    spring_bounce: u32,
}

impl Default for IslandState {
    fn default() -> Self {
        IslandState {
            index: 0,
            expanded: false,
            pinned: false,
            anim: ExpandAnimator::default(),
            fade: ExpandAnimator::default(),
            spring_stiffness: 290.0,
            spring_bounce: 34,
        }
    }
}

impl IslandState {
    /// Règle les paramètres du ressort d'expand (Wacisland : stiffness/bounce).
    pub fn set_spring(&mut self, stiffness: f32, bounce: u32) {
        self.spring_stiffness = stiffness.clamp(160.0, 460.0);
        self.spring_bounce = bounce.min(40);
    }

    pub fn next(&mut self, count: usize) {
        if count > 0 {
            self.index = (self.index + 1) % count;
        }
    }
    pub fn prev(&mut self, count: usize) {
        if count > 0 {
            self.index = (self.index + count - 1) % count;
        }
    }
    pub fn current(&self, count: usize) -> usize {
        if count == 0 {
            0
        } else {
            self.index % count
        }
    }

    /// Avance l'animation d'expand/collapse (ease-out-cubic, `duration_ms`) et
    /// retourne `((largeur, hauteur), (x, y), animating)` pour le viewport,
    /// centré horizontalement en haut de l'écran `screen_w`.
    pub fn viewport(
        &mut self,
        now: Instant,
        duration_ms: f32,
        screen_w: f32,
    ) -> ((f32, f32), (f32, f32), bool) {
        let (t, animating) = self.anim.update(self.expanded, now, duration_ms);
        let (iw, ih) = view_size(t);
        let x = ((screen_w - iw) * 0.5).max(0.0);
        ((iw, ih), (x, VIEW_Y), animating)
    }

    /// Variante complète : taille étendue par widget, placement (7 options),
    /// offsets et hauteur d'écran. Utilisée par `update_impl`.
    pub fn viewport_sized(
        &mut self,
        now: Instant,
        duration_ms: f32,
        screen_w: f32,
        screen_h: f32,
        expanded: (f32, f32),
        placement: &str,
        off_x: f32,
        off_y: f32,
    ) -> ((f32, f32), (f32, f32), bool) {
        let (t, animating) = self.anim.update(self.expanded, now, duration_ms);
        let (iw, ih) = view_size_for(t, expanded);
        let pos = placement_xy(placement, screen_w, screen_h, (iw, ih), off_x, off_y);
        ((iw, ih), pos, animating)
    }

    /// Géométrie configurée (Largeur/Max width, Expand upwards, pin barre) :
    /// nchor est le coin haut-gauche de la racine repliée (44 px de haut).
    /// En Expand upwards ou en ancrage bas, la pastille reste fixe et le
    /// panneau grandit vers le haut ; sinon le panneau grandit vers le bas.
    pub fn viewport_configured(
        &mut self,
        now: Instant,
        duration_ms: f32,
        screen_w: f32,
        screen_h: f32,
        width: f32,
        expanded_h: f32,
        anchor: (f32, f32),
        expand_up: bool,
        bottom_anchored: bool,
    ) -> ((f32, f32), (f32, f32), bool) {
        let (t, animating) = self.anim.update_spring(
            self.expanded,
            now,
            duration_ms,
            self.spring_stiffness,
            self.spring_bounce,
        );
        let tc = t.clamp(0.0, 1.0);
        let collapsed_h = 44.0;
        let h = collapsed_h + (expanded_h.max(collapsed_h) - collapsed_h) * tc;
        let (ax, ay) = anchor;
        let y = if expand_up || bottom_anchored {
            ay + collapsed_h - h
        } else {
            ay
        };
        let x = ax.clamp(0.0, (screen_w - width).max(0.0));
        let y = y.clamp(0.0, (screen_h - h).max(0.0));
        ((width, h), (x, y), animating)
    }

    /// Progression courante 0..1 (0 = pilule repliée, 1 = panneau étendu).
    pub fn anim_t(&self) -> f32 {
        self.anim.value()
    }

    /// Avance l'animation de fondu (durée ExpandFadeMs du .NET, indépendante de
    /// la durée de dépliage) et retourne sa progression 0..1.
    pub fn update_fade(&mut self, expanded: bool, now: Instant, duration_ms: f32) -> f32 {
        self.fade.update(expanded, now, duration_ms).0
    }

    pub fn fade_t(&self) -> f32 {
        self.fade.value()
    }

    pub fn fade_animating(&self) -> bool {
        self.fade.is_animating()
    }

    pub fn is_animating(&self) -> bool {
        self.anim.is_animating()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn view_size_interpolates_and_clamps() {
        assert_eq!(view_size(0.0), (340.0, 56.0));
        assert_eq!(view_size(1.0), (380.0, 300.0));
        assert_eq!(view_size(0.5), (360.0, 178.0));
        assert_eq!(view_size(-1.0), (340.0, 56.0));
        assert_eq!(view_size(2.0), (380.0, 300.0));
    }

    #[test]
    fn layout_switches_late_to_avoid_clipping() {
        assert!(!layout_is_expanded(0.0));
        assert!(!layout_is_expanded(0.51));
        assert!(!layout_is_expanded(0.65));
        assert!(!layout_is_expanded(0.8));
        assert!(!layout_is_expanded(0.9));
        assert!(layout_is_expanded(0.91));
        assert!(layout_is_expanded(1.0));
    }

    #[test]
    fn placement_handles_corners_offsets_and_clamp() {
        let s = (340.0, 56.0);
        assert_eq!(placement_xy("TopCenter", 1920.0, 1080.0, s, 0.0, 0.0), (790.0, 6.0));
        assert_eq!(placement_xy("TopRight", 1920.0, 1080.0, s, 0.0, 0.0), (1574.0, 6.0));
        assert_eq!(placement_xy("BottomLeft", 1920.0, 1080.0, s, 0.0, 0.0), (6.0, 1018.0));
        assert_eq!(placement_xy("BottomCenter", 1920.0, 1080.0, s, 0.0, 0.0), (790.0, 1018.0));
        assert_eq!(placement_xy("TopCenter", 1920.0, 1080.0, s, 50.0, -20.0), (840.0, 0.0));
    }

    #[test]
    fn configured_geometry_respects_width_expand_up_and_custom() {
        // Placement du .NET : marges 12 px, offsets signés, Custom libre.
        assert_eq!(
            placement_xy_custom("TopLeft", 1920.0, 1080.0, (400.0, 44.0), 0.0, 8.0, 0.0, 0.0),
            (12.0, 8.0)
        );
        assert_eq!(
            placement_xy_custom("BottomCenter", 1920.0, 1080.0, (400.0, 44.0), 0.0, 8.0, 0.0, 0.0),
            (760.0, 1032.0)
        );
        assert_eq!(
            placement_xy_custom("Custom", 1920.0, 1080.0, (400.0, 44.0), 0.0, 8.0, 584.0, 839.0),
            (584.0, 839.0)
        );
        // Largeur fixe + Expand upwards : la pastille reste collée en bas,
        // le panneau grandit vers le haut.
        let t0 = Instant::now();
        let mut s = IslandState::default();
        let anchor = (760.0, 1024.0);
        let (size, pos, anim) =
            s.viewport_configured(t0, 60.0, 1920.0, 1080.0, 400.0, 400.0, anchor, true, true);
        assert_eq!((size, pos, anim), ((400.0, 44.0), anchor, false));
        s.expanded = true;
        let (_, _, anim) =
            s.viewport_configured(t0, 60.0, 1920.0, 1080.0, 400.0, 400.0, anchor, true, true);
        assert!(anim);
        let (size, pos, anim) = s.viewport_configured(
            t0 + Duration::from_millis(60),
            60.0,
            1920.0,
            1080.0,
            400.0,
            400.0,
            anchor,
            true,
            true,
        );
        assert!(!anim);
        assert_eq!(size, (400.0, 400.0));
        assert_eq!(pos, (760.0, 668.0));
        assert!((pos.1 + size.1 - (anchor.1 + 44.0)).abs() < 0.01);
        // Sans Expand upwards ni ancrage bas, la racine garde son haut et
        // grandit vers le bas.
        let mut down = IslandState::default();
        down.expanded = true;
        let (_, _, anim) = down.viewport_configured(
            t0,
            60.0,
            1920.0,
            1080.0,
            400.0,
            400.0,
            (12.0, 8.0),
            false,
            false,
        );
        assert!(anim);
        let (size, pos, anim) = down.viewport_configured(
            t0 + Duration::from_millis(60),
            60.0,
            1920.0,
            1080.0,
            400.0,
            400.0,
            (12.0, 8.0),
            false,
            false,
        );
        assert!(!anim);
        assert_eq!(size, (400.0, 400.0));
        assert_eq!(pos, (12.0, 8.0));
    }

    #[test]
    fn viewport_animates_and_recenters() {
        let t0 = Instant::now();
        let mut s = IslandState::default();
        // Repliée : 340×56 centrée en haut.
        assert_eq!(
            s.viewport(t0, 60.0, 1920.0),
            ((340.0, 56.0), (790.0, 6.0), false)
        );
        // Expand : ease-out-cubic (0,875 à mi-durée).
        s.expanded = true;
        let (size, pos, anim) = s.viewport(t0, 60.0, 1920.0);
        assert!(anim);
        assert_eq!((size, pos), ((340.0, 56.0), (790.0, 6.0)));
        let (size, pos, anim) = s.viewport(t0 + Duration::from_millis(30), 60.0, 1920.0);
        assert!(anim);
        assert!((s.anim_t() - 0.875).abs() < 1e-3);
        assert!((size.0 - 375.0).abs() < 0.01 && (size.1 - 269.5).abs() < 0.01);
        assert!((pos.0 - 772.5).abs() < 0.01 && pos.1 == VIEW_Y);
        // Fin : 380×300 centrée, plus d'animation.
        assert_eq!(
            s.viewport(t0 + Duration::from_millis(60), 60.0, 1920.0),
            ((380.0, 300.0), (770.0, 6.0), false)
        );
        assert_eq!(s.anim_t(), 1.0);
        assert!(!s.is_animating());
        // Repli : repart de 1 vers 0 et se termine.
        s.expanded = false;
        let (_, _, anim) = s.viewport(t0 + Duration::from_millis(70), 60.0, 1920.0);
        assert!(anim);
        assert_eq!(
            s.viewport(t0 + Duration::from_millis(130), 60.0, 1920.0),
            ((340.0, 56.0), (790.0, 6.0), false)
        );
    }
}
