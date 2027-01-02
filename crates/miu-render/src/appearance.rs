//! Ngoại hình của một chú mèo: màu, kiểu lông, tỉ lệ và phụ kiện.
//!
//! `Appearance::from_name` biến một cái tên bất kỳ thành một chú mèo riêng. Cùng tên
//! (không phân biệt hoa thường, khoảng trắng hai đầu) luôn ra cùng một con.

use crate::palette::{Palette, Rgb};

/// Kiểu lông.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pattern {
    /// Mướp: vằn trên lưng, trán và đuôi.
    Tabby,
    /// Lông trơn một màu.
    Solid,
    /// Tuxedo: yếm, mõm và bàn chân trắng.
    Tuxedo,
    /// Tam thể: nền trắng, mảng cam và đen.
    Calico,
    /// Xiêm: thân kem, tai, mặt, đuôi và chân sẫm.
    Points,
}

impl Pattern {
    pub const ALL: [Pattern; 5] = [
        Pattern::Tabby,
        Pattern::Solid,
        Pattern::Tuxedo,
        Pattern::Calico,
        Pattern::Points,
    ];

    /// Mã lưu trong tệp cấu hình.
    pub fn id(self) -> &'static str {
        match self {
            Pattern::Tabby => "tabby",
            Pattern::Solid => "solid",
            Pattern::Tuxedo => "tuxedo",
            Pattern::Calico => "calico",
            Pattern::Points => "points",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.id() == id)
    }

    /// Tên tiếng Việt.
    pub fn name(self) -> &'static str {
        match self {
            Pattern::Tabby => "Mướp",
            Pattern::Solid => "Trơn",
            Pattern::Tuxedo => "Tuxedo",
            Pattern::Calico => "Tam thể",
            Pattern::Points => "Xiêm",
        }
    }

    /// Màu phụ dùng vào việc gì với kiểu lông này; `None` là kiểu không có màu phụ.
    pub fn trim_label(self) -> Option<&'static str> {
        match self {
            Pattern::Tabby => Some("Màu vằn"),
            Pattern::Solid => None,
            Pattern::Tuxedo => Some("Màu yếm và bàn chân"),
            Pattern::Calico => Some("Màu mảng loang"),
            Pattern::Points => Some("Màu tai, mặt và đuôi"),
        }
    }
}

/// Loài vật. Cùng một bộ xương bốn chân, khác nhau ở tai, mõm, đuôi và dáng người.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Species {
    #[default]
    Cat,
    /// Cáo: tai to nhọn, mõm dài, đuôi xù chóp trắng.
    Fox,
    /// Thỏ: tai dài dựng đứng, đuôi cục bông.
    Bunny,
    /// Gấu: tai tròn nhỏ, mõm to, đuôi cụt, người mập.
    Bear,
    /// Cún: tai cụp rủ hai bên, mõm to.
    Puppy,
    /// Gấu trúc: dáng gấu, quầng mắt đen.
    Panda,
    /// Hổ con: dáng mèo, tai tròn, vằn đậm.
    Tiger,
    /// Chuột hamster: tròn mập, tai tròn nhỏ, má phúng phính, đuôi cục xíu.
    Hamster,
    /// Gấu mèo: mặt nạ đen quanh mắt, mõm nhọn, đuôi xù khoanh vằn.
    Raccoon,
    /// Gấu trúc đỏ: tai tròn viền trắng, đốm trắng trên mặt, đuôi to khoanh vằn.
    RedPanda,
    /// Chuột nhắt: tai tròn thật to, mõm nhọn, đuôi dài mảnh.
    Mouse,
    /// Dê con: sừng nhỏ cong ra sau, tai chìa ngang, chòm râu dưới cằm.
    Goat,
    /// Rồng con: sừng nhỏ, gai lưng, cánh non và đuôi chóp hình lá.
    Dragon,
    /// Bê con: mõm hồng to có hai lỗ mũi, sừng nhú, tai chìa ngang.
    Cow,
    /// Heo con: mõm tròn dẹt, tai tam giác cụp về trước, đuôi cuộn.
    Pig,
    /// Hươu con: gạc nhỏ phân nhánh, tai thuôn, đốm trắng trên lưng, đuôi cụt.
    Deer,
    /// Koala: tai tròn thật to xù lông, mũi to sẫm hình bầu dục, không đuôi.
    Koala,
    /// Ong: bay lơ lửng, thân vàng sọc đen, râu có núm, cánh trong suốt vỗ liên tục.
    Bee,
    /// Sư tử con: bờm xù tròn quanh đầu, tai tròn nhỏ, đuôi mảnh có chùm lông ở chóp.
    Lion,
    /// Sóc: tai nhọn nhỏ, đuôi thật to xù cong vút lên lưng.
    Squirrel,
    /// Nhím: lưng phủ gai xoè, mõm nhọn mũi đen, tai tròn nhỏ; giật mình thì cuộn tròn.
    Hedgehog,
    /// Rái cá: thân dài, mõm bè có ria, tai tròn xíu, đuôi to khoẻ thon dần về chóp.
    Otter,
    /// Sói con: tai nhọn dựng cao, mõm dài, đuôi xù, yếm sáng; hay ngồi ngửa cổ tru.
    Wolf,
    /// Voi con: vòi dài rủ xuống, tai to bè phe phẩy, thân tròn, đuôi mảnh chóp có chùm.
    Elephant,
}

