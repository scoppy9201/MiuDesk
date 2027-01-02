//! Giao diện C tối giản cho trang web: JavaScript gọi các hàm `miu_*`,
//! rồi đọc ảnh RGBA (đã nhân trước alpha) từ bộ nhớ WebAssembly.
//!
//! Dùng cùng lõi hành vi và bộ vẽ với app desktop, nên chú mèo trên web giống hệt.

use std::cell::RefCell;

use miu_audio::{Sound, Voice};
use miu_core::{Button, Event, Input, Pet, PetConfig, Pose, ToyKind, Vec2};
use miu_render::{Accessory, Appearance, CatRenderer, Palette, Pattern, Species, Style};

struct Demo {
    pet: Pet,
    renderer: CatRenderer,
    scale: f32,
    straight: Vec<u8>,
    events: u32,
    sound: Vec<f32>,
    text: Vec<u8>,
    portrait: CatRenderer,
    portrait_rgba: Vec<u8>,
}

thread_local! {
    static DEMO: RefCell<Option<Demo>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Demo) -> R) -> Option<R> {
    DEMO.with(|d| d.borrow_mut().as_mut().map(f))
}

fn palette(index: u32) -> Palette {
    match index {
        1 => Palette::grey(),
        2 => Palette::black(),
        _ => Palette::default(),
    }
}

/// Giọng kêu theo loài của nhân vật đang chọn.
fn voice_of(species: Species) -> Voice {
    match species {
        Species::Cat => Voice::Cat,
        Species::Tiger | Species::Goat | Species::Dragon | Species::Cow | Species::Lion => {
            Voice::Tiger
        }
        Species::Fox | Species::Raccoon | Species::RedPanda | Species::Otter => Voice::Fox,
        Species::Bunny
        | Species::Hamster
        | Species::Mouse
        | Species::Deer
        | Species::Bee
        | Species::Squirrel
        | Species::Hedgehog => Voice::Bunny,
        Species::Bear | Species::Panda | Species::Pig | Species::Koala | Species::Elephant => {
            Voice::Bear
        }
        Species::Puppy | Species::Wolf => Voice::Dog,
    }
}

