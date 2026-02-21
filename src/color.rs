use crate::interval::Interval;
use crate::vec3::Vec3;

pub type Color = Vec3;

pub fn write_color(out: &mut String, pixel_color: Color) {
    let r = pixel_color.x();
    let g = pixel_color.y();
    let b = pixel_color.z();

    const intensity: Interval = Interval { min: 0.0, max: 1.0 };
    let ir: u16 = (256.0 * intensity.clamp(r)) as u16;
    let ig: u16 = (256.0 * intensity.clamp(g)) as u16;
    let ib: u16 = (256.0 * intensity.clamp(b)) as u16;

    out.push_str(&format!("{ir} {ig} {ib}\n"));
}
