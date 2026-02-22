use crate::{
    HitRecord, Hittable, Interval,
    color::{Color, write_color},
    ray::Ray,
    rtweekend::{INFINITY, degrees_to_radians, gaussian_sample, random_f64_range},
    vec3::{Point3, Vec3},
};

#[derive(Clone, Default, Debug)]
pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: usize,
    pub sample_per_pixels: usize,
    pub max_depth: usize,
    pub fov: f64,
    pub look_from: Point3,
    pub look_at: Point3,
    pub vup: Vec3,
    pixel_sample_scale: f64,
    image_height: usize,
    center: Point3,
    pixel00_loc: Point3,
    delta_u: Vec3,
    delta_v: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
}

impl Camera {
    pub fn render(&mut self, world: &(impl Hittable + 'static)) {
        self.initialize();

        let mut out = String::new();
        out.push_str(&format!(
            "P3\n{} {}\n255\n",
            self.image_width, self.image_height
        ));
        println!("{:?}", self);

        for j in 0..self.image_height {
            eprint!("\rScanlines remaining : {} \n", self.image_height - j);
            for i in 0..self.image_width {
                let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                for _ in 0..self.sample_per_pixels {
                    let r = self.get_ray(i, j);
                    pixel_color += Self::ray_color(&r, world, self.max_depth);
                }
                write_color(&mut out, pixel_color * self.pixel_sample_scale);
            }
        }
        // In the guide I'm following, the output is written to stdout then redirected to a file. Because I don't know how to access stdout in Rust anyway,
        // I'm just writing to a string and I'll write that string to a file at the end. I also think it makes it easier to use, at least while coding.
        std::fs::write("output.ppm", out).unwrap();
    }

    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as usize;

        self.center = self.look_from;

        let focal_length: f64 = (self.look_from - self.look_at).length();
        let theta = degrees_to_radians(self.fov);
        let h = (theta/2.0).tan();
        let viewport_height: f64 = 2.0 * h * focal_length;
        let viewport_width: f64 = viewport_height * (self.image_width as f64 / self.image_height as f64);
        
        self.w = (self.look_from - self.look_at).unit_vector();
        self.u = self.vup.cross(self.w).unit_vector();
        self.v = self.w.cross(self.u);

        // Compute delta vectors from pixels to pixels
        let viewport_u = viewport_width * self.u;
        let viewport_v = viewport_height * -self.v;

        self.delta_u = viewport_u / self.image_width as f64;
        self.delta_v = viewport_v / self.image_height as f64;

        let viewport_upper_left = self.center - (focal_length * self.w) - viewport_u/2.0 - viewport_v/2.0;
        self.pixel00_loc = viewport_upper_left + self.delta_u * 0.5 + self.delta_v * 0.5;

        self.pixel_sample_scale = 1.0 / (self.sample_per_pixels as f64);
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
        let offset = Self::sample_area();
        let pixel_sample = self.pixel00_loc
            + ((i as f64 + offset.x()) * self.delta_u)
            + ((j as f64 + offset.y()) * self.delta_v);
        let ray_origin = self.center;
        let ray_direction = pixel_sample - ray_origin;

        return Ray::new(ray_origin, ray_direction);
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
