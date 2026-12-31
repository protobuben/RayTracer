use crate::vec3::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct BlackHole {
    pub center: Vec3,
    pub rs: f64,
}

impl BlackHole {
    pub fn orbit_speed(&self, r: f64) -> f64 {
        let f = 1f64 - self.rs / r;
        (self.rs / (2f64 * r * f)).sqrt()
    }
}

impl Default for BlackHole {
    fn default() -> Self {
        BlackHole {
            center: Vec3 {
                x: 0f64,
                y: 0f64,
                z: 0f64,
            },
            rs: 1f64,
        }
    }
}
