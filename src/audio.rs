use cpal::{
    SampleFormat, Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

pub fn init_audio() -> Option<Stream> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .expect("no output device available");
    let supported_config = device
        .default_output_config()
        .expect("error while querying configs");

    if supported_config.sample_format() != SampleFormat::F32 {
        println!("Sample format not F32!");
        return None;
    }

    let sample_rate = supported_config.sample_rate() as f64;
    let channel_count = supported_config.channels() as usize;
    let mut next_value = 0.0;

    if let Ok(stream) = device.build_output_stream(
        supported_config.config(),
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {},
        move |err| println!("Error building output stream: {err}"),
        None,
    ) {
        // start the stream
        if let Ok(_result) = stream.play() {
            Some(stream)
        } else {
            println!("Could not start playing");
            None
        }
    } else {
        println!("Could not build output stream");
        None
    }
}
