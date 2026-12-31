use std::f64::consts::TAU;

use crate::blackhole::BlackHole;
use crate::hittable::{HitRecord, Hittable};
use crate::sky::hash;
use crate::vec3::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct Disk {
    bh: BlackHole,
    pub normal: Vec3,
    r_in: f64,
    r_out: f64,
    temperature: f64,
    opacity: f64,
    pub time: f64,
}

fn noise(x: f64, y: f64, cells_around: u32) -> f64 {
    let (wx, dx) = (x as i64, x.fract());
    let wy = y.floor() as i64;
    let dy = y - wy as f64;

    let curve_t = |t: f64| t.powi(2) * (3.0 - 2.0 * t);
    let lerp = |a: f64, b: f64, t| a + (b - a) * curve_t(t);

    let fraction = |hashed| hashed as f64 / u32::MAX as f64;
    let n = cells_around as i64;
    let corner = |row: i64, col: i64| fraction(hash((row * n + col.rem_euclid(n)) as u32));

    let [f11, f12, f21, f22] =
        [(wx, wy), (wx + 1, wy), (wx, wy + 1), (wx + 1, wy + 1)].map(|(e, f)| corner(e, f));

    let lerp_bottom = lerp(f11, f21, dy);
    let lerp_top = lerp(f12, f22, dy);
    lerp(lerp_bottom, lerp_top, dx)
}

impl Disk {
    pub fn new(
        bh: BlackHole,
        normal: Vec3,
        r_in: f64,
        r_out: f64,
        temperature: f64,
        opacity: f64,
        time: f64,
    ) -> Self {
        Disk {
            bh,
            normal: normal.unit(),
            r_in,
            r_out,
            temperature,
            opacity,
            time,
        }
    }

    fn opacity_at(&self, p: Vec3) -> f64 {
        let disk_u = if self.normal.z.abs() > 0.999 {
            self.normal.cross(&Vec3::new(0.0, 1.0, 0.0))
        } else {
            self.normal.cross(&Vec3::new(0.0, 0.0, 1.0))
        };
        let disk_v = self.normal.cross(&disk_u);
        let d = p - self.bh.center;
        let phi = f64::atan2(disk_v.dot(&d), disk_u.dot(&d));
        let turned = (self.bh.rs / (2.0 * d.length().powi(3))).sqrt() * self.time;
        let start = phi - turned;

        let mut sum = 0.0;
        let mut share = 0.5;
        let mut cells_around = 8;
        let mut cells_r = 2.0;

        for _ in 0..7 {
            sum += share
                * noise(
                    d.length() * cells_r,
                    start / TAU * cells_around as f64,
                    cells_around,
                );
            share /= 2.0;
            cells_around *= 2;
            cells_r *= 2.0;
        }

        ((sum - 0.2) / 0.4).clamp(0.0, 1.0).powf(2.5) * self.opacity
    }

    pub fn at(&self, point: Vec3) -> Option<HitRecord> {
        let r = (point - self.bh.center).length();
        if r < self.r_in || r > self.r_out {
            return None;
        };

        Some(HitRecord {
            p: point,
            velocity: self.bh.orbit_speed(r) * self.normal.cross(&(point - self.bh.center)).unit(),
            temperature: self.temperature * (self.r_in / r).powf(0.75),
            opacity: self.opacity_at(point),
        })
    }
}

impl Hittable for Disk {
    fn hit(&self, ray: crate::ray::Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let cos_tilt = self.normal.dot(&ray.direction);
        if cos_tilt.abs() < 1e-9 {
            return None;
        };
        let t = self.normal.dot(&(self.bh.center - ray.origin)) / cos_tilt;
        if t < t_min || t > t_max {
            return None;
        };

        let point = ray.at(t);
        self.at(point)
    }
}
