use serde::Deserialize;

use crate::{
    rtweekend::{random_f64, random_f64_range},
};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, Deserialize)]
pub struct Vec3 {
    coords: [f64; 3],
}

impl Vec3 {
    pub fn x(&self) -> f64 {
        self.coords[0]
    }
    pub fn y(&self) -> f64 {
        self.coords[1]
    }
    pub fn z(&self) -> f64 {
        self.coords[2]
    }

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Vec3 { coords: [x, y, z] }
    }

    pub fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }

    pub fn length_squared(&self) -> f64 {
        self.x() * self.x() + self.y() * self.y() + self.z() * self.z()
    }

    pub fn unit_vector(&self) -> Vec3 {
        *self / self.length()
    }

    pub fn cross(&self, rhs: Vec3) -> Vec3 {
        Vec3 {
            coords: [
                self.y() * rhs.z() - self.z() * rhs.y(),
                self.z() * rhs.x() - self.x() * rhs.z(),
                self.x() * rhs.y() - self.y() * rhs.x(),
            ],
        }
    }

    pub fn dot(&self, rhs: Vec3) -> f64 {
        self.x() * rhs.x() + self.y() * rhs.y() + self.z() * rhs.z()
    }

    pub fn random() -> Self {
        Self::new(random_f64(), random_f64(), random_f64())
    }

    pub fn random_range(min: f64, max: f64) -> Self {
        Self::new(
            random_f64_range(min, max),
            random_f64_range(min, max),
            random_f64_range(min, max),
        )
    }

    pub fn random_unit_vector() -> Vec3 {
        loop {
            let in_cube = Self::random_range(-1.0, 1.0);
            let len_sq = in_cube.length_squared();
            if len_sq < 1.0 && len_sq > 1e-100 {
                return in_cube.unit_vector();
            }
        }
    }

    pub fn random_on_hemisphere(normal: &Vec3) -> Vec3 {
        let on_unit_sphere = Self::random_unit_vector();
        if on_unit_sphere.dot(*normal) > 0.0 {
            on_unit_sphere
        } else {
            -on_unit_sphere
        }
    }

    pub fn random_in_unit_disk() -> Vec3 {
        loop {
            let p = Vec3::new(random_f64_range(-1.0, 1.0), random_f64_range(-1.0, 1.0), 0.0);
            if p.length_squared() < 1.0 {
                return p;
            }
        }
    }

    pub fn reflect(v: &Vec3, normal: &Vec3) -> Vec3 {
        return *v - 2.0 * (*normal).dot(*v) * *normal;
    }

    pub fn refract(uv: &Vec3, normal: &Vec3, eta_over_eta_prime: f64) -> Vec3 {
        let cos_theta = normal.dot(-*uv).min(1.0);
        let r_out_perp = eta_over_eta_prime * (*uv + cos_theta * *normal);
        let r_out_parallel = -(1.0 - r_out_perp.length_squared()).abs().sqrt() * *normal;
        r_out_parallel + r_out_perp
    }

    pub fn near_zero(&self) -> bool {
        const THRESHOLD: f64 = 1e-10;
        self.x() < THRESHOLD
            && self.x() > -THRESHOLD
            && self.y() < THRESHOLD
            && self.y() > -THRESHOLD
            && self.z() < THRESHOLD
            && self.z() > -THRESHOLD
    }
}

impl std::fmt::Debug for Vec3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Vec3({}, {}, {})", self.x(), self.y(), self.z())
    }
}

impl Default for Vec3 {
    fn default() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, rhs: Vec3) -> Vec3 {
        Vec3 {
            coords: [self.x() + rhs.x(), self.y() + rhs.y(), self.z() + rhs.z()],
        }
    }
}

impl Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, rhs: f64) -> Vec3 {
        Vec3 {
            coords: [self.x() * rhs, self.y() * rhs, self.z() * rhs],
        }
    }
}

/// Hadamard (elementwise) product, used for color attenuation
impl Mul<Vec3> for Vec3 {
    type Output = Vec3;
    /// Multiplies two vectors component-wise: [a.x*b.x, a.y*b.y, a.z*b.z]
    fn mul(self, rhs: Vec3) -> Self::Output {
        Vec3::new(self.x() * rhs.x(), self.y() * rhs.y(), self.z() * rhs.z())
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, rhs: Vec3) -> Vec3 {
        Vec3 {
            coords: [self.x() - rhs.x(), self.y() - rhs.y(), self.z() - rhs.z()],
        }
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3 {
            coords: [-self.x(), -self.y(), -self.z()],
        }
    }
}

impl Div<f64> for Vec3 {
    type Output = Vec3;
    fn div(self, rhs: f64) -> Vec3 {
        self * (1.0 / rhs)
    }
}

impl Mul<Vec3> for f64 {
    type Output = Vec3;
    fn mul(self, rhs: Vec3) -> Self::Output {
        rhs * self
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

pub type Point3 = Vec3;
