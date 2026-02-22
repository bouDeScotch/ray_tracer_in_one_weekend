mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod ray;
mod rtweekend;
mod sphere;
mod vec3;
mod material;

use std::sync::Arc;
use crate::{
    camera::Camera, color::Color, hittable::{HitRecord, Hittable}, hittable_list::HittableList, interval::Interval, material::{Dielectric, Lambertian, Metal}, rtweekend::{PI, random_f64_range}, sphere::Sphere, vec3::{Point3, Vec3}
};

fn main() {
    let mut world = HittableList::new();

    let ground_material = Arc::new(Lambertian::new(Color::new(0.8, 0.8, 0.0)));
    let center_material = Arc::new(Dielectric::new(1.5));
    let left_material = Arc::new(Metal::new(Color::new(0.2, 0.2, 0.8), 0.0));
    let right_material = Arc::new(Metal::new(Color::new(0.8, 0.2, 0.2), 0.7));
    let bubble_material = Arc::new(Dielectric::new(1.0/1.5));

    world.add(Sphere::new(Point3::new(0.0, -1001.0, -1.0), 1000.0, ground_material));
    world.add(Sphere::new(Point3::new(0.0, 0.0, -3.0), 1.0, center_material));
    world.add(Sphere::new(Point3::new(0.0, 0.0, -3.0), 0.9, bubble_material));
    world.add(Sphere::new(Point3::new(-1.5, 0.0, -1.5), 1.0, left_material));
    world.add(Sphere::new(Point3::new(1.5, 0.0, -1.5), 1.0, right_material));

    // Render
    let mut cam = Camera::default();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 800;
    cam.sample_per_pixels = 10;
    cam.max_depth = 50;

    cam.render(&world);
}