impl Species {
    pub const ALL: [Species; 24] = [
        Species::Cat,
        Species::Fox,
        Species::Bunny,
        Species::Bear,
        Species::Puppy,
        Species::Panda,
        Species::Tiger,
        Species::Hamster,
        Species::Raccoon,
        Species::RedPanda,
        Species::Mouse,
        Species::Goat,
        Species::Dragon,
        Species::Cow,
        Species::Pig,
        Species::Deer,
        Species::Koala,
        Species::Bee,
        Species::Lion,
        Species::Squirrel,
        Species::Hedgehog,
        Species::Otter,
        Species::Wolf,
        Species::Elephant,
    ];

    /// Mã lưu trong tệp cấu hình.
    pub fn id(self) -> &'static str {
        match self {
            Species::Cat => "cat",
            Species::Fox => "fox",
            Species::Bunny => "bunny",
            Species::Bear => "bear",
            Species::Puppy => "puppy",
            Species::Panda => "panda",
            Species::Tiger => "tiger",
            Species::Hamster => "hamster",
            Species::Raccoon => "raccoon",
            Species::RedPanda => "red-panda",
            Species::Mouse => "mouse",
            Species::Goat => "goat",
            Species::Dragon => "dragon",
            Species::Cow => "cow",
            Species::Pig => "pig",
            Species::Deer => "deer",
            Species::Koala => "koala",
            Species::Bee => "bee",
            Species::Lion => "lion",
            Species::Squirrel => "squirrel",
            Species::Hedgehog => "hedgehog",
            Species::Otter => "otter",
            Species::Wolf => "wolf",
            Species::Elephant => "elephant",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.id() == id)
    }

    /// Tên tiếng Việt.
    pub fn name(self) -> &'static str {
        match self {
            Species::Cat => "Mèo",
            Species::Fox => "Cáo",
            Species::Bunny => "Thỏ",
            Species::Bear => "Gấu",
            Species::Puppy => "Cún",
            Species::Panda => "Gấu trúc",
            Species::Tiger => "Hổ con",
            Species::Hamster => "Chuột hamster",
            Species::Raccoon => "Gấu mèo",
            Species::RedPanda => "Gấu trúc đỏ",
            Species::Mouse => "Chuột nhắt",
            Species::Goat => "Dê con",
            Species::Dragon => "Rồng con",
            Species::Cow => "Bê con",
            Species::Pig => "Heo con",
            Species::Deer => "Hươu con",
            Species::Koala => "Koala",
            Species::Bee => "Ong",
            Species::Lion => "Sư tử con",
            Species::Squirrel => "Sóc",
            Species::Hedgehog => "Nhím",
            Species::Otter => "Rái cá",
            Species::Wolf => "Sói con",
            Species::Elephant => "Voi con",
        }
    }

    /// Đặt các thông số hành vi riêng của loài: món ăn vặt, thỏ đi bằng cách nhảy cóc...
    pub fn tune(self, c: &mut miu_core::PetConfig) {
        c.food = self.food();
        c.snack_chance = self.snack_chance();
        c.hop_gait = matches!(self, Species::Bunny | Species::Squirrel);
        self.pace(c);
        c.happy_wag = self == Species::Puppy;
        c.dive_pounce = self == Species::Fox;
        c.rears_up = matches!(self, Species::Bear | Species::Panda);
        // Gấu, gấu trúc và thỏ không chạy vòng quanh con trỏ.
        if matches!(
            self,
            Species::Bear | Species::Panda | Species::Bunny | Species::Koala
        ) {
            c.zoom_chance = 0.0;
        }
        c.chases_tail = matches!(
            self,
            Species::Cat | Species::Puppy | Species::Tiger | Species::Dragon | Species::Lion
        );
        c.kneads = matches!(self, Species::Cat | Species::Tiger);
        c.washes_face = matches!(
            self,
            Species::Bunny
                | Species::Hamster
                | Species::Raccoon
                | Species::Mouse
                | Species::Squirrel
        );
        c.scratches_back = matches!(
            self,
            Species::Bear | Species::Panda | Species::RedPanda | Species::Koala
        );
        c.listens = matches!(
            self,
            Species::Fox
                | Species::Bunny
                | Species::Mouse
                | Species::Goat
                | Species::Cow
                | Species::Deer
                | Species::Squirrel
        );
        // Heo con hay dụi mõm xuống đất đánh hơi như đang tìm đồ ăn; cún cũng mê đánh hơi.
        if self == Species::Pig {
            c.zoom_chance = 0.0;
        }
        c.sniffs = matches!(self, Species::Pig | Species::Puppy);
        // Ong báo chỗ có mật bằng điệu nhảy lắc hình số 8.
        c.waggles = self == Species::Bee;
        // Nhím giật mình thì cuộn tròn thành quả bóng gai, nằm im một lúc mới mở ra.
        c.curls_up = self == Species::Hedgehog;
        // Rái cá hay ngồi chụm tay xoa xoa như đang chà hòn sỏi.
        c.rubs_paws = self == Species::Otter;
        // Sói con thỉnh thoảng ngồi ngửa cổ tru một tràng dài.
        c.howls = self == Species::Wolf;
        // Voi con nghịch nước: ngẩng vòi phun một vòng tia nước.
        c.sprays = self == Species::Elephant;
        if c.curls_up {
            c.startle_time = 2.0;
        }
    }

    /// Món ăn vặt của loài: mèo và hổ gặm cá khô, cún gặm xương, gấu liếm mật ong,
    /// gấu trúc và gấu trúc đỏ nhai tre, cáo và gấu mèo ăn quả mọng, thỏ, hamster,
    /// chuột, dê và bê gặm cà rốt, rồng nhai cá, heo ăn quả mọng.
    pub fn food(self) -> miu_core::Food {
        use miu_core::Food;
        match self {
            Species::Cat | Species::Tiger | Species::Dragon | Species::Lion | Species::Otter => {
                Food::Fish
            }
            Species::Puppy | Species::Wolf => Food::Bone,
            Species::Bunny
            | Species::Hamster
            | Species::Mouse
            | Species::Goat
            | Species::Cow
            | Species::Deer => Food::Carrot,
            Species::Bear | Species::Bee => Food::Honey,
            // Koala nhai lá; gần nhất trong các món là cành tre lá xanh.
            Species::Panda | Species::RedPanda | Species::Koala | Species::Elephant => Food::Bamboo,
            Species::Fox
            | Species::Raccoon
            | Species::Pig
            | Species::Squirrel
            | Species::Hedgehog => Food::Berry,
        }
    }

    /// Nhịp di chuyển riêng: koala lững thững, bò và gấu chậm rãi nặng nề, hươu, chuột
    /// và sóc lanh lẹ. Koala buồn ngủ sớm, sóc hiếu động ít chịu ngủ.
    fn pace(self, c: &mut miu_core::PetConfig) {
        let (speed, accel) = match self {
            Species::Koala => (0.55, 0.6),
            Species::Cow => (0.7, 0.7),
            Species::Bear | Species::Panda => (0.8, 0.75),
            Species::Pig => (0.85, 0.9),
            Species::Dragon | Species::Lion => (0.95, 0.9),
            Species::Fox | Species::Deer => (1.12, 1.15),
            Species::Mouse | Species::Squirrel => (1.18, 1.4),
            Species::Hamster => (0.9, 1.3),
            // Nhím chân ngắn: đi lon ton không nhanh, nhưng khởi động và dừng gấp.
            Species::Hedgehog => (0.8, 1.25),
            // Rái cá uốn người lướt nhanh, bám theo con trỏ rất lanh.
            Species::Otter => (1.08, 1.2),
            // Sói chạy bền, sải dài.
            Species::Wolf => (1.1, 1.0),
            // Voi con đi chậm chắc, lắc lư.
            Species::Elephant => (0.75, 0.7),
            _ => (1.0, 1.0),
        };
        c.max_speed *= speed;
        c.run_speed *= speed;
        c.accel *= accel;
        let (sit, sleep) = match self {
            Species::Koala => (1.5, 12.0),
            Species::Bear | Species::Panda | Species::Lion | Species::Elephant => (2.2, 18.0),
            Species::Squirrel | Species::Mouse => (3.5, 40.0),
            _ => (1.0, 1.0),
        };
        if sit != 1.0 {
            c.sit_after = sit;
            c.sleep_after = sleep;
        }
    }

    /// Tỉ lệ tự lôi đồ ăn vặt ra gặm lúc rảnh: thỏ mê cà rốt, loài khác thỉnh thoảng.
    pub fn snack_chance(self) -> f32 {
        match self {
            Species::Bunny => 0.4,
            Species::Hamster => 0.35,
            Species::Mouse => 0.3,
            Species::Goat => 0.2,
            Species::Pig => 0.35,
            Species::Cow => 0.15,
            Species::Squirrel => 0.4,
            Species::Hedgehog => 0.25,
            _ => 0.0,
        }
    }
}

