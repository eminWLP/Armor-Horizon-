//! Taktik Bot Yapay Zekâsı (Faz 2): hedef seçimi, engel kaçınma, elmas zırh açılama,
//! öngörülü balistik nişan alma, onarım ve kritik kurtarma (Recovery).
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::f64::consts::{PI, TAU};

use ballistics::constants::GRAVITY;
use ballistics::geometry::{line_of_sight_clear, Aabb, Vec3};
use content::{Obstacle, Team};

use crate::event::DamageState;
use crate::world::{CaptureState, Control, Recovery, VehicleState, EYE_HEIGHT_M};

fn normalize_angle(mut rad: f64) -> f64 {
    while rad > PI {
        rad -= TAU;
    }
    while rad < -PI {
        rad += TAU;
    }
    rad
}

/// Bot taktik rolü (B-121).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotRole {
    Recon,
    Flank,
    Support,
}

impl BotRole {
    pub fn for_vehicle_class(class: &str) -> Self {
        match class {
            "light" | "ifv" | "spaag" => BotRole::Recon,
            "medium" | "medium-tank" | "tank_destroyer" | "tank-destroyer" => BotRole::Flank,
            _ => BotRole::Support,
        }
    }
}

/// Role göre hedef konum ofsetini hesaplar.
pub fn role_goal_offset(role: BotRole, goal: Vec3, bot_pos: Vec3) -> Vec3 {
    let dx = goal.x - bot_pos.x;
    let dz = goal.z - bot_pos.z;
    let dist = dx.hypot(dz).max(1.0);
    let nx = dx / dist;
    let nz = dz / dist;
    match role {
        BotRole::Recon => goal,
        BotRole::Flank => Vec3::new(goal.x - nz * 45.0, goal.y, goal.z + nx * 45.0),
        BotRole::Support => {
            let standoff = 80.0_f64.min(dist * 0.4);
            Vec3::new(goal.x - nx * standoff, goal.y, goal.z - nz * standoff)
        }
    }
}

/// 2B ızgara A* yol bulucu: engellerden kaçınan bir sonraki ara hedef noktasını döner.
pub fn grid_astar_next_waypoint(
    start: Vec3,
    goal: Vec3,
    obstacles: &[Aabb],
    cell_m: f64,
    half_extent_m: f64,
) -> Vec3 {
    let step = cell_m.max(4.0);
    let clearance = 3.0;
    let inflated: Vec<Aabb> = obstacles
        .iter()
        .map(|b| Aabb {
            min: Vec3::new(b.min.x - clearance, -1.0, b.min.z - clearance),
            max: Vec3::new(b.max.x + clearance, b.max.y.max(EYE_HEIGHT_M + 2.0), b.max.z + clearance),
        })
        .collect();
    let los_start = Vec3::new(start.x, 1.0, start.z);
    let los_goal = Vec3::new(goal.x, 1.0, goal.z);
    if inflated.is_empty() || line_of_sight_clear(los_start, los_goal, &inflated) {
        return goal;
    }

    let blocked = |wx: f64, wz: f64| -> bool {
        obstacles.iter().any(|b| {
            wx >= b.min.x - clearance
                && wx <= b.max.x + clearance
                && wz >= b.min.z - clearance
                && wz <= b.max.z + clearance
        })
    };
    let to_cell = |v: f64| -> i32 { (v / step).round() as i32 };
    let to_world = |c: i32| -> f64 { f64::from(c) * step };
    let max_cell = ((half_extent_m / step).ceil() as i32).clamp(4, 48);

    let sx = to_cell(start.x).clamp(-max_cell, max_cell);
    let sz = to_cell(start.z).clamp(-max_cell, max_cell);
    let gx = to_cell(goal.x).clamp(-max_cell, max_cell);
    let gz = to_cell(goal.z).clamp(-max_cell, max_cell);
    if (sx, sz) == (gx, gz) {
        return goal;
    }

    let heur = |x: i32, z: i32| -> i64 {
        let dx = i64::from((gx - x).abs());
        let dz = i64::from((gz - z).abs());
        (dx + dz) * 10
    };

    let mut open = BinaryHeap::new();
    let mut g_score: BTreeMap<(i32, i32), i64> = BTreeMap::new();
    let mut came_from: BTreeMap<(i32, i32), (i32, i32)> = BTreeMap::new();
    g_score.insert((sx, sz), 0);
    open.push(Reverse((heur(sx, sz), 0_i64, sx, sz)));

    let dirs: [(i32, i32, i64); 8] = [
        (1, 0, 10),
        (-1, 0, 10),
        (0, 1, 10),
        (0, -1, 10),
        (1, 1, 14),
        (1, -1, 14),
        (-1, 1, 14),
        (-1, -1, 14),
    ];

    let mut reached = None;
    let mut expansions = 0usize;
    while let Some(Reverse((_f, g, cx, cz))) = open.pop() {
        if (cx, cz) == (gx, gz) {
            reached = Some((cx, cz));
            break;
        }
        expansions += 1;
        if expansions > 1600 {
            break;
        }
        if g > *g_score.get(&(cx, cz)).unwrap_or(&i64::MAX) {
            continue;
        }
        for (dx, dz, cost) in dirs {
            let nx = cx + dx;
            let nz = cz + dz;
            if nx.abs() > max_cell || nz.abs() > max_cell {
                continue;
            }
            if (nx, nz) != (gx, gz) && blocked(to_world(nx), to_world(nz)) {
                continue;
            }
            let ng = g + cost;
            if ng < *g_score.get(&(nx, nz)).unwrap_or(&i64::MAX) {
                g_score.insert((nx, nz), ng);
                came_from.insert((nx, nz), (cx, cz));
                open.push(Reverse((ng + heur(nx, nz), ng, nx, nz)));
            }
        }
    }

    let Some(mut cur) = reached else {
        return goal;
    };
    let mut path = Vec::new();
    while cur != (sx, sz) {
        path.push(cur);
        match came_from.get(&cur) {
            Some(&prev) => cur = prev,
            None => break,
        }
    }
    if path.is_empty() {
        return goal;
    }
    // Yol düzleştirme (string-pulling): doğrudan görüş hattı açık olan en uzak ara noktayı seç.
    for &(cx, cz) in &path {
        let wp = Vec3::new(to_world(cx), goal.y, to_world(cz));
        if line_of_sight_clear(los_start, Vec3::new(wp.x, 1.0, wp.z), &inflated) {
            return wp;
        }
    }
    let first = path[path.len() - 1];
    Vec3::new(to_world(first.0), goal.y, to_world(first.1))
}

