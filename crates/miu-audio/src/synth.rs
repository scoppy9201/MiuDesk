use std::f32::consts::{PI, TAU};

use crate::{Sound, Voice};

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

struct Tone<'a> {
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

impl Tone<'_> {
    /// Tiếng ngắn một âm: cao độ đi từ `from` tới `to`, formant cố định.
    fn short(seconds: f32, pitch: &[(f32, f32)], f1: f32, f2: f32, breath: f32) -> Vec<f32> {
        render(
            &Tone {
                seconds,
                pitch,
                f1: &[(0.0, f1), (1.0, f1)],
                f2: &[(0.0, f2), (1.0, f2)],
                envelope: &[(0.0, 0.0), (0.06, 1.0), (0.45, 0.75), (1.0, 0.0)],
                breath,
                trill: (0.0, 0.0),
                gain: 0.6,
            },
            1.0,
        )
    }
}

/// Nối các tiếng, chèn khoảng lặng `gap` giây giữa chúng.
fn join(parts: &[Vec<f32>], gap: f32) -> Vec<f32> {
    let silence = vec![0.0; (gap * SAMPLE_RATE as f32) as usize];
    let mut out = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            out.extend_from_slice(&silence);
        }
        out.extend_from_slice(p);
    }
    out
}

fn render(v: &Tone, pitch_scale: f32) -> Vec<f32> {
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
        let f0 = curve(v.pitch, t) * vibrato * pitch_scale;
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
    cat(sound, 1.0)
}

/// Một loạt tiếng nhiễu ngắn qua bộ cộng hưởng: mỗi tiếng là (dài, tần số, độ rộng dải,
/// mức), cách nhau `gap` giây, tắt theo luỹ thừa `decay`. Nền của các tiếng ăn.
fn bursts(seed: u32, hits: &[(f32, f32, f32, f32)], gap: f32, decay: i32, gain: f32) -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let mut noise = Noise(seed);
    let mut out = Vec::new();
    for (i, &(len, freq, bandwidth, level)) in hits.iter().enumerate() {
        if i > 0 {
            out.extend(std::iter::repeat_n(0.0, (gap * sr) as usize));
        }
        let mut r = Resonator::default();
        let n = (len * sr) as usize;
        for k in 0..n {
            let t = k as f32 / n as f32;
            let env = (1.0 - t).powi(decay) * level;
            out.push(r.step(noise.next(), freq, bandwidth) * env);
        }
    }
    normalize(&mut out, gain);
    out
}

/// Tiếng cắn cà rốt: ba tiếng tách giòn ngắn rồi một tiếng nhai nhỏ, như nhiễu qua
/// bộ cộng hưởng cao, tắt rất nhanh.
fn crunch() -> Vec<f32> {
    let hits = [
        (0.03, 2600.0, 900.0, 1.0),
        (0.025, 3400.0, 900.0, 0.7),
        (0.035, 2200.0, 900.0, 0.85),
        (0.05, 1500.0, 900.0, 0.35),
    ];
    bursts(0x2468_ace1, &hits, 0.035, 3, 0.45)
}

/// Nhai cá khô "nhóp nhép": tiếng ướt, dải rộng ở tần số giữa, nhịp chậm, tắt mềm.
fn nibble() -> Vec<f32> {
    let hits = [
        (0.07, 1100.0, 500.0, 1.0),
        (0.06, 800.0, 450.0, 0.8),
        (0.08, 1300.0, 550.0, 0.9),
        (0.07, 700.0, 400.0, 0.6),
    ];
    bursts(0x51ab_0f15, &hits, 0.055, 2, 0.4)
}

/// Gặm xương "rộp rộp": trầm hơn cà rốt, tiếng chắc, có độ vang của xương cứng.
fn gnaw() -> Vec<f32> {
    let hits = [
        (0.05, 900.0, 350.0, 1.0),
        (0.045, 650.0, 300.0, 0.85),
        (0.06, 1100.0, 400.0, 0.9),
    ];
    let mut out = bursts(0x0b0e_5eed, &hits, 0.08, 3, 0.5);
    // Một tiếng "cộc" trầm khi răng nghiến vào xương.
    let sr = SAMPLE_RATE as f32;
    let n = (0.05 * sr) as usize;
    for k in 0..n.min(out.len()) {
        let t = k as f32 / n as f32;
        out[k] += (TAU * 180.0 * k as f32 / sr).sin() * (1.0 - t).powi(3) * 0.3;
    }
    normalize(&mut out, 0.5);
    out
}

