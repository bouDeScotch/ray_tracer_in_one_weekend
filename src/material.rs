use crate::{color::Color, hittable::{self, HitRecord}, ray::Ray};

pub trait Material {
    fn scatter(r_in: &Ray, rec: HitRecord, attenuation: Color, scattered: &Ray) -> bool;
}