/// Phụ kiện đeo trên người.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Accessory {
    None,
    Bell,
    Bow,
    Flower,
    Scarf,
    /// Mũ Noel đỏ vành trắng.
    SantaHat,
    /// Kính tròn gọng mảnh.
    Glasses,
    /// Vòng hoa vắt qua đỉnh đầu.
    FlowerCrown,
    /// Nơ to buộc trên tai, có hai dải ruy băng.
    EarBow,
    /// Áo choàng anh hùng buộc ở cổ, bay phấp phới sau lưng.
    Cape,
    /// Mặt nạ che mắt kiểu anh hùng, khoét hai lỗ tròn.
    Mask,
}

impl Accessory {
    pub const ALL: [Accessory; 11] = [
        Accessory::None,
        Accessory::Bell,
        Accessory::Bow,
        Accessory::Flower,
        Accessory::Scarf,
        Accessory::SantaHat,
        Accessory::Glasses,
        Accessory::FlowerCrown,
        Accessory::EarBow,
        Accessory::Cape,
        Accessory::Mask,
    ];

    /// Mã lưu trong tệp cấu hình.
    pub fn id(self) -> &'static str {
        match self {
            Accessory::None => "none",
            Accessory::Bell => "bell",
            Accessory::Bow => "bow",
            Accessory::Flower => "flower",
            Accessory::Scarf => "scarf",
            Accessory::SantaHat => "santa-hat",
            Accessory::Glasses => "glasses",
            Accessory::FlowerCrown => "flower-crown",
            Accessory::EarBow => "ear-bow",
            Accessory::Cape => "cape",
            Accessory::Mask => "mask",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.id() == id)
    }

    /// Tên tiếng Việt.
    pub fn name(self) -> &'static str {
        match self {
            Accessory::None => "Không",
            Accessory::Bell => "Chuông",
            Accessory::Bow => "Nơ",
            Accessory::Flower => "Hoa",
            Accessory::Scarf => "Khăn",
            Accessory::SantaHat => "Mũ Noel",
            Accessory::Glasses => "Kính",
            Accessory::FlowerCrown => "Vòng hoa",
            Accessory::EarBow => "Nơ tai",
            Accessory::Cape => "Áo choàng",
            Accessory::Mask => "Mặt nạ",
        }
    }
}

