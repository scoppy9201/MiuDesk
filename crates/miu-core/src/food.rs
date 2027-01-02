//! Món ăn vặt của từng loài: mèo gặm cá khô, cún gặm xương, gấu liếm mật ong...

/// Món nhân vật ôm gặm khi ăn vặt (`Trick::Eat`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Food {
    /// Củ cà rốt: thỏ, chuột hamster.
    #[default]
    Carrot,
    /// Con cá khô: mèo, hổ con.
    Fish,
    /// Khúc xương: cún.
    Bone,
    /// Hũ mật ong: gấu.
    Honey,
    /// Cành tre non: gấu trúc.
    Bamboo,
    /// Chùm quả mọng: cáo.
    Berry,
}

impl Food {
    pub const ALL: [Food; 6] = [
        Food::Carrot,
        Food::Fish,
        Food::Bone,
        Food::Honey,
        Food::Bamboo,
        Food::Berry,
    ];

    /// Tên món tiếng Việt.
    pub fn name(self) -> &'static str {
        match self {
            Food::Carrot => "cà rốt",
            Food::Fish => "cá khô",
            Food::Bone => "xương",
            Food::Honey => "mật ong",
            Food::Bamboo => "cành tre",
            Food::Berry => "quả mọng",
        }
    }

    /// Nhãn nút động tác ăn, theo món: "Ăn cá", "Gặm xương"...
    pub fn action_label(self) -> &'static str {
        match self {
            Food::Carrot => "Ăn cà rốt",
            Food::Fish => "Ăn cá",
            Food::Bone => "Gặm xương",
            Food::Honey => "Ăn mật ong",
            Food::Bamboo => "Nhai tre",
            Food::Berry => "Ăn quả mọng",
        }
    }

    /// Nhãn mục cho ăn trên menu khay: "Cho ăn cá khô"...
    pub fn feed_label(self) -> &'static str {
        match self {
            Food::Carrot => "Cho ăn cà rốt",
            Food::Fish => "Cho ăn cá khô",
            Food::Bone => "Cho gặm xương",
            Food::Honey => "Cho ăn mật ong",
            Food::Bamboo => "Cho nhai tre",
            Food::Berry => "Cho ăn quả mọng",
        }
    }

    /// Mã số gửi sang trang web, theo thứ tự `ALL`.
    pub fn code(self) -> u32 {
        Food::ALL.iter().position(|&f| f == self).unwrap_or(0) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_food_has_distinct_labels() {
        for (i, a) in Food::ALL.iter().enumerate() {
            assert_eq!(a.code(), i as u32);
            for b in &Food::ALL[i + 1..] {
                assert_ne!(a.action_label(), b.action_label());
                assert_ne!(a.feed_label(), b.feed_label());
            }
        }
    }
}
