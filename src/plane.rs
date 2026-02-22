use std::sync::Arc;

use crate::{hittable::{HitRecord, Hittable}, material::Material, vec3::{Point3, Vec3}};

pub struct Plane {
    normal: Vec3,
    point_inside: Point3,
    mat: Arc<dyn Material>,
}

impl Hittable for Plane {
    fn hit(&self, ray: &crate::ray::Ray, ray_t: &crate::interval::Interval, rec: &mut HitRecord) -> bool {
        let t = (ray.origin() - self.point_inside).dot(self.normal) / ray.direction().dot(self.normal);
        if !ray_t.surrounds(t) {
            return false;
        };

        // Update hit record
        rec.t = t;
        rec.point = ray.at(t);
        let normal = if ray.direction().dot(self.normal) < 0.0 {
            self.normal
        } else {
            -self.normal
        };
        rec.normal = normal;
        rec.mat = self.mat.clone();

        true
    }
}

impl Plane {
    pub fn new(normal: Vec3, point_inside: Point3, mat: Arc<dyn Material>) -> Self {
        Plane {
            normal: normal,
            point_inside: point_inside,
            mat: mat
        }
    }
}