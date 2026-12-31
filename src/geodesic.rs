use std::ops::{Add, Mul};
use crate::blackhole::BlackHole;
use crate::vec3::Vec3;
use crate::schwarzschild::derivative;

#[derive(Debug, Clone, Copy)]
pub struct GeoFrame {
    u: Vec3,
    w: Vec3,
}

#[derive(Debug, Clone, Copy)]
pub struct GeodesicState {
    pub t: f64,
    pub r: f64,
    pub phi: f64,
    pub dt: f64,
    pub dr: f64,
    pub dphi: f64,
}

impl Mul<f64> for GeodesicState {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        GeodesicState {
            t: self.t * rhs,
            r: self.r * rhs,
            phi: self.phi * rhs,
            dt: self.dt * rhs,
            dr: self.dr * rhs,
            dphi: self.dphi * rhs            
        }
    }
}
impl Add for GeodesicState {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        GeodesicState {
            t: self.t + rhs.t,
            r: self.r + rhs.r,
            phi: self.phi + rhs.phi,
            dt: self.dt + rhs.dt,
            dr: self.dr + rhs.dr,
            dphi: self.dphi + rhs.dphi            
        }
    }
}

pub fn rk4_step(s: GeodesicState, h: f64, bh: BlackHole) -> GeodesicState {
    let k1 = derivative(s, bh);
    let k2 = derivative(s + k1 * (h / 2.0), bh);
    let k3 = derivative(s + k2 * (h / 2.0), bh);
    let k4 = derivative(s + k3 * h, bh);
    
    s + (k1 + k2*2.0 + k3*2.0 + k4) * (h/6.0)
}

pub fn start_ray(origin: Vec3, dir: Vec3, bh: BlackHole) -> (GeodesicState, GeoFrame) {
    let distance = origin - bh.center;
    let r = distance.length();
    let sqrtf = (1.0 - bh.rs / r).sqrt();
    let u = distance.unit();
    let colinear = dir.dot(&u);
    let orthogonal = dir - colinear * u;
    let sideways = orthogonal.length();
    let w = if sideways > 1e-12 {
        orthogonal.unit()
    } else if u.x.abs() < 0.9 {
        Vec3::new(0.0, u.z, -u.y).unit()
    } else {
        Vec3::new(-u.z, 0.0, u.x).unit()
    };
    let dphi = sideways / r;
    let dt = 1.0 / sqrtf;
    let dr = sqrtf * colinear;

    (
        GeodesicState {
            t: 0.0,
            r,
            phi: 0.0,
            dt,
            dr,
            dphi,
        },
        GeoFrame { u, w },
    )
}

pub fn to_cartesian(state: GeodesicState, frame: GeoFrame, center: Vec3) -> Vec3 {
    center + state.r * (state.phi.cos() * frame.u + state.phi.sin() * frame.w)
}