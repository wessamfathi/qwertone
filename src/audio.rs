use std::f32::consts::PI;

use cpal::{
    SampleFormat, Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

pub fn init_audio() -> Option<Stream> {
    let host = cpal::default_host();
    let Some(device) = host.default_output_device() else {
        println!("no output device available");
        return None;
    };

    let Ok(supported_config) = device.default_output_config() else {
        println!("error while querying configs");
        return None;
    };

    if supported_config.sample_format() != SampleFormat::F32 {
        println!("Sample format not F32!");
        return None;
    }

    let sample_rate = supported_config.sample_rate() as f32;
    let channel_count = supported_config.channels() as usize;
    let mut position = 0.0;

    match device.build_output_stream(
        supported_config.config(),
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            for chunk in data.chunks_mut(channel_count) {
                let sin_val = f32::sin(position * 2.0 * PI);

                for elem in chunk.iter_mut() {
                    *elem = sin_val * 0.1;
                }

                position += 440.0 / sample_rate;

                if position >= 1.0 {
                    position -= 1.0;
                }
            }
        },
        move |err| println!("Error while stream is running: {err}"),
        None,
    ) {
        Ok(stream) => {
            // start the stream
            match stream.play() {
                Ok(()) => Some(stream),
                Err(err) => {
                    println!("Could not start playing: {err}");
                    None
                }
            }
        }
        Err(err) => {
            println!("Could not build output stream: {err}");
            None
        }
    }
}
