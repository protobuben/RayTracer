use crate::{blackhole::BlackHole, disk::Disk, geodesic::{rk4_step, start_ray, to_cartesian}, hittable::{HitRecord, Hittable}, ray::Ray, vec3::Vec3};

pub struct MarchSettings {
    pub h: f64,
    pub escape_r: f64,
    pub max_steps: u32,
}


pub struct Hit {
    pub record: HitRecord,
    pub dir: Vec3
}

pub enum End {
    Escaped { dir: Vec3 },
    Horizon,
}

pub struct Path {
    pub hits: Vec<Hit>,
    pub end: End
}

impl Default for MarchSettings { 
    fn default() -> Self {
        MarchSettings { h: 0.05, escape_r: 45.0, max_steps: 4000 }
    }
}

pub fn march(ray: Ray, disk: &Disk, bh: BlackHole, settings: &MarchSettings) -> Path {
    let (mut state, frame) = start_ray(ray.origin, ray.direction, bh);
    let mut a = to_cartesian(state, frame, bh.center);
    let mut hits = Vec::new();

    for _ in 0..settings.max_steps {
        let step = settings.h * (state.r / (4.0 * bh.rs)).max(1.0);
        state = rk4_step(state, step, bh);
        let b = to_cartesian(state, frame, bh.center);

        if let Some(record) = disk.hit(Ray::new(a, b-a), 0.0, 1.0) {
            hits.push(Hit { record, dir: (b-a).unit() });
        }
        if state.r < 1.05 * bh.rs {
            return Path {
                hits,
                end: End::Horizon
            };
        }
        if state.r > settings.escape_r {
            return Path {
                hits,
                end: End::Escaped { dir: (b-a).unit() }
            };
        }

        a = b;
    }

    Path {
        hits,
        end: End::Horizon
    }
}