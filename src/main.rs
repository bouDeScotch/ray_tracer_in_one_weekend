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

use crate::{
    camera::Camera, hittable::{HitRecord, Hittable}, hittable_list::HittableList, interval::Interval, rtweekend::{PI, random_f64_range}, sphere::Sphere, vec3::{Point3, Vec3}
};

fn main() {
    let mut world = HittableList::new();
    
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5));

    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0));

    // Render
    let mut cam = Camera::default();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 800;
    cam.sample_per_pixels = 10;
    cam.max_depth = 100;

    cam.render(&world);
}
