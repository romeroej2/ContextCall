use crate::audio::{AudioStream, MicCaptureService};
use async_trait::async_trait;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};
use futures::StreamExt;
use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use tokio::sync::mpsc;

const TARGET_RATE: u32 = 16_000;
const CHUNK_SIZE: usize = 480;

pub struct CpalMicCapture {
    finished: Arc<AtomicBool>,
    audio_level: Arc<Mutex<f32>>,
}

impl CpalMicCapture {
    pub fn new() -> Self {
        Self {
            finished: Arc::new(AtomicBool::new(false)),
            audio_level: Arc::new(Mutex::new(0.0)),
        }
    }

    /// Share an external stop signal as this capture's finished flag.
    /// When the signal fires the CPAL callback drops its sender, closing the
    /// channel so the downstream ReceiverStream ends naturally.
    pub fn with_stop_signal(mut self, signal: Arc<AtomicBool>) -> Self {
        self.finished = signal;
        self
    }

    /// Returns names of all available input devices.
    pub fn available_device_names() -> Vec<String> {
        let host = cpal::default_host();
        host.input_devices()
            .map(|devs| devs.filter_map(|d| d.name().ok()).collect())
            .unwrap_or_default()
    }

    /// Returns the name of the default input device, if any.
    pub fn default_device_name() -> Option<String> {
        cpal::default_host().default_input_device()?.name().ok()
    }
}

impl Default for CpalMicCapture {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MicCaptureService for CpalMicCapture {
    fn audio_level(&self) -> f32 {
        *self.audio_level.lock().unwrap()
    }

    fn buffer_stream_for_device(&self, device_name: Option<&str>) -> AudioStream {
        let (tx, rx) = mpsc::channel::<Vec<f32>>(200);
        let (lifetime, released) = std::sync::mpsc::channel::<()>();
        let name = device_name.map(str::to_owned);
        let capture = Self {
            finished: self.finished.clone(),
            audio_level: self.audio_level.clone(),
        };
        // CPAL streams are !Send. Create and release on the same OS thread,
        // including when the receiver is dropped on cancellation or timeout.
        std::thread::spawn(move || {
            if let Some(_stream) = capture.open_stream(name.as_deref(), tx) {
                let _ = released.recv();
            }
        });
        Box::pin(
            tokio_stream::wrappers::ReceiverStream::new(rx).map(move |samples| {
                let _keep_alive = &lifetime;
                samples
            }),
        )
    }

    async fn is_authorized(&self) -> bool {
        true
    }

    fn finish_stream(&self) {
        self.finished.store(true, Ordering::Relaxed);
    }

    async fn stop(&self) {
        self.finish_stream();
    }
}

impl CpalMicCapture {
    fn open_stream(&self, device_name: Option<&str>, tx: mpsc::Sender<Vec<f32>>) -> Option<Stream> {
        let host = cpal::default_host();

        let device = if let Some(name) = device_name {
            host.input_devices()
                .ok()
                .and_then(|mut devs| devs.find(|d| d.name().ok().as_deref() == Some(name)))
                .or_else(|| host.default_input_device())
        } else {
            host.default_input_device()
        };

        let Some(device) = device else {
            log::error!("No input device available");
            return None;
        };

        let finished = self.finished.clone();
        let level_arc = self.audio_level.clone();

        let Ok(config) = device.default_input_config() else {
            return None;
        };

        let sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        let needs_resample = sample_rate != TARGET_RATE;

        let mut resampler = if needs_resample {
            let sinc_params = SincInterpolationParameters {
                sinc_len: 64,
                f_cutoff: 0.95,
                interpolation: SincInterpolationType::Linear,
                oversampling_factor: 64,
                window: WindowFunction::BlackmanHarris2,
            };
            SincFixedIn::<f32>::new(
                TARGET_RATE as f64 / sample_rate as f64,
                1.0,
                sinc_params,
                CHUNK_SIZE,
                1,
            )
            .ok()
        } else {
            None
        };

        let mut ring: Vec<f32> = Vec::new();
        let err_fn = |err| log::error!("Audio stream error: {}", err);
        // Wrap the sender in an Option so we can drop it (closing the channel)
        // the moment finished fires. Dropping the last sender causes the
        // ReceiverStream to return None, letting the transcriber drain naturally.
        let mut tx_opt: Option<mpsc::Sender<Vec<f32>>> = Some(tx);

        let mut process = move |mono: Vec<f32>| {
            let rms = (mono.iter().map(|s| s * s).sum::<f32>() / mono.len() as f32).sqrt();
            *level_arc.lock().unwrap() = rms;

            if finished.load(Ordering::Relaxed) {
                tx_opt = None; // close the channel
                return;
            }

            let Some(ref tx) = tx_opt else { return };

            if let Some(ref mut resampler) = resampler {
                ring.extend_from_slice(&mono);
                while ring.len() >= CHUNK_SIZE {
                    let chunk: Vec<f32> = ring.drain(..CHUNK_SIZE).collect();
                    if let Ok(out) = resampler.process(&[chunk], None) {
                        if let Some(ch) = out.into_iter().next() {
                            if !ch.is_empty() {
                                tx.try_send(ch).ok();
                            }
                        }
                    }
                }
            } else {
                tx.try_send(mono).ok();
            }
        };

        let stream_result = match config.sample_format() {
            SampleFormat::F32 => device.build_input_stream(
                &config.into(),
                move |data: &[f32], _: &_| {
                    let mono: Vec<f32> = data
                        .chunks(channels)
                        .map(|c| c.iter().sum::<f32>() / c.len() as f32)
                        .collect();
                    process(mono);
                },
                err_fn,
                None,
            ),
            SampleFormat::I16 => {
                let mut process2 = process;
                device.build_input_stream(
                    &config.into(),
                    move |data: &[i16], _: &_| {
                        let mono: Vec<f32> = data
                            .chunks(channels)
                            .map(|c| {
                                c.iter().map(|&s| s as f32 / 32768.0).sum::<f32>() / c.len() as f32
                            })
                            .collect();
                        process2(mono);
                    },
                    err_fn,
                    None,
                )
            }
            SampleFormat::U16 => {
                let mut process3 = process;
                device.build_input_stream(
                    &config.into(),
                    move |data: &[u16], _: &_| {
                        let mono: Vec<f32> = data
                            .chunks(channels)
                            .map(|c| {
                                c.iter()
                                    .map(|&s| (s as f32 - 32768.0) / 32768.0)
                                    .sum::<f32>()
                                    / c.len() as f32
                            })
                            .collect();
                        process3(mono);
                    },
                    err_fn,
                    None,
                )
            }
            fmt => {
                log::error!("Unsupported sample format: {:?}", fmt);
                return None;
            }
        };

        let stream = stream_result
            .map_err(|e| log::error!("Failed to build mic stream: {e}"))
            .ok()?;
        stream
            .play()
            .map_err(|e| log::error!("Failed to start mic stream: {e}"))
            .ok()?;
        Some(stream)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_available_devices() {
        let devices = CpalMicCapture::available_device_names();
        println!("Available mic devices: {:?}", devices);
    }

    #[test]
    fn default_device_name_is_some_or_none() {
        let name = CpalMicCapture::default_device_name();
        println!("Default device: {:?}", name);
    }
}