/// Liếm mật ong "chùn chụt": hai tiếng chụt, cao độ tụt nhanh, lẫn chút nhiễu ướt.
fn lick() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let smack = |seed: u32, from: f32, to: f32| {
        let n = (0.06 * sr) as usize;
        let mut noise = Noise(seed);
        let mut r = Resonator::default();
        let mut phase = 0.0f32;
        (0..n)
            .map(|k| {
                let t = k as f32 / n as f32;
                phase = (phase + (from + (to - from) * t.sqrt()) / sr).fract();
                let wet = r.step(noise.next(), 1400.0, 700.0) * 2.0;
                ((TAU * phase).sin() + wet) * (1.0 - t).powi(3) * (t * 40.0).min(1.0)
            })
            .collect::<Vec<f32>>()
    };
    let mut out = join(
        &[
            smack(0x11c4_0001, 1500.0, 500.0),
            smack(0x11c4_0002, 1700.0, 600.0),
        ],
        0.09,
    );
    normalize(&mut out, 0.4);
    out
}

/// Nhai tre "rắc rắc": tràng tiếng tách cao, gắt, sát nhau như thớ tre gãy.
fn crack() -> Vec<f32> {
    let hits = [
        (0.015, 4200.0, 1500.0, 1.0),
        (0.012, 3600.0, 1500.0, 0.8),
        (0.018, 4600.0, 1600.0, 0.9),
        (0.014, 3200.0, 1400.0, 0.7),
        (0.04, 2400.0, 1200.0, 0.4),
    ];
    bursts(0x0ba3_b000, &hits, 0.03, 4, 0.5)
}

/// Tiếng ăn, giống nhau ở mọi giọng.
fn eating(sound: Sound) -> Vec<f32> {
    match sound {
        Sound::Nibble => nibble(),
        Sound::Gnaw => gnaw(),
        Sound::Lick => lick(),
        Sound::Crack => crack(),
        _ => crunch(),
    }
}

/// Tổng hợp một tiếng theo giọng của loài.
pub fn synth_voice(voice: Voice, sound: Sound) -> Vec<f32> {
    if sound.is_eating() {
        return eating(sound);
    }
    if sound == Sound::Howl {
        // Giọng to con thì tru trầm hơn.
        let pitch = match voice {
            Voice::Bear => 0.7,
            Voice::Tiger | Voice::Dog => 0.9,
            Voice::Bunny | Voice::Fox => 1.25,
            Voice::Cat => 1.1,
        };
        return howl(pitch);
    }
    match voice {
        Voice::Cat => cat(sound, 1.0),
        Voice::Tiger => {
            let mut buf = cat(sound, 0.72);
            // Khàn hơn: trộn chút nhiễu theo đường bao của chính tiếng đó.
            let mut noise = Noise(0x7165_7200);
            buf.iter_mut()
                .for_each(|s| *s += s.abs() * 0.25 * noise.next());
            normalize(&mut buf, 0.65);
            buf
        }
        Voice::Fox => fox(sound),
        Voice::Bunny => bunny(sound),
        Voice::Bear => bear(sound),
        Voice::Dog => dog(sound),
    }
}

