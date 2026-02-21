use crate::vec3::Vec3;

pub type Color = Vec3;

pub fn write_color(out: &mut String, pixel_color: Color) {
    let ir: u16 = (256.0 * pixel_color.x()) as u16;
    let ig: u16 = (256.0 * pixel_color.y()) as u16;
    let ib: u16 = (256.0 * pixel_color.z()) as u16;

    out.push_str(&format!("{ir} {ig} {ib}\n"));
}
