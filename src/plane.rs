use std::sync::Arc;

use crate::{hittable::{HitRecord, Hittable}, material::Material, vec3::{Point3, Vec3}};

pub struct Plane {
    normal: Vec3,
    point_inside: Point3,
    mat: Arc<dyn Material>,
}

impl Hittable for Plane {
    fn hit(&self, ray: &crate::ray::Ray, ray_t: &crate::interval::Interval, rec: &mut HitRecord) -> bool {
        let denom = ray.direction().dot(self.normal);
        if denom.abs() < 1e-9 {
            return false;
        }
        let t = (self.point_inside - ray.origin()).dot(self.normal) / denom;
        if !ray_t.surrounds(t) {
            return false;
        };

        // Update hit record
        rec.t = t;
        rec.point = ray.at(t);
        rec.set_face_normal(ray, &self.normal);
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