/// Cáo: "ét ét" cao, vui thì kêu "ké ké ké".
fn fox(sound: Sound) -> Vec<f32> {
    match sound {
        Sound::Howl => howl(1.25),
        Sound::Meow => {
            let yip = Tone::short(
                0.11,
                &[(0.0, 1050.0), (0.4, 1400.0), (1.0, 900.0)],
                900.0,
                2300.0,
                0.18,
            );
            join(&[yip.clone(), yip], 0.07)
        }
        Sound::Mew => Tone::short(
            0.18,
            &[(0.0, 1300.0), (0.3, 1700.0), (1.0, 1100.0)],
            1000.0,
            2500.0,
            0.25,
        ),
        Sound::Chirp => cat(Sound::Chirp, 1.35),
        Sound::Yawn => cat(Sound::Yawn, 1.2),
        // "ké ké ké" nhanh, cáo vui thì kêu lách cách như vậy.
        Sound::Happy => {
            let ke = Tone::short(0.06, &[(0.0, 1250.0), (1.0, 1450.0)], 1100.0, 2600.0, 0.3);
            join(&[ke.clone(), ke.clone(), ke], 0.04)
        }
        s @ (Sound::Munch | Sound::Nibble | Sound::Gnaw | Sound::Lick | Sound::Crack) => eating(s),
    }
}

/// Tiếng chân dậm xuống sàn: tiếng đục trầm, tắt nhanh.
fn thump() -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let n = (0.12 * sr) as usize;
    let mut noise = Noise(0x0bad_5eed);
    let mut r = Resonator::default();
    let mut out: Vec<f32> = (0..n)
        .map(|k| {
            let t = k as f32 / n as f32;
            let time = k as f32 / sr;
            let body = (TAU * (95.0 - 40.0 * t) * time).sin();
            let hit = r.step(noise.next(), 180.0, 120.0);
            (body * 0.8 + hit * 2.0) * (1.0 - t).powi(4)
        })
        .collect();
    normalize(&mut out, 1.0);
    out
}

/// Thỏ: "chít" khẽ, vui thì khịt mũi.
fn bunny(sound: Sound) -> Vec<f32> {
    let mut buf = match sound {
        Sound::Howl => howl(1.25),
        Sound::Meow => {
            let peep = Tone::short(0.08, &[(0.0, 1700.0), (1.0, 2000.0)], 1500.0, 3000.0, 0.45);
            join(&[peep.clone(), peep], 0.06)
        }
        // Giật mình: dậm chân sau "thịch" rồi kêu "chít".
        Sound::Mew => {
            let peep = Tone::short(0.12, &[(0.0, 2000.0), (1.0, 2400.0)], 1600.0, 3200.0, 0.4);
            join(&[thump(), peep], 0.05)
        }
        Sound::Chirp => Tone::short(0.1, &[(0.0, 1500.0), (1.0, 1900.0)], 1400.0, 2900.0, 0.5),
        Sound::Yawn => cat(Sound::Yawn, 1.6),
        // Thỏ vui chỉ khịt mũi khe khẽ.
        Sound::Happy => {
            let sniff = Tone::short(0.05, &[(0.0, 1800.0), (1.0, 1700.0)], 2500.0, 4200.0, 0.85);
            join(&[sniff.clone(), sniff.clone(), sniff], 0.05)
        }
        s @ (Sound::Munch | Sound::Nibble | Sound::Gnaw | Sound::Lick | Sound::Crack) => {
            return eating(s);
        }
    };
    // Thỏ kêu rất khẽ.
    normalize(&mut buf, 0.35);
    buf
}

/// Gấu: gầm trầm, vui thì "hừm".
fn bear(sound: Sound) -> Vec<f32> {
    match sound {
        Sound::Howl => howl(0.7),
        Sound::Meow => render(
            &Tone {
                seconds: 0.75,
                pitch: &[(0.0, 150.0), (0.35, 220.0), (1.0, 120.0)],
                f1: &[(0.0, 450.0), (0.4, 700.0), (1.0, 420.0)],
                f2: &[(0.0, 900.0), (1.0, 750.0)],
                envelope: &[(0.0, 0.0), (0.12, 1.0), (0.7, 0.8), (1.0, 0.0)],
                breath: 0.3,
                trill: (28.0, 0.35),
                gain: 0.7,
            },
            1.0,
        ),
        Sound::Mew => Tone::short(
            0.3,
            &[(0.0, 220.0), (0.3, 280.0), (1.0, 200.0)],
            600.0,
            1000.0,
            0.3,
        ),
        Sound::Chirp => {
            let mut buf = cat(Sound::Chirp, 0.4);
            normalize(&mut buf, 0.6);
            buf
        }
        Sound::Yawn => cat(Sound::Yawn, 0.55),
        // "hừm" trầm, ngậm miệng.
        Sound::Happy => render(
            &Tone {
                seconds: 0.5,
                pitch: &[(0.0, 130.0), (0.4, 165.0), (1.0, 120.0)],
                f1: &[(0.0, 300.0), (1.0, 280.0)],
                f2: &[(0.0, 700.0), (1.0, 650.0)],
                envelope: &[(0.0, 0.0), (0.15, 1.0), (0.7, 0.7), (1.0, 0.0)],
                breath: 0.35,
                trill: (0.0, 0.0),
                gain: 0.6,
            },
            1.0,
        ),
        s @ (Sound::Munch | Sound::Nibble | Sound::Gnaw | Sound::Lick | Sound::Crack) => eating(s),
    }
}

