pub fn read_wav(filename: &str) -> Result<Vec<i32>, hound::Error> {
    let mut reader = hound::WavReader::open(filename)?;
    let data: Result<Vec<i32>, hound::Error> = reader.samples::<i32>().collect();
    data
}

pub fn write_wav(filename: &str, samples: &[i32], spec: hound::WavSpec) -> Result<(), hound::Error> {
    let mut writer = hound::WavWriter::create(filename, spec)?;
    for sample in samples {
        writer.write_sample(*sample)?;
    }
    writer.finalize()?;
    Ok(())
}

pub fn get_wav_spec(filename: &str) -> Result<hound::WavSpec, hound::Error> {
    let reader = hound::WavReader::open(filename)?;
    Ok(reader.spec())
}