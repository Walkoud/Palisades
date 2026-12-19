//! Instrumentation des intervalles de frame (P0.1, docs/MISSING_VS_DOTNET.md §1.3).
//! Désactivée par défaut ; `PALISADES_FRAMESTATS=1` l'active. Seules les frames d'une
//! animation (rafale active) sont mesurées : le repos/polling ne pollue pas les stats.
//! Chaque rafale produit une ligne dans `%TEMP%\palisades_frames.log` (FPS, p50/p95/p99,
//! max, slow > 8 ms, dropped > 16 ms) au moment où l'animation se termine.

use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

const MAX_SAMPLES: usize = 4096;
/// Au-delà, l'intervalle est un trou (repos/veille), pas une frame de la rafale.
const MAX_BURST_GAP_MS: f32 = 250.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameSummary {
    pub frames: usize,
    pub fps: f32,
    pub avg_ms: f32,
    pub p50_ms: f32,
    pub p95_ms: f32,
    pub p99_ms: f32,
    pub max_ms: f32,
    pub slow_8ms: usize,
    pub dropped_16ms: usize,
}

impl FrameSummary {
    pub fn format_line(&self) -> String {
        format!(
            "[frames] n={} fps={:.1} avg={:.2}ms p50={:.2} p95={:.2} p99={:.2} max={:.2} slow8={} drop16={}",
            self.frames,
            self.fps,
            self.avg_ms,
            self.p50_ms,
            self.p95_ms,
            self.p99_ms,
            self.max_ms,
            self.slow_8ms,
            self.dropped_16ms
        )
    }
}

/// Quantile (0..100) d'une liste déjà triée, par rang supérieur.
pub fn percentile(sorted: &[f32], p: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = (((p.clamp(0.0, 100.0) / 100.0) * (sorted.len() - 1) as f32).ceil() as usize)
        .min(sorted.len() - 1);
    sorted[idx]
}

pub fn summarize(samples_ms: &[f32]) -> FrameSummary {
    if samples_ms.is_empty() {
        return FrameSummary::default();
    }
    let mut s = samples_ms.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = s.len();
    let avg = s.iter().sum::<f32>() / n as f32;
    FrameSummary {
        frames: n,
        fps: if avg > 0.0 { 1000.0 / avg } else { 0.0 },
        avg_ms: avg,
        p50_ms: percentile(&s, 50.0),
        p95_ms: percentile(&s, 95.0),
        p99_ms: percentile(&s, 99.0),
        max_ms: *s.last().unwrap_or(&0.0),
        slow_8ms: s.iter().filter(|&&v| v > 8.0).count(),
        dropped_16ms: s.iter().filter(|&&v| v > 16.0).count(),
    }
}

pub struct FrameStats {
    enabled: bool,
    in_burst: bool,
    last: Option<Instant>,
    samples: Vec<f32>,
    log_path: Option<PathBuf>,
}

impl FrameStats {
    pub fn from_env() -> Self {
        let enabled = std::env::var("PALISADES_FRAMESTATS")
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes"))
            .unwrap_or(false);
        FrameStats {
            enabled,
            in_burst: false,
            last: None,
            samples: Vec::new(),
            log_path: if enabled {
                Some(std::env::temp_dir().join("palisades_frames.log"))
            } else {
                None
            },
        }
    }

    /// Instance désactivée (tests headless : aucun log n'est écrit).
    pub fn disabled() -> Self {
        FrameStats {
            enabled: false,
            in_burst: false,
            last: None,
            samples: Vec::new(),
            log_path: None,
        }
    }

    /// À appeler à chaque frame de l'overlay avec `active = true` pendant une animation.
    /// Retourne le résumé quand une rafale se termine (frame inactive ou rafale pleine).
    pub fn record(&mut self, now: Instant, active: bool) -> Option<FrameSummary> {
        if !self.enabled {
            return None;
        }
        if active {
            if !self.in_burst {
                self.in_burst = true;
                self.samples.clear();
                self.last = None;
            }
            if let Some(prev) = self.last {
                let ms = now.saturating_duration_since(prev).as_secs_f64() as f32 * 1000.0;
                if ms <= MAX_BURST_GAP_MS {
                    self.samples.push(ms);
                }
            }
            self.last = Some(now);
            if self.samples.len() >= MAX_SAMPLES {
                return self.flush();
            }
            None
        } else if self.in_burst {
            self.flush()
        } else {
            None
        }
    }

