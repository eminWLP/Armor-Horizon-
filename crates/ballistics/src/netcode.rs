//! B-105: İstemci enterpolasyonu (100 ms tampon) için saf, deterministik Rust/WASM yardımcıları.
use std::f64::consts::{PI, TAU};

/// Varsayılan uzak varlık enterpolasyon tamponu (ms).
pub const DEFAULT_INTERP_BUFFER_MS: f64 = 100.0;

/// `[0.0, 1.0]` aralığında doğrusal enterpolasyon. Sonlu olmayan girdide `a` (veya `0.0`) döner.
pub fn lerp_f64(a: f64, b: f64, t: f64) -> f64 {
    if !a.is_finite() || !b.is_finite() || !t.is_finite() {
        return if a.is_finite() { a } else { 0.0 };
    }
    let u = t.clamp(0.0, 1.0);
    a + (b - a) * u
}

/// İki radyan açı arasında en kısa yay üzerinden enterpolasyon yapar (`±π` geçişinde sıçrama yok).
pub fn lerp_angle_rad(a: f64, b: f64, t: f64) -> f64 {
    if !a.is_finite() || !b.is_finite() || !t.is_finite() {
        return if a.is_finite() { a } else { 0.0 };
    }
    let u = t.clamp(0.0, 1.0);
    let mut diff = (b - a) % TAU;
    if diff > PI {
        diff -= TAU;
    } else if diff < -PI {
        diff += TAU;
    }
    a + diff * u
}

/// İki anlık görüntü zaman damgası (`t0_ms..t1_ms`) arasında `render_time_ms` için `[0.0, 1.0]` ilerleme oranını hesaplar.
pub fn compute_interp_alpha(render_time_ms: f64, t0_ms: f64, t1_ms: f64) -> f64 {
    if !render_time_ms.is_finite() || !t0_ms.is_finite() || !t1_ms.is_finite() {
        return 0.0;
    }
    let span = t1_ms - t0_ms;
    if span <= 0.0 {
        return 1.0;
    }
    ((render_time_ms - t0_ms) / span).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angle_interpolation_wraps_shortest_arc_without_jump() {
        let mid = lerp_angle_rad(PI - 0.1, -PI + 0.1, 0.5);
        assert!((mid.abs() - PI).abs() < 1e-9, "±π sınırında en kısa yay kullanılmalı: {mid}");
    }

    #[test]
    fn jitter_buffer_alpha_is_smooth_and_bounded() {
        assert_eq!(compute_interp_alpha(1000.0 - DEFAULT_INTERP_BUFFER_MS, 850.0, 950.0), 0.5);
        assert_eq!(compute_interp_alpha(1200.0, 850.0, 950.0), 1.0);
        assert_eq!(compute_interp_alpha(800.0, 850.0, 950.0), 0.0);
        assert_eq!(compute_interp_alpha(f64::NAN, 850.0, 950.0), 0.0);
    }
}
