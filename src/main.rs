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
    let blue = Arc::new(Lambertian::new(Color::new(0.1, 0.0, 0.8)));
    let red   = Arc::new(Lambertian::new(Color::new(0.8, 0.1, 0.1)));
    let green = Arc::new(Lambertian::new(Color::new(0.1, 0.8, 0.1)));
    let mirror = Arc::new(Metal::new(Color::new(0.5, 0.5, 0.5), 0.0));

    // Ground
    world.add(Plane::new(Vec3::new(0.0, 1.0, 0.0), Point3::new(0.0, -1.0, 0.0), green.clone()));
    
    world.add(Sphere::new(Point3::new(1.0, 0.0, -5.0), 1.0, mirror.clone()));
    world.add(Sphere::new(Point3::new(2.0, 0.0, -5.0), 0.5, mirror.clone()));
    world.add(Sphere::new(Point3::new(2.75, 0.0, -5.0), 0.25, mirror.clone()));
    world.add(Sphere::new(Point3::new(3.125, 0.0, -5.0), 0.125, mirror.clone()));

    world.add(Sphere::new(Point3::new(2.5, 0.0, -7.25), 2.0, red.clone()));
    world.add(Sphere::new(Point3::new(2.5, 0.0, -2.75), 2.0, red.clone()));

    // Render
    let mut cam = Camera::default();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 1200;
    cam.sample_per_pixels = 400;
    cam.max_depth = 20;

    cam.fov = 20.0;
    cam.look_from = Point3::new(6.125, 2.0, -5.0);
    cam.look_at = Point3::new(2.75, 0.0, -5.0);
    cam.vup = Vec3::new(0.0, 1.0, 0.0);

    cam.render(&world);
}
