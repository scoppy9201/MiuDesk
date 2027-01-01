use std::collections::HashMap;

use rodio::buffer::SamplesBuffer;
use rodio::{OutputStream, OutputStreamBuilder, Sink, Source};

use crate::{SAMPLE_RATE, Sound, Voice, purr_voice, synth_voice};

/// Trình phát âm thanh. Nếu máy không có thiết bị âm thanh, `Player::new` trả lỗi
/// và ứng dụng vẫn chạy bình thường, chỉ không có tiếng.
pub struct Player {
    _stream: OutputStream,
    sfx: Sink,
    purr: Sink,
    sounds: HashMap<Sound, Vec<f32>>,
    muted: bool,
    volume: f32,
    voice: Voice,
}

fn voice_sounds(voice: Voice) -> HashMap<Sound, Vec<f32>> {
    Sound::ALL
        .iter()
        .map(|&s| (s, synth_voice(voice, s)))
        .collect()
}

impl Player {
    pub fn new(volume: f32) -> Result<Self, String> {
        let mut stream = OutputStreamBuilder::open_default_stream().map_err(|e| e.to_string())?;
        stream.log_on_drop(false);
        let sfx = Sink::connect_new(stream.mixer());
        let purr = Sink::connect_new(stream.mixer());
        purr.append(SamplesBuffer::new(1, SAMPLE_RATE, purr_voice(Voice::Cat)).repeat_infinite());
        purr.pause();
        let sounds = voice_sounds(Voice::Cat);
        let mut player = Self {
            _stream: stream,
            sfx,
            purr,
            sounds,
            muted: false,
            volume: 0.0,
            voice: Voice::Cat,
        };
        player.set_volume(volume);
        Ok(player)
    }

    /// Phát một tiếng; bỏ qua nếu đang tắt tiếng hoặc tiếng trước chưa xong.
    pub fn play(&self, sound: Sound) {
        if self.muted || !self.sfx.empty() {
            return;
        }
        if let Some(buf) = self.sounds.get(&sound) {
            self.sfx
                .append(SamplesBuffer::new(1, SAMPLE_RATE, buf.clone()));
        }
    }

    /// Đổi giọng theo loài; tổng hợp lại các tiếng chỉ khi giọng thật sự đổi.
    pub fn set_voice(&mut self, voice: Voice) {
        if voice != self.voice {
            self.voice = voice;
            self.sounds = voice_sounds(voice);
            // Thay vòng gừ gừ theo loài, giữ nguyên trạng thái đang phát hay dừng.
            let paused = self.purr.is_paused();
            self.purr.clear();
            self.purr
                .append(SamplesBuffer::new(1, SAMPLE_RATE, purr_voice(voice)).repeat_infinite());
            if paused {
                self.purr.pause();
            } else {
                self.purr.play();
            }
        }
    }

    pub fn set_purring(&self, on: bool) {
        if on && !self.muted {
            self.purr.play();
        } else {
            self.purr.pause();
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        if muted {
            self.purr.pause();
            self.sfx.clear();
            self.sfx.play();
        }
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        self.sfx.set_volume(self.volume);
        self.purr.set_volume(self.volume * 0.6);
    }
}