/// Cún: "gâu gâu", vui thì rên "ư ư".
fn dog(sound: Sound) -> Vec<f32> {
    match sound {
        Sound::Howl => howl(0.9),
        Sound::Meow => {
            let woof = Tone::short(
                0.15,
                &[(0.0, 420.0), (0.3, 480.0), (1.0, 300.0)],
                750.0,
                1450.0,
                0.3,
            );
            join(&[woof.clone(), woof], 0.12)
        }
        Sound::Mew => Tone::short(
            0.16,
            &[(0.0, 800.0), (0.3, 1050.0), (1.0, 700.0)],
            900.0,
            1800.0,
            0.25,
        ),
        Sound::Chirp => Tone::short(0.12, &[(0.0, 500.0), (1.0, 620.0)], 800.0, 1500.0, 0.3),
        Sound::Yawn => cat(Sound::Yawn, 0.85),
        // Rên "ư ư" cao, đuôi vẫy.
        Sound::Happy => {
            let whine = |from: f32, to: f32| {
                Tone::short(
                    0.22,
                    &[(0.0, from), (0.6, to), (1.0, to * 0.9)],
                    700.0,
                    1900.0,
                    0.15,
                )
            };
            join(&[whine(780.0, 1100.0), whine(850.0, 1200.0)], 0.08)
        }
        s @ (Sound::Munch | Sound::Nibble | Sound::Gnaw | Sound::Lick | Sound::Crack) => eating(s),
    }
}

/// Tiếng tru "a-ooo": vào từ nốt trầm, vút lên, ngân có rung rồi hạ dần; nguyên âm đi
/// từ "a" sang "ô" rồi "u" khi khép miệng.
fn howl(pitch: f32) -> Vec<f32> {
    render(
        &Tone {
            seconds: 1.7,
            pitch: &[
                (0.0, 330.0),
                (0.18, 560.0),
                (0.3, 640.0),
                (0.72, 610.0),
                (1.0, 400.0),
            ],
            f1: &[(0.0, 750.0), (0.3, 620.0), (0.8, 480.0), (1.0, 380.0)],
            f2: &[(0.0, 1250.0), (0.3, 1000.0), (0.8, 820.0), (1.0, 700.0)],
            envelope: &[(0.0, 0.0), (0.12, 0.85), (0.3, 1.0), (0.8, 0.8), (1.0, 0.0)],
            breath: 0.07,
            trill: (5.5, 0.12),
            gain: 0.6,
        },
        pitch,
    )
}

