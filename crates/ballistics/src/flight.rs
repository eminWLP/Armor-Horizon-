//! Mermi uçuşu: sürükleme, yönlü rüzgâr bağıl hızı ve yerçekimi (Anayasa §4.3).
use crate::constants::{FLIGHT_DT, FLIGHT_MAX_STEPS, GRAVITY};
use crate::geometry::Vec3;

/// Uçuş sonucu: çarpma hızı, düşüş (m) ve uçuş süresi (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightSolution {
    pub impact_speed: f64,
    pub drop_m: f64,
    pub time_of_flight: f64,
}

/// Sürükleme çarpanı `exp(-k·|v_bağıl|·dt)`. Negatif girdiler sıfıra kırpılır.
pub fn drag_factor(relative_speed: f64, drag_coef: f64, dt: f64) -> f64 {
    (-drag_coef.max(0.0) * relative_speed.max(0.0) * dt.max(0.0)).exp()
}

/// Tek adım entegrasyon: (yeni konum, yeni hız).
pub fn integrate_step(position: Vec3, velocity: Vec3, wind: Vec3, drag_coef: f64, dt: f64) -> (Vec3, Vec3) {
    let rel = velocity - wind;
    let k = drag_factor(rel.length(), drag_coef, dt);
    let next_velocity = Vec3::new(
        wind.x + rel.x * k,
        wind.y + rel.y * k - GRAVITY * dt,
        wind.z + rel.z * k,
    );
    (position + next_velocity * dt, next_velocity)
}

/// Namlu hızından menzile kadar uçuşu entegre eder. Geçersiz hız/menzil güvenli döner.
pub fn simulate_flight(speed: f64, range: f64, drag_coef: f64, wind: Vec3, direction: Vec3) -> FlightSolution {
    if !(speed.is_finite() && speed > 0.0) {
        return FlightSolution { impact_speed: 0.0, drop_m: 0.0, time_of_flight: 0.0 };
    }
    if !(range.is_finite() && range > 0.0) {
        return FlightSolution { impact_speed: speed, drop_m: 0.0, time_of_flight: 0.0 };
    }
    let dir = direction.normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let mut velocity = dir * speed;
    let mut position = Vec3::ZERO;
    let mut elapsed = 0.0_f64;
    for _ in 0..FLIGHT_MAX_STEPS {
        if position.horizontal_distance(Vec3::ZERO) >= range {
            break;
        }
        let (next_position, next_velocity) = integrate_step(position, velocity, wind, drag_coef, FLIGHT_DT);
        position = next_position;
        velocity = next_velocity;
        elapsed += FLIGHT_DT;
    }
    FlightSolution {
        impact_speed: velocity.length(),
        drop_m: (-position.y).max(0.0),
        time_of_flight: elapsed,
    }
}
