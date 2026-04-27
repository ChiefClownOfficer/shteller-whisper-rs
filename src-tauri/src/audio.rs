//! 16 kHz mono i16 audio recorder via cpal.
//! `Recorder::start()` opens default input device, downsamples to 16k mono on stop.
use anyhow::{anyhow, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use parking_lot::Mutex;
use std::sync::Arc;

pub struct Recorder {
    samples: Arc<Mutex<Vec<i16>>>,
    stream: Option<cpal::Stream>,
    input_sample_rate: u32,
    input_channels: u16,
}

impl Recorder {
    pub fn new() -> Self {
        Self {
            samples: Arc::new(Mutex::new(Vec::new())),
            stream: None,
            input_sample_rate: 0,
            input_channels: 1,
        }
    }

    pub fn start(&mut self) -> Result<()> {
        // Reset
        self.samples.lock().clear();
        self.stream.take();

        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| anyhow!("no default input device"))?;
        let config = device.default_input_config()?;
        self.input_sample_rate = config.sample_rate().0;
        self.input_channels = config.channels();

        let buf = self.samples.clone();
        let channels = self.input_channels;
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_input_stream(
                &config.into(),
                move |data: &[f32], _| {
                    let mut g = buf.lock();
                    g.extend(data.chunks(channels as usize).map(|c| {
                        let m: f32 = c.iter().sum::<f32>() / channels as f32;
                        (m.clamp(-1.0, 1.0) * i16::MAX as f32) as i16
                    }));
                },
                |e| eprintln!("audio err: {}", e),
                None,
            )?,
            cpal::SampleFormat::I16 => device.build_input_stream(
                &config.into(),
                move |data: &[i16], _| {
                    let mut g = buf.lock();
                    g.extend(data.chunks(channels as usize).map(|c| {
                        let s: i32 = c.iter().map(|x| *x as i32).sum::<i32>() / channels as i32;
                        s as i16
                    }));
                },
                |e| eprintln!("audio err: {}", e),
                None,
            )?,
            cpal::SampleFormat::U16 => device.build_input_stream(
                &config.into(),
                move |data: &[u16], _| {
                    let mut g = buf.lock();
                    g.extend(data.chunks(channels as usize).map(|c| {
                        let s: i32 = c
                            .iter()
                            .map(|x| (*x as i32) - 32768)
                            .sum::<i32>()
                            / channels as i32;
                        s as i16
                    }));
                },
                |e| eprintln!("audio err: {}", e),
                None,
            )?,
            other => return Err(anyhow!("unsupported sample fmt {:?}", other)),
        };
        stream.play()?;
        self.stream = Some(stream);
        Ok(())
    }

    pub fn stop_to_wav_bytes(&mut self) -> Result<Vec<u8>> {
        // Drop stream to flush
        self.stream.take();
        let raw = std::mem::take(&mut *self.samples.lock());
        if raw.is_empty() {
            return Err(anyhow!("no audio captured"));
        }
        let in_rate = self.input_sample_rate.max(1);
        let resampled = resample_linear(&raw, in_rate, 16000);

        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 16000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut writer = hound::WavWriter::new(&mut buf, spec)?;
            for s in resampled {
                writer.write_sample(s)?;
            }
            writer.finalize()?;
        }
        Ok(buf.into_inner())
    }
}

fn resample_linear(input: &[i16], in_rate: u32, out_rate: u32) -> Vec<i16> {
    if in_rate == out_rate || input.is_empty() {
        return input.to_vec();
    }
    let ratio = in_rate as f64 / out_rate as f64;
    let out_len = (input.len() as f64 / ratio).ceil() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src = i as f64 * ratio;
        let lo = src.floor() as usize;
        let hi = (lo + 1).min(input.len() - 1);
        let frac = src - lo as f64;
        let v = input[lo] as f64 * (1.0 - frac) + input[hi] as f64 * frac;
        out.push(v.round().clamp(i16::MIN as f64, i16::MAX as f64) as i16);
    }
    out
}
