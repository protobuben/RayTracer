use crate::vec3::Vec3;

pub fn aberrate(d: Vec3, n: Vec3, beta: f64) -> Vec3 {
    let a = n.dot(&d);
    let inv_gamma = (1.0 - beta * beta).sqrt();
    (n * (a - beta) + inv_gamma * (d - n * a)) / (1.0 - a * beta)
}

pub fn doppler_factor(d: Vec3, n: Vec3, beta: f64) -> f64 {
    let a = d.unit().dot(&n);
    let gamma = 1f64 / (1f64 - beta * beta).sqrt();
    gamma * (1f64 + a * beta)
}

pub fn beaming_factor(doppler: f64) -> f64 {
    doppler.powi(4)
}

// Schwarzchild
pub fn grav_g(rs: f64, r_out: f64, r_in: f64) -> f64 {
    ((1f64 - rs / r_in) / (1f64 - rs / r_out)).sqrt()
}

pub fn doppler_from_source(d: Vec3, beta_src: Vec3) -> f64 {
    let beta = beta_src.length();
    let gamma = 1f64 / (1f64 - beta * beta).sqrt();
    1f64 / (gamma * (1f64 + beta_src.dot(&d)))
}