/// Một mảng màu của mèo tam thể, toạ độ tương đối trong hình elip của thân hoặc đầu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub color: Rgb,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Appearance {
    pub species: Species,
    pub palette: Palette,
    pub pattern: Pattern,
    pub accessory: Accessory,
    pub accessory_color: Rgb,
    /// Độ mũm mĩm của thân, khoảng 0.92..1.12.
    pub chubby: f32,
    pub ear_size: f32,
    pub eye_size: f32,
    pub tail_length: f32,
    /// Màu đuôi, bàn chân, mặt (khác màu lông với mèo Xiêm, tuxedo).
    pub tail_color: Rgb,
    pub paw_color: Rgb,
    pub ear_color: Rgb,
    pub patches: Vec<Patch>,
    /// Màu mắt trái khi hai mắt khác màu (mèo "mắt âm dương").
    pub odd_eye: Option<Rgb>,
    /// Độ dày viền sticker, 0 là bỏ viền, 1 là mặc định.
    pub edge: f32,
    /// Màu viền sticker.
    pub edge_color: Rgb,
    odd_eye_name: &'static str,
    fur_name: &'static str,
    eye_name: &'static str,
    accessory_color_name: &'static str,
}

struct Fur {
    name: &'static str,
    fur: Rgb,
    shade: Rgb,
    stripe: Rgb,
    cream: Rgb,
    outline: Rgb,
}

