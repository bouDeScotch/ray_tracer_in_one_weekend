mod color;
mod vec3;
mod ray;
mod hittable;
mod hittable_list;
mod rtweekend;
mod interval;
mod sphere;

use color::{Color, write_color};
use vec3::{Vec3, Point3};
use ray::Ray;
use rtweekend::{*};
use crate::{hittable::{HitRecord, Hittable}, hittable_list::HittableList, interval::Interval, sphere::Sphere};

fn ray_color(ray: &Ray, world: &HittableList) -> Color {
    let mut rec = HitRecord::default();
    if world.hit(ray, &Interval{min: 0.0, max: INFINITY}, &mut rec) {
        (rec.normal + Color::new(1.0, 1.0, 1.0)) * 0.5
    } else {
        let unit_direction = ray.direction().unit_vector();
        let a = (unit_direction.y() + 1.0) * 0.5;
        Color::new(1.0, 1.0, 1.0) * (1.0 - a) + Color::new(0.5, 0.7, 1.0) * a
    }
}

fn main() {
    // Image parameters

    const ASPECT_RATIO: f64 = 16.0 / 9.0;
    const IMAGE_WIDTH: usize = 800;
    const IMAGE_HEIGHT: usize = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as usize;
    
    // World
    let mut world = HittableList::new();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0));

    // Camera parameters

    const FOCAL_LENGTH: f64 = 1.0;
    const VIEWPORT_HEIGHT: f64 = 2.0;
    const VIEWPORT_WIDTH: f64 = VIEWPORT_HEIGHT * (IMAGE_WIDTH as f64 / IMAGE_HEIGHT as f64);
    let camera_center = Vec3::new(0.0, 0.0, 0.0);

    // Compute vertical and horizontal vectors reprensenting the viewport
    let viewport_u = Vec3::new(VIEWPORT_WIDTH, 0.0, 0.0);
    let viewport_v = Vec3::new(0.0, -VIEWPORT_HEIGHT, 0.0);

    // Compute delta vectors from pixels to pixels
    let delta_u = viewport_u / (IMAGE_WIDTH - 1) as f64;
    let delta_v = viewport_v / (IMAGE_HEIGHT - 1) as f64;

    // Compute upper left corner of the viewport
    let viewport_upper_left = camera_center
        - Vec3::new(0.0, 0.0, FOCAL_LENGTH)
        - viewport_u / 2.0
        - viewport_v / 2.0;
    let pixel00_loc = viewport_upper_left + delta_u * 0.5 + delta_v * 0.5;

    // Render

    let mut out = String::new();
    out.push_str(&format!("P3\n{} {}\n255\n", IMAGE_WIDTH, IMAGE_HEIGHT));

    for j in 0..=IMAGE_HEIGHT {
        eprint!("\rScanlines remaining : {} \n", IMAGE_HEIGHT - j);
        for i in 0..IMAGE_WIDTH {
            let pixel_loc = pixel00_loc + delta_u * (i as f64) + delta_v * (j as f64);
            let ray_direction = pixel_loc - camera_center;
            let ray = Ray::new(camera_center, ray_direction);

            let pixel_color = ray_color(&ray, &world);
            write_color(&mut out, pixel_color);
        }
    }
    // In the guide I'm following, the output is written to stdout then redirected to a file. Because I don't know how to access stdout in Rust anyway,
    // I'm just writing to a string and I'll write that string to a file at the end. I also think it makes it easier to use, at least while coding.
    std::fs::write("output.ppm", out).unwrap();
}
