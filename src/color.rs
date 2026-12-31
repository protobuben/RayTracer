use std::sync::LazyLock;
use crate::vec3::Vec3;

static COLORS: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    (0..=20_000).map(|i| blackbody_exact(i as f64 * 5.0)).collect()
});

pub fn tonemap(mut c: Vec3) -> Vec3 {
    let min = c.x.min(c.y).min(c.z);
    if min < 0.0 {
        c = c - Vec3::new(min, min, min);
    }

    let lum = 0.2126 * c.x + 0.7152 * c.y + 0.0722 * c.z;
    c = c / (1.0 + lum);

    let max = c.x.max(c.y).max(c.z);
    if max > 1.0 {
        c = c / max;
    }

    c
}

fn apply_gamma(v: f64) -> f64 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn x_hat(lambda: f64) -> f64 {
    let tosquare1 = (lambda - 595.8) / 33.33;
    let tosquare2 = (lambda - 446.8) / 19.44;
    1.065 * (-0.5 * tosquare1.powi(2)).exp() + 0.366 * (-0.5 * tosquare2.powi(2)).exp()
}
fn y_hat(lambda: f64) -> f64 {
    let tosquare = (lambda / 556.3).ln() / 0.075;
    1.014 * (-0.5 * tosquare.powi(2)).exp()
}
fn z_hat(lambda: f64) -> f64 {
    let tosquare = (lambda / 449.8).ln() / 0.051;
    1.839 * (-0.5 * tosquare.powi(2)).exp()
}

fn wavelength_to_xyz(lambda: f64) -> Vec3 {
    Vec3 {
        x: x_hat(lambda),
        y: y_hat(lambda),
        z: z_hat(lambda),
    }
}

pub fn xyz_to_srgb(xyz: Vec3) -> Vec3 {
    let srgb_prime = Vec3::new(
        Vec3::new(3.2404542, -1.5371385, -0.4985314).dot(&xyz),
        Vec3::new(-0.9692660, 1.8760108, 0.0415560).dot(&xyz),
        Vec3::new(0.0556434, -0.2040259, 1.0572252).dot(&xyz),
    );
    tonemap(srgb_prime).map(apply_gamma)
}

fn blackbody_exact(temperature: f64) -> Vec3 {
    let mut sum = Vec3::default();
    for lambda in (380..780).step_by(5) {
        let x = 1.4388e7 / (lambda as f64 * temperature);
        let light = 1.0 / ((x.exp() - 1.0) * (lambda as f64 / 500.0).powi(5));
        sum += light*wavelength_to_xyz(lambda as f64);
    }
    sum
}

pub fn blackbody_to_xyz(temperature: f64) -> Vec3 {
    let idx = temperature / 5.0;
    if idx < 1.0 || idx as usize + 1 >= COLORS.len() { return blackbody_exact(temperature); }
    Vec3::lerp(COLORS[idx as usize], COLORS[idx as usize + 1], idx.fract())
}

pub fn classical_to_xyz(temperature: f64) -> Vec3 {
    let mut sum = Vec3::default();
    for lambda in (380..780).step_by(5) {
        let x = 1.4388e7 / (lambda as f64 * temperature);
        let light = 1.0 / (x * (lambda as f64 / 500.0).powi(5));
        sum += light*wavelength_to_xyz(lambda as f64);
    }
    sum
}