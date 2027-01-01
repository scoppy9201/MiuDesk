pub type Rgb = [u8; 3];

/// Bảng màu của một chú mèo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub fur: Rgb,
    /// Màu lông phía xa (chân và tai bên kia).
    pub fur_shade: Rgb,
    pub stripe: Rgb,
    /// Bụng, mõm và bàn chân.
    pub cream: Rgb,
    pub outline: Rgb,
    pub eye: Rgb,
    pub pupil: Rgb,
    pub inner_ear: Rgb,
    pub nose: Rgb,
    pub blush: Rgb,
}

impl Default for Palette {
    /// Mèo mướp cam.
    fn default() -> Self {
        Self {
            fur: [246, 166, 86],
            fur_shade: [222, 134, 62],
            stripe: [214, 116, 48],
            cream: [255, 240, 222],
            outline: [92, 52, 36],
            eye: [112, 186, 96],
            pupil: [38, 28, 26],
            inner_ear: [250, 178, 172],
            nose: [236, 128, 136],
            blush: [255, 150, 150],
        }
    }
}

impl Palette {
    /// Mèo xám tro.
    pub fn grey() -> Self {
        Self {
            fur: [176, 182, 196],
            fur_shade: [146, 152, 168],
            stripe: [128, 134, 152],
            cream: [240, 242, 248],
            outline: [52, 54, 70],
            eye: [236, 190, 72],
            ..Self::default()
        }
    }

    /// Mèo đen.
    pub fn black() -> Self {
        Self {
            fur: [64, 62, 74],
            fur_shade: [46, 44, 54],
            stripe: [54, 52, 62],
            cream: [92, 90, 104],
            outline: [24, 22, 30],
            eye: [240, 204, 80],
            ..Self::default()
        }
    }
}
