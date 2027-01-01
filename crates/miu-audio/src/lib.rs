//! Âm thanh của MiuDesk, tổng hợp hoàn toàn bằng code: không có tệp âm thanh nào
//! nên không vướng bản quyền, và đổi giọng mèo chỉ bằng vài tham số.
//!
//! Phần tổng hợp thuần Rust (dùng được cả trên web); trình phát chỉ có trên Windows.

mod synth;

#[cfg(windows)]
mod player;

#[cfg(windows)]
pub use player::Player;
pub use synth::{SAMPLE_RATE, purr_loop, purr_voice, synth, synth_voice};

/// Các tiếng mèo có sẵn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    /// "Meo" dài khi vừa thức dậy.
    Meow,
    /// "Mew!" ngắn, cao khi giật mình.
    Mew,
    /// "Mrrp" rung rung khi vồ.
    Chirp,
    /// Tiếng ngáp, thở ra.
    Yawn,
    /// Tiếng vui khi được vuốt ve: mèo "mrrr", cún rên khe khẽ, cáo "kékéké".
    Happy,
    /// Tiếng rộp khi cắn cà rốt, giống nhau ở mọi loài.
    Munch,
}

impl Sound {
    pub const ALL: [Sound; 6] = [
        Sound::Meow,
        Sound::Mew,
        Sound::Chirp,
        Sound::Yawn,
        Sound::Happy,
        Sound::Munch,
    ];
}

/// Giọng theo loài. Mỗi giọng có đủ bốn tiếng trong `Sound`, chỉ khác âm sắc và nhịp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Voice {
    /// Mèo: "meo", "mew", "mrrp".
    #[default]
    Cat,
    /// Hổ con: tiếng mèo trầm và khàn hơn.
    Tiger,
    /// Cáo: "ét ét" cao, ngắn.
    Fox,
    /// Thỏ: "chít" khẽ.
    Bunny,
    /// Gấu: gầm "grào" trầm.
    Bear,
    /// Cún: "gâu gâu".
    Dog,
}

impl Voice {
    pub const ALL: [Voice; 6] = [
        Voice::Cat,
        Voice::Tiger,
        Voice::Fox,
        Voice::Bunny,
        Voice::Bear,
        Voice::Dog,
    ];
}