const FURS: [Fur; 7] = [
    Fur {
        name: "cam",
        fur: [246, 166, 86],
        shade: [222, 134, 62],
        stripe: [214, 116, 48],
        cream: [255, 240, 222],
        outline: [92, 52, 36],
    },
    Fur {
        name: "kem",
        fur: [247, 214, 160],
        shade: [228, 186, 128],
        stripe: [214, 158, 98],
        cream: [255, 246, 232],
        outline: [110, 72, 44],
    },
    Fur {
        name: "xám",
        fur: [176, 182, 196],
        shade: [146, 152, 168],
        stripe: [120, 126, 146],
        cream: [240, 242, 248],
        outline: [52, 54, 70],
    },
    Fur {
        name: "xanh tro",
        fur: [140, 156, 182],
        shade: [114, 130, 158],
        stripe: [96, 110, 140],
        cream: [226, 232, 242],
        outline: [40, 46, 66],
    },
    Fur {
        name: "nâu",
        fur: [170, 120, 84],
        shade: [140, 96, 64],
        stripe: [110, 72, 46],
        cream: [246, 228, 208],
        outline: [60, 36, 24],
    },
    Fur {
        name: "mun",
        fur: [64, 62, 74],
        shade: [46, 44, 54],
        stripe: [40, 38, 48],
        cream: [92, 90, 104],
        outline: [20, 18, 26],
    },
    Fur {
        name: "trắng",
        fur: [248, 246, 242],
        shade: [224, 220, 214],
        stripe: [206, 200, 192],
        cream: [255, 255, 255],
        outline: [96, 88, 84],
    },
];

const EYES: [(&str, Rgb); 5] = [
    ("xanh lá", [112, 186, 96]),
    ("hổ phách", [236, 176, 60]),
    ("xanh dương", [96, 160, 230]),
    ("màu đồng", [214, 128, 60]),
    ("ngọc lục bảo", [64, 170, 150]),
];

const ACCESSORY_COLORS: [(&str, Rgb); 6] = [
    ("đỏ", [226, 72, 80]),
    ("hồng", [240, 130, 170]),
    ("xanh", [80, 140, 220]),
    ("vàng", [240, 190, 60]),
    ("tím", [150, 110, 210]),
    ("xanh lá", [90, 170, 100]),
];

const WHITE: Rgb = [252, 250, 246];
const GINGER: Rgb = [240, 150, 70];
const INK: Rgb = [58, 54, 64];
const POINT_BROWN: Rgb = [112, 82, 66];

/// Bộ sinh số ngẫu nhiên nhỏ, ổn định giữa các phiên bản (không phụ thuộc thư viện ngoài).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }

    fn index(&mut self, n: usize) -> usize {
        ((self.next() * n as f32) as usize).min(n - 1)
    }

    /// Chọn theo trọng số.
    fn weighted<T: Copy>(&mut self, items: &[(T, u32)]) -> T {
        let total: u32 = items.iter().map(|i| i.1).sum();
        let mut x = (self.next() * total as f32) as u32;
        for &(item, w) in items {
            if x < w {
                return item;
            }
            x -= w;
        }
        items[items.len() - 1].0
    }
}

/// FNV-1a 64 bit trên tên đã chuẩn hoá.
fn hash_name(name: &str) -> u64 {
    let normalized = name.trim().to_lowercase();
    normalized.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}

impl Default for Appearance {
    /// Mèo mướp cam mắt xanh lá, không phụ kiện.
    fn default() -> Self {
        Self::from_palette(Palette::default())
    }
}

impl Appearance {
    /// Mèo mướp với bảng màu cho trước.
    pub fn from_palette(palette: Palette) -> Self {
        Self {
            species: Species::Cat,
            tail_color: palette.fur,
            paw_color: palette.cream,
            ear_color: palette.fur,
            palette,
            pattern: Pattern::Tabby,
            accessory: Accessory::None,
            accessory_color: ACCESSORY_COLORS[0].1,
            chubby: 1.0,
            ear_size: 1.0,
            eye_size: 1.0,
            tail_length: 1.0,
            patches: Vec::new(),
            odd_eye: None,
            edge: 1.0,
            edge_color: crate::EDGE_PAPER,
            odd_eye_name: "",
            fur_name: "cam",
            eye_name: "xanh lá",
            accessory_color_name: "đỏ",
        }
    }

