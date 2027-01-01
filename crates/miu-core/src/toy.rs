//! Đồ chơi để nhân vật chơi một mình: cuộn len lăn, chuột đồ chơi chạy, lông vũ bay,
//! cá bông quẫy.
//!
//! Đồ chơi chỉ tồn tại khi nhân vật đang ở trạng thái `Play` và luôn ở ngay cạnh nó,
//! nên được vẽ chung trong cửa sổ của nhân vật. Toạ độ tính bằng pixel màn hình.

/// Loại đồ chơi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToyKind {
    /// Cuộn len: bị vả thì lăn, lăn chậm dần.
    Yarn,
    /// Chuột đồ chơi: bị vả thì nảy lên rồi trượt vụt đi xa.
    Mouse,
    /// Lông vũ: bị vả thì bay bổng lên rồi rơi lả lướt.
    Feather,
    /// Cá bông: bị vả thì văng lên, rơi xuống quẫy đuôi đành đạch.
    Fish,
}

impl ToyKind {
    pub const ALL: [ToyKind; 4] = [
        ToyKind::Yarn,
        ToyKind::Mouse,
        ToyKind::Feather,
        ToyKind::Fish,
    ];
}

/// Trạng thái đồ chơi ở một khung hình.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toy {
    pub kind: ToyKind,
    /// Vị trí ngang trên màn hình, pixel.
    pub x: f32,
    /// Độ cao so với mặt đất, pixel (dương là lên trên).
    pub height: f32,
    pub vx: f32,
    pub vy: f32,
    /// Góc lăn hoặc lắc, radian; bộ vẽ dùng để xoay hình.
    pub spin: f32,
}

impl Toy {
    pub fn new(kind: ToyKind, x: f32) -> Self {
        Self {
            kind,
            x,
            height: 0.0,
            vx: 0.0,
            vy: 0.0,
            spin: 0.0,
        }
    }

    /// Bị vả theo chiều `dir` (±1). `size` là chiều cao thân nhân vật, pixel, để lực
    /// vả tỉ lệ với kích thước hiển thị. `r` là số ngẫu nhiên trong 0..1.
    pub fn kick(&mut self, dir: f32, size: f32, r: f32) {
        let power = 0.8 + 0.5 * r;
        match self.kind {
            ToyKind::Yarn => {
                self.vx = dir * size * 4.0 * power;
                self.vy = size * 1.5 * r;
            }
            ToyKind::Mouse => {
                self.vx = dir * size * 5.5 * power;
                self.vy = size * 2.5;
            }
            ToyKind::Feather => {
                self.vx = dir * size * 1.6 * power;
                self.vy = size * 5.0 * power;
            }
            ToyKind::Fish => {
                self.vx = dir * size * 3.2 * power;
                self.vy = size * 3.5 * power;
            }
        }
    }

    /// Cập nhật một bước. Đồ chơi không ra xa `anchor` quá `leash` pixel: chạm biên thì nảy lại.
    pub fn step(&mut self, dt: f32, size: f32, anchor: f32, leash: f32) {
        let (gravity, drag, friction) = match self.kind {
            ToyKind::Yarn => (size * 30.0, 0.0, 1.6),
            ToyKind::Mouse => (size * 40.0, 0.0, 3.5),
            // Lông vũ rơi chậm, bị không khí cản mạnh và lắc qua lại.
            ToyKind::Feather => (size * 4.0, 2.2, 2.2),
            // Cá bông nặng, mềm: rơi nhanh, nằm xuống là trượt ít.
            ToyKind::Fish => (size * 34.0, 0.0, 4.5),
        };
        self.vy -= gravity * dt;
        if drag > 0.0 {
            self.vy *= (-drag * dt).exp();
            self.vx *= (-drag * dt).exp();
        }
        self.x += self.vx * dt;
        self.height += self.vy * dt;
        if self.height <= 0.0 {
            self.height = 0.0;
            // Nảy nhẹ rồi nằm yên.
            self.vy = if self.vy < -size * 2.0 {
                -self.vy * 0.3
            } else {
                0.0
            };
            self.vx *= (-friction * dt).exp();
        }
        let off = self.x - anchor;
        if off.abs() > leash {
            self.x = anchor + leash * off.signum();
            self.vx = -self.vx * 0.5;
        }
        self.spin += match self.kind {
            // Lăn không trượt: góc quay theo quãng đi được trên bán kính cuộn len.
            ToyKind::Yarn => self.vx * dt / (size * 0.21),
            ToyKind::Mouse => 0.0,
            ToyKind::Feather => dt * 3.0,
            // Quẫy nhanh khi còn chuyển động, chậm dần khi nằm yên.
            ToyKind::Fish => dt * (3.0 + (self.vx.abs() / size).min(14.0)),
        };
    }

    /// Đồ chơi gần như đứng yên trên mặt đất.
    pub fn at_rest(&self, size: f32) -> bool {
        self.height < 0.5 && self.vx.abs() < size * 0.3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 240.0;
    const SIZE: f32 = 45.0;

    fn settle(toy: &mut Toy, secs: f32) {
        for _ in 0..(secs / DT) as usize {
            toy.step(DT, SIZE, 0.0, 1_000.0);
        }
    }

    #[test]
    fn a_kicked_toy_moves_away_then_comes_to_rest() {
        for kind in ToyKind::ALL {
            let mut toy = Toy::new(kind, 0.0);
            toy.kick(1.0, SIZE, 0.5);
            settle(&mut toy, 0.3);
            assert!(toy.x > 5.0, "{kind:?} phải bay về phía bị vả: {toy:?}");
            settle(&mut toy, 8.0);
            assert!(toy.at_rest(SIZE), "{kind:?} phải dừng lại: {toy:?}");
            assert_eq!(toy.height, 0.0);
        }
    }

    #[test]
    fn feather_floats_higher_and_longer_than_yarn() {
        let airtime = |kind| {
            let mut toy = Toy::new(kind, 0.0);
            toy.kick(1.0, SIZE, 0.5);
            let (mut top, mut air) = (0.0f32, 0.0);
            for _ in 0..(4.0 / DT) as usize {
                toy.step(DT, SIZE, 0.0, 1_000.0);
                top = top.max(toy.height);
                if toy.height > 0.0 {
                    air += DT;
                }
            }
            (top, air)
        };
        let (yarn_top, yarn_air) = airtime(ToyKind::Yarn);
        let (feather_top, feather_air) = airtime(ToyKind::Feather);
        assert!(feather_top > yarn_top && feather_air > yarn_air * 2.0);
    }

    #[test]
    fn toy_stays_on_its_leash() {
        let mut toy = Toy::new(ToyKind::Yarn, 0.0);
        toy.kick(1.0, SIZE, 1.0);
        for _ in 0..(3.0 / DT) as usize {
            toy.step(DT, SIZE, 0.0, 60.0);
            assert!(toy.x.abs() <= 60.0 + 1e-3);
        }
    }
}
