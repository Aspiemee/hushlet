use hushlet::{haar_pair, inverse_haar_pair};
use hushlet::hard_threshold;
use hushlet::soft_threshold;

fn main() {
    let mut data: [f32; 4] = [1.0, -1.9, 0.5, 3.0];
    soft_threshold(&mut data, 1.5);

    dbg!(data);
}