/// Bot zorluk seviyesi (SEVIYE_HEDEFLERI A5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotDifficulty {
    Recruit,
    Regular,
    Veteran,
}

impl BotDifficulty {
    pub fn aim_tolerance_rad(self) -> f64 {
        match self {
            BotDifficulty::Recruit => 0.03,
            BotDifficulty::Regular => 0.09,
            BotDifficulty::Veteran => 0.14,
        }
    }

    pub fn speed_scale(self) -> f64 {
        match self {
            BotDifficulty::Recruit => 0.65,
            BotDifficulty::Regular => 1.0,
            BotDifficulty::Veteran => 1.0,
        }
    }

    pub fn aim_offset_rad(self) -> f64 {
        match self {
            BotDifficulty::Recruit => 0.06,
            BotDifficulty::Regular => 0.015,
            BotDifficulty::Veteran => 0.0,
        }
    }
}

/// Bir bot için deterministik kontrol girdisi üretir (`Regular` zorluk).
pub fn compute_bot_control(
    bot: &VehicleState,
    enemies: &[&VehicleState],
    captures: &[CaptureState],
    obstacles: &[Obstacle],
    muzzle_velocity: f64,
) -> Control {
    compute_bot_control_with_difficulty(bot, enemies, captures, obstacles, muzzle_velocity, BotDifficulty::Regular)
}

