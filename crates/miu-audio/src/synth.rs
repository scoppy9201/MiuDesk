use std::f32::consts::{PI, TAU};

use crate::Sound;

pub const SAMPLE_RATE: u32 = 44_100;

/// Bộ cộng hưởng hai cực, mô phỏng một formant của khoang miệng.
#[derive(Default)]
struct Resonator {
    y1: f32,
    y2: f32,
}

impl Resonator {
    fn step(&mut self, x: f32, freq: f32, bandwidth: f32) -> f32 {
        let sr = SAMPLE_RATE as f32;
        let r = (-PI * bandwidth / sr).exp();
        let a1 = 2.0 * r * (TAU * freq / sr).cos();
        let a2 = -r * r;
        let y = x * (1.0 - r) + a1 * self.y1 + a2 * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// Đường cong mượt qua các điểm (t, giá trị) với t tăng dần trong 0..1.
fn curve(points: &[(f32, f32)], t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    for w in points.windows(2) {
        let ((t0, v0), (t1, v1)) = (w[0], w[1]);
        if t <= t1 {
            let k = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            return v0 + (v1 - v0) * k;
        }
    }
    points.last().map_or(0.0, |p| p.1)
}

struct Voice<'a> {
    seconds: f32,
    pitch: &'a [(f32, f32)],
    f1: &'a [(f32, f32)],
    f2: &'a [(f32, f32)],
    envelope: &'a [(f32, f32)],
    /// Lượng hơi thở (nhiễu) trộn vào, 0..1.
    breath: f32,
    /// Rung biên độ (Hz, độ sâu) cho tiếng "rrr".
    trill: (f32, f32),
    gain: f32,
}

fn render(v: &Voice) -> Vec<f32> {
    let n = (v.seconds * SAMPLE_RATE as f32) as usize;
    let sr = SAMPLE_RATE as f32;
    let (mut phase, mut out) = (0.0f32, Vec::with_capacity(n));
    let (mut r1, mut r2, mut r3) = (
        Resonator::default(),
        Resonator::default(),
        Resonator::default(),
    );
    let mut noise = Noise(0x1234_5678);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let time = i as f32 / sr;
        let vibrato = 1.0 + 0.012 * (TAU * 6.0 * time).sin();
        let f0 = curve(v.pitch, t) * vibrato;
        phase = (phase + f0 / sr).fract();
        // Nguồn thanh quản: răng cưa mềm cộng hơi thở.
        let saw = 2.0 * phase - 1.0;
        let source = saw * (1.0 - v.breath) + noise.next() * v.breath;
        let formants = r1.step(source, curve(v.f1, t), 110.0) * 1.0
            + r2.step(source, curve(v.f2, t), 160.0) * 0.55
            + r3.step(source, 3200.0, 300.0) * 0.2;
        let trill = 1.0 - v.trill.1 * (0.5 + 0.5 * (TAU * v.trill.0 * time).sin());
        out.push(formants * curve(v.envelope, t) * trill);
    }
    normalize(&mut out, v.gain);
    out
}

fn normalize(buf: &mut [f32], gain: f32) {
    let peak = buf.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak > 0.0 {
        let k = gain / peak;
        buf.iter_mut().for_each(|s| *s *= k);
    }
}

