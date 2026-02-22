use crate::interval::Interval;
use crate::vec3::Vec3;
use std::fmt::Write;

pub type Color = Vec3;

fn linear_to_gamma(linear_component: f64) -> f64 {
    linear_component.sqrt()
}

pub fn write_color(out: &mut String, pixel_color: Color) {
    let r = pixel_color.x();
    let g = pixel_color.y();
    let b = pixel_color.z();

    let r = linear_to_gamma(r);
    let g = linear_to_gamma(g);
    let b = linear_to_gamma(b);

    const INTENSITY: Interval = Interval { min: 0.0, max: 1.0 };
    let ir: u16 = (256.0 * INTENSITY.clamp(r)) as u16;
    let ig: u16 = (256.0 * INTENSITY.clamp(g)) as u16;
    let ib: u16 = (256.0 * INTENSITY.clamp(b)) as u16;

    write!(out, "{ir} {ig} {ib}\n").unwrap();
}
