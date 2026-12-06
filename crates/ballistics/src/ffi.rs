//! Geriye dönük C-ABI dışa aktarımları. Adlar ve imzalar eski `ballistics_core`
//! ile birebir aynıdır; böylece `src/core/ballistics_wasm.js` köprüsü değişmeden çalışır.
//! Yeni kod bu modülü değil, typed API'yi kullanmalıdır.
// `#[no_mangle]` dışa aktarımları için tek istisna. Bu dosyada `unsafe` bloğu YOKTUR;
// xtask bunu doğrular (AGENTS.md §3).
#![allow(unsafe_code)]

use crate::acoustics;
use crate::flight;
use crate::geometry::{self, Aabb, Vec3};
use crate::netcode;
use crate::penetration::{self, Material, PenMode};
use crate::rules::{self, Era, ModuleLevel};

#[no_mangle]
pub extern "C" fn de_marre_penetration(caliber: f64, mass_kg: f64, impact_speed: f64, k: f64) -> f64 {
    penetration::de_marre_penetration(caliber, mass_kg, impact_speed, k)
}

#[no_mangle]
pub extern "C" fn lanz_odermatt_penetration(
    length_mm: f64,
    diameter: f64,
    density_kgm3: f64,
    impact_speed: f64,
    impact_angle_deg: f64,
    material_code: i32,
) -> f64 {
    penetration::lanz_odermatt_penetration(
        length_mm,
        diameter,
        density_kgm3,
        impact_speed,
        impact_angle_deg,
        Material::from_code(material_code),
    )
}

#[no_mangle]
pub extern "C" fn resolve_effective_armor(armor_thickness: f64, projectile_diameter: f64, effective_angle_deg: f64) -> f64 {
    penetration::effective_armor(armor_thickness, projectile_diameter, effective_angle_deg)
}

#[no_mangle]
pub extern "C" fn simulate_flight_impact_speed(speed: f64, range: f64, drag_coef: f64, wind_x: f64, wind_z: f64) -> f64 {
    flight::simulate_flight(speed, range, drag_coef, Vec3::new(wind_x, 0.0, wind_z), Vec3::new(1.0, 0.0, 0.0))
        .impact_speed
}

#[no_mangle]
pub extern "C" fn compute_ricochet_probability(effective_angle_deg: f64, projectile_diameter: f64, armor_thickness: f64) -> f64 {
    penetration::ricochet_probability(effective_angle_deg, projectile_diameter, armor_thickness)
}

#[no_mangle]
pub extern "C" fn compute_spall_fraction(effective_penetration: f64, effective_armor: f64, armor_thickness: f64) -> f64 {
    penetration::spall_fraction(effective_penetration, effective_armor, armor_thickness)
}

#[no_mangle]
pub extern "C" fn intersect_segment_aabb_hit(
    p0x: f64,
    p0y: f64,
    p0z: f64,
    p1x: f64,
    p1y: f64,
    p1z: f64,
    min_x: f64,
    min_y: f64,
    min_z: f64,
    max_x: f64,
    max_y: f64,
    max_z: f64,
) -> i32 {
    let bounds = Aabb {
        min: Vec3::new(min_x, min_y, min_z),
        max: Vec3::new(max_x, max_y, max_z),
    };
    i32::from(geometry::segment_aabb(Vec3::new(p0x, p0y, p0z), Vec3::new(p1x, p1y, p1z), bounds).is_some())
}

#[no_mangle]
pub extern "C" fn segment_intersects_sphere_xz(p0x: f64, p0z: f64, p1x: f64, p1z: f64, cx: f64, cz: f64, radius: f64) -> i32 {
    i32::from(geometry::segment_hits_circle_xz(
        Vec3::new(p0x, 0.0, p0z),
        Vec3::new(p1x, 0.0, p1z),
        Vec3::new(cx, 0.0, cz),
        radius,
    ))
}

#[no_mangle]
pub extern "C" fn is_inside_view_cone(
    ox: f64,
    oy: f64,
    oz: f64,
    fx: f64,
    fy: f64,
    fz: f64,
    tx: f64,
    ty: f64,
    tz: f64,
    max_distance: f64,
) -> i32 {
    i32::from(geometry::is_inside_view_cone(
        Vec3::new(ox, oy, oz),
        Vec3::new(fx, fy, fz),
        Vec3::new(tx, ty, tz),
        max_distance,
    ))
}

