//! Animations basées sur le temps (équivalent WPF CompositionTarget.Rendering).
//! Chaque animation est un Tween `{ from, to, start, duration, easing }` : la valeur
//! ne dépend que du temps écoulé, jamais du nombre de frames (docs/MISSING_VS_DOTNET.md §1.3).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Interrupteur global : quand vrai, toutes les animations sont coupees
/// (retour immediat a l'etat final, aucune transition).
static ANIMATIONS_DISABLED: AtomicBool = AtomicBool::new(false);

pub fn set_disabled(v: bool) {
    ANIMATIONS_DISABLED.store(v, Ordering::Relaxed);
}

pub fn disabled() -> bool {
    ANIMATIONS_DISABLED.load(Ordering::Relaxed)
}

/// `Context::animate_bool_with_time` qui respecte l'interrupteur global.
pub fn bool_time(ctx: &egui::Context, id: egui::Id, on: bool, secs: f32) -> f32 {
    if disabled() {
        if on { 1.0 } else { 0.0 }
    } else {
        ctx.animate_bool_with_time(id, on, secs)
    }
}

/// `Context::animate_value_with_time` qui respecte l'interrupteur global.
pub fn value_time(ctx: &egui::Context, id: egui::Id, value: f32, secs: f32) -> f32 {
    if disabled() {
        value
    } else {
        ctx.animate_value_with_time(id, value, secs)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    Linear,
    /// Courbe du .NET : t*t*(3-2t)
    Smoothstep,
    /// Sortie douce pour les expand (Island, panneaux).
    EaseOutCubic,
}

impl Easing {
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::Smoothstep => t * t * (3.0 - 2.0 * t),
            Easing::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Tween {
    from: f32,
    to: f32,
    start: Instant,
    duration: Duration,
    easing: Easing,
    /// Paramètres ressort (omega, zeta) si l'animation est un ressort amorti.
    spring: Option<(f32, f32)>,
}

impl Tween {
    pub fn new(from: f32, to: f32, start: Instant, duration: Duration, easing: Easing) -> Self {
        Tween { from, to, start, duration, easing, spring: None }
    }

    /// Ressort amorti analytique : x(t) = 1 - e^(-ζωt)(cos(ωd t) + ζ/√(1-ζ²) sin(ωd t)).
    pub fn new_spring(
        from: f32,
        to: f32,
        start: Instant,
        duration: Duration,
        omega: f32,
        zeta: f32,
    ) -> Self {
        Tween {
            from,
            to,
            start,
            duration,
            easing: Easing::Linear,
            spring: Some((omega.max(1.0), zeta.clamp(0.2, 1.5))),
        }
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    /// Change la cible sans saut : la nouvelle animation repart de la valeur courante.
    pub fn retarget(&mut self, now: Instant, to: f32, duration: Duration, easing: Easing) {
        let cur = self.sample(now);
        if (cur - to).abs() < 0.01 {
            self.from = to;
            self.to = to;
            self.start = now;
            self.duration = Duration::ZERO;
            self.easing = easing;
            return;
        }
        self.from = cur;
        self.to = to;
        self.start = now;
        self.duration = duration;
        self.easing = easing;
        self.spring = None;
    }

    pub fn sample(&self, now: Instant) -> f32 {
        if disabled() || self.duration.is_zero() {
            return self.to;
        }
        let elapsed = now.saturating_duration_since(self.start).as_secs_f32();
        let total = self.duration.as_secs_f32();
        let t = (elapsed / total).clamp(0.0, 1.0);
        if t >= 1.0 {
            return self.to;
        }
        if let Some((omega, zeta)) = self.spring {
            let x = omega * self.duration.as_secs_f32() * t;
            let step = if zeta >= 0.999 {
                1.0 - (-x).exp() * (1.0 + x)
            } else {
                let wd = omega * (1.0 - zeta * zeta).sqrt();
                let tt = self.duration.as_secs_f32() * t;
                1.0 - (-zeta * omega * tt).exp()
                    * ((wd * tt).cos() + zeta / (1.0 - zeta * zeta).sqrt() * (wd * tt).sin())
            };
            return self.from + (self.to - self.from) * step;
        }
        self.from + (self.to - self.from) * self.easing.apply(t)
    }

    pub fn is_done(&self, now: Instant) -> bool {
        disabled()
            || (self.to - self.from).abs() < 0.01
            || now.saturating_duration_since(self.start) >= self.duration
    }
}

/// Hauteurs animées des containers (collapse/expand), clé = id de container.
/// Gère l'état précédent, le démarrage sur bascule et le retarget sans saut.
#[derive(Default)]
pub struct HeightAnimator {
    anims: HashMap<String, Tween>,
    heights: HashMap<String, f32>,
    expanded: HashMap<String, bool>,
}

impl HeightAnimator {
    /// Retourne `(hauteur visible, animating)`. Ne démarre rien au premier rendu ;
    /// démarre un tween quand l'état replié/déplié change ; retarge sans saut si la
    /// cible change en vol ; supprime le tween à la fin exacte.
    pub fn height(
        &mut self,
        id: &str,
        expanded: bool,
        target: f32,
        duration_ms: f32,
        now: Instant,
    ) -> (f32, bool) {
        if disabled() {
            self.anims.remove(id);
            self.expanded.insert(id.to_string(), expanded);
            self.heights.insert(id.to_string(), target);
            return (target, false);
        }
        let dur = Duration::from_millis(duration_ms.max(50.0) as u64);
        if let Some(tw) = self.anims.get_mut(id) {
            if (tw.target() - target).abs() > 0.5 {
                tw.retarget(now, target, dur, Easing::Smoothstep);
            }
        } else if self.expanded.get(id).map(|pe| *pe != expanded).unwrap_or(false) {
            let from = self.heights.get(id).copied().unwrap_or(target);
            self.anims
                .insert(id.to_string(), Tween::new(from, target, now, dur, Easing::Smoothstep));
        }
        self.expanded.insert(id.to_string(), expanded);
        let (h, animating) = match self.anims.get(id) {
            Some(tw) if tw.is_done(now) => {
                self.anims.remove(id);
                (target, false)
            }
            Some(tw) => (tw.sample(now), true),
            None => (target, false),
        };
        self.heights.insert(id.to_string(), h);
        (h, animating)
    }

    #[cfg(test)]
    pub fn is_animating(&self, id: &str) -> bool {
        self.anims.contains_key(id)
    }

    /// Purge les entrées des containers supprimés.
    pub fn retain(&mut self, keep: impl Fn(&str) -> bool) {
        self.anims.retain(|k, _| keep(k));
        self.heights.retain(|k, _| keep(k));
        self.expanded.retain(|k, _| keep(k));
    }
}

/// Progression 0→1 (replié → étendu) pour l'expand/collapse de l'Island.
/// Ease-out-cubic ; retarget sans saut si l'état change en vol.
#[derive(Debug, Default)]
pub struct ExpandAnimator {
    tween: Option<Tween>,
    target: f32,
    value: f32,
}

impl ExpandAnimator {
    /// Retourne `(progression 0..1, animating)`. Ne démarre rien tant que
    /// `expanded` ne change pas ; retargete depuis la valeur courante sinon.
    pub fn update(&mut self, expanded: bool, now: Instant, duration_ms: f32) -> (f32, bool) {
        let to = if expanded { 1.0 } else { 0.0 };
        if disabled() {
            self.tween = None;
            self.target = to;
            self.value = to;
            return (to, false);
        }
        let dur = Duration::from_millis(duration_ms.max(50.0) as u64);
        if (to - self.target).abs() > 0.001 {
            if let Some(old) = self.tween.as_ref() {
                self.value = old.sample(now);
            }
            let tw = Tween::new(self.value, to, now, dur, Easing::EaseOutCubic);
            self.value = tw.sample(now);
            self.tween = Some(tw);
            self.target = to;
        }
        let (v, animating) = match &self.tween {
            Some(tw) if tw.is_done(now) => {
                self.tween = None;
                (to, false)
            }
            Some(tw) => (tw.sample(now), true),
            None => (to, false),
        };
        self.value = v;
        (v, animating)
    }

    /// Animation ressort amorti (inspirée Wacisland) : `stiffness` 160..460 et
    /// `bounce` 0..40 (0 = critique sans dépassement, 40 = rebond marqué).
    /// `duration_ms` borne le temps de stabilisation ; la valeur peut dépasser
    /// 1 (ou passer sous 0) pendant le rebond.
    pub fn update_spring(
        &mut self,
        expanded: bool,
        now: Instant,
        duration_ms: f32,
        stiffness: f32,
        bounce: u32,
    ) -> (f32, bool) {
        let to = if expanded { 1.0 } else { 0.0 };
        if disabled() {
            self.tween = None;
            self.target = to;
            self.value = to;
            return (to, false);
        }
        let dur = Duration::from_millis(duration_ms.max(50.0) as u64);
        if (to - self.target).abs() > 0.001 {
            if let Some(old) = self.tween.as_ref() {
                self.value = old.sample(now);
            }
            // Omega calé sur la durée choisie (4.6 ≈ -ln(0.01) : stabilisé à ~1 %).
            let omega = 4.6 / dur.as_secs_f32();
            let zeta = (1.0 - (bounce.min(40) as f32) / 100.0).clamp(0.55, 1.0);
            let tw = Tween::new_spring(self.value, to, now, dur, omega, zeta);
            self.value = tw.sample(now);
            self.tween = Some(tw);
            self.target = to;
        }
        let (v, animating) = match &self.tween {
            Some(tw) if tw.is_done(now) => {
                self.tween = None;
                (to, false)
            }
            Some(tw) => (tw.sample(now), true),
            None => (to, false),
        };
        self.value = v;
        (v, animating)
    }

    /// Dernière progression calculée (0 = replié, 1 = étendu).
    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn is_animating(&self) -> bool {
        self.tween.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_endpoints_and_midpoints() {
        assert_eq!(Easing::Smoothstep.apply(0.0), 0.0);
        assert_eq!(Easing::Smoothstep.apply(1.0), 1.0);
        assert!((Easing::Smoothstep.apply(0.5) - 0.5).abs() < 1e-6);
        assert!((Easing::Smoothstep.apply(0.25) - 0.15625).abs() < 1e-6);
        assert_eq!(Easing::EaseOutCubic.apply(0.0), 0.0);
        assert_eq!(Easing::EaseOutCubic.apply(1.0), 1.0);
        assert!((Easing::EaseOutCubic.apply(0.5) - 0.875).abs() < 1e-6);
        // Hors bornes clampé
        assert_eq!(Easing::Linear.apply(-1.0), 0.0);
        assert_eq!(Easing::Linear.apply(2.0), 1.0);
    }

    #[test]
    fn spring_easing_overshoots_with_bounce_and_settles() {
        let start = Instant::now();
        let mut a = ExpandAnimator::default();
        // Bounce 34 -> zeta 0.66 : dépasse 1 puis revient à 1 à la fin.
        let (v0, anim) = a.update_spring(true, start, 300.0, 290.0, 34);
        assert!(anim);
        assert_eq!(v0, 0.0);
        let mut peak = 0.0f32;
        for ms in 1..300 {
            let (v, _) = a.update_spring(true, start + Duration::from_millis(ms), 300.0, 290.0, 34);
            peak = peak.max(v);
        }
        assert!(peak > 1.02, "le ressort doit dépasser 1 (peak {peak})");
        let (v_end, anim) = a.update_spring(true, start + Duration::from_millis(300), 300.0, 290.0, 34);
        assert!(!anim);
        assert_eq!(v_end, 1.0);
        // Bounce 0 -> critique, aucun dépassement.
        let mut b = ExpandAnimator::default();
        let mut peak2 = 0.0f32;
        for ms in 1..300 {
            let (v, _) = b.update_spring(true, start + Duration::from_millis(ms), 300.0, 290.0, 0);
            peak2 = peak2.max(v);
        }
        assert!(peak2 <= 1.0001, "sans bounce pas de dépassement (peak {peak2})");
    }

    #[test]
    fn tween_is_time_based() {
        let start = Instant::now();
        let tw = Tween::new(100.0, 300.0, start, Duration::from_millis(400), Easing::Smoothstep);
        assert_eq!(tw.sample(start), 100.0);
        assert!((tw.sample(start + Duration::from_millis(200)) - 200.0).abs() < 0.01);
        assert_eq!(tw.sample(start + Duration::from_millis(400)), 300.0);
        assert_eq!(tw.sample(start + Duration::from_millis(900)), 300.0);
        assert!(!tw.is_done(start + Duration::from_millis(399)));
        assert!(tw.is_done(start + Duration::from_millis(400)));
    }

    #[test]
    fn retarget_starts_from_current_value() {
        let start = Instant::now();
        let mut tw = Tween::new(0.0, 100.0, start, Duration::from_millis(1000), Easing::Linear);
        let mid = start + Duration::from_millis(500);
        assert!((tw.sample(mid) - 50.0).abs() < 0.01);
        tw.retarget(mid, 200.0, Duration::from_millis(500), Easing::Linear);
        assert_eq!(tw.target(), 200.0);
        assert!((tw.sample(mid) - 50.0).abs() < 0.01);
        assert!((tw.sample(mid + Duration::from_millis(250)) - 125.0).abs() < 0.01);
        assert!(tw.is_done(mid + Duration::from_millis(500)));
    }

    #[test]
    fn retarget_to_current_value_finishes_immediately() {
        let start = Instant::now();
        let mut tw = Tween::new(0.0, 100.0, start, Duration::from_millis(1000), Easing::Linear);
        tw.retarget(start, 0.0, Duration::from_millis(500), Easing::Smoothstep);
        assert!(tw.is_done(start));
        assert_eq!(tw.sample(start), 0.0);
    }

    #[test]
    fn height_animator_starts_on_toggle_and_retargets_midflight() {
        let t0 = Instant::now();
        let mut a = HeightAnimator::default();
        // Premier rendu : pas d'animation, hauteur finale directe.
        assert_eq!(a.height("c1", true, 300.0, 400.0, t0), (300.0, false));
        assert_eq!(a.height("c1", true, 300.0, 400.0, t0 + Duration::from_millis(10)), (300.0, false));

        // Repli : part de 300 vers 50.
        let (h, anim) = a.height("c1", false, 50.0, 400.0, t0 + Duration::from_millis(20));
        assert!(anim);
        assert!((h - 300.0).abs() < 0.01);
        let mid = t0 + Duration::from_millis(220);
        let (h, anim) = a.height("c1", false, 50.0, 400.0, mid);
        assert!(anim);
        assert!((h - 175.0).abs() < 0.01);

        // Dépli en vol : retarget sans saut depuis la valeur courante.
        let (h_turn, anim) = a.height("c1", true, 300.0, 400.0, mid);
        assert!(anim);
        assert!((h_turn - 175.0).abs() < 0.01);
        let (h, anim) = a.height("c1", true, 300.0, 400.0, mid + Duration::from_millis(100));
        assert!(anim);
        assert!(h > h_turn && h < 300.0);

        // Fin exacte : hauteur cible, plus d'animation.
        let end = mid + Duration::from_millis(400);
        assert_eq!(a.height("c1", true, 300.0, 400.0, end), (300.0, false));
        assert_eq!(a.height("c1", true, 300.0, 400.0, end + Duration::from_millis(50)), (300.0, false));
    }

    #[test]
    fn expand_animator_eases_and_retargets() {
        let t0 = Instant::now();
        let mut a = ExpandAnimator::default();
        assert_eq!(a.update(false, t0, 380.0), (0.0, false));
        assert!(!a.is_animating());

        // Expand : démarre à 0, ease-out-cubic (0,875 à mi-durée).
        let start = t0 + Duration::from_millis(10);
        let (v, anim) = a.update(true, start, 380.0);
        assert!(anim && v.abs() < 1e-6);
        let (v, anim) = a.update(true, start + Duration::from_millis(190), 380.0);
        assert!(anim);
        assert!((v - 0.875).abs() < 1e-4);
        assert_eq!(a.update(true, start + Duration::from_millis(380), 380.0), (1.0, false));
        assert!(!a.is_animating());
        assert_eq!(a.value(), 1.0);

        // Repli en vol : repart de la valeur courante, sans saut.
        let rev = start + Duration::from_millis(400);
        let (v, anim) = a.update(false, rev, 380.0);
        assert!(anim);
        assert!((v - 1.0).abs() < 1e-4);
        let (v, anim) = a.update(false, rev + Duration::from_millis(190), 380.0);
        assert!(anim);
        assert!((v - 0.125).abs() < 1e-4);
        // Retarget vers expand au milieu du repli : pas de saut.
        let turn = rev + Duration::from_millis(200);
        let (v, anim) = a.update(true, turn, 380.0);
        assert!(anim);
        assert!(v > 0.0 && v < 0.2);
        assert_eq!(a.update(true, turn + Duration::from_millis(380), 380.0), (1.0, false));
        // Durée plancher 50 ms.
        assert_eq!(a.update(false, turn + Duration::from_millis(381), 5.0).1, true);
        assert_eq!(a.update(false, turn + Duration::from_millis(381 + 50), 5.0), (0.0, false));
    }

    #[test]
    fn height_animator_retain_purges_deleted_containers() {
        let t0 = Instant::now();
        let mut a = HeightAnimator::default();
        let _ = a.height("gone", true, 300.0, 400.0, t0);
        let _ = a.height("gone", false, 50.0, 400.0, t0 + Duration::from_millis(1));
        let _ = a.height("kept", true, 300.0, 400.0, t0);
        a.retain(|id| id == "kept");
        assert!(!a.anims.contains_key("gone"));
        assert!(!a.heights.contains_key("gone"));
        assert!(!a.expanded.contains_key("gone"));
        assert!(a.expanded.contains_key("kept"));
    }
}

/// Easing sortie avec léger dépassement (pop).
pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158f32;
    let c3 = c1 + 1.0;
    let x = t - 1.0;
    1.0 + c3 * x * x * x + c1 * x * x
}

/// Easing sortie douce cubique.
pub fn ease_out_cubic(t: f32) -> f32 {
    let x = 1.0 - t.clamp(0.0, 1.0);
    1.0 - x * x * x
}

/// Oscillation amortie pour les wiggle / secousses (retourne un décalage).
pub fn wiggle(t: f32, cycles: f32, amplitude: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    (t * std::f32::consts::TAU * cycles).sin() * amplitude * (1.0 - t)
}

/// Facteur d'échelle de pop : démarre petit, dépasse légèrement 1 puis revient.
pub fn pop_scale(t: f32) -> f32 {
    let p = (t.clamp(0.0, 1.0) / 0.55).clamp(0.0, 1.0);
    0.45 + 0.55 * ease_out_back(p)
}

/// Horloge d'effets transitoires : clé -> instant de déclenchement.
/// Permet aux animations ponctuelles (collage, pulse, wiggle...) de vivre
/// sans polling : on ne redemande un repaint que tant qu'une clé est active.
#[derive(Default)]
pub struct Fx {
    starts: HashMap<String, Instant>,
}

impl Fx {
    pub fn trigger(&mut self, key: impl Into<String>) {
        self.starts.insert(key.into(), Instant::now());
    }

    /// Progression 0..1 pour une durée donnée, None si absent ou terminé.
    pub fn progress(&self, key: &str, duration_s: f32) -> Option<f32> {
        if disabled() {
            return None;
        }
        let st = self.starts.get(key)?;
        let t = st.elapsed().as_secs_f32() / duration_s.max(0.001);
        if t >= 1.0 {
            None
        } else {
            Some(t.clamp(0.0, 1.0))
        }
    }

    pub fn has(&self, key: &str) -> bool {
        self.starts.contains_key(key)
    }

    /// Retire les clés terminées depuis plus de `max_age_s` secondes.
    pub fn cleanup(&mut self, max_age_s: f32) {
        let now = Instant::now();
        self.starts
            .retain(|_, t| now.saturating_duration_since(*t).as_secs_f32() < max_age_s);
    }
}

#[cfg(test)]
mod fx_anim_tests {
    use super::*;

    #[test]
    fn easing_helpers_bounds() {
        assert!((ease_out_back(0.0)).abs() < 1e-5);
        assert!((ease_out_back(1.0) - 1.0).abs() < 1e-5);
        assert!(ease_out_back(0.6) > 1.0, "pop should overshoot");
        assert!((ease_out_cubic(0.0)).abs() < 1e-5);
        assert!((ease_out_cubic(1.0) - 1.0).abs() < 1e-5);
        assert!(ease_out_cubic(0.5) > 0.5);
        assert_eq!(wiggle(1.0, 3.0, 6.0), 0.0);
        assert_eq!(wiggle(0.0, 3.0, 6.0), 0.0);
        assert!(wiggle(0.08, 3.0, 6.0).abs() > 0.0);
        assert!((pop_scale(0.0) - 0.45).abs() < 1e-5);
        assert!((pop_scale(1.0) - 1.0).abs() < 1e-5);
        assert!(pop_scale(0.35) > 1.0);
    }

    #[test]
    fn fx_clock_tracks_and_cleans_keys() {
        let mut fx = Fx::default();
        assert!(fx.progress("k", 0.5).is_none());
        fx.trigger("k");
        assert!(fx.has("k"));
        let p = fx.progress("k", 0.5).expect("active key");
        assert!((0.0..=1.0).contains(&p));
        fx.trigger("other");
        fx.cleanup(60.0);
        assert!(fx.has("k"));
        assert!(fx.has("other"));
    }
}
