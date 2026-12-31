use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub};

#[derive(Debug, Clone, Copy)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl std::fmt::Display for Vec3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

impl Add for Vec3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let (x1, y1, z1) = (self.x, self.y, self.z);
        let (x2, y2, z2) = (rhs.x, rhs.y, rhs.z);

        Vec3::new(x1 + x2, y1 + y2, z1 + z2)
    }
}
impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let (x1, y1, z1) = (self.x, self.y, self.z);
        let (x2, y2, z2) = (rhs.x, rhs.y, rhs.z);

        Vec3::new(x1 - x2, y1 - y2, z1 - z2)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        let (x1, y1, z1) = (self.x, self.y, self.z);

        Vec3::new(x1 * rhs, y1 * rhs, z1 * rhs)
    }
}
impl Mul<Vec3> for f64 {
    type Output = Vec3;

    fn mul(self, rhs: Vec3) -> Self::Output {
        rhs * self
    }
}
impl Mul for Vec3 {
    type Output = Vec3;

    fn mul(self, rhs: Self) -> Self::Output {
        let (x1, y1, z1) = (self.x, self.y, self.z);
        let (x2, y2, z2) = (rhs.x, rhs.y, rhs.z);

        Vec3::new(x1 * x2, y1 * y2, z1 * z2)
    }
}

impl Div<f64> for Vec3 {
    type Output = Self;

    fn div(self, rhs: f64) -> Self::Output {
        (1.0 / rhs) * self
    }
}

impl Neg for Vec3 {
    type Output = Vec3;

    fn neg(self) -> Self::Output {
        -1.0 * self
    }
}
impl AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}
impl MulAssign for Vec3 {
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
        self.z *= rhs.z;
    }
}

impl Default for Vec3 {
    fn default() -> Self {
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

impl Vec3 {
    pub fn new(x0: f64, y0: f64, z0: f64) -> Self {
        Vec3 {
            x: x0,
            y: y0,
            z: z0,
        }
    }

    pub fn length(&self) -> f64 {
        let (x, y, z) = (self.x, self.y, self.z);
        (x * x + y * y + z * z).sqrt()
    }
    pub fn dot_self(&self) -> f64 {
        let (x, y, z) = (self.x, self.y, self.z);
        x * x + y * y + z * z
    }

    pub fn unit(self) -> Self {
        let len: f64 = self.length();
        self / len
    }

    pub fn dot(&self, v: &Vec3) -> f64 {
        let (x1, y1, z1) = (self.x, self.y, self.z);
        let (x2, y2, z2) = (v.x, v.y, v.z);
        x1 * x2 + y1 * y2 + z1 * z2
    }
    pub fn cross(&self, v: &Vec3) -> Self {
        Vec3::new(
            self.y * v.z - v.y * self.z,
            self.z * v.x - v.z * self.x,
            self.x * v.y - v.x * self.y,
        )
    }
    pub fn lerp(u: Vec3, v: Vec3, alpha: f64) -> Vec3 {
        u * (1.0 - alpha) + v * alpha
    }

    pub fn unpack(&self) -> (f64, f64, f64) {
        (self.x, self.y, self.z)
    }
    pub fn map(&self, f: impl Fn(f64) -> f64) -> Vec3 {
        Vec3 {
            x: f(self.x),
            y: f(self.y),
            z: f(self.z),
        }
    }
}
