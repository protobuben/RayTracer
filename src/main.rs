use crate::{
    blackhole::BlackHole,
    camera::{Camera, CameraConfig},
    color::blackbody_to_xyz,
    disk::Disk,
    march::MarchSettings,
    render::{Scene, render},
    vec3::Vec3,
};

mod blackhole;
mod camera;
mod color;
mod disk;
mod geodesic;
mod hittable;
mod march;
mod ray;
mod relativity;
mod render;
mod schwarzschild;
mod sky;
mod vec3;

// config
const OUTPUT: &str = "renders/black_hole.png";
const RESOLUTION: (u32, u32) = (1920, 1080);
const SAMPLES: u32 = 4;

fn main() {
    let bh = BlackHole::default();
    let disk = Disk::new(
        bh,
        Vec3::new(-0.1, 1.0, 0.0),
        3.0 * bh.rs,
        18.0 * bh.rs,
        7000.0,
        0.5,
    );
    let cam_origin = Vec3::new(0.0, 5.0, 16.0) / 2.3;
    let camera = Camera::new(CameraConfig {
        origin: cam_origin,
        look_at: bh.center,
        res_x: RESOLUTION.0,
        res_y: RESOLUTION.1,
        ..Default::default()
    });
    let settings = MarchSettings::default();

    let scene = Scene {
        bh,
        disk,
        camera,
        settings,
        exposure: 1.0 / blackbody_to_xyz(4500.0).y,
        samples: SAMPLES,
    };

    let img = render(&scene);
    img.save(OUTPUT).expect("cannot save image");
}