#[no_mangle]
pub extern "C" fn estimate_effective_penetration(
    pen_mode: i32,
    impact_speed: f64,
    diameter: f64,
    normalized_pen: f64,
    effective_angle_deg: f64,
    mass_kg: f64,
    length_mm: f64,
    density_kgm3: f64,
    material_code: i32,
) -> f64 {
    penetration::estimate_effective_penetration(
        PenMode::from_code(pen_mode),
        impact_speed,
        diameter,
        normalized_pen,
        effective_angle_deg,
        mass_kg,
        length_mm,
        density_kgm3,
        Material::from_code(material_code),
    )
}

#[no_mangle]
pub extern "C" fn compute_drag_factor(vx: f64, vy: f64, vz: f64, wx: f64, wy: f64, wz: f64, drag_coef: f64, dt: f64) -> f64 {
    flight::drag_factor((Vec3::new(vx, vy, vz) - Vec3::new(wx, wy, wz)).length(), drag_coef, dt)
}

#[no_mangle]
pub extern "C" fn solve_tdoa_3(
    r0x: f64,
    r0z: f64,
    t0: f64,
    r1x: f64,
    r1z: f64,
    t1: f64,
    r2x: f64,
    r2z: f64,
    t2: f64,
    half_extent: f64,
    axis_out: i32,
) -> f64 {
    let receivers = [(r0x, r0z), (r1x, r1z), (r2x, r2z)];
    let times = [t0, t1, t2];
    match acoustics::solve_tdoa(&receivers, &times, half_extent) {
        Some(solution) => match axis_out {
            0 => solution.x,
            1 => solution.z,
            _ => solution.residual,
        },
        None => f64::NAN,
    }
}

#[no_mangle]
pub extern "C" fn get_era_code_for_br(br: f64) -> i32 {
    match rules::era_for_br(br) {
        Era::Wwii => 0,
        Era::ColdWar => 1,
        Era::Modern => 2,
    }
}

#[no_mangle]
pub extern "C" fn get_br_spread(wait_seconds: f64) -> f64 {
    rules::br_spread(wait_seconds)
}

#[no_mangle]
pub extern "C" fn compute_speed_factor(engine_state: i32, trans_state: i32, driver_destroyed: i32, degraded: i32) -> f64 {
    rules::speed_factor(
        ModuleLevel::from_code(engine_state),
        ModuleLevel::from_code(trans_state),
        driver_destroyed != 0,
        degraded != 0,
    )
}

#[no_mangle]
pub extern "C" fn compute_traverse_factor(turret_side_state: i32, gunner_destroyed: i32) -> f64 {
    rules::traverse_factor(ModuleLevel::from_code(turret_side_state), gunner_destroyed != 0)
}

#[no_mangle]
pub extern "C" fn compute_reload_factor(breech_or_front_state: i32, loader_or_crew_pen: i32, degraded: i32) -> f64 {
    rules::reload_factor(
        ModuleLevel::from_code(breech_or_front_state),
        loader_or_crew_pen != 0,
        degraded != 0,
    )
}

#[no_mangle]
pub extern "C" fn interp_lerp_f64(a: f64, b: f64, t: f64) -> f64 {
    netcode::lerp_f64(a, b, t)
}

#[no_mangle]
pub extern "C" fn interp_angle_rad(a: f64, b: f64, t: f64) -> f64 {
    netcode::lerp_angle_rad(a, b, t)
}

#[no_mangle]
pub extern "C" fn interp_alpha(render_time_ms: f64, t0_ms: f64, t1_ms: f64) -> f64 {
    netcode::compute_interp_alpha(render_time_ms, t0_ms, t1_ms)
}

#[no_mangle]
pub extern "C" fn predict_step_axis(pos: f64, speed: f64, throttle: f64, max_speed: f64, dt: f64) -> f64 {
    netcode::predict_step_axis(pos, speed, throttle, max_speed, dt)
}

#[no_mangle]
pub extern "C" fn reconcile_distance_m(pred_x: f64, pred_z: f64, auth_x: f64, auth_z: f64) -> f64 {
    netcode::reconcile_distance_m(pred_x, pred_z, auth_x, auth_z)
}
