use crate::{
    HitRecord, Hittable, Interval,
    color::{Color, write_color},
    ray::Ray,
    rtweekend::{INFINITY, degrees_to_radians, random_f64_range},
    vec3::{Point3, Vec3},
};
use std::time::Instant;
use image::ImageBuffer;
use rayon::prelude::*;

#[derive(Clone, Default, Debug)]
pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: usize,
    pub samples_per_pixel: usize,
    pub max_depth: usize,
    pub fov: f64,
    pub look_from: Point3,
    pub look_at: Point3,
    pub vup: Vec3,
    pub defocus_angle: f64,
    pub focus_dist: f64,
    pixel_sample_scale: f64,
    image_height: usize,
    center: Point3,
    pixel00_loc: Point3,
    delta_u: Vec3,
    delta_v: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
    defocus_disk_u: Vec3,
    defocus_disk_v: Vec3,
}

impl Camera {
    pub fn render(&mut self, world: &(impl Hittable + Sync + 'static)) {
        self.initialize();

        let mut out = String::new();
        out.push_str(&format!(
            "P3\n{} {}\n255\n",
            self.image_width, self.image_height
        ));
        println!("{:?}", self);

        let start = Instant::now();

        let image_data: Vec<Vec<Color>> = (0..self.image_height)
            .into_par_iter()
            .map(|j| {
                let mut scan_line = Vec::with_capacity(self.image_width);
                
                for i in 0..self.image_width {
                    let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                    for _ in 0..self.samples_per_pixel {
                        let r = self.get_ray(i, j);
                        pixel_color += Self::ray_color(&r, world, self.max_depth);
                    }
                    scan_line.push(pixel_color * self.pixel_sample_scale);
                }
                scan_line
            })
            .collect();

        let mut img = ImageBuffer::new(self.image_width as u32, self.image_height as u32);
        for (j, scan_line) in image_data.into_iter().enumerate() {
            for (i, color) in scan_line.into_iter().enumerate() {
                write_color(&mut img, color, i as u32, j as u32);
            }
        }

        let total_time = start.elapsed();
        eprintln!("\nDone! Total time: {:.2}s", total_time.as_secs_f64());
        img.save("output.png").unwrap();  // or "output.jpg"
    }

    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as usize;

        self.center = self.look_from;

        let theta = degrees_to_radians(self.fov);
        let h = (theta/2.0).tan();
        let viewport_height: f64 = 2.0 * h * self.focus_dist;
        let viewport_width: f64 = viewport_height * (self.image_width as f64 / self.image_height as f64);
        
        self.w = (self.look_from - self.look_at).unit_vector();
        self.u = self.vup.cross(self.w).unit_vector();
        self.v = self.w.cross(self.u);

        // Compute delta vectors from pixels to pixels
        let viewport_u = viewport_width * self.u;
        let viewport_v = viewport_height * -self.v;

        self.delta_u = viewport_u / self.image_width as f64;
        self.delta_v = viewport_v / self.image_height as f64;

        let viewport_upper_left = self.center - (self.focus_dist * self.w) - viewport_u/2.0 - viewport_v/2.0;
        self.pixel00_loc = viewport_upper_left + self.delta_u * 0.5 + self.delta_v * 0.5;

        self.pixel_sample_scale = 1.0 / (self.samples_per_pixel as f64);

        let defocus_radius = self.focus_dist * degrees_to_radians(self.defocus_angle / 2.0).tan();
        self.defocus_disk_u = self.u * defocus_radius;
        self.defocus_disk_v = self.v * defocus_radius;
    }

    fn ray_color(ray: &Ray, world: &(impl Hittable + 'static), depth: usize) -> Color {
        if depth <= 0 {
            return Color::new(0.0, 0.0, 0.0);
        }

        let mut rec = HitRecord::default();
        if world.hit(
            ray,
            &Interval {
                min: 1e-5,
                max: INFINITY,
            },
            &mut rec,
        ) {
            let mut scattered: Ray = Ray::default();
            let mut attenuation: Color = Color::default();
            if rec.mat.scatter(ray, &rec, &mut attenuation, &mut scattered) {
                Self::ray_color(&scattered, world, depth - 1) * attenuation
            } else {
                Color::default()
            }
        } else {
            let unit_direction = ray.direction().unit_vector();
            let a = (unit_direction.y() + 1.0) * 0.5;
            Color::new(1.0, 1.0, 1.0) * (1.0 - a) + Color::new(0.5, 0.7, 1.0) * a // Sky's color
        }
    }

    fn get_ray(&self, i: usize, j: usize) -> Ray {
        // A ray origininating from the defocus disk and directed at the randomly sampled point.

        let offset = Self::sample_area();
        let pixel_sample = self.pixel00_loc
            + ((i as f64 + offset.x()) * self.delta_u)
            + ((j as f64 + offset.y()) * self.delta_v);
        let ray_origin = if self.defocus_angle <= 0.0 {self.center} else {self.defocus_disk_sample()};
        let ray_direction = pixel_sample - ray_origin;

        return Ray::new(ray_origin, ray_direction);
    }

    fn defocus_disk_sample(&self) -> Point3 {
        let p = Vec3::random_in_unit_disk();
        self.center + (p.x() * self.defocus_disk_u) + (p.y() * self.defocus_disk_v)
    }

    fn sample_area() -> Vec3 {
        // Generate a random offset vector to sample from different parts of the pixel.
        // In the guide, they use a square, but I'm gonna use a gaussian because I believe it gives better results
        // This is overkill and probably won't make a change but I'll see
        // Update : It looks cleaner with the right std value.
        // Idea taken from this article : https://www.researchgate.net/publication/244986797_A_Pixel_Is_Not_A_Little_Square_A_Pixel_Is_Not_A_Little_Square_A_Pixel_Is_Not_A_Little_Square

        /*
        It is actually very expensive, so I'll keep the standard one for now at least
        let x = gaussian_sample(0.2);
        let y = gaussian_sample(0.2);
        */

        let x = random_f64_range(-0.5, 0.5);
        let y = random_f64_range(-0.5, 0.5);

        Vec3::new(x, y, 0.0)
    }
}
