use rayon::prelude::*;

use image::{Rgb, RgbImage};

use crate::{
    blackhole::BlackHole,
    camera::Camera,
    color::{blackbody_to_xyz, classical_to_xyz, xyz_to_srgb},
    disk::Disk,
    march::{End, MarchSettings, Path, march},
    ray::Ray,
    relativity::{doppler_factor, doppler_from_source, grav_g},
    sky::star,
    table::PathTable,
    vec3::Vec3,
};

pub struct Scene {
    pub bh: BlackHole,
    pub disk: Disk,
    pub camera: Camera,
    pub settings: MarchSettings,
    pub table: PathTable,
    pub exposure: f64,
    pub samples: u32,
}

fn ray_light(ray: Ray, scene: &Scene) -> Vec3 {
    // let path = march(ray, &scene.disk, scene.bh, &scene.settings);
    let path = scene.table.trace(ray, &scene.disk, scene.bh);

    let mut light = Vec3::default();
    let mut left = 1.0;

    for hit in path.hits {
        let (record, dir) = (hit.record, hit.dir);

        let gravshift = grav_g(
            scene.bh.rs,
            (ray.origin - scene.bh.center).length(),
            (record.p - scene.bh.center).length(),
        );
        let doppler = doppler_factor(
            ray.direction,
            scene.camera.cfg.velocity_dir,
            scene.camera.cfg.beta,
        );
        let gas = doppler_from_source(dir, record.velocity);

        let d = gravshift * doppler * gas;

        light += blackbody_to_xyz(record.temperature * d) * record.opacity * left;
        left *= 1.0 - record.opacity;
    }

    match path.end {
        End::Horizon => {}
        End::Escaped { dir } => match star(dir) {
            None => {}
            Some(s) => {
                let gravshift = grav_g(
                    scene.bh.rs,
                    (ray.origin - scene.bh.center).length(),
                    f64::INFINITY,
                );
                let doppler_factor = doppler_factor(
                    ray.direction,
                    scene.camera.cfg.velocity_dir,
                    scene.camera.cfg.beta,
                );

                let d = gravshift * doppler_factor;
                let star_light =
                    blackbody_to_xyz(s.temperature * d) / blackbody_to_xyz(s.temperature).y;
                light += star_light * s.brightness / scene.exposure * left
            }
        },
    }

    light
}

pub fn render(scene: &Scene) -> RgbImage {
    let mut img = RgbImage::new(scene.camera.cfg.res_x, scene.camera.cfg.res_y);
    let to_byte = |v: f64| (v * 255.0) as u8;

    img.par_enumerate_pixels_mut().for_each(|(x, y, pixel)| {
        let mut sum = Vec3::default();
        for _ in 0..scene.samples {
            let dx = rand::random_range(-0.5..0.5);
            let dy = rand::random_range(-0.5..0.5);
            sum += ray_light(scene.camera.project(x as f64, y as f64, dx, dy), scene);
        }
        let c = xyz_to_srgb(sum / scene.samples as f64 * scene.exposure);
        *pixel = Rgb([c.x, c.y, c.z].map(to_byte))
    });
    img
}
