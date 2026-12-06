//! Akustik TDOA: varış zamanı farkından atış kaynağının konumu (Anayasa §4.2).
//! Üç veya daha fazla alıcı için kaba ızgara taraması ve yerel iyileştirme yapılır.
use crate::constants::SPEED_OF_SOUND;

/// Çözüm: yatay konum (x, z) ve artık hata (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TdoaSolution {
    pub x: f64,
    pub z: f64,
    pub residual: f64,
}

/// `receivers` (x, z) alıcı konumları, `arrival_times` (s) varış zamanları.
pub fn solve_tdoa(receivers: &[(f64, f64)], arrival_times: &[f64], half_extent: f64) -> Option<TdoaSolution> {
    if receivers.len() < 3 || receivers.len() != arrival_times.len() {
        return None;
    }
    if !half_extent.is_finite() || half_extent <= 0.0 {
        return None;
    }
    if receivers.iter().any(|(x, z)| !x.is_finite() || !z.is_finite()) || arrival_times.iter().any(|t| !t.is_finite()) {
        return None;
    }
    let (&(r0x, r0z), &t0) = (receivers.first()?, arrival_times.first()?);
    let loss = |x: f64, z: f64| -> f64 {
        let d0 = (x - r0x).hypot(z - r0z);
        receivers
            .iter()
            .zip(arrival_times.iter())
            .skip(1)
            .map(|(&(rx, rz), &t)| {
                let di = (x - rx).hypot(z - rz);
                let diff = (di - d0) - SPEED_OF_SOUND * (t - t0);
                diff * diff
            })
            .sum::<f64>()
    };
    let n = (half_extent / 20.0).floor() as i64;
    let mut best = (0.0_f64, 0.0_f64, f64::INFINITY);
    for ix in -n..=n {
        for iz in -n..=n {
            let x = ix as f64 * 20.0;
            let z = iz as f64 * 20.0;
            let e = loss(x, z);
            if e < best.2 {
                best = (x, z, e);
            }
        }
    }
    let (mut bx, mut bz, mut be) = best;
    for stride in [8.0_f64, 4.0, 2.0, 1.0, 0.5] {
        let mut improved = true;
        while improved {
            improved = false;
            for (dx, dz) in [(stride, 0.0), (-stride, 0.0), (0.0, stride), (0.0, -stride)] {
                let (nx, nz) = (bx + dx, bz + dz);
                let e = loss(nx, nz);
                if e < be {
                    be = e;
                    bx = nx;
                    bz = nz;
                    improved = true;
                }
            }
        }
    }
    Some(TdoaSolution { x: bx, z: bz, residual: be.sqrt() })
}
