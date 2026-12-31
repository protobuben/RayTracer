use crate::blackhole::BlackHole;
use crate::hittable::{HitRecord, Hittable};
use crate::vec3::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct Disk {
    bh: BlackHole,
    normal: Vec3,
    r_in: f64,
    r_out: f64,
    temperature: f64,
    opacity: f64
}

impl Disk {
    pub fn new(bh: BlackHole, normal: Vec3, r_in: f64, r_out: f64, temperature: f64, opacity: f64) -> Self {
        Disk {
            bh,
            normal: normal.unit(),
            r_in,
            r_out,
            temperature,
            opacity
        }
    }
}

impl Hittable for Disk {
    fn hit(&self, ray: crate::ray::Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let cos_tilt = self.normal.dot(&ray.direction);
        if cos_tilt.abs() < 1e-9 { return None };
        let t = self.normal.dot(&(self.bh.center - ray.origin)) / cos_tilt;
        if t < t_min || t > t_max { return None };

        let point = ray.at(t);
        let r = (point - self.bh.center).length();
        if r < self.r_in || r > self.r_out { return None };

        Some(HitRecord { 
            p: point, 
            velocity: self.bh.orbit_speed(r) * self.normal.cross(&(point-self.bh.center)).unit(), 
            temperature: self.temperature * (self.r_in / r).powf(0.75),
            opacity: self.opacity,
            t
        })
    }
}