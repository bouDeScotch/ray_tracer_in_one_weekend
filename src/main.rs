mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod material;
mod ray;
mod rtweekend;
mod sphere;
mod vec3;

use crate::{
    camera::Camera,
    color::Color,
    hittable::{HitRecord, Hittable},
    hittable_list::HittableList,
    interval::Interval,
    material::{Dielectric, Lambertian, Metal},
    rtweekend::{PI, random_f64_range},
    sphere::Sphere,
    vec3::{Point3, Vec3},
};
use std::sync::Arc;

fn main() {
    let mut world = HittableList::new();

    // Materials
    let snow = Arc::new(Lambertian::new(Color::new(0.95, 0.95, 0.95)));
    let ground_mat = Arc::new(Lambertian::new(Color::new(0.9, 0.9, 0.95)));
    let carrot = Arc::new(Lambertian::new(Color::new(0.9, 0.4, 0.05)));
    let coal = Arc::new(Metal::new(Color::new(0.05, 0.05, 0.05), 0.0));
    let scarf = Arc::new(Lambertian::new(Color::new(0.8, 0.1, 0.1)));
    let glass = Arc::new(Dielectric::new(1.5));
    let glass_inner = Arc::new(Dielectric::new(1.0 / 1.5));

    // Ground
    world.add(Sphere::new(
        Point3::new(0.0, -1001.0, -3.0),
        1000.0,
        ground_mat,
    ));

    // Body (bottom)
    world.add(Sphere::new(Point3::new(0.0, -0.6, -4.0), 0.7, snow.clone()));
    // Torso (middle)
    world.add(Sphere::new(Point3::new(0.0, 0.3, -4.0), 0.45, snow.clone()));
    // Head (top)
    world.add(Sphere::new(Point3::new(0.0, 1.0, -4.0), 0.32, snow.clone()));

    // Nose
    world.add(Sphere::new(Point3::new(0.0, 1.0, -3.68), 0.05, carrot));

    // Eyes
    world.add(Sphere::new(
        Point3::new(-0.13, 1.1, -3.71),
        0.04,
        coal.clone(),
    ));
    world.add(Sphere::new(
        Point3::new(0.13, 1.1, -3.71),
        0.04,
        coal.clone(),
    ));

    // Buttons
    world.add(Sphere::new(
        Point3::new(0.0, 0.42, -3.56),
        0.04,
        coal.clone(),
    ));
    world.add(Sphere::new(
        Point3::new(0.0, 0.28, -3.56),
        0.04,
        coal.clone(),
    ));
    world.add(Sphere::new(
        Point3::new(0.0, 0.14, -3.56),
        0.04,
        coal.clone(),
    ));

    // Scarf (flat-ish, between head and torso)
    world.add(Sphere::new(Point3::new(0.0, 0.66, -4.0), 0.25, scarf));

    // Globe outer shell
    world.add(Sphere::new(Point3::new(0.0, -0.1, -4.0), 1.7, glass));
    // Globe inner shell (hollow effect)
    world.add(Sphere::new(Point3::new(0.0, -0.1, -4.0), 1.55, glass_inner));

    // Render
    let mut cam = Camera::default();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 800;
    cam.sample_per_pixels = 100;
    cam.max_depth = 50;

    cam.render(&world);
}
