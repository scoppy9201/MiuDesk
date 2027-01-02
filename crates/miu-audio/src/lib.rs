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
    /// Tiếng rộp giòn khi cắn cà rốt hay quả mọng. Các tiếng ăn giống nhau ở mọi giọng.
    Munch,
    /// Nhai cá khô nhóp nhép, ướt và mềm.
    Nibble,
    /// Gặm xương rộp rộp, trầm và chắc.
    Gnaw,
    /// Liếm mật ong chùn chụt.
    Lick,
    /// Nhai tre rắc rắc, giòn gắt.
    Crack,
    /// Tiếng tru "a-ooo" dài của sói: cao dần, ngân, rồi hạ xuống.
    Howl,
}

impl Sound {
    pub const ALL: [Sound; 11] = [
        Sound::Meow,
        Sound::Mew,
        Sound::Chirp,
        Sound::Yawn,
        Sound::Happy,
        Sound::Munch,
        Sound::Nibble,
        Sound::Gnaw,
        Sound::Lick,
        Sound::Crack,
        Sound::Howl,
    ];

    /// Tiếng cắn một miếng của món ăn vặt `food`.
    pub fn bite_of(food: miu_core::Food) -> Sound {
        use miu_core::Food;
        match food {
            Food::Carrot | Food::Berry => Sound::Munch,
            Food::Fish => Sound::Nibble,
            Food::Bone => Sound::Gnaw,
            Food::Honey => Sound::Lick,
            Food::Bamboo => Sound::Crack,
        }
    }

    /// Có phải tiếng ăn (giống nhau ở mọi giọng) không.
    pub fn is_eating(self) -> bool {
        matches!(
            self,
            Sound::Munch | Sound::Nibble | Sound::Gnaw | Sound::Lick | Sound::Crack
        )
    }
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