/// Tổng hợp một tiếng mèo ở `SAMPLE_RATE`, mono, giá trị trong -1..1.
pub fn synth(sound: Sound) -> Vec<f32> {
    let fade = [(0.0, 0.0), (0.08, 1.0), (0.7, 0.9), (1.0, 0.0)];
    match sound {
        // "mi-ao": cao dần rồi hạ, nguyên âm i → a → u.
        Sound::Meow => render(&Voice {
            seconds: 0.62,
            pitch: &[(0.0, 540.0), (0.35, 820.0), (0.75, 640.0), (1.0, 500.0)],
            f1: &[(0.0, 550.0), (0.4, 1000.0), (1.0, 650.0)],
            f2: &[(0.0, 2200.0), (0.4, 1550.0), (1.0, 1000.0)],
            envelope: &fade,
            breath: 0.08,
            trill: (0.0, 0.0),
            gain: 0.7,
        }),
        Sound::Mew => render(&Voice {
            seconds: 0.26,
            pitch: &[(0.0, 900.0), (0.3, 1150.0), (1.0, 950.0)],
            f1: &[(0.0, 800.0), (1.0, 900.0)],
            f2: &[(0.0, 2000.0), (1.0, 1700.0)],
            envelope: &[(0.0, 0.0), (0.1, 1.0), (0.6, 0.8), (1.0, 0.0)],
            breath: 0.1,
            trill: (0.0, 0.0),
            gain: 0.6,
        }),
        Sound::Chirp => render(&Voice {
            seconds: 0.24,
            pitch: &[(0.0, 470.0), (0.7, 760.0), (1.0, 720.0)],
            f1: &[(0.0, 600.0), (1.0, 850.0)],
            f2: &[(0.0, 1300.0), (1.0, 1700.0)],
            envelope: &[(0.0, 0.0), (0.15, 1.0), (0.8, 0.8), (1.0, 0.0)],
            breath: 0.06,
            trill: (38.0, 0.55),
            gain: 0.55,
        }),
        Sound::Yawn => render(&Voice {
            seconds: 1.1,
            pitch: &[(0.0, 430.0), (0.3, 470.0), (1.0, 250.0)],
            f1: &[(0.0, 850.0), (0.6, 750.0), (1.0, 450.0)],
            f2: &[(0.0, 1300.0), (1.0, 800.0)],
            envelope: &[(0.0, 0.0), (0.2, 0.9), (0.6, 0.7), (1.0, 0.0)],
            breath: 0.4,
            trill: (0.0, 0.0),
            gain: 0.4,
        }),
    }
}

/// Một chu kỳ gừ gừ (hít vào rồi thở ra) dài khoảng 2 giây, nối đầu đuôi liền để lặp.
pub fn purr_loop() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (2.0 * sr) as usize;
    let mut noise = Noise(0x0bad_cafe);
    let (mut lp, mut out) = (0.0f32, Vec::with_capacity(n));
    let rate = 26.0; // nhịp rung của thanh quản mèo, Hz
    let cutoff = 1.0 - (-TAU * 260.0 / sr).exp();
    for i in 0..n {
        let time = i as f32 / sr;
        let t = i as f32 / n as f32;
        lp += (noise.next() - lp) * cutoff;
        let pulse = (PI * rate * time).sin().abs().powi(6);
        let body = (TAU * rate * time).sin() * 0.25;
        // Hít vào nhẹ hơn thở ra, có khoảng lặng ngắn giữa hai nhịp.
        let breath = curve(
            &[
                (0.0, 0.0),
                (0.05, 0.55),
                (0.42, 0.55),
                (0.48, 0.0),
                (0.53, 1.0),
                (0.94, 0.9),
                (1.0, 0.0),
            ],
            t,
        );
        out.push((lp * 3.0 * pulse + body * pulse) * breath);
    }
    normalize(&mut out, 0.35);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(buf: &[f32]) -> f32 {
        (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt()
    }

    #[test]
    fn every_sound_is_audible_bounded_and_fades_out() {
        for sound in Sound::ALL {
            let buf = synth(sound);
            assert!(buf.len() > SAMPLE_RATE as usize / 10, "{sound:?} quá ngắn");
            assert!(
                buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0),
                "{sound:?} vượt biên"
            );
            assert!(rms(&buf) > 0.03, "{sound:?} gần như im lặng");
            let tail = &buf[buf.len() - 64..];
            assert!(
                tail.iter().all(|s| s.abs() < 0.05),
                "{sound:?} bị cắt cụt ở cuối"
            );
        }
    }

    #[test]
    fn synthesis_is_deterministic() {
        assert_eq!(synth(Sound::Meow), synth(Sound::Meow));
    }

    #[test]
    fn purr_loops_without_a_click() {
        let buf = purr_loop();
        assert_eq!(buf.len(), 2 * SAMPLE_RATE as usize);
        assert!(rms(&buf) > 0.01);
        let (first, last) = (buf[0], buf[buf.len() - 1]);
        assert!(
            first.abs() < 0.01 && last.abs() < 0.01,
            "đầu/cuối phải êm để lặp"
        );
    }

    #[test]
    fn curve_interpolates_between_points() {
        let pts = [(0.0, 0.0), (1.0, 10.0)];
        assert_eq!(curve(&pts, 0.0), 0.0);
        assert_eq!(curve(&pts, 1.0), 10.0);
        assert!((curve(&pts, 0.5) - 5.0).abs() < 1e-4);
    }
}