    /// Tên trùng một nhân vật dựng sẵn (không phân biệt hoa thường) thì ra đúng nhân vật đó,
    /// còn lại sinh một chú mèo riêng từ tên.
    pub fn from_name(name: &str) -> Self {
        let wanted = name.trim().to_lowercase();
        if let Some((_, look)) = crate::roster::all()
            .into_iter()
            .find(|(n, _)| n.to_lowercase() == wanted)
        {
            return look;
        }
        let mut rng = Rng(hash_name(name));
        // Vài vòng đầu để trộn đều các bit của hash.
        for _ in 0..3 {
            rng.next();
        }
        let pattern = rng.weighted(&[
            (Pattern::Tabby, 35),
            (Pattern::Solid, 20),
            (Pattern::Tuxedo, 15),
            (Pattern::Calico, 15),
            (Pattern::Points, 15),
        ]);
        let mut fur = &FURS[rng.index(FURS.len())];
        match pattern {
            Pattern::Calico => fur = &FURS[6],
            Pattern::Points => fur = &FURS[1],
            Pattern::Tuxedo if fur.name == "trắng" || fur.name == "kem" => fur = &FURS[5],
            _ => {}
        }
        let (mut eye_name, mut eye) = EYES[rng.index(EYES.len())];
        if pattern == Pattern::Points {
            (eye_name, eye) = EYES[2];
        }
        let accessory = rng.weighted(&[
            (Accessory::None, 30),
            (Accessory::Bell, 25),
            (Accessory::Bow, 20),
            (Accessory::Flower, 15),
            (Accessory::Scarf, 10),
        ]);
        let (accessory_color_name, accessory_color) =
            ACCESSORY_COLORS[rng.index(ACCESSORY_COLORS.len())];

        let palette = Palette {
            fur: fur.fur,
            fur_shade: fur.shade,
            stripe: fur.stripe,
            cream: fur.cream,
            outline: fur.outline,
            eye,
            ..Palette::default()
        };
        let point = if rng.next() < 0.5 { POINT_BROWN } else { INK };
        let (tail_color, paw_color, ear_color) = match pattern {
            Pattern::Points => (point, point, point),
            Pattern::Tuxedo => (fur.fur, WHITE, fur.fur),
            _ => (fur.fur, fur.cream, fur.fur),
        };
        let patches = if pattern == Pattern::Calico {
            (0..4)
                .map(|i| Patch {
                    x: rng.range(-0.8, 0.8),
                    y: rng.range(-1.0, 0.2),
                    size: rng.range(0.35, 0.6),
                    color: if i % 2 == 0 { GINGER } else { INK },
                })
                .collect()
        } else {
            Vec::new()
        };
        let palette = if pattern == Pattern::Tuxedo {
            Palette {
                cream: WHITE,
                ..palette
            }
        } else {
            palette
        };
        Self {
            species: Species::Cat,
            palette,
            pattern,
            accessory,
            accessory_color,
            chubby: rng.range(0.92, 1.12),
            ear_size: rng.range(0.88, 1.12),
            eye_size: rng.range(0.9, 1.12),
            tail_length: rng.range(0.9, 1.15),
            tail_color,
            paw_color,
            ear_color,
            patches,
            odd_eye: None,
            edge: 1.0,
            edge_color: crate::EDGE_PAPER,
            odd_eye_name: "",
            fur_name: fur.name,
            eye_name,
            accessory_color_name,
        }
    }

    /// Mô tả ngắn bằng tiếng Việt, ví dụ "Mướp cam · mắt xanh lá · đeo chuông đỏ".
    /// Cho mắt trái một màu khác, ví dụ mèo trắng mắt xanh một bên vàng một bên.
    pub fn with_odd_eye(mut self, color: Rgb, name: &'static str) -> Self {
        self.odd_eye = Some(color);
        self.odd_eye_name = name;
        self
    }

    fn eye_text(&self) -> String {
        match self.odd_eye {
            Some(_) => format!("{} và {}", self.eye_name, self.odd_eye_name),
            None => self.eye_name.to_string(),
        }
    }