/// Khởi tạo thú cưng tại (x, y) với tỉ lệ vẽ `scale` (thường là devicePixelRatio).
#[unsafe(no_mangle)]
pub extern "C" fn miu_init(scale: f32, x: f32, y: f32) {
    let demo = Demo {
        pet: Pet::new(PetConfig::default().scaled(scale), Vec2::new(x, y)),
        renderer: CatRenderer::new(scale, Palette::default()),
        scale,
        straight: Vec::new(),
        events: 0,
        sound: Vec::new(),
        text: vec![0; 256],
        portrait: CatRenderer::new(scale, Palette::default()),
        portrait_rgba: Vec::new(),
    };
    DEMO.with(|d| *d.borrow_mut() = Some(demo));
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_set_palette(index: u32) {
    with(|d| d.renderer.set_palette(palette(index)));
}

/// Đồ chơi khi rảnh: 0 không chơi, 1 cuộn len, 2 chuột đồ chơi, 3 lông vũ, 4 cá bông,
/// 5 bất ngờ (mỗi lần một món).
#[unsafe(no_mangle)]
pub extern "C" fn miu_set_toy(kind: u32) {
    with(|d| {
        let mut cfg = d.pet.config().clone();
        cfg.toy = match kind {
            1 => Some(ToyKind::Yarn),
            2 => Some(ToyKind::Mouse),
            3 => Some(ToyKind::Feather),
            4 => Some(ToyKind::Fish),
            5 => Some(ToyKind::Yarn),
            _ => None,
        };
        cfg.toy_mix = kind == 5;
        d.pet.set_config(cfg);
    });
}

/// Đưa cho nhân vật món ăn vặt của loài: ngồi xuống gặm ngay.
#[unsafe(no_mangle)]
pub extern "C" fn miu_feed() {
    with(|d| d.pet.perform(miu_core::Trick::Eat));
}

/// Món ăn vặt của nhân vật đang chọn: 0 cà rốt, 1 cá khô, 2 xương, 3 mật ong,
/// 4 cành tre, 5 quả mọng (theo `Food::ALL`).
#[unsafe(no_mangle)]
pub extern "C" fn miu_food() -> u32 {
    with(|d| d.pet.config().food.code()).unwrap_or(0)
}

/// Vùng nhớ để JavaScript ghi tên (UTF-8, tối đa 256 byte) trước khi gọi `miu_set_name`.
#[unsafe(no_mangle)]
pub extern "C" fn miu_text_buffer() -> *mut u8 {
    with(|d| {
        d.text.resize(256, 0);
        d.text.as_mut_ptr()
    })
    .unwrap_or(std::ptr::null_mut())
}

/// Đổi mèo theo tên vừa ghi vào `miu_text_buffer` (dài `len` byte). Sau khi gọi,
/// bộ đệm chứa mô tả tiếng Việt của mèo, độ dài là giá trị trả về.
#[unsafe(no_mangle)]
pub extern "C" fn miu_set_name(len: u32) -> u32 {
    with(|d| {
        let len = (len as usize).min(d.text.len());
        let name = String::from_utf8_lossy(&d.text[..len]).into_owned();
        let look = Appearance::from_name(&name);
        let text = look.describe().into_bytes();
        let mut cfg = d.pet.config().clone();
        look.species.tune(&mut cfg);
        d.pet.set_config(cfg);
        d.renderer.set_appearance(look);
        d.text = text;
        d.text.len() as u32
    })
    .unwrap_or(0)
}

/// Tiến một bước; toạ độ con trỏ cùng đơn vị với vị trí đã khởi tạo.
/// `press`: nút vừa bấm ở khung này (0 không, 1 trái, 2 phải, 3 giữa). `held`: nút trái
/// đang giữ. `scroll`: số nấc lăn chuột, dương là lăn lên.
#[unsafe(no_mangle)]
pub extern "C" fn miu_update(
    dt: f32,
    cursor_x: f32,
    cursor_y: f32,
    press: u32,
    held: u32,
    scroll: f32,
) {
    with(|d| {
        let input = Input {
            cursor: Vec2::new(cursor_x, cursor_y),
            press: match press {
                1 => Some(Button::Left),
                2 => Some(Button::Right),
                3 => Some(Button::Middle),
                _ => None,
            },
            held: held != 0,
            scroll: if scroll.is_finite() { scroll } else { 0.0 },
        };
        d.pet.update(dt, input);
        for e in d.pet.drain_events() {
            d.events |= 1 << event_bit(e);
        }
        if d.pet.is_purring() {
            d.events |= 1 << 4;
        }
    });
}

/// Vẽ khung hình, trả về con trỏ tới ảnh RGBA kích thước `miu_width` × `miu_height`.
#[unsafe(no_mangle)]
pub extern "C" fn miu_render() -> *const u8 {
    with(|d| {
        d.renderer
            .render_rig(d.pet.rig().skeleton(), d.pet.pose(), 0.0, 0.0)
            .data()
            .as_ptr()
    })
    .unwrap_or(std::ptr::null())
}

/// Như `miu_render` nhưng alpha thường (không nhân trước), đúng định dạng `ImageData` của canvas.
#[unsafe(no_mangle)]
pub extern "C" fn miu_render_rgba() -> *const u8 {
    with(|d| {
        let pm = d
            .renderer
            .render_rig(d.pet.rig().skeleton(), d.pet.pose(), 0.0, 0.0);
        d.straight.clear();
        d.straight.extend(pm.pixels().iter().flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        }));
        d.straight.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_width() -> u32 {
    with(|d| d.renderer.size().0).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_height() -> u32 {
    with(|d| d.renderer.size().1).unwrap_or(0)
}

/// Vị trí góc trên trái của ảnh để chân mèo trùng vị trí thú cưng.
#[unsafe(no_mangle)]
pub extern "C" fn miu_left() -> f32 {
    with(|d| d.pet.position().x - d.renderer.origin_px().0).unwrap_or(0.0)
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_top() -> f32 {
    with(|d| d.pet.position().y - d.renderer.origin_px().1).unwrap_or(0.0)
}

fn event_bit(e: Event) -> u32 {
    match e {
        Event::Woke => 0,
        Event::Startled => 1,
        Event::Pounced => 2,
        Event::Yawned => 3,
        Event::Petted | Event::Ate => 5,
        Event::Swatted => 6,
        Event::Rolled => 7,
        Event::Picked => 8,
        Event::Dropped => 9,
        Event::Dizzy => 10,
        Event::Munched => 11,
        Event::Howled => 12,
    }
}

/// 1 nếu điểm (x, y) nằm trên mèo, để trang web quyết định có giữ chuột lại không.
#[unsafe(no_mangle)]
pub extern "C" fn miu_hits(x: f32, y: f32) -> u32 {
    with(|d| u32::from(d.pet.hits(Vec2::new(x, y)))).unwrap_or(0)
}

/// 1 nếu đang giữ chuột trên mèo hoặc đang xách mèo.
#[unsafe(no_mangle)]
pub extern "C" fn miu_held() -> u32 {
    with(|d| u32::from(d.pet.is_held())).unwrap_or(0)
}

/// Lấy và xoá các sự kiện từ lần gọi trước, dạng bit:
/// 1 thức dậy, 2 giật mình, 4 vồ, 8 ngáp, 16 đang gừ gừ, 32 được vuốt ve, 64 vả,
/// 128 lăn ngửa, 256 bị nhấc lên, 512 được thả, 1024 chóng mặt, 2048 cắn một miếng, 4096 tru.
#[unsafe(no_mangle)]
pub extern "C" fn miu_take_events() -> u32 {
    with(|d| std::mem::take(&mut d.events)).unwrap_or(0)
}

/// Tổng hợp âm thanh theo giọng của nhân vật đang chọn: 0 tiếng chính (meo, gâu gâu…),
/// 1 giật mình, 2 vồ, 3 ngáp, 4 một vòng gừ gừ theo loài, 5 tiếng vui khi được vuốt ve,
/// 6 tiếng cắn một miếng món ăn vặt của loài, 7 tiếng tru.
/// Trả về con trỏ tới mẫu f32 mono ở `miu_sample_rate`; độ dài lấy bằng `miu_sound_len`.
#[unsafe(no_mangle)]
pub extern "C" fn miu_sound(kind: u32) -> *const f32 {
    with(|d| {
        let voice = voice_of(d.renderer.appearance().species);
        d.sound = match kind {
            0 => miu_audio::synth_voice(voice, Sound::Meow),
            1 => miu_audio::synth_voice(voice, Sound::Mew),
            2 => miu_audio::synth_voice(voice, Sound::Chirp),
            3 => miu_audio::synth_voice(voice, Sound::Yawn),
            5 => miu_audio::synth_voice(voice, Sound::Happy),
            6 => miu_audio::synth_voice(voice, Sound::bite_of(d.pet.config().food)),
            7 => miu_audio::synth_voice(voice, Sound::Howl),
            _ => miu_audio::purr_voice(voice),
        };
        d.sound.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_sound_len() -> u32 {
    with(|d| d.sound.len() as u32).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_sample_rate() -> u32 {
    miu_audio::SAMPLE_RATE
}

/// Trạng thái hiện tại: 0 đứng, 1 đi, 2 chạy, 3 ngồi, 4 ngủ, 5 giật mình,
/// 6 ngáp, 7 liếm chân, 8 phục rình, 9 vồ, 10 được vuốt ve, 11 vả, 12 lăn ngửa,
/// 13 bị xách, 14 chóng mặt, 15 vươn vai, 16 chơi đồ chơi, 17 ăn vặt, 18 chạy vòng,
/// 19 nhảy cẫng, 20 đứng hai chân, 21 đuổi đuôi, 22 nhồi bột, 23 rửa mặt, 24 gãi lưng,
/// 25 nghe ngóng, 26 đánh hơi, 27 nhảy lắc, 28 xoa tay, 29 tru, 30 phun nước.
#[unsafe(no_mangle)]
pub extern "C" fn miu_state() -> u32 {
    use miu_core::State::*;
    with(|d| match d.pet.state() {
        Idle => 0,
        Walk => 1,
        Run => 2,
        Sit => 3,
        Sleep => 4,
        Startled => 5,
        Yawn => 6,
        Groom => 7,
        Crouch => 8,
        Pounce => 9,
        Petted => 10,
        Swat => 11,
        Rolling => 12,
        Dragged => 13,
        Dizzy => 14,
        Stretch => 15,
        Play => 16,
        Eat => 17,
        Zoom => 18,
        Binky => 19,
        Rear => 20,
        ChaseTail => 21,
        Knead => 22,
        FaceWash => 23,
        BackScratch => 24,
        Listen => 25,
        Sniff => 26,
        Waggle => 27,
        PawRub => 28,
        Howl => 29,
        Spray => 30,
    })
    .unwrap_or(0)
}

/// Các động tác hợp với loài đang hiện: bit thứ `i` bật nghĩa là `Trick::ALL[i]` dùng được.
#[unsafe(no_mangle)]
pub extern "C" fn miu_tricks() -> u32 {
    with(|d| {
        let c = d.pet.config();
        miu_core::Trick::ALL
            .iter()
            .enumerate()
            .filter(|(_, t)| t.available(c))
            .fold(0u32, |bits, (i, _)| bits | 1 << i)
    })
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_scale() -> f32 {
    with(|d| d.scale).unwrap_or(1.0)
}

/// Tư thế mẫu cho thẻ minh hoạ trên trang web, chuyển động theo thời gian `t` (giây).
/// 0 đứng, 1 đi, 2 chạy, 3 ngồi, 4 ngủ, 5 giật mình, 6 ngáp, 7 liếm chân, 8 rình, 9 vồ.
fn sample_pose(kind: u32, t: f32) -> Pose {
    let wave = |speed: f32| (t * speed).sin() * 0.5 + 0.5;
    let base = Pose {
        facing: 1.0,
        // Nghiêng 3/4 về phía người xem để thẻ minh hoạ thấy mặt.
        heading: -0.5,
        tail_phase: t * 1.3,
        tail_swing: 0.5,
        breath: t * 1.6,
        blink: if (t % 4.0) < 0.12 { 1.0 } else { 0.0 },
        look: Vec2::new(0.4, -0.2),
        time: t,
        ..Pose::default()
    };
    match kind {
        1 => Pose {
            gait: 1.0,
            gait_phase: t * 7.0,
            ..base
        },
        2 => Pose {
            gait: 1.0,
            run: 1.0,
            gait_phase: t * 11.0,
            lean: 0.3,
            ..base
        },
        3 => Pose {
            sit: 1.0,
            look: Vec2::new(0.6, -0.6),
            ..base
        },
        4 => Pose {
            sleep: 1.0,
            blink: 1.0,
            tail_swing: 0.1,
            ..base
        },
        5 => Pose {
            startle: 0.6 + 0.4 * wave(6.0),
            ..base
        },
        6 => Pose {
            sit: 1.0,
            yawn: wave(1.4),
            ..base
        },
        7 => Pose {
            sit: 1.0,
            groom: 1.0,
            ..base
        },
        8 => Pose {
            crouch: 1.0,
            tail_swing: 1.0,
            tail_phase: t * 4.0,
            ..base
        },
        9 => Pose {
            hop: wave(3.0),
            lean: 0.4,
            ..base
        },
        // Động tác riêng theo loài, cho phần "Mỗi bạn một nết" trên trang web.
        10 => Pose {
            bound: 1.0,
            binky: (t * 0.7).fract(),
            ..base
        },
        11 => Pose { rear: 1.0, ..base },
        12 => Pose {
            chase_tail: 1.0,
            ..base
        },
        13 => Pose {
            sit: 1.0,
            knead: 1.0,
            blink: 0.6,
            ..base
        },
        14 => Pose {
            sit: 1.0,
            wash: 1.0,
            blink: 1.0,
            ..base
        },
        15 => Pose {
            rear: 1.0,
            scratch: 1.0,
            ..base
        },
        16 => Pose {
            listen: 1.0,
            ..base
        },
        17 => Pose { sniff: 1.0, ..base },
        18 => Pose {
            waggle: 1.0,
            ..base
        },
        19 => Pose { curl: 1.0, ..base },
        20 => Pose {
            sit: 1.0,
            paw_rub: 1.0,
            ..base
        },
        21 => Pose {
            sit: 1.0,
            howl: 1.0,
            yawn: 0.8,
            ..base
        },
        22 => Pose {
            spray: 1.0,
            heading: -0.3,
            ..base
        },
        _ => base,
    }
}

/// Vẽ chân dung mèo theo tên trong `miu_text_buffer` (dài `len` byte) với tư thế mẫu `kind`, tỉ lệ `scale`.
/// `kind`: 0–9 như `miu_state`, 10 nhảy cẫng, 11 đứng hai chân, 12 đuổi đuôi, 13 nhồi bột,
/// 14 rửa mặt, 15 gãi lưng, 16 nghe ngóng, 17 đánh hơi, 18 nhảy lắc, 19 cuộn tròn, 20 xoa tay, 21 tru, 22 phun nước.
/// Không đụng tới chú mèo chính. Trả về ảnh RGBA alpha thường, cỡ `miu_portrait_width` × `miu_portrait_height`.
#[unsafe(no_mangle)]
pub extern "C" fn miu_portrait(len: u32, kind: u32, t: f32, scale: f32) -> *const u8 {
    with(|d| {
        let scale = scale.clamp(0.5, 8.0);
        if (d.portrait.scale() - scale).abs() > f32::EPSILON {
            d.portrait.set_scale(scale);
        }
        let len = (len as usize).min(d.text.len());
        let name = String::from_utf8_lossy(&d.text[..len]).into_owned();
        d.portrait.set_appearance(Appearance::from_name(&name));
        let pm = d.portrait.render(&sample_pose(kind, t));
        d.portrait_rgba.clear();
        d.portrait_rgba.extend(pm.pixels().iter().flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        }));
        d.portrait_rgba.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_portrait_width() -> u32 {
    with(|d| d.portrait.size().0).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_portrait_height() -> u32 {
    with(|d| d.portrait.size().1).unwrap_or(0)
}

/// Mô tả tiếng Việt cho tên trong `miu_text_buffer`, ghi đè vào chính bộ đệm đó.
#[unsafe(no_mangle)]
pub extern "C" fn miu_describe(len: u32) -> u32 {
    with(|d| {
        let len = (len as usize).min(d.text.len());
        let name = String::from_utf8_lossy(&d.text[..len]).into_owned();
        let text = Appearance::from_name(&name).describe().into_bytes();
        d.text = text;
        d.text.len() as u32
    })
    .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_through_the_c_interface() {
        miu_init(1.0, 100.0, 200.0);
        for _ in 0..30 {
            miu_update(1.0 / 60.0, 500.0, 200.0, 0, 0, 0.0);
        }
        assert!(!miu_render().is_null());
        assert!(!miu_render_rgba().is_null());
        assert_eq!((miu_width(), miu_height()), (240, 200));
        assert!(matches!(miu_state(), 1 | 2));
        assert!(miu_left() > 100.0 - 120.0);
        assert!(!miu_sound(0).is_null() && miu_sound_len() > 1000);
        assert_eq!(miu_take_events(), 0);

        // Bấm trái trúng mèo: vuốt ve (bit 32) và gừ gừ (bit 16).
        let (x, y) = (miu_left() + 120.0, miu_top() + 154.0 - 45.0);
        assert_eq!(miu_hits(x, y), 1);
        assert_eq!(miu_hits(x + 900.0, y), 0);
        miu_update(1.0 / 60.0, x, y, 1, 0, 0.0);
        let events = miu_take_events();
        assert_ne!(events & 32, 0, "{events:b}");
        assert_eq!(miu_state(), 10);
        // Giữ chuột trái rồi kéo: bị nhấc lên.
        for _ in 0..200 {
            miu_update(1.0 / 60.0, x, y, 0, 0, 0.0);
        }
        miu_update(1.0 / 60.0, x, y, 1, 1, 0.0);
        assert_eq!(miu_held(), 1);
        miu_update(1.0 / 60.0, x + 40.0, y, 0, 1, 0.0);
        assert_eq!(miu_state(), 13);
        assert_ne!(miu_take_events() & 256, 0);
        miu_update(1.0 / 60.0, x + 40.0, y, 0, 0, 0.0);
        assert_ne!(miu_take_events() & 512, 0);
        assert_eq!(miu_held(), 0);

        let name = "Mochi".as_bytes();
        let buf = miu_text_buffer();
        // AN TOÀN: buf là bộ đệm tĩnh đủ chỗ cho name trong phép thử.
        unsafe { std::ptr::copy_nonoverlapping(name.as_ptr(), buf, name.len()) };
        let len = miu_set_name(name.len() as u32) as usize;
        // AN TOÀN: len không vượt kích thước bộ đệm văn bản.
        let text = unsafe { std::slice::from_raw_parts(miu_text_buffer(), len) };
        assert_eq!(
            std::str::from_utf8(text).unwrap(),
            Appearance::from_name("Mochi").describe()
        );
    }
}

fn hex(c: [u8; 3]) -> String {
    format!("{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn unhex(s: &str) -> Option<[u8; 3]> {
    let v = u32::from_str_radix(s.get(..6)?, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

/// Kiểu nhân vật dạng chữ cho trang web, các trường cách nhau bởi `|`:
/// loài, kiểu lông, màu lông, màu phụ, màu mắt, mắt trái (`-` nếu không), phụ kiện,
/// màu phụ kiện, độ mũm mĩm, cỡ tai, cỡ mắt, độ dài đuôi, độ dày viền, màu viền và câu
/// nói (đặt cuối để câu có dấu `|` vẫn đọc đúng).
fn style_text(s: &Style) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{:.3}|{:.3}|{:.3}|{:.3}|{:.3}|{}|{}",
        s.species.id(),
        s.pattern.id(),
        hex(s.fur),
        hex(s.trim),
        hex(s.eye),
        s.odd_eye.map_or("-".into(), hex),
        s.accessory.id(),
        hex(s.accessory_color),
        s.chubby,
        s.ear_size,
        s.eye_size,
        s.tail_length,
        s.edge,
        hex(s.edge_color),
        s.says,
    )
}

/// Đọc kiểu dạng chữ; trường hỏng thì giữ giá trị mặc định.
fn parse_style(text: &str) -> Style {
    let mut s = Style::default();
    let f: Vec<&str> = text.splitn(15, '|').collect();
    let get = |i: usize| f.get(i).copied().unwrap_or("");
    if let Some(v) = Species::from_id(get(0)) {
        s.species = v;
    }
    if let Some(v) = Pattern::from_id(get(1)) {
        s.pattern = v;
    }
    if let Some(v) = unhex(get(2)) {
        s.fur = v;
    }
    if let Some(v) = unhex(get(3)) {
        s.trim = v;
    }
    if let Some(v) = unhex(get(4)) {
        s.eye = v;
    }
    s.odd_eye = unhex(get(5));
    if let Some(v) = Accessory::from_id(get(6)) {
        s.accessory = v;
    }
    if let Some(v) = unhex(get(7)) {
        s.accessory_color = v;
    }
    for (i, slot) in [
        &mut s.chubby,
        &mut s.ear_size,
        &mut s.eye_size,
        &mut s.tail_length,
    ]
    .into_iter()
    .enumerate()
    {
        if let Ok(v) = get(8 + i).parse::<f32>() {
            *slot = v;
        }
    }
    if let Ok(v) = get(12).parse::<f32>() {
        s.edge = v;
    }
    if let Some(v) = unhex(get(13)) {
        s.edge_color = v;
    }
    if f.len() > 14 {
        s.says = get(14).to_string();
    }
    s.clamped()
}

fn read_text(d: &Demo, len: u32) -> String {
    let len = (len as usize).min(d.text.len());
    String::from_utf8_lossy(&d.text[..len]).into_owned()
}

/// Kiểu của nhân vật mang tên trong bộ đệm, ghi đè dạng chữ vào bộ đệm. Trả về độ dài.
#[unsafe(no_mangle)]
pub extern "C" fn miu_style_of(len: u32) -> u32 {
    with(|d| {
        let name = read_text(d, len);
        d.text = style_text(&Style::from_appearance(&Appearance::from_name(&name))).into_bytes();
        d.text.len() as u32
    })
    .unwrap_or(0)
}

/// Danh mục cho bảng chỉnh, ghi vào bộ đệm dạng `mã:tên` mỗi dòng.
/// `which`: 0 loài, 1 kiểu lông, 2 phụ kiện, 3 màu lông, 4 màu phụ, 5 màu mắt,
/// khác: khoảng dáng người `thấp:cao`.
#[unsafe(no_mangle)]
pub extern "C" fn miu_catalog(which: u32) -> u32 {
    with(|d| {
        let lines: Vec<String> = match which {
            0 => Species::ALL
                .iter()
                .map(|v| format!("{}:{}", v.id(), v.name()))
                .collect(),
            1 => Pattern::ALL
                .iter()
                .map(|v| format!("{}:{}", v.id(), v.name()))
                .collect(),
            2 => Accessory::ALL
                .iter()
                .map(|v| format!("{}:{}", v.id(), v.name()))
                .collect(),
            3 => miu_render::FUR_SWATCHES
                .iter()
                .map(|(n, c)| format!("{}:{n}", hex(*c)))
                .collect(),
            4 => miu_render::TRIM_SWATCHES
                .iter()
                .map(|(n, c)| format!("{}:{n}", hex(*c)))
                .collect(),
            5 => miu_render::EYE_SWATCHES
                .iter()
                .map(|(n, c)| format!("{}:{n}", hex(*c)))
                .collect(),
            _ => vec![format!(
                "{}:{}",
                miu_render::SHAPE_RANGE.0,
                miu_render::SHAPE_RANGE.1
            )],
        };
        d.text = lines.join("\n").into_bytes();
        d.text.len() as u32
    })
    .unwrap_or(0)
}

/// Như `miu_portrait` nhưng theo kiểu dạng chữ trong bộ đệm, xoay thêm `turn` radian.
#[unsafe(no_mangle)]
pub extern "C" fn miu_portrait_style(
    len: u32,
    kind: u32,
    t: f32,
    scale: f32,
    turn: f32,
) -> *const u8 {
    with(|d| {
        let scale = scale.clamp(0.5, 8.0);
        if (d.portrait.scale() - scale).abs() > f32::EPSILON {
            d.portrait.set_scale(scale);
        }
        let style = parse_style(&read_text(d, len));
        d.portrait.set_appearance(Appearance::from_style(&style));
        let mut pose = sample_pose(kind, t);
        if turn.is_finite() {
            pose.heading += turn;
        }
        let pm = d.portrait.render(&pose);
        d.portrait_rgba.clear();
        d.portrait_rgba.extend(pm.pixels().iter().flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        }));
        d.portrait_rgba.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}

/// Cho chú thú chính mang kiểu dạng chữ trong bộ đệm. Trả về độ dài mô tả ghi lại vào bộ đệm.
#[unsafe(no_mangle)]
pub extern "C" fn miu_set_style(len: u32) -> u32 {
    with(|d| {
        let look = Appearance::from_style(&parse_style(&read_text(d, len)));
        let mut cfg = d.pet.config().clone();
        look.species.tune(&mut cfg);
        d.pet.set_config(cfg);
        d.text = look.describe().into_bytes();
        d.renderer.set_appearance(look);
        d.text.len() as u32
    })
    .unwrap_or(0)
}

#[cfg(test)]
mod style_tests {
    use super::*;

    #[test]
    fn style_text_round_trips() {
        let s = Style::from_appearance(&Appearance::from_name("Vòi Vòi"));
        assert_eq!(parse_style(&style_text(&s)), s.clone().clamped());
        let mut t = s.clone();
        t.says = "Ò|e".into();
        t.edge = 0.4;
        t.edge_color = [1, 2, 3];
        assert_eq!(parse_style(&style_text(&t)), t.clone().clamped());
    }

    #[test]
    fn old_style_text_keeps_default_edge() {
        let old = "cat|tabby|f08c2e|b9531a|3a8f4a|-|none|d94a4a|1.000|1.000|1.000|1.000";
        let s = parse_style(old);
        assert_eq!(s.edge, Style::default().edge);
        assert!(s.says.is_empty());
    }
}
