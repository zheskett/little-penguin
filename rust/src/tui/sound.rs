use std::{io::Cursor, ops::Index};

use rodio::{DeviceSinkBuilder, MixerDeviceSink};

#[derive(Debug)]
pub enum AppSound {
    Move,
    Capture,
}

impl<T> Index<AppSound> for [T] {
    type Output = T;

    fn index(&self, index: AppSound) -> &Self::Output {
        &self[index as usize]
    }
}

impl AppSound {
    pub fn source(self) -> &'static [u8] {
        match self {
            AppSound::Move => include_bytes!("../../../assets/capture.wav"),
            AppSound::Capture => include_bytes!("../../../assets/wood_block.wav"),
        }
    }
}

#[derive(Debug)]
pub struct SoundHandler {
    rodio_handle: MixerDeviceSink,
}

impl Default for SoundHandler {
    fn default() -> Self {
        Self {
            rodio_handle: DeviceSinkBuilder::from_default_device()
                .expect("open rodio handle 1")
                .with_buffer_size(rodio::cpal::BufferSize::Fixed(512))
                .open_sink_or_fallback()
                .expect("open rodio handle 2"),
        }
    }
}

impl SoundHandler {
    pub fn play_sound(&self, sound: AppSound) {
        rodio::play(self.rodio_handle.mixer(), Cursor::new(sound.source()))
            .unwrap()
            .detach();
    }
}