    pub fn describe(&self) -> String {
        if self.species != Species::Cat {
            let extra = self.accessory_text();
            return format!(
                "{} {} · mắt {}{extra}",
                self.species.name(),
                self.fur_name,
                self.eye_text()
            );
        }
        let coat = match self.pattern {
            Pattern::Tabby => format!("Mướp {}", self.fur_name),
            Pattern::Solid => format!("Lông {} trơn", self.fur_name),
            Pattern::Tuxedo => format!("Tuxedo {}", self.fur_name),
            Pattern::Calico => "Tam thể".to_string(),
            Pattern::Points => "Mèo Xiêm".to_string(),
        };
        let extra = self.accessory_text();
        format!("{coat} · mắt {}{extra}", self.eye_text())
    }

    fn accessory_text(&self) -> String {
        match self.accessory {
            Accessory::None => String::new(),
            Accessory::Bell => format!(" · đeo chuông {}", self.accessory_color_name),
            Accessory::Bow => format!(" · thắt nơ {}", self.accessory_color_name),
            Accessory::Flower => format!(" · cài hoa {}", self.accessory_color_name),
            Accessory::Scarf => format!(" · quàng khăn {}", self.accessory_color_name),
            Accessory::SantaHat => " · đội mũ Noel".to_string(),
            Accessory::Glasses => format!(" · đeo kính gọng {}", self.accessory_color_name),
            Accessory::FlowerCrown => format!(" · đội vòng hoa {}", self.accessory_color_name),
            Accessory::EarBow => format!(" · thắt nơ tai {}", self.accessory_color_name),
            Accessory::Cape => format!(" · khoác áo choàng {}", self.accessory_color_name),
            Accessory::Mask => format!(" · đeo mặt nạ {}", self.accessory_color_name),
        }
    }

    /// Bộ nhân vật dựng sẵn, theo thứ tự hiện trong phần chọn nhân vật.
    pub fn characters() -> Vec<(&'static str, Appearance)> {
        crate::roster::all()
    }

    /// Bộ nhân vật dựng sẵn kèm nhóm và lời giới thiệu.
    pub fn roster() -> Vec<crate::Character> {
        crate::roster::entries()
    }

    /// Dựng một nhân vật từ các thông số rời (dùng cho bộ nhân vật dựng sẵn).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn preset(
        species: Species,
        pattern: Pattern,
        palette: Palette,
        fur_name: &'static str,
        eye_name: &'static str,
        (accessory, accessory_color_name, accessory_color): (Accessory, &'static str, Rgb),
        (tail_color, paw_color, ear_color): (Rgb, Rgb, Rgb),
        (chubby, ear_size, eye_size, tail_length): (f32, f32, f32, f32),
    ) -> Self {
        Self {
            species,
            palette,
            pattern,
            accessory,
            accessory_color,
            chubby,
            ear_size,
            eye_size,
            tail_length,
            tail_color,
            paw_color,
            ear_color,
            patches: Vec::new(),
            odd_eye: None,
            edge: 1.0,
            edge_color: crate::EDGE_PAPER,
            odd_eye_name: "",
            fur_name,
            eye_name,
            accessory_color_name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn each_species_eats_its_own_food() {
        use miu_core::{Food, PetConfig};
        let food = |sp: Species| {
            let mut c = PetConfig::default();
            sp.tune(&mut c);
            c.food
        };
        assert_eq!(food(Species::Cat), Food::Fish);
        assert_eq!(food(Species::Tiger), Food::Fish);
        assert_eq!(food(Species::Puppy), Food::Bone);
        assert_eq!(food(Species::Bunny), Food::Carrot);
        assert_eq!(food(Species::Hamster), Food::Carrot);
        assert_eq!(food(Species::Bear), Food::Honey);
        assert_eq!(food(Species::Panda), Food::Bamboo);
        assert_eq!(food(Species::Fox), Food::Berry);
        let used: HashSet<Food> = Species::ALL.into_iter().map(food).collect();
        assert_eq!(used.len(), Food::ALL.len(), "món nào cũng có loài ăn");
    }

    #[test]
    fn each_species_moves_at_its_own_pace() {
        use miu_core::PetConfig;
        let tuned = |sp: Species| {
            let mut c = PetConfig::default();
            sp.tune(&mut c);
            c
        };
        let (cat, koala, squirrel) = (
            tuned(Species::Cat),
            tuned(Species::Koala),
            tuned(Species::Squirrel),
        );
        assert!(koala.max_speed < cat.max_speed * 0.7);
        assert!(squirrel.max_speed > cat.max_speed);
        assert!(koala.sleep_after < cat.sleep_after);
        assert!(squirrel.hop_gait && !cat.hop_gait);
        // Ngưỡng chạy co theo tốc độ tối đa: loài chậm vẫn chuyển sang chạy được.
        assert!(koala.run_speed < koala.max_speed);
    }

    #[test]
    fn each_species_gets_only_fitting_tricks() {
        use miu_core::{PetConfig, Trick};
        let tricks = |sp: Species| {
            let mut c = PetConfig::default();
            sp.tune(&mut c);
            Trick::ALL
                .into_iter()
                .filter(|t| t.available(&c))
                .collect::<Vec<_>>()
        };
        let cat = tricks(Species::Cat);
        assert!(cat.contains(&Trick::Knead) && cat.contains(&Trick::ChaseTail));
        assert!(cat.contains(&Trick::Zoom) && !cat.contains(&Trick::Binky));
        let bunny = tricks(Species::Bunny);
        assert!(bunny.contains(&Trick::Binky) && bunny.contains(&Trick::FaceWash));
        assert!(bunny.contains(&Trick::Listen) && !bunny.contains(&Trick::Zoom));
        let bear = tricks(Species::Panda);
        assert!(bear.contains(&Trick::Rear) && bear.contains(&Trick::BackScratch));
        assert!(!bear.contains(&Trick::Zoom) && !bear.contains(&Trick::ChaseTail));
        let fox = tricks(Species::Fox);
        assert!(fox.contains(&Trick::Listen) && fox.contains(&Trick::Zoom));
        assert!(tricks(Species::Hamster).contains(&Trick::FaceWash));
        assert!(!tricks(Species::Puppy).contains(&Trick::Knead));
        for sp in Species::ALL {
            assert!(tricks(sp).contains(&Trick::Eat), "{sp:?}");
        }
    }

    #[test]
    fn ids_round_trip() {
        for s in Species::ALL {
            assert_eq!(Species::from_id(s.id()), Some(s));
        }
        for p in Pattern::ALL {
            assert_eq!(Pattern::from_id(p.id()), Some(p));
        }
        for a in Accessory::ALL {
            assert_eq!(Accessory::from_id(a.id()), Some(a));
        }
        assert_eq!(Species::from_id("unicorn"), None);
    }

    #[test]
    fn same_name_gives_the_same_cat() {
        assert_eq!(
            Appearance::from_name("Miu"),
            Appearance::from_name("  miu ")
        );
        assert_ne!(Appearance::from_name("Miu"), Appearance::from_name("Mun"));
    }

    #[test]
    fn names_cover_every_pattern_and_accessory() {
        let cats: Vec<_> = (0..300)
            .map(|i| Appearance::from_name(&format!("mèo {i}")))
            .collect();
        let patterns: HashSet<_> = cats.iter().map(|c| c.pattern).collect();
        let accessories: HashSet<_> = cats.iter().map(|c| c.accessory).collect();
        let furs: HashSet<_> = cats.iter().map(|c| c.palette.fur).collect();
        assert_eq!(patterns.len(), 5);
        assert_eq!(accessories.len(), 5);
        assert!(furs.len() >= 5);
    }

    #[test]
    fn roster_has_every_species_and_unique_names() {
        let all = Appearance::characters();
        assert!(all.len() >= 40, "{}", all.len());
        let species: HashSet<_> = all.iter().map(|c| c.1.species).collect();
        assert_eq!(species.len(), Species::ALL.len());
        let names: HashSet<_> = all.iter().map(|c| c.0).collect();
        assert_eq!(names.len(), all.len());
        assert_eq!(Appearance::from_name(" trúc ").species, Species::Panda);
        let roster = Appearance::roster();
        for g in crate::Group::ALL {
            assert!(roster.iter().any(|c| c.group == g), "{g:?}");
        }
        assert!(roster.iter().all(|c| !c.note.is_empty()));
        let worn: HashSet<_> = roster.iter().map(|c| c.look.accessory).collect();
        assert_eq!(worn.len(), Accessory::ALL.len());
    }

    #[test]
    fn describe_is_vietnamese_and_mentions_the_eyes() {
        let d = Appearance::from_name("Bơ").describe();
        assert!(d.contains("mắt"), "{d}");
        assert_eq!(Appearance::default().describe(), "Mướp cam · mắt xanh lá");
    }

    #[test]
    fn odd_eyes_are_named_in_the_description() {
        let look = Appearance::default().with_odd_eye([226, 168, 60], "vàng");
        assert_eq!(look.describe(), "Mướp cam · mắt xanh lá và vàng");
        assert!(
            Appearance::characters()
                .iter()
                .any(|(_, a)| a.odd_eye.is_some())
        );
    }
}
