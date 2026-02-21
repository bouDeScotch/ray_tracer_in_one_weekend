mod color;
mod vec3;
mod ray;
mod hittable;
mod hittable_list;
mod rtweekend;
mod interval;
mod sphere;
mod camera;

use crate::{camera::Camera, hittable::{HitRecord, Hittable}, hittable_list::HittableList, interval::Interval, sphere::Sphere, vec3::{Point3}};


fn main() {
    let mut world = HittableList::new();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0));

    // Render
    let mut cam = Camera::default();
    cam.aspect_ratio = 16.0/9.0;
    cam.image_width = 800;

    cam.render(&world);
}
