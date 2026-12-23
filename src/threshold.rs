pub fn hard_threshold(data: &mut [f32], threshold: f32) {
    for value in data {
        if value.abs() < threshold {
            *value = 0f32;
        } 
    }
} 

pub fn soft_threshold(data: &mut [f32], threshold: f32) {
    for value in data {
        if value.abs() < threshold {
            *value = 0f32;
        } else {
            *value -= threshold * value.signum();
        }
    }
}