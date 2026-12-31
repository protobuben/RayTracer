use crate::{
    blackhole::BlackHole,
    camera::{Camera, CameraConfig},
    color::blackbody_to_xyz,
    disk::Disk,
    march::MarchSettings,
    render::{Scene, render},
    table::{PathTable, paths_for},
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
mod table;
mod vec3;

// config
const OUTPUT: &str = "renders/black_hole.png";
const RESOLUTION: (u32, u32) = (1920 * 8, 1080 * 8);
const SAMPLES: u32 = 64;
const TIME: f64 = 60.0;

const MAX_CACHE_MB: usize = 2000;

const DO_MULTIPLE_FRAMES: bool = false;
const FRAMES: u32 = 240;
const TIME_STEP: f64 = 0.4;

fn main() {
    let bh = BlackHole::default();
    let disk = Disk::new(
        bh,
        Vec3::new(-0.1, 1.0, 0.0),
        3.0 * bh.rs,
        18.0 * bh.rs,
        7000.0,
        1.0,
        TIME,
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

    let table = PathTable::new(
        (cam_origin - bh.center).length(),
        bh,
        &settings,
        paths_for(RESOLUTION.1, MAX_CACHE_MB),
    );
    let mut scene = Scene {
        bh,
        disk,
        camera,
        settings,
        table,
        exposure: 1.0 / blackbody_to_xyz(4500.0).y,
        samples: SAMPLES,
    };

    if DO_MULTIPLE_FRAMES {
        std::fs::create_dir_all("renders/frames").expect("cannot create folder");
        for frame in 0..FRAMES {
            scene.disk.time = TIME + frame as f64 * TIME_STEP;
            let img = render(&scene);
            img.save(format!("renders/frames/{frame:04}.png"))
                .expect("cannot save image");
        }
    } else {
        let img = render(&scene);
        img.save(OUTPUT).expect("cannot save image");
    }
}
