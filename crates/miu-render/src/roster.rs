//! Bộ nhân vật dựng sẵn: mèo nhiều kiểu lông và các loài khác trên cùng bộ xương.
//!
//! Mỗi nhân vật có tên tiếng Việt riêng, một nhóm để lọc và một câu giới thiệu ngắn.
//! Màu do MiuDesk tự chọn.

mod more;

use crate::appearance::{Accessory, Appearance, Patch, Pattern, Species};
use crate::palette::{Palette, Rgb};

/// Nhóm nhân vật trong phần chọn nhân vật.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Cat,
    /// Các loài khác mèo.
    Friend,
    /// Nhân vật mặc đồ lễ hội: Noel, Tết, Trung thu, Halloween.
    Festive,
    /// Nhân vật anh hùng đeo áo choàng hoặc mặt nạ.
    Hero,
}

impl Group {
    pub const ALL: [Group; 4] = [Group::Cat, Group::Friend, Group::Festive, Group::Hero];

    /// Tên tiếng Việt.
    pub fn name(self) -> &'static str {
        match self {
            Group::Cat => "Mèo",
            Group::Friend => "Bạn thú",
            Group::Festive => "Lễ hội",
            Group::Hero => "Anh hùng",
        }
    }
}

/// Một nhân vật dựng sẵn.
#[derive(Clone, Debug)]
pub struct Character {
    pub name: &'static str,
    pub group: Group,
    /// Một câu giới thiệu ngắn.
    pub note: &'static str,
    pub look: Appearance,
}

/// Nhóm và lời giới thiệu của bộ nhân vật đầu tiên, theo đúng thứ tự trong `classic`.
const CLASSIC_INFO: [(Group, &str); 18] = [
    (
        Group::Cat,
        "Mèo mướp cam mắt xanh, linh vật đầu tiên của MiuDesk.",
    ),
    (Group::Cat, "Mèo mun đeo chuông đỏ, đi đâu cũng leng keng."),
    (
        Group::Cat,
        "Tuxedo đen yếm trắng thắt nơ, lịch sự như đi dự tiệc.",
    ),
    (
        Group::Cat,
        "Mèo tam thể cài hoa hồng, mang may mắn tới bàn làm việc.",
    ),
    (Group::Cat, "Mèo Xiêm thân kem mặt sẫm, đôi mắt xanh biếc."),
    (Group::Cat, "Mèo mướp xám hay lảng vảng như làn khói."),
    (
        Group::Friend,
        "Cáo cam đuôi xù chóp trắng, thích vồ con trỏ.",
    ),
    (Group::Friend, "Thỏ trắng tai dài, nhảy cóc khắp màn hình."),
    (
        Group::Friend,
        "Gấu nâu mũm mĩm, hay đứng hai chân vươn vai.",
    ),
    (Group::Friend, "Cún vàng tai cụp, vui là vẫy đuôi tít."),
    (Group::Friend, "Gấu trúc quầng mắt đen, ăn xong là ngủ."),
    (Group::Friend, "Hổ con vằn đậm, gầm thì nhỏ mà oai thì to."),
    (Group::Friend, "Cún nâu yếm trắng quàng khăn vàng."),
    (Group::Friend, "Cáo trắng như tuyết, đeo chuông xanh."),
    (Group::Friend, "Thỏ nâu yếm trắng, gặm cà rốt cả ngày."),
    (
        Group::Cat,
        "Mèo trắng hai màu mắt, một bên xanh một bên vàng.",
    ),
    (
        Group::Friend,
        "Cún corgi chân ngắn đuôi cụt, quàng khăn xanh.",
    ),
    (
        Group::Friend,
        "Hamster vàng cam má phúng phính, thắt nơ đỏ.",
    ),
];

/// Toàn bộ nhân vật dựng sẵn: bộ đầu tiên rồi tới các nhân vật thêm sau.
pub fn entries() -> Vec<Character> {
    let mut list: Vec<Character> = classic()
        .into_iter()
        .zip(CLASSIC_INFO)
        .map(|((name, look), (group, note))| Character {
            name,
            group,
            note,
            look,
        })
        .collect();
    list.extend(more::SPECS.iter().map(|s| Character {
        name: s.name,
        group: s.group,
        note: s.note,
        look: from_spec(s),
    }));
    list
}

