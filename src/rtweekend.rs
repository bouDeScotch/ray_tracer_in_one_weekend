use crate::interval::Interval;
use rand::rngs::SmallRng;
use rand::{SeedableRng, Rng};
use std::cell::RefCell;


thread_local! {
    static RNG: RefCell<SmallRng> = RefCell::new(SmallRng::from_entropy());
}


// Constants
pub const INFINITY: f64 = f64::INFINITY;
pub const PI: f64 = 3.1415926535897932385;

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

pub fn random_f64() -> f64 {
    RNG.with(|rng| rng.borrow_mut().r#gen())
}

pub fn random_f64_interval(interval: Interval) -> f64 {
    interval.min + interval.size() * random_f64()
}

pub fn random_f64_range(min: f64, max: f64) -> f64 {
    min + (max - min) * random_f64()
}

pub fn gaussian_sample(std_dev: f64) -> f64 {
    let u1 = random_f64();
    let u2 = random_f64();
    (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos() * std_dev
}
