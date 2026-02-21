mod color;
mod vec3;
mod ray;
mod hittable;

use color::{Color, write_color};
use vec3::{Vec3, Point3};
use ray::Ray;

fn hit_sphere(center: Point3, radius: f64, ray: &Ray) -> f64 {
    let oc = ray.origin() - center;
    let a = ray.direction().length_squared();
    let h = oc.dot(ray.direction());
    let c = oc.length_squared() - radius * radius;
    let discriminant = h * h - a * c;
    if discriminant < 0.0 {
        return -1.0;
    } else {
        return (-h - discriminant.sqrt()) / a;
    }
}

fn ray_color(ray: &Ray) -> Color {
    let sphere_center = Vec3::new(0.0, 0.0, -1.0);
    let t = hit_sphere(sphere_center, 0.5, ray);
    if t > 0.0 {
        let normal = (ray.at(t) - sphere_center).unit_vector();
        return Vec3::new(normal.x()+1.0, normal.y()+1.0, normal.z()+1.0) * 0.5;
    }

    let unit_direction = ray.direction().unit_vector();
    let a = 0.5 * (unit_direction.y() + 1.0);
    return Vec3::new(1.0, 1.0, 1.0) * (1.0 - a) + Vec3::new(0.5, 0.7, 1.0) * a;
}

fn main() {
    // Image parameters

    const ASPECT_RATIO: f64 = 16.0 / 9.0;
    const IMAGE_WIDTH: usize = 800;
    const IMAGE_HEIGHT: usize = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as usize;
    const SAMPLES_ROW_PER_PIXEL: usize = 3; // With 2, this is equivalent to MSAA 4x. Anything higher than 3 is probably not worth it.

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
            // Anti-aliasing because funny
            let mut pixel_color = Vec3::new(0.0, 0.0, 0.0);
            for j_pix in 0..SAMPLES_ROW_PER_PIXEL {
                for i_pix in 0..SAMPLES_ROW_PER_PIXEL {
                    let pixel_loc = pixel00_loc
                        + delta_u * (i as f64 + i_pix as f64 / SAMPLES_ROW_PER_PIXEL as f64)
                        + delta_v * (j as f64 + j_pix as f64 / SAMPLES_ROW_PER_PIXEL as f64);
                    let ray_direction = pixel_loc - camera_center;
                    let ray = Ray::new(camera_center, ray_direction);
                    pixel_color = pixel_color + ray_color(&ray);
                }
            }
            /*
            I keep this because later anti-aliasing will probably be added and this is the code without anti-aliasing, but I don't want to have to rewrite it later. 
            let pixel_loc = pixel00_loc + delta_u * (i as f64) + delta_v * (j as f64);
            let ray_direction = pixel_loc - camera_center;
            let ray = Ray::new(camera_center, ray_direction);
            */

            let pixel_color = pixel_color / SAMPLES_ROW_PER_PIXEL as f64 / SAMPLES_ROW_PER_PIXEL as f64;
            write_color(&mut out, pixel_color);
        }
    }
    // In the guide I'm following, the output is written to stdout then redirected to a file. Because I don't know how to access stdout in Rust anyway,
    // I'm just writing to a string and I'll write that string to a file at the end. I also think it makes it easier to use, at least while coding.
    std::fs::write("output.ppm", out).unwrap();
}
