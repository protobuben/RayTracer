use crate::vec3::Vec3;

pub struct Star {
    pub temperature: f64,
    pub brightness: f64,
}

pub fn star(dir: Vec3) -> Option<Star> {
    let (size_x, size_u) = (140, 140);
    let threshold = 0.7;
    let size = 0.07;

    let d = [dir.x, dir.y, dir.z];
    let a = d.map(f64::abs);
    let axis = if a[0] >= a[1] && a[0] >= a[2] {
        0
    } else if a[1] >= a[2] {
        1
    } else {
        2
    };

    let big = a[axis];
    let face = axis * 2 + (d[axis] < 0.0) as usize;

    let u = d[(axis + 1) % 3] / big;
    let v = d[(axis + 2) % 3] / big;

    let gu = (u + 1.0) / 2.0 * size_x as f64;
    let gv = (v + 1.0) / 2.0 * size_u as f64;

    let cell_idx_u = gu as u32;
    let cell_idx_v = gv as u32;

    let cell_idx = (face as u32 * size_x + cell_idx_u) * size_u + cell_idx_v;
    let h = hash(cell_idx);
    let fraction = |hashed| hashed as f64 / u32::MAX as f64;

    if fraction(h) > threshold {
        return None;
    };

    let star_u = 0.2 + 0.6 * fraction(hash(h));
    let star_v = 0.2 + 0.6 * fraction(hash(h ^ 1));

    let dist2 = (gu.fract() - star_u).powi(2) + (gv.fract() - star_v).powi(2);
    let glow = (-dist2 / (size * size)).exp();

    let temperature = 3000.0 + 9000.0 * fraction(hash(h ^ 2)).powi(2);
    let brightness = 6.0 * fraction(hash(h ^ 3)).powi(4) * glow;

    Some(Star {
        temperature,
        brightness,
    })
}

pub fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
