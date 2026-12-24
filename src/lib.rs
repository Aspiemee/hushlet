mod haar; 
mod threshold;
mod wav;

pub use haar::{haar_pair, inverse_haar_pair};
pub use threshold::{hard_threshold, soft_threshold};
pub use wav::{read_wav, write_wav, get_wav_spec};