/// Tiếng mèo, cao độ nhân `pitch`.
fn cat(sound: Sound, pitch: f32) -> Vec<f32> {
    let fade = [(0.0, 0.0), (0.08, 1.0), (0.7, 0.9), (1.0, 0.0)];
    match sound {
        Sound::Howl => howl(pitch),
        s @ (Sound::Munch | Sound::Nibble | Sound::Gnaw | Sound::Lick | Sound::Crack) => eating(s),
        // "mi-ao": cao dần rồi hạ, nguyên âm i → a → u.
        Sound::Meow => render(
            &Tone {
                seconds: 0.62,
                pitch: &[(0.0, 540.0), (0.35, 820.0), (0.75, 640.0), (1.0, 500.0)],
                f1: &[(0.0, 550.0), (0.4, 1000.0), (1.0, 650.0)],
                f2: &[(0.0, 2200.0), (0.4, 1550.0), (1.0, 1000.0)],
                envelope: &fade,
                breath: 0.08,
                trill: (0.0, 0.0),
                gain: 0.7,
            },
            pitch,
        ),
        Sound::Mew => render(
            &Tone {
                seconds: 0.26,
                pitch: &[(0.0, 900.0), (0.3, 1150.0), (1.0, 950.0)],
                f1: &[(0.0, 800.0), (1.0, 900.0)],
                f2: &[(0.0, 2000.0), (1.0, 1700.0)],
                envelope: &[(0.0, 0.0), (0.1, 1.0), (0.6, 0.8), (1.0, 0.0)],
                breath: 0.1,
                trill: (0.0, 0.0),
                gain: 0.6,
            },
            pitch,
        ),
        Sound::Chirp => render(
            &Tone {
                seconds: 0.24,
                pitch: &[(0.0, 470.0), (0.7, 760.0), (1.0, 720.0)],
                f1: &[(0.0, 600.0), (1.0, 850.0)],
                f2: &[(0.0, 1300.0), (1.0, 1700.0)],
                envelope: &[(0.0, 0.0), (0.15, 1.0), (0.8, 0.8), (1.0, 0.0)],
                breath: 0.06,
                trill: (38.0, 0.55),
                gain: 0.55,
            },
            pitch,
        ),
        // "mrrrp" dài, lên giọng ở cuối: tiếng chào vui của mèo.
        Sound::Happy => render(
            &Tone {
                seconds: 0.42,
                pitch: &[(0.0, 420.0), (0.6, 560.0), (1.0, 700.0)],
                f1: &[(0.0, 500.0), (1.0, 800.0)],
                f2: &[(0.0, 1200.0), (1.0, 1650.0)],
                envelope: &[(0.0, 0.0), (0.12, 0.9), (0.85, 0.8), (1.0, 0.0)],
                breath: 0.08,
                trill: (30.0, 0.6),
                gain: 0.5,
            },
            pitch,
        ),
        Sound::Yawn => render(
            &Tone {
                seconds: 1.1,
                pitch: &[(0.0, 430.0), (0.3, 470.0), (1.0, 250.0)],
                f1: &[(0.0, 850.0), (0.6, 750.0), (1.0, 450.0)],
                f2: &[(0.0, 1300.0), (1.0, 800.0)],
                envelope: &[(0.0, 0.0), (0.2, 0.9), (0.6, 0.7), (1.0, 0.0)],
                breath: 0.4,
                trill: (0.0, 0.0),
                gain: 0.4,
            },
            pitch,
        ),
    }
}

/// Kiểu tiếng khi được vuốt ve của từng loài.
struct Purr {
    /// Nhịp rung, Hz. 2 giây phải chứa số nguyên nhịp để lặp không bị vấp.
    rate: f32,
    /// Tần số cắt của nhiễu, Hz: thấp là rù rù, cao là xì xì.
    cutoff: f32,
    /// Độ nhọn của mỗi nhịp: cao là từng tiếng tách rời.
    sharp: i32,
    /// Lượng âm trầm theo nhịp (thanh quản rung).
    body: f32,
    gain: f32,
}

/// Một chu kỳ gừ gừ của mèo, dài 2 giây, nối đầu đuôi liền để lặp.
pub fn purr_loop() -> Vec<f32> {
    purr_voice(Voice::Cat)
}

