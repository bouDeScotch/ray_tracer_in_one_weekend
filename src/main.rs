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
    camera::Camera, color::Color, hittable::{HitRecord, Hittable}, hittable_list::HittableList, interval::Interval, material::{Dielectric, Lambertian, Metal}, plane::Plane, rtweekend::{PI, random_f64_range}, sphere::Sphere, vec3::{Point3, Vec3}
};
use std::sync::Arc;

fn main() {
    let mut world = HittableList::new();

    // Materials
    let white = Arc::new(Lambertian::new(Color::new(0.9, 0.9, 0.9)));
    let red   = Arc::new(Lambertian::new(Color::new(0.8, 0.1, 0.1)));
    let green = Arc::new(Lambertian::new(Color::new(0.1, 0.8, 0.1)));
    let mirror = Arc::new(Metal::new(Color::new(0.95, 0.95, 0.95), 0.0));

    // Ground
    world.add(Plane::new(Vec3::new(0.0, -1.0, 0.0), Point3::new(0.0, 5.0, 0.0), green));
    world.add(Sphere::new(Point3::new(1.0, 1.0, -3.0), 0.5, white));
    world.add(Sphere::new(Point3::new(1.0, -1.0, -3.0), 0.5, red));

    // Render
    let mut cam = Camera::default();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 800;
    cam.fov = 60.0;
    cam.sample_per_pixels = 100;
    cam.max_depth = 10;

    cam.render(&world);
}