/// Seçilen zorluk seviyesine göre deterministik bot kontrol girdisi üretir (A5).
pub fn compute_bot_control_with_difficulty(
    bot: &VehicleState,
    enemies: &[&VehicleState],
    captures: &[CaptureState],
    obstacles: &[Obstacle],
    muzzle_velocity: f64,
    difficulty: BotDifficulty,
) -> Control {
    if !bot.alive {
        return Control::default();
    }

    let boxes: Vec<Aabb> = obstacles
        .iter()
        .map(|o| {
            Aabb::from_base_center(
                Vec3::new(o.position.x, o.position.y, o.position.z),
                Vec3::new(o.size.x, o.size.y, o.size.z),
            )
        })
        .collect();

    let bot_eye = Vec3::new(bot.position.x, bot.position.y + EYE_HEIGHT_M, bot.position.z);
    let mut best_target: Option<&VehicleState> = None;
    let mut best_score = f64::INFINITY;
    let mut has_los = false;
    let mut actual_dist = f64::INFINITY;

    for &enemy in enemies {
        if !enemy.alive || enemy.team == bot.team {
            continue;
        }
        let d = (enemy.position.x - bot.position.x).hypot(enemy.position.z - bot.position.z);
        let enemy_eye = Vec3::new(enemy.position.x, enemy.position.y + EYE_HEIGHT_M, enemy.position.z);
        let visible = line_of_sight_clear(bot_eye, enemy_eye, &boxes);
        let score = if visible { d * 0.55 } else { d };
        if score < best_score {
            best_score = score;
            best_target = Some(enemy);
            has_los = visible;
            actual_dist = d;
        }
    }

    let goal = if !captures.is_empty() {
        let mut best_cap = &captures[0];
        let mut best_cap_score = f64::INFINITY;
        for cp in captures {
            let owned = cp.owner == Some(bot.team);
            let d = (cp.position.x - bot.position.x).hypot(cp.position.z - bot.position.z);
            let s = if owned { d + 140.0 } else { d };
            if s < best_cap_score {
                best_cap_score = s;
                best_cap = cp;
            }
        }
        best_cap.position
    } else if let Some(target) = best_target {
        target.position
    } else {
        Vec3::ZERO
    };

    let mut throttle = 0.85_f64;
    let mut steer = 0.0_f64;

    if has_los && actual_dist < 95.0 {
        throttle = if actual_dist < 45.0 { -0.35 } else { 0.15 };
        if let Some(target) = best_target {
            if bot.class != "spg" {
                let target_yaw = (target.position.z - bot.position.z).atan2(target.position.x - bot.position.x);
                let angle_diff = normalize_angle((target_yaw + 0.6) - bot.yaw);
                steer = (angle_diff * 1.5).clamp(-1.0, 1.0);
            }
        }
    } else if bot.class == "spg" && actual_dist < 220.0 {
        // Kundağı motorlu topçu yakın temastan kaçınır
        throttle = -0.5;
    } else {
        let role = BotRole::for_vehicle_class(&bot.class);
        let role_goal = role_goal_offset(role, goal, bot.position);
        let waypoint = grid_astar_next_waypoint(bot.position, role_goal, &boxes, 16.0, 480.0);
        let to_goal_yaw = (waypoint.z - bot.position.z).atan2(waypoint.x - bot.position.x);
        let mut diff = normalize_angle(to_goal_yaw - bot.yaw);

        for obs in obstacles {
            let ox = obs.position.x - bot.position.x;
            let oz = obs.position.z - bot.position.z;
            let od = ox.hypot(oz);
            let safe_r = obs.size.x.max(obs.size.z) * 0.65 + 7.0;
            if od < safe_r {
                let away_yaw = (-oz).atan2(-ox);
                diff = normalize_angle(away_yaw - bot.yaw);
                break;
            }
        }

        steer = (diff * 1.8).clamp(-1.0, 1.0);
        if diff.abs() > 1.2 {
            throttle = 0.35;
        }
    }

    let mut aim_yaw = if bot.team == Team::Allies { 0.0 } else { PI };
    let mut aim_pitch = 0.01_f64;
    let mut fire = false;

    if let Some(target) = best_target {
        let v0 = muzzle_velocity.max(100.0);
        let flight_time = actual_dist / v0;
        let tvx = target.yaw.cos() * target.speed;
        let tvz = target.yaw.sin() * target.speed;
        let lead_x = target.position.x + tvx * flight_time;
        let lead_z = target.position.z + tvz * flight_time;
        let dx = lead_x - bot.position.x;
        let dz = lead_z - bot.position.z;
        let lead_dist = dx.hypot(dz);

        aim_yaw = dz.atan2(dx) + difficulty.aim_offset_rad();
        aim_pitch = ((0.5 * GRAVITY * lead_dist) / (v0 * v0)).min(0.35);

        let yaw_err = normalize_angle(aim_yaw - bot.turret_yaw).abs();
        let max_fire_range = if bot.class == "spg" { 520.0 } else { 320.0 };
        let can_indirect = bot.class == "spg" && actual_dist < max_fire_range;
        if (has_los || can_indirect)
            && yaw_err < difficulty.aim_tolerance_rad()
            && actual_dist < max_fire_range
            && bot.reload_timer <= 0.0
        {
            fire = true;
        }
    }

    let engine_broken = bot
        .modules
        .get("engine")
        .is_some_and(|m| m.state == DamageState::Destroyed);
    let turret_broken = bot
        .modules
        .get("turret-front")
        .is_some_and(|m| m.state == DamageState::Destroyed);
    let repair = !has_los && (engine_broken || turret_broken);
    let recover = bot.recovery == Recovery::CriticalDisabled;
    let extinguish = bot.fire_ticks > 0 && bot.extinguisher_charges > 0;
    let smoke = bot.smoke_charges > 0
        && bot.smoke_cooldown <= 0.0
        && (bot.lwr_warning || bot.fire_ticks > 0 || (engine_broken && has_los));
    let coax_fire = best_target.is_some() && has_los && actual_dist < 120.0 && bot.reload_timer > 0.5;
    let launch_drone = !has_los
        && best_target.is_some()
        && bot.drone_charges > 0
        && bot.drone_cooldown <= 0.0
        && (bot.class == "light"
            || bot
                .capabilities
                .iter()
                .any(|c| c == "RECON_DRONE" || c == "OPTICS_THERMAL" || c == "FLIR_THERMAL"));

    Control {
        throttle: (throttle * difficulty.speed_scale()).clamp(-1.0, 1.0),
        steer,
        aim_yaw: Some(aim_yaw),
        aim_pitch: Some(aim_pitch),
        fire,
        ammo_index: None,
        repair,
        recover,
        smoke,
        extinguish,
        coax_fire,
        launch_drone,
        input_seq: None,
    }
}
