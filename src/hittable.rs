use crate::interval::Interval;
use crate::material::{Material, NoMaterial};
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};
use std::sync::Arc;
use std::sync::OnceLock;

#[derive(Clone)]
pub struct HitRecord {
    pub point: Point3,
    pub normal: Vec3,
    pub t: f64,
    pub front_face: bool,
    pub mat: Arc<dyn Material>,
}

static NO_MATERIAL: OnceLock<Arc<dyn Material>> = OnceLock::new();

fn no_material() -> Arc<dyn Material> {
    NO_MATERIAL.get_or_init(|| Arc::new(NoMaterial)).clone()
}

impl HitRecord {
    pub fn set_face_normal(&mut self, ray: &Ray, outward_normal: &Vec3) {
        self.front_face = ray.direction().dot(*outward_normal) < 0.0;
        self.normal = if self.front_face {
            *outward_normal
        } else {
            -*outward_normal
        };
    }

    pub fn default() -> Self {
        Self {
            point: Vec3::default(),
            normal: Vec3::default(),
            t: f64::default(),
            front_face: bool::default(),
            mat: no_material()
        }
    }
}

pub trait Hittable {
    fn hit(&self, ray: &Ray, ray_t: &Interval, rec: &mut HitRecord) -> bool;
}


impl Hittable for Box<dyn Hittable + Sync + Send> {
    fn hit(&self, ray: &Ray, ray_t: &Interval, rec: &mut HitRecord) -> bool {
        self.as_ref().hit(ray, ray_t, rec)
    }
}