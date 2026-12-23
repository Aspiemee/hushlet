use std::f32::consts::FRAC_1_SQRT_2;

pub fn haar_pair(left: f32, right: f32) -> (f32, f32) {
    let approximation = (left + right) * FRAC_1_SQRT_2;
    let details = (left - right) * FRAC_1_SQRT_2;

    (approximation, details)
} 

pub fn inverse_haar_pair(approximation: f32, signal: f32) -> (f32, f32) {
    let left = (approximation + signal) * FRAC_1_SQRT_2;
    let right = (approximation - signal) * FRAC_1_SQRT_2;

    (left, right)
}