pub fn all() -> Vec<(&'static str, Appearance)> {
    entries().into_iter().map(|c| (c.name, c.look)).collect()
}

fn from_spec(s: &more::Spec) -> Appearance {
    let [fur, shade, stripe, cream, outline] = s.coat;
    let [tail, paw, ear] = s.trims;
    let [chubby, ears, eyes, tail_len] = s.shape;
    let mut a = Appearance::preset(
        s.species,
        s.pattern,
        pal(fur, shade, stripe, cream, outline, s.eye.1),
        s.fur_name,
        s.eye.0,
        s.wear,
        (tail, paw, ear),
        (chubby, ears, eyes, tail_len),
    );
    if s.pattern == Pattern::Calico {
        // Đốm loang cố định một màu (màu vằn): bò sữa đốm đen, heo lấm bùn.
        const SPOTS: [(f32, f32, f32); 4] = [
            (-0.5, -0.55, 0.5),
            (0.5, -0.15, 0.42),
            (-0.05, 0.15, 0.36),
            (0.55, -0.8, 0.34),
        ];
        a.patches = SPOTS
            .iter()
            .map(|&(x, y, size)| Patch {
                x,
                y,
                size,
                color: stripe,
            })
            .collect();
    }
    a
}

const RED: (Accessory, &str, Rgb) = (Accessory::None, "đỏ", [226, 72, 80]);

fn pal(fur: Rgb, shade: Rgb, stripe: Rgb, cream: Rgb, outline: Rgb, eye: Rgb) -> Palette {
    Palette {
        fur,
        fur_shade: shade,
        stripe,
        cream,
        outline,
        eye,
        ..Palette::default()
    }
}

fn wear(kind: Accessory, name: &'static str, color: Rgb) -> (Accessory, &'static str, Rgb) {
    (kind, name, color)
}

