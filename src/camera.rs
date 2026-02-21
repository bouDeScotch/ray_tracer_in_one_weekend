use crate::{HitRecord, Hittable, Interval, color::Color, ray::Ray, rtweekend::INFINITY, vec3::{Point3, Vec3}, color::write_color};

#[derive(Clone, Default, Debug)]
pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: usize,
    image_height: usize,
    center: Point3,
    pixel00_loc: Point3,
    delta_u: Vec3,
    delta_v: Vec3,
}

impl Camera {
    pub fn render(&mut self, world: &(impl Hittable + 'static)) {
        self.initialize();

        let mut out = String::new();
        out.push_str(&format!("P3\n{} {}\n255\n", self.image_width, self.image_height));
        println!("{:?}", self);

        for j in 0..=self.image_height {
            eprint!("\rScanlines remaining : {} \n", self.image_height - j);
            for i in 0..self.image_width {
                let pixel_loc = self.pixel00_loc + self.delta_u * (i as f64) + self.delta_v * (j as f64);
                let ray_direction = pixel_loc - self.center;
                let ray = Ray::new(self.center, ray_direction);

                let pixel_color = Self::ray_color(&ray, world);
                write_color(&mut out, pixel_color);
            }
        }
        // In the guide I'm following, the output is written to stdout then redirected to a file. Because I don't know how to access stdout in Rust anyway,
        // I'm just writing to a string and I'll write that string to a file at the end. I also think it makes it easier to use, at least while coding.
        std::fs::write("output.ppm", out).unwrap();
    }

    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as usize;
        let focal_length: f64 = 1.0;
        let viewport_height: f64 = 2.0;
        let viewport_width: f64 = viewport_height * (self.image_width as f64 / self.image_height as f64);
        self.center = Vec3::new(0.0, 0.0, 0.0);

        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        // Compute delta vectors from pixels to pixels
        self.delta_u = viewport_u / (self.image_width - 1) as f64;
        self.delta_v = viewport_v / (self.image_height - 1) as f64;

        let viewport_upper_left = self.center
            - Vec3::new(0.0, 0.0, focal_length)
            - viewport_u / 2.0
            - viewport_v / 2.0;
        self.pixel00_loc = viewport_upper_left + self.delta_u * 0.5 + self.delta_v * 0.5;
    }

    fn ray_color(ray: &Ray, world: &(impl Hittable + 'static)) -> Color {
        let mut rec = HitRecord::default();
        if world.hit(ray, &Interval{min: 0.0, max: INFINITY}, &mut rec) {
            (rec.normal + Color::new(1.0, 1.0, 1.0)) * 0.5
        } else {
            let unit_direction = ray.direction().unit_vector();
            let a = (unit_direction.y() + 1.0) * 0.5;
            Color::new(1.0, 1.0, 1.0) * (1.0 - a) + Color::new(0.5, 0.7, 1.0) * a
        }
    }
}