mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod material;
mod ray;
mod rtweekend;
mod sphere;
mod plane;
mod vec3;

use crate::{
    camera::Camera, color::Color, hittable::{HitRecord, Hittable}, hittable_list::HittableList, interval::Interval, material::{Dielectric, Lambertian, Material, Metal}, plane::Plane, sphere::Sphere, vec3::{Point3, Vec3}
};
use std::sync::Arc;
use std::collections::HashMap;
use serde::Deserialize;
use toml;

#[derive(Deserialize, Debug)]
#[serde(tag = "type", rename_all = "lowercase")]
enum MaterialConfig {
    Lambertian { albedo: [f64; 3] },
    Metal { albedo: [f64; 3], fuzz: f64 },
    Dielectric { ior: f64 },
}

#[derive(Deserialize, Debug)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ObjectConfig {
    Sphere { center: [f64; 3], radius: f64, material: String },
    Plane { normal: [f64; 3], point: [f64; 3], material: String },
}

#[derive(Deserialize, Debug)]
struct CameraConfig {
    pub aspect_ratio: f64,
    pub image_width: usize,
    pub samples_per_pixel: usize,
    pub max_depth: usize,
    pub fov: f64,
    pub look_from: [f64; 3],
    pub look_at: [f64; 3],
    pub vup: [f64; 3],
    pub defocus_angle: f64,
    pub focus_dist: f64,
}

#[derive(Deserialize, Debug)]
struct SceneFile {
    camera: CameraConfig,
    materials: HashMap<String, MaterialConfig>,
    objects: Vec<ObjectConfig>,
}

impl SceneFile {
    pub fn build(&self) -> (HittableList, Camera) {
        for (mat_name, mat_config) in &self.materials {
            println!("Material {}: {:?}", mat_name, mat_config);
        };
        let materials: HashMap<String, Arc<dyn Material>> = self.materials.iter().map(|(name, config)| {
            let material: Arc<dyn Material> = match config {
                MaterialConfig::Lambertian { albedo } => Arc::new(Lambertian::new(Color::new(albedo[0], albedo[1], albedo[2]))),
                MaterialConfig::Metal { albedo, fuzz } => Arc::new(Metal::new(Color::new(albedo[0], albedo[1], albedo[2]), *fuzz)),
                MaterialConfig::Dielectric { ior } => Arc::new(Dielectric::new(*ior)),
            };
            (name.clone(), material)
        }).collect();
        let mut world = HittableList::new();
        for obj in &self.objects {
            let hittable: Box<dyn Hittable + Sync + Send> = match obj {
                ObjectConfig::Sphere { center, radius, material } => Box::new(Sphere::new(Point3::new(center[0], center[1], center[2]), *radius, materials.get(material).unwrap().clone())),
                ObjectConfig::Plane { normal, point, material } => Box::new(Plane::new(Vec3::new(normal[0], normal[1], normal[2]), Point3::new(point[0], point[1], point[2]), materials.get(material).unwrap().clone())),
            };
            world.add(hittable);
        };
        let mut cam = Camera::default();
        cam.look_from = Point3::new(self.camera.look_from[0], self.camera.look_from[1], self.camera.look_from[2]);
        cam.look_at = Point3::new(self.camera.look_at[0], self.camera.look_at[1], self.camera.look_at[2]);
        cam.vup = Vec3::new(self.camera.vup[0], self.camera.vup[1], self.camera.vup[2]);
        cam.fov = self.camera.fov;
        cam.image_width = self.camera.image_width;
        cam.aspect_ratio = self.camera.aspect_ratio;
        cam.samples_per_pixel = self.camera.samples_per_pixel;
        cam.max_depth = self.camera.max_depth;
        cam.defocus_angle = self.camera.defocus_angle;
        cam.focus_dist = self.camera.focus_dist;
        (world, cam)
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("scene.toml".to_string());
    let source = std::fs::read_to_string(path).expect("Could not read scene file");
    let scene_file: SceneFile = toml::from_str(&source).expect("Invalid scene file");

    let (world,mut cam) = scene_file.build();
    cam.render(&world);
}