/// Bộ nhân vật đầu tiên.
fn classic() -> Vec<(&'static str, Appearance)> {
    use Pattern::*;
    use Species::*;
    let white: Rgb = [252, 250, 246];
    let ink: Rgb = [46, 44, 54];
    let mut list = vec![
        (
            "Miu",
            Appearance::preset(
                Cat,
                Tabby,
                Palette::default(),
                "cam",
                "xanh lá",
                RED,
                ([246, 166, 86], [255, 240, 222], [246, 166, 86]),
                (1.0, 1.0, 1.0, 1.0),
            ),
        ),
        (
            "Mun",
            Appearance::preset(
                Cat,
                Solid,
                pal(
                    [58, 56, 68],
                    [42, 40, 50],
                    [48, 46, 56],
                    [74, 72, 86],
                    [18, 16, 24],
                    [240, 200, 70],
                ),
                "mun",
                "vàng",
                wear(Accessory::Bell, "đỏ", [226, 72, 80]),
                ([58, 56, 68], [58, 56, 68], [58, 56, 68]),
                (1.0, 1.05, 1.08, 1.05),
            ),
        ),
        (
            "Tiêu",
            Appearance::preset(
                Cat,
                Tuxedo,
                pal(
                    [52, 52, 60],
                    [38, 38, 46],
                    [44, 44, 52],
                    white,
                    [18, 18, 24],
                    [140, 204, 96],
                ),
                "mun",
                "xanh lá",
                wear(Accessory::Bow, "đỏ", [226, 72, 80]),
                ([52, 52, 60], white, [52, 52, 60]),
                (1.0, 1.0, 1.0, 1.0),
            ),
        ),
        ("Bông", {
            let mut a = Appearance::preset(
                Cat,
                Calico,
                pal(
                    white,
                    [226, 220, 212],
                    [206, 200, 192],
                    [255, 255, 255],
                    [110, 96, 86],
                    [112, 186, 96],
                ),
                "trắng",
                "xanh lá",
                wear(Accessory::Flower, "hồng", [240, 130, 170]),
                (white, white, white),
                (1.02, 1.0, 1.05, 1.0),
            );
            a.patches = vec![
                crate::Patch {
                    x: -0.5,
                    y: -0.6,
                    size: 0.55,
                    color: [240, 150, 70],
                },
                crate::Patch {
                    x: 0.5,
                    y: -0.4,
                    size: 0.45,
                    color: ink,
                },
                crate::Patch {
                    x: 0.2,
                    y: -0.2,
                    size: 0.4,
                    color: [240, 150, 70],
                },
            ];
            a
        }),
        (
            "Sữa",
            Appearance::preset(
                Cat,
                Points,
                pal(
                    [240, 226, 204],
                    [220, 204, 178],
                    [200, 180, 150],
                    [252, 246, 236],
                    [92, 70, 56],
                    [100, 170, 234],
                ),
                "kem",
                "xanh dương",
                wear(Accessory::Scarf, "xanh", [80, 140, 220]),
                ([86, 64, 52], [86, 64, 52], [86, 64, 52]),
                (0.96, 1.08, 1.05, 1.1),
            ),
        ),
        (
            "Khói",
            Appearance::preset(
                Cat,
                Tabby,
                pal(
                    [150, 158, 172],
                    [124, 132, 148],
                    [92, 100, 116],
                    [232, 236, 242],
                    [48, 52, 66],
                    [242, 210, 76],
                ),
                "xám khói",
                "vàng",
                wear(Accessory::Bell, "tím", [150, 110, 210]),
                ([150, 158, 172], [232, 236, 242], [150, 158, 172]),
                (1.1, 1.0, 1.0, 1.0),
            ),
        ),
        (
            "Cam Cam",
            Appearance::preset(
                Fox,
                Tuxedo,
                pal(
                    [232, 110, 52],
                    [204, 88, 38],
                    [180, 74, 30],
                    [255, 246, 234],
                    [96, 40, 20],
                    [70, 46, 36],
                ),
                "cam đỏ",
                "nâu",
                RED,
                ([232, 110, 52], [70, 46, 40], [232, 110, 52]),
                (1.0, 1.05, 1.0, 1.05),
            ),
        ),
        (
            "Bánh Bao",
            Appearance::preset(
                Bunny,
                Solid,
                pal(
                    [255, 250, 244],
                    [232, 226, 218],
                    [220, 214, 206],
                    [255, 255, 255],
                    [150, 128, 124],
                    [70, 50, 50],
                ),
                "trắng",
                "nâu",
                wear(Accessory::Bow, "hồng", [240, 130, 170]),
                ([255, 250, 244], [255, 250, 244], [255, 250, 244]),
                (1.05, 1.0, 1.05, 1.0),
            ),
        ),
        (
            "Gấu Mật",
            Appearance::preset(
                Bear,
                Solid,
                pal(
                    [150, 100, 66],
                    [124, 80, 52],
                    [110, 70, 44],
                    [222, 186, 146],
                    [58, 34, 22],
                    [48, 32, 26],
                ),
                "nâu",
                "nâu",
                wear(Accessory::Bell, "đỏ", [226, 72, 80]),
                ([150, 100, 66], [150, 100, 66], [150, 100, 66]),
                (1.18, 1.0, 1.0, 1.0),
            ),
        ),
        (
            "Lu Lu",
            Appearance::preset(
                Puppy,
                Solid,
                pal(
                    [255, 242, 222],
                    [236, 218, 192],
                    [220, 200, 172],
                    [255, 250, 240],
                    [120, 84, 56],
                    [60, 40, 32],
                ),
                "kem",
                "nâu",
                wear(Accessory::Bell, "xanh", [62, 142, 222]),
                ([255, 242, 222], [255, 250, 240], [176, 112, 66]),
                (1.05, 1.0, 1.0, 0.9),
            ),
        ),
        (
            "Trúc",
            Appearance::preset(
                Panda,
                Points,
                pal(
                    [250, 250, 248],
                    [226, 226, 224],
                    [210, 210, 208],
                    [255, 255, 255],
                    [40, 40, 46],
                    [40, 36, 36],
                ),
                "trắng đen",
                "đen",
                wear(Accessory::Flower, "xanh lá", [90, 170, 100]),
                ([250, 250, 248], ink, ink),
                (1.15, 1.0, 0.9, 1.0),
            ),
        ),
        (
            "Hổ Con",
            Appearance::preset(
                Tiger,
                Tabby,
                pal(
                    [244, 150, 56],
                    [220, 122, 40],
                    [60, 40, 34],
                    [255, 246, 232],
                    [86, 44, 22],
                    [236, 180, 60],
                ),
                "cam vằn",
                "hổ phách",
                RED,
                ([244, 150, 56], [255, 246, 232], [244, 150, 56]),
                (1.08, 0.95, 1.0, 1.05),
            ),
        ),
        (
            "Sô Cô La",
            Appearance::preset(
                Puppy,
                Tuxedo,
                pal(
                    [132, 86, 58],
                    [108, 68, 46],
                    [96, 60, 40],
                    white,
                    [50, 30, 20],
                    [60, 40, 30],
                ),
                "nâu",
                "nâu",
                wear(Accessory::Scarf, "vàng", [240, 190, 60]),
                ([132, 86, 58], white, [90, 56, 38]),
                (1.0, 1.0, 1.0, 1.0),
            ),
        ),
        (
            "Tuyết",
            Appearance::preset(
                Fox,
                Solid,
                pal(
                    [246, 248, 252],
                    [220, 226, 236],
                    [206, 212, 224],
                    [255, 255, 255],
                    [110, 116, 136],
                    [90, 150, 220],
                ),
                "trắng tuyết",
                "xanh dương",
                wear(Accessory::Bell, "xanh", [80, 140, 220]),
                ([246, 248, 252], [246, 248, 252], [246, 248, 252]),
                (1.0, 1.0, 1.05, 1.1),
            ),
        ),
    ];
    // Thỏ nâu cho đủ hai màu thỏ.
    list.push((
        "Hạt Dẻ",
        Appearance::preset(
            Bunny,
            Tuxedo,
            pal(
                [176, 130, 96],
                [150, 106, 76],
                [130, 92, 64],
                white,
                [70, 44, 30],
                [60, 40, 32],
            ),
            "nâu",
            "nâu",
            RED,
            ([255, 255, 255], white, [176, 130, 96]),
            (1.0, 1.0, 1.0, 1.0),
        ),
    ));
    // Mèo trắng hai màu mắt: một bên xanh dương, một bên vàng hổ phách.
    list.push((
        "Âm Dương",
        Appearance::preset(
            Cat,
            Solid,
            pal(
                [250, 249, 246],
                [226, 224, 220],
                [214, 212, 208],
                [255, 255, 255],
                [112, 110, 118],
                [86, 146, 222],
            ),
            "trắng",
            "xanh dương",
            wear(Accessory::Bow, "hồng", [236, 120, 160]),
            ([250, 249, 246], [250, 249, 246], [250, 249, 246]),
            (1.0, 1.05, 1.08, 1.05),
        )
        .with_odd_eye([226, 168, 60], "vàng"),
    ));
    // Chó corgi: lông cam, ngực và chân trắng, tai to, đuôi ngắn.
    list.push((
        "Bánh Mì",
        Appearance::preset(
            Puppy,
            Tuxedo,
            pal(
                [228, 146, 72],
                [200, 120, 56],
                [180, 104, 46],
                white,
                [92, 52, 26],
                [64, 40, 28],
            ),
            "cam",
            "nâu",
            wear(Accessory::Scarf, "xanh", [70, 130, 200]),
            ([228, 146, 72], white, [228, 146, 72]),
            (1.12, 1.25, 1.0, 0.55),
        ),
    ));
    // Chuột hamster vàng cam, bụng trắng, má phúng phính.
    list.push((
        "Su Su",
        Appearance::preset(
            Hamster,
            Tuxedo,
            pal(
                [236, 172, 100],
                [214, 148, 80],
                [196, 130, 66],
                white,
                [112, 68, 38],
                [40, 30, 28],
            ),
            "vàng cam",
            "đen",
            wear(Accessory::Bow, "đỏ", [226, 72, 80]),
            ([236, 172, 100], [255, 226, 216], [236, 172, 100]),
            (1.35, 0.95, 1.1, 0.4),
        ),
    ));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_classic_character_has_a_group_and_a_note() {
        assert_eq!(classic().len(), CLASSIC_INFO.len());
    }
}
