use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::time::{Duration, Instant};

use rodio::buffer::SamplesBuffer;
use rodio::{OutputStream, OutputStreamBuilder, Sink, Source};

use crate::{SAMPLE_RATE, Sound, Voice, purr_voice, synth_voice};

/// Im lặng chừng này thì đóng thiết bị âm thanh: bộ trộn của hệ điều hành thôi chạy,
/// bớt một luồng và bộ đệm. Tiếng kế tiếp mở lại, chậm hơn một chút không đáng kể.
const REST_AFTER: Duration = Duration::from_secs(20);

/// Trình phát âm thanh. Nếu máy không có thiết bị âm thanh, `Player::new` trả lỗi
/// và ứng dụng vẫn chạy bình thường, chỉ không có tiếng.
pub struct Player {
    out: RefCell<Option<Output>>,
    sounds: HashMap<Sound, Vec<f32>>,
    purr: Vec<f32>,
    purring: Cell<bool>,
    last_sound: Cell<Instant>,
    muted: bool,
    volume: f32,
    voice: Voice,
}

/// Thiết bị âm thanh đang mở, với một kênh cho tiếng ngắn và một kênh gừ gừ lặp lại.
struct Output {
    _stream: OutputStream,
    sfx: Sink,
    purr: Sink,
}

impl Output {
    fn open(purr: &[f32], volume: f32) -> Result<Self, String> {
        let mut stream = OutputStreamBuilder::open_default_stream().map_err(|e| e.to_string())?;
        stream.log_on_drop(false);
        let sfx = Sink::connect_new(stream.mixer());
        let purr_sink = Sink::connect_new(stream.mixer());
        purr_sink.append(SamplesBuffer::new(1, SAMPLE_RATE, purr.to_vec()).repeat_infinite());
        purr_sink.pause();
        let out = Self {
            _stream: stream,
            sfx,
            purr: purr_sink,
        };
        out.set_volume(volume);
        Ok(out)
    }

    fn set_volume(&self, volume: f32) {
        self.sfx.set_volume(volume);
        self.purr.set_volume(volume * 0.6);
    }

    fn quiet(&self) -> bool {
        self.sfx.empty() && self.purr.is_paused()
    }
}

fn voice_sounds(voice: Voice) -> HashMap<Sound, Vec<f32>> {
    Sound::ALL
        .iter()
        .map(|&s| (s, synth_voice(voice, s)))
        .collect()
}

impl Player {
    pub fn new(volume: f32) -> Result<Self, String> {
        let volume = volume.clamp(0.0, 1.0);
        let purr = purr_voice(Voice::Cat);
        // Mở thử ngay để biết máy có thiết bị âm thanh không.
        let out = Output::open(&purr, volume)?;
        Ok(Self {
            out: RefCell::new(Some(out)),
            sounds: voice_sounds(Voice::Cat),
            purr,
            purring: Cell::new(false),
            last_sound: Cell::new(Instant::now()),
            muted: false,
            volume,
            voice: Voice::Cat,
        })
    }

    /// Chạy `f` với thiết bị âm thanh, mở lại nếu đang nghỉ.
    fn with_output(&self, f: impl FnOnce(&Output)) {
        let mut out = self.out.borrow_mut();
        if out.is_none() {
            match Output::open(&self.purr, self.volume) {
                Ok(o) => *out = Some(o),
                // Thiết bị vừa bị rút hay bận: bỏ qua tiếng này, lần sau thử lại.
                Err(_) => return,
            }
        }
        if let Some(o) = out.as_ref() {
            f(o);
        }
        self.last_sound.set(Instant::now());
    }

    /// Phát một tiếng; bỏ qua nếu đang tắt tiếng hoặc tiếng trước chưa xong.
    pub fn play(&self, sound: Sound) {
        if self.muted {
            return;
        }
        let Some(buf) = self.sounds.get(&sound) else {
            return;
        };
        self.with_output(|o| {
            if o.sfx.empty() {
                o.sfx
                    .append(SamplesBuffer::new(1, SAMPLE_RATE, buf.clone()));
            }
        });
    }

    /// Đổi giọng theo loài; tổng hợp lại các tiếng chỉ khi giọng thật sự đổi.
    pub fn set_voice(&mut self, voice: Voice) {
        if voice == self.voice {
            return;
        }
        self.voice = voice;
        self.sounds = voice_sounds(voice);
        self.purr = purr_voice(voice);
        // Thay vòng gừ gừ theo loài, giữ nguyên trạng thái đang phát hay dừng.
        if let Some(o) = self.out.borrow().as_ref() {
            let paused = o.purr.is_paused();
            o.purr.clear();
            o.purr
                .append(SamplesBuffer::new(1, SAMPLE_RATE, self.purr.clone()).repeat_infinite());
            if paused {
                o.purr.pause();
            } else {
                o.purr.play();
            }
        }
    }

    pub fn set_purring(&self, on: bool) {
        let on = on && !self.muted;
        if on == self.purring.get() {
            if on {
                self.last_sound.set(Instant::now());
            }
            return;
        }
        self.purring.set(on);
        if on {
            self.with_output(|o| o.purr.play());
        } else if let Some(o) = self.out.borrow().as_ref() {
            o.purr.pause();
        }
    }

    /// Gọi mỗi khung hình: im lặng đủ lâu thì đóng thiết bị âm thanh.
    pub fn rest(&self) {
        let idle = self.last_sound.get().elapsed() >= REST_AFTER;
        let mut out = self.out.borrow_mut();
        if idle && out.as_ref().is_some_and(Output::quiet) {
            *out = None;
        }
    }

    /// Thiết bị âm thanh có đang mở không.
    pub fn is_open(&self) -> bool {
        self.out.borrow().is_some()
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        if muted {
            self.purring.set(false);
            // Tắt tiếng thì đóng luôn thiết bị, không đợi.
            *self.out.borrow_mut() = None;
        }
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(o) = self.out.borrow().as_ref() {
            o.set_volume(self.volume);
        }
    }
}