/// Vòng lặp 2 giây khi được vuốt ve, theo loài: mèo gừ gừ, hổ gừ trầm, gấu rù rù,
/// cáo kêu lách cách, thỏ nghiến răng khe khẽ, cún thở hổn hển.
pub fn purr_voice(voice: Voice) -> Vec<f32> {
    let p = match voice {
        Voice::Cat => Purr {
            rate: 26.0,
            cutoff: 260.0,
            sharp: 6,
            body: 0.25,
            gain: 0.35,
        },
        Voice::Tiger => Purr {
            rate: 20.0,
            cutoff: 190.0,
            sharp: 4,
            body: 0.45,
            gain: 0.42,
        },
        Voice::Bear => Purr {
            rate: 15.0,
            cutoff: 150.0,
            sharp: 3,
            body: 0.6,
            gain: 0.45,
        },
        Voice::Fox => Purr {
            rate: 11.0,
            cutoff: 1400.0,
            sharp: 14,
            body: 0.05,
            gain: 0.25,
        },
        Voice::Bunny => Purr {
            rate: 7.0,
            cutoff: 3200.0,
            sharp: 24,
            body: 0.0,
            gain: 0.18,
        },
        Voice::Dog => Purr {
            rate: 3.5,
            cutoff: 1700.0,
            sharp: 2,
            body: 0.0,
            gain: 0.3,
        },
    };
    let sr = SAMPLE_RATE as f32;
    let n = (2.0 * sr) as usize;
    let mut noise = Noise(0x0bad_cafe);
    let (mut lp, mut out) = (0.0f32, Vec::with_capacity(n));
    let cutoff = 1.0 - (-TAU * p.cutoff / sr).exp();
    for i in 0..n {
        let time = i as f32 / sr;
        let t = i as f32 / n as f32;
        lp += (noise.next() - lp) * cutoff;
        let pulse = (PI * p.rate * time).sin().abs().powi(p.sharp);
        let body = (TAU * p.rate * time).sin() * p.body;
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
    normalize(&mut out, p.gain);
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
    fn every_voice_has_every_sound_and_they_differ() {
        for voice in Voice::ALL {
            for sound in Sound::ALL {
                let buf = synth_voice(voice, sound);
                assert!(
                    buf.len() > SAMPLE_RATE as usize / 20,
                    "{voice:?} {sound:?} quá ngắn"
                );
                assert!(
                    buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0),
                    "{voice:?} {sound:?} vượt biên"
                );
                assert!(rms(&buf) > 0.02, "{voice:?} {sound:?} gần như im lặng");
                assert!(
                    buf[buf.len() - 32..].iter().all(|s| s.abs() < 0.05),
                    "{voice:?} {sound:?} bị cắt"
                );
            }
        }
        assert_eq!(synth_voice(Voice::Cat, Sound::Meow), synth(Sound::Meow));
        assert_ne!(synth_voice(Voice::Dog, Sound::Meow), synth(Sound::Meow));
    }

    #[test]
    fn every_food_has_its_own_bite_sound() {
        use miu_core::Food;
        let sounds: Vec<Sound> = [
            Food::Carrot,
            Food::Fish,
            Food::Bone,
            Food::Honey,
            Food::Bamboo,
        ]
        .into_iter()
        .map(Sound::bite_of)
        .collect();
        for i in 0..sounds.len() {
            assert!(sounds[i].is_eating());
            for j in i + 1..sounds.len() {
                assert_ne!(synth(sounds[i]), synth(sounds[j]), "{:?}", sounds[i]);
            }
        }
        // Tiếng ăn không đổi theo giọng.
        assert_eq!(synth_voice(Voice::Bear, Sound::Gnaw), synth(Sound::Gnaw));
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
    fn every_voice_purrs_its_own_way() {
        let loops: Vec<_> = Voice::ALL.iter().map(|&v| purr_voice(v)).collect();
        for (v, buf) in Voice::ALL.iter().zip(&loops) {
            assert_eq!(buf.len(), 2 * SAMPLE_RATE as usize, "{v:?}");
            assert!(rms(buf) > 0.005, "{v:?} gần như im lặng");
            assert!(
                buf[0].abs() < 0.01 && buf[buf.len() - 1].abs() < 0.01,
                "{v:?}"
            );
        }
        for i in 0..loops.len() {
            for j in i + 1..loops.len() {
                assert_ne!(loops[i], loops[j]);
            }
        }
        assert_eq!(purr_loop(), purr_voice(Voice::Cat));
    }

    #[test]
    fn curve_interpolates_between_points() {
        let pts = [(0.0, 0.0), (1.0, 10.0)];
        assert_eq!(curve(&pts, 0.0), 0.0);
        assert_eq!(curve(&pts, 1.0), 10.0);
        assert!((curve(&pts, 0.5) - 5.0).abs() < 1e-4);
    }
}
