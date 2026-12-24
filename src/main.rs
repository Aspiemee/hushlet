#![allow(unused)]

use hushlet::soft_threshold;
use hushlet::haar_pair;

use hound;

fn main() {
    let mut reader = hound::WavReader::open("hushlet-noisy-speech.wav").unwrap();
    let wav_spec = reader.spec();
    let data: Result<Vec<i32>, hound::Error> = reader.samples::<i32>().collect();
    let mut samples =  data.unwrap();

    let mut details: Vec<f32> = Vec::new();

    if samples.len() % 2 != 0 {
        samples.push(0);        
    }

    for i in 0..samples.len() {
        let (approximation, detail) = haar_pair(samples[i * 2 as usize] as f32, samples[i * 2 as usize + 1] as f32);
        details.push(detail);
    }
}