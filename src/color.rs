use image::ImageBuffer;

use crate::interval::Interval;
use crate::vec3::Vec3;

pub type Color = Vec3;

fn linear_to_gamma(linear_component: f64) -> f64 {
    linear_component.sqrt()
}

pub fn write_color(img: &mut ImageBuffer<image::Rgb<u8>, Vec<u8>>, pixel_color: Color, i: u32, j: u32) {
    let r = pixel_color.x();
    let g = pixel_color.y();
    let b = pixel_color.z();

    let r = linear_to_gamma(r);
    let g = linear_to_gamma(g);
    let b = linear_to_gamma(b);

    const INTENSITY: Interval = Interval { min: 0.0, max: 1.0 };
    let ir: u8 = (255.0 * INTENSITY.clamp(r)) as u8;
    let ig: u8 = (255.0 * INTENSITY.clamp(g)) as u8;
    let ib: u8 = (255.0 * INTENSITY.clamp(b)) as u8;

    img.put_pixel(i, j, image::Rgb([ir, ig, ib]));
}