    fn flush(&mut self) -> Option<FrameSummary> {
        let had_samples = !self.samples.is_empty();
        let summary = summarize(&self.samples);
        self.samples.clear();
        self.in_burst = false;
        self.last = None;
        if !had_samples {
            return None;
        }
        if let Some(p) = &self.log_path {
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
                let _ = writeln!(f, "{}", summary.format_line());
            }
        }
        Some(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn test_stats(enabled: bool) -> FrameStats {
        FrameStats { enabled, in_burst: false, last: None, samples: Vec::new(), log_path: None }
    }

    #[test]
    fn percentile_uses_upper_rank() {
        let sorted = [1.0, 2.0, 3.0, 4.0, 100.0];
        assert_eq!(percentile(&sorted, 0.0), 1.0);
        assert_eq!(percentile(&sorted, 50.0), 3.0);
        assert_eq!(percentile(&sorted, 95.0), 100.0);
        assert_eq!(percentile(&sorted, 100.0), 100.0);
        assert_eq!(percentile(&[], 50.0), 0.0);
    }

    #[test]
    fn summarize_counts_slow_and_dropped_frames() {
        let samples = [4.0, 4.0, 4.0, 4.0, 8.5, 16.5];
        let s = summarize(&samples);
        assert_eq!(s.frames, 6);
        assert_eq!(s.p50_ms, 4.0);
        assert_eq!(s.p99_ms, 16.5);
        assert_eq!(s.max_ms, 16.5);
        assert_eq!(s.slow_8ms, 2);
        assert_eq!(s.dropped_16ms, 1);
        assert!((s.avg_ms - (41.0 / 6.0)).abs() < 1e-4);
        assert!(s.fps > 100.0);
        assert_eq!(summarize(&[]), FrameSummary::default());
        assert!(s.format_line().contains("p99=16.50"));
    }

    #[test]
    fn bursts_ignore_idle_and_flush_when_animation_ends() {
        let mut st = test_stats(true);
        let t0 = Instant::now();
        // Repos avant l'animation : ignoré.
        assert!(st.record(t0, false).is_none());
        assert!(st.record(t0 + Duration::from_millis(1000), false).is_none());
        // Rafale active : la première frame pose la référence, les suivantes mesurent.
        let b = t0 + Duration::from_millis(2000);
        assert!(st.record(b, true).is_none());
        assert!(st.record(b + Duration::from_millis(4), true).is_none());
        assert!(st.record(b + Duration::from_millis(8), true).is_none());
        assert!(st.record(b + Duration::from_millis(12) + Duration::from_micros(500), true).is_none());
        assert!(st.record(b + Duration::from_millis(18), true).is_none());
        // Fin de l'animation : flush de la rafale uniquement (4 intervalles : 4, 4, 4.5, 5.5).
        let s = st.record(b + Duration::from_millis(112), false).expect("flush");
        assert_eq!(s.frames, 4);
        assert_eq!(s.p50_ms, 4.5);
        assert_eq!(s.max_ms, 5.5);
        assert_eq!(s.slow_8ms, 0);
        assert_eq!(s.dropped_16ms, 0);
        assert!((s.fps - 1000.0 / 4.5).abs() < 0.1);
        // Retour au repos : plus rien.
        assert!(st.record(b + Duration::from_millis(300), false).is_none());
    }

    #[test]
    fn single_frame_burst_flushes_nothing() {
        let mut st = test_stats(true);
        let t0 = Instant::now();
        assert!(st.record(t0, true).is_none());
        assert!(st.record(t0 + Duration::from_millis(50), false).is_none());
        assert!(!st.in_burst);
        assert!(st.samples.is_empty());
    }

    #[test]
    fn disabled_stats_record_nothing() {
        let mut st = test_stats(false);
        let t0 = Instant::now();
        assert!(st.record(t0, false).is_none());
        assert!(st.record(t0 + Duration::from_millis(4), true).is_none());
        assert!(st.record(t0 + Duration::from_millis(8), true).is_none());
        assert!(st.record(t0 + Duration::from_millis(40), false).is_none());
        assert!(st.samples.is_empty());
        assert!(!st.in_burst);
    }
}
