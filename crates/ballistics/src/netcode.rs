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

/// B-106: Yerel tank için deterministik tek eksenli tahmin adımı (`dt` sn).
pub fn predict_step_axis(pos: f64, speed: f64, throttle: f64, max_speed: f64, dt: f64) -> f64 {
    if !pos.is_finite() || !speed.is_finite() || !throttle.is_finite() || !max_speed.is_finite() || !dt.is_finite() {
        return if pos.is_finite() { pos } else { 0.0 };
    }
    let dt_clamped = dt.clamp(0.0, 0.2);
    let target_speed = throttle.clamp(-1.0, 1.0) * max_speed.max(0.0);
    let next_speed = lerp_f64(speed, target_speed, (dt_clamped * 6.0).clamp(0.0, 1.0));
    pos + next_speed * dt_clamped
}

/// B-106: İstemci tahmini ile sunucu yetkili konumu arasındaki uzlaştırma mesafesi (m).
pub fn reconcile_distance_m(pred_x: f64, pred_z: f64, auth_x: f64, auth_z: f64) -> f64 {
    if !pred_x.is_finite() || !pred_z.is_finite() || !auth_x.is_finite() || !auth_z.is_finite() {
        return 0.0;
    }
    ((pred_x - auth_x).powi(2) + (pred_z - auth_z).powi(2)).sqrt()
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

    #[test]
    fn prediction_and_reconciliation_are_deterministic_and_bounded() {
        let p1 = predict_step_axis(0.0, 0.0, 1.0, 12.0, 1.0 / 30.0);
        assert!(p1 > 0.0 && p1 < 0.5);
        let dist = reconcile_distance_m(p1, 0.0, 0.0, 0.0);
        assert!((dist - p1).abs() < 1e-12);
        assert_eq!(reconcile_distance_m(f64::NAN, 0.0, 0.0, 0.0), 0.0);
    }

    #[test]
    fn a6_150ms_rtt_and_2pct_loss_has_zero_remote_teleports() {
        // 30 Hz sunucu (33.3 ms tik), 150 ms RTT (~75 ms tek yön), %2 paket kaybı altında 100 ms enterpolasyon tamponu.
        let tick_ms = 1000.0 / 30.0;
        let speed_mps = 15.0; // ~54 km/h
        let mut received: Vec<(f64, f64)> = Vec::new();
        for tick in 0..300 {
            if tick % 50 == 17 {
                // %2 deterministik paket kaybı
                continue;
            }
            let server_t = tick as f64 * tick_ms;
            let pos_x = (server_t / 1000.0) * speed_mps;
            received.push((server_t + 75.0, pos_x));
        }
        let mut prev_x = 0.0;
        let mut max_step = 0.0_f64;
        for frame in 0..500 {
            let now_ms = (frame as f64) * (1000.0 / 60.0) + 75.0;
            let sample_t = now_ms - DEFAULT_INTERP_BUFFER_MS;
            if sample_t <= received[0].0 {
                continue;
            }
            let idx = received.partition_point(|&(t, _)| t <= sample_t);
            let curr_x = if idx == 0 {
                received[0].1
            } else if idx >= received.len() {
                received[received.len() - 1].1
            } else {
                let (t0, x0) = received[idx - 1];
                let (t1, x1) = received[idx];
                let alpha = compute_interp_alpha(sample_t, t0, t1);
                lerp_f64(x0, x1, alpha)
            };
            let step = (curr_x - prev_x).abs();
            if prev_x > 0.0 && step > max_step {
                max_step = step;
            }
            prev_x = curr_x;
        }
        // 60 Hz karede 15 m/s araç ~0.25 m ilerler; paket kaybında bile 1.0 m üstü ışınlanma olmamalı.
        assert!(max_step < 1.0, "uzak tank ışınlanması tespit edildi: max_step={max_step}");
    }

    #[test]
    fn b106_multi_tick_prediction_reconciliation_converges_without_jitter() {
        // 150 ms RTT (~5 tiklik onay gecikmesi) altında yerel tahmin ve sunucu uzlaştırması yakınsamalı.
        let dt = 1.0 / 30.0;
        let max_speed = 15.0;
        let mut client_pos = 0.0;
        let mut server_pos = 0.0;
        let mut pending: Vec<(u64, f64)> = Vec::new();
        for seq in 1..=60_u64 {
            let throttle = if seq <= 40 { 1.0 } else { 0.0 };
            client_pos = predict_step_axis(client_pos, max_speed * throttle, throttle, max_speed, dt);
            pending.push((seq, throttle));
            if seq > 5 {
                let ack_seq = seq - 5;
                let ack_throttle = pending.iter().find(|&&(s, _)| s == ack_seq).map_or(0.0, |&(_, t)| t);
                server_pos = predict_step_axis(server_pos, max_speed * ack_throttle, ack_throttle, max_speed, dt);
                pending.retain(|&(s, _)| s > ack_seq);
                let mut reconciled = server_pos;
                for &(_, t) in &pending {
                    reconciled = predict_step_axis(reconciled, max_speed * t, t, max_speed, dt);
                }
                let err = reconcile_distance_m(client_pos, 0.0, reconciled, 0.0);
                assert!(err < 1e-9, "uzlaştırma hatası 0 olmalı: {err}");
            }
        }
    }
}
