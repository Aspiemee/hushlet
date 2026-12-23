use hushlet::{haar_pair, inverse_haar_pair};

fn main() {
    let (approximation, signal) = haar_pair(4.0, 2.0);

    println!("Approximation: {:.2}", approximation);
    println!("Details: {:.2}", signal);

    let (left, right) = inverse_haar_pair(approximation, signal);

    println!("Signal: {:.2}", left);
    println!("Right: {:.2}", right);
}