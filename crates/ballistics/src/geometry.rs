//! 3B geometri: vektör, eksen hizalı ve yönlü kutu (AABB/OBB) ışın kesişimi,
//! XZ düzleminde daire kesişimi, LoS ve PVS görüş konisi (Anayasa §5.2).
//! Sonlu olmayan girdilerde kapalı (görünmez / isabet yok) sonuç döndürür.
use std::ops::{Add, Mul, Neg, Sub};

use crate::constants::VIEW_CONE_COS;

/// Koordinat sistemi: x ve z yatay düzlemdir, y yukarı eksenidir.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Vec3 { x, y, z }
    }

    pub fn dot(self, other: Vec3) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    /// Birim vektör. Uzunluk sıfıra yakın veya sonlu değilse `fallback` döner.
    pub fn normalized_or(self, fallback: Vec3) -> Vec3 {
        let len = self.length();
        if len.is_finite() && len > 1e-12 {
            self * (1.0 / len)
        } else {
            fallback
        }
    }

    /// XZ düzleminde iki nokta arası mesafe (y yok sayılır).
    pub fn horizontal_distance(self, other: Vec3) -> f64 {
        (self.x - other.x).hypot(self.z - other.z)
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f64) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

/// Eksen hizalı kutu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// Harita engeli: `base` taban merkezi (y = taban yüksekliği), `size` tam boyut.
    pub fn from_base_center(base: Vec3, size: Vec3) -> Aabb {
        Aabb {
            min: Vec3::new(base.x - size.x * 0.5, base.y, base.z - size.z * 0.5),
            max: Vec3::new(base.x + size.x * 0.5, base.y + size.y, base.z + size.z * 0.5),
        }
    }
}

/// Işın–kutu kesişimi sonucu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentHit {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
}

/// Segment (p0→p1, t∈[0,1]) ile AABB kesişimi (slab yöntemi).
pub fn segment_aabb(p0: Vec3, p1: Vec3, bounds: Aabb) -> Option<SegmentHit> {
    let d = p1 - p0;
    let mut t_min = 0.0_f64;
    let mut t_max = 1.0_f64;
    let mut normal = Vec3::new(0.0, 1.0, 0.0);
    let axes = [
        (p0.x, d.x, bounds.min.x, bounds.max.x, 0_usize),
        (p0.y, d.y, bounds.min.y, bounds.max.y, 1_usize),
        (p0.z, d.z, bounds.min.z, bounds.max.z, 2_usize),
    ];
    for (origin, dir, lo, hi, axis) in axes {
        if dir.abs() < 1e-8 {
            if origin < lo || origin > hi {
                return None;
            }
            continue;
        }
        let inv = 1.0 / dir;
        let mut t1 = (lo - origin) * inv;
        let mut t2 = (hi - origin) * inv;
        let mut sign = -1.0_f64;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            sign = 1.0;
        }
        if t1 > t_min {
            t_min = t1;
            normal = match axis {
                0 => Vec3::new(sign, 0.0, 0.0),
                1 => Vec3::new(0.0, sign, 0.0),
                _ => Vec3::new(0.0, 0.0, sign),
            };
        }
        if t2 < t_max {
            t_max = t2;
        }
        if t_min > t_max {
            return None;
        }
    }
    Some(SegmentHit { t: t_min, point: p0 + d * t_min, normal })
}

/// Araç plakası yüzü (zırh eşlemesi için).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Front,
    Rear,
    Left,
    Right,
    Top,
    Bottom,
}

/// Yönlü kutu (OBB) kesişim sonucu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObbHit {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
    pub face: Face,
}

/// Yaw ekseninde döndürülmüş kutu ile segment kesişimi. `center` kutunun merkezidir.
pub fn segment_obb(p0: Vec3, p1: Vec3, center: Vec3, yaw: f64, half: Vec3) -> Option<ObbHit> {
    let (sin_y, cos_y) = (-yaw).sin_cos();
    let to_local = |p: Vec3| {
        let r = p - center;
        Vec3::new(r.x * cos_y - r.z * sin_y, r.y, r.x * sin_y + r.z * cos_y)
    };
    let local = segment_aabb(to_local(p0), to_local(p1), Aabb { min: -half, max: half })?;
    let n = local.normal;
    let face = if n.x > 0.5 {
        Face::Front
    } else if n.x < -0.5 {
        Face::Rear
    } else if n.z.abs() > 0.5 {
        if n.z > 0.0 { Face::Right } else { Face::Left }
    } else if n.y > 0.5 {
        Face::Top
    } else {
        Face::Bottom
    };
    let (sin_w, cos_w) = yaw.sin_cos();
    let normal = Vec3::new(n.x * cos_w - n.z * sin_w, n.y, n.x * sin_w + n.z * cos_w);
    let lp = local.point;
    let point = Vec3::new(
        center.x + lp.x * cos_w - lp.z * sin_w,
        center.y + lp.y,
        center.z + lp.x * sin_w + lp.z * cos_w,
    );
    Some(ObbHit { t: local.t, point, normal, face })
}

/// XZ düzleminde segment ile daire kesişimi (duman perdesi gibi silindirik alanlar).
pub fn segment_hits_circle_xz(p0: Vec3, p1: Vec3, center: Vec3, radius: f64) -> bool {
    let (dx, dz) = (p1.x - p0.x, p1.z - p0.z);
    let len_sq = dx * dx + dz * dz;
    let dist = if len_sq < 1e-6 {
        (p0.x - center.x).hypot(p0.z - center.z)
    } else {
        let t = (((center.x - p0.x) * dx + (center.z - p0.z) * dz) / len_sq).clamp(0.0, 1.0);
        (p0.x + t * dx - center.x).hypot(p0.z + t * dz - center.z)
    };
    dist <= radius
}

/// PVS görüş konisi (±69.5°). Sıfır ileri vektörü kapalı sonuç verir (AUDIT Y5).
pub fn is_inside_view_cone(observer: Vec3, forward: Vec3, target: Vec3, max_distance: f64) -> bool {
    let d = target - observer;
    let dist = d.length();
    if !dist.is_finite() || dist > max_distance {
        return false;
    }
    if dist < 1e-6 {
        return true;
    }
    let f_len = forward.length();
    if !f_len.is_finite() || f_len < 1e-6 {
        return false;
    }
    d.dot(forward) / (dist * f_len) >= VIEW_CONE_COS
}

/// İki nokta arasında engel kutularına çarpmayan doğru var mı?
pub fn line_of_sight_clear(from: Vec3, to: Vec3, boxes: &[Aabb]) -> bool {
    !boxes.iter().any(|b| segment_aabb(from, to, *b).is_some())
}
