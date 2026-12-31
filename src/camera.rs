use crate::ray::Ray;
use crate::relativity;
use crate::vec3::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct CameraConfig {
    pub origin: Vec3,
    pub look_at: Vec3,
    pub res_x: u32,
    pub res_y: u32,
    pub focus_length: f64,
    pub velocity_dir: Vec3,
    pub beta: f64,
}

impl Default for CameraConfig {
    fn default() -> Self {
        CameraConfig {
            origin: Vec3::new(0.0, 0.0, 0.0),
            look_at: Vec3::new(0.0, 0.0, -1.0),
            res_x: 800,
            res_y: 600,
            focus_length: 1.0,
            velocity_dir: Vec3::new(0.0, 0.0, -1.0),
            beta: 0.0,
        }
    }
}

pub struct Camera {
    pub cfg: CameraConfig,
    fwd: Vec3,
    right: Vec3,
    up: Vec3,
}

impl Camera {
    pub fn new(mut cfg: CameraConfig) -> Self {
        let fwd = (cfg.look_at - cfg.origin).unit();
        let reference = if fwd.y.abs() > 0.999 {
            Vec3::new(0.0, 0.0, 1.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let right = Vec3::cross(&fwd, &reference).unit();
        let up = Vec3::cross(&right, &fwd);
        cfg.velocity_dir = cfg.velocity_dir.unit();

        Camera {
            cfg,
            fwd,
            right,
            up,
        }
    }

    pub fn project(&self, x: f64, y: f64, dx: f64, dy: f64) -> Ray {
        let cfg = self.cfg;
        let aspect = cfg.res_x as f64 / cfg.res_y as f64;
        let px = (2.0 * (x + 0.5 + dx) / cfg.res_x as f64 - 1.0) * aspect;
        let py = 1.0 - 2.0 * (y + 0.5 + dy) / cfg.res_y as f64;
        let d = (cfg.focus_length * self.fwd + px * self.right + py * self.up).unit();
        Ray::new(
            cfg.origin,
            relativity::aberrate(d, cfg.velocity_dir, cfg.beta),
        )
    }
}
