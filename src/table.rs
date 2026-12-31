use std::f64::consts::PI;

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::{
    blackhole::BlackHole,
    disk::Disk,
    geodesic::{GeodesicState, rk4_step, start_ray, to_cartesian},
    march::{End, Hit, MarchSettings, Path},
    ray::Ray,
    vec3::Vec3,
};

pub struct SavedPath {
    states: Vec<GeodesicState>,
    escaped: bool,
}

pub struct PathTable {
    paths: Vec<SavedPath>,
}

const PATHS_PER_PIXEL: f64 = 12.0;
const BYTES_PER_PATH: usize = 16 * 1024;
pub fn paths_for(res_y: u32, max_mb: usize) -> usize {
    let needed = (PATHS_PER_PIXEL * res_y as f64 * PI / 2.0).ceil() as usize;
    let allowed = max_mb * 1024 * 1024 / BYTES_PER_PATH;
    if allowed < needed {
        println!("table is capped by memory: {allowed} paths instead of {needed}");
    }
    needed.min(allowed)
}

impl PathTable {
    pub fn new(r0: f64, bh: BlackHole, settings: &MarchSettings, n: usize) -> Self {
        let paths = (0..n)
            .into_par_iter()
            .map(|i| {
                let alpha = PI * i as f64 / (n - 1) as f64;
                let origin = bh.center + Vec3::new(r0, 0.0, 0.0);
                let dir = Vec3::new(alpha.cos(), alpha.sin(), 0.0);
                let (mut state, _) = start_ray(origin, dir, bh);
                let mut states = vec![state];
                let mut escaped = false;

                for _ in 0..settings.max_steps {
                    let step = settings.h * (state.r / (4.0 * bh.rs)).max(1.0);
                    state = rk4_step(state, step, bh);
                    states.push(state);

                    if state.r < 1.05 * bh.rs {
                        break;
                    }
                    if state.r > settings.escape_r {
                        escaped = true;
                        break;
                    }
                }

                SavedPath { states, escaped }
            })
            .collect();
        PathTable { paths }
    }

    pub fn trace(&self, ray: Ray, disk: &Disk, bh: BlackHole) -> Path {
        let (_, frame) = start_ray(ray.origin, ray.direction, bh);

        let alpha = frame.u.dot(&ray.direction).clamp(-1.0, 1.0).acos();
        let n = self.paths.len();
        let i = ((n - 1) as f64 * alpha / PI).round() as usize;
        let path = &self.paths[i];

        let mut phi =
            f64::atan2(-frame.u.dot(&disk.normal), frame.w.dot(&disk.normal)).rem_euclid(PI);

        let states = &path.states;
        let last = states[states.len() - 1];
        let mut hits = Vec::new();

        while phi < last.phi {
            let k = states.partition_point(|s| s.phi <= phi);
            let (p, q) = (states[k - 1], states[k]);

            let t = (phi - p.phi) / (q.phi - p.phi);
            let r = p.r + (q.r - p.r) * t;

            let point = to_cartesian(GeodesicState { r, phi, ..p }, frame, bh.center);
            let a = to_cartesian(p, frame, bh.center);
            let b = to_cartesian(q, frame, bh.center);
            let dir = (b - a).unit();

            if let Some(record) = disk.at(point) {
                hits.push(Hit { record, dir });
            }

            phi += PI;
        }

        let end = if path.escaped {
            let a = to_cartesian(states[states.len() - 2], frame, bh.center);
            let b = to_cartesian(last, frame, bh.center);
            End::Escaped {
                dir: (b - a).unit(),
            }
        } else {
            End::Horizon
        };

        Path { hits, end }
    }
}
