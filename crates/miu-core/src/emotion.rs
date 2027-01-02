//! Cảm xúc và tình cảm: vui, tò mò, buồn ngủ, toát mồ hôi, cùng các bong bóng nhỏ.
//!
//! Tách khỏi máy trạng thái: mỗi khung đọc trạng thái hiện tại và vị trí con trỏ rồi
//! đặt các giá trị biểu cảm trên `Pose`. Tình cảm (`affection`) tăng khi được vuốt,
//! được cho ăn, và giảm chậm theo thời gian.

use crate::behavior::State;
use crate::math::approach;
use crate::pose::Pose;

/// Tình cảm lúc mới gặp.
const START_AFFECTION: f32 = 0.3;
/// Con trỏ đứng yên cạnh bên bấy nhiêu giây thì hiện dấu hỏi.
pub const WONDER_AFTER: f32 = 3.0;
/// Con trỏ đi xa bấy nhiêu giây mới tính là vắng lâu, quay lại thì được chào.
pub const AWAY_LONG: f32 = 20.0;
/// Không được ngó ngàng bấy nhiêu giây thì ngồi chờ, mắt hướng về con trỏ.
pub const NEGLECT_AFTER: f32 = 90.0;
/// Giữ vẻ vui bấy nhiêu giây sau khi được vuốt, ăn xong, nhảy cẫng.
const AFTERGLOW: f32 = 2.5;
/// Dấu hỏi hiện bấy nhiêu giây.
const WONDER_TIME: f32 = 2.5;

/// Những gì cảm xúc cần biết về khung hình này.
#[derive(Clone, Copy, Debug)]
pub struct Sense {
    pub state: State,
    pub state_time: f32,
    /// Khoảng cách tới con trỏ, pixel.
    pub dist: f32,
    pub follow_distance: f32,
    /// Con trỏ đã đứng yên bao lâu, giây.
    pub quiet_time: f32,
    pub sleep_after: f32,
}

#[derive(Clone, Debug)]
pub struct Emotion {
    affection: f32,
    /// Còn vui bấy nhiêu giây.
    glow: f32,
    /// Còn buồn ngủ bấy nhiêu giây sau cái ngáp.
    drowsy: f32,
    /// Con trỏ đã ở xa bao lâu.
    away: f32,
    /// Còn chào mừng bấy nhiêu giây.
    greet: f32,
    /// Thời gian từ lần cuối được vuốt hoặc cho ăn.
    neglect: f32,
    /// Còn hiện dấu hỏi bấy nhiêu giây.
    wonder: f32,
    /// Đã thắc mắc trong lần con trỏ dừng này.
    wondered: bool,
    prev: State,
}

impl Default for Emotion {
    fn default() -> Self {
        Self {
            affection: START_AFFECTION,
            glow: 0.0,
            drowsy: 0.0,
            away: 0.0,
            greet: 0.0,
            neglect: 0.0,
            wonder: 0.0,
            wondered: false,
            prev: State::Idle,
        }
    }
}

impl Emotion {
    /// Tình cảm với người dùng, 0..1.
    pub fn affection(&self) -> f32 {
        self.affection
    }

    pub fn set_affection(&mut self, v: f32) {
        self.affection = v.clamp(0.0, 1.0);
    }

    /// Đang chào người dùng vừa quay lại.
    pub fn greeting(&self) -> bool {
        self.greet > 0.0
    }

    /// Lâu không được ngó ngàng: ngồi chờ, quay về phía con trỏ.
    pub fn expectant(&self) -> bool {
        self.neglect > NEGLECT_AFTER && self.affection < 0.5
    }

    /// Hệ số khoảng cách theo sau: thân nhiều thì theo sát hơn (tới 75%).
    pub fn follow_scale(&self) -> f32 {
        1.0 - 0.25 * ((self.affection - 0.5) / 0.5).clamp(0.0, 1.0)
    }

    pub fn update(&mut self, dt: f32, s: Sense, p: &mut Pose) {
        let entered = s.state != self.prev;
        self.prev = s.state;
        let loved = matches!(s.state, State::Petted | State::Eat | State::Binky);
        if loved {
            self.affection = (self.affection + dt * 0.08).min(1.0);
            self.glow = AFTERGLOW;
            self.neglect = 0.0;
        } else {
            // Giảm hết từ 1 về 0 trong khoảng nửa giờ.
            self.affection = (self.affection - dt / 1800.0).max(0.0);
            self.glow = (self.glow - dt).max(0.0);
            self.neglect += dt;
        }
        if entered && s.state == State::Yawn {
            self.drowsy = 6.0;
        } else if s.state == State::Sleep {
            self.drowsy = 0.0;
        } else {
            self.drowsy = (self.drowsy - dt).max(0.0);
        }
        self.track_absence(dt, &s);

        let resting = matches!(s.state, State::Idle | State::Sit);
        let near = s.dist < s.follow_distance * 2.0;
        let awake = !matches!(s.state, State::Sleep | State::Dragged);
        // Mỗi lần con trỏ dừng lại chỉ thắc mắc một lần, rồi thôi.
        if s.quiet_time < WONDER_AFTER {
            self.wondered = false;
        } else if !self.wondered && near && awake && self.greet <= 0.0 {
            self.wondered = true;
            self.wonder = WONDER_TIME;
        }
        self.wonder = (self.wonder - dt).max(0.0);
        let wonder = self.wonder > 0.0 && near && awake;
        let toy_new = s.state == State::Play && s.state_time < 1.2;
        let expect = resting && self.expectant();
        let sleepy = if s.state == State::Sleep {
            0.0
        } else {
            let waiting = resting && s.quiet_time > s.sleep_after * 0.6;
            f32::from(self.drowsy > 0.0 || waiting)
        };
        let happy = loved || self.glow > 0.0 || self.greet > 0.0;
        let playing = matches!(s.state, State::Play | State::Binky | State::Zoom);
        let fed = s.state == State::Eat && s.state_time < 2.0;

        p.happy = approach(
            p.happy,
            f32::from(happy && s.state != State::Sleep),
            6.0,
            dt,
        );
        let curious = if wonder || toy_new {
            1.0
        } else if expect {
            0.6
        } else {
            0.0
        };
        p.curious = approach(p.curious, curious, 6.0, dt);
        p.sleepy = approach(p.sleepy, sleepy * (1.0 - p.happy), 3.0, dt);
        p.sweat = approach(p.sweat, f32::from(s.state == State::Dragged), 6.0, dt);
        p.fed = approach(p.fed, f32::from(fed), 7.0, dt);
        p.note = approach(p.note, f32::from(playing || self.greet > 0.0), 7.0, dt);
        p.wonder = approach(p.wonder, f32::from(wonder), 7.0, dt);
    }

    /// Con trỏ đi xa lâu rồi quay lại gần: nhân vật thân thì vui mừng chào.
    fn track_absence(&mut self, dt: f32, s: &Sense) {
        self.greet = (self.greet - dt).max(0.0);
        if s.dist > s.follow_distance * 6.0 {
            self.away += dt;
        } else if s.dist < s.follow_distance * 2.0 {
            if self.away > AWAY_LONG && self.affection >= 0.4 && s.state != State::Sleep {
                self.greet = AFTERGLOW;
            }
            self.away = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn sense(state: State, dist: f32, quiet: f32) -> Sense {
        Sense {
            state,
            state_time: 0.5,
            dist,
            follow_distance: 70.0,
            quiet_time: quiet,
            sleep_after: 25.0,
        }
    }

    fn run(e: &mut Emotion, p: &mut Pose, s: Sense, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            e.update(DT, s, p);
        }
    }

    #[test]
    fn petting_makes_it_happy_and_raises_affection() {
        let (mut e, mut p) = (Emotion::default(), Pose::default());
        run(&mut e, &mut p, sense(State::Petted, 40.0, 0.0), 2.0);
        assert!(p.happy > 0.9);
        assert!(e.affection() > START_AFFECTION + 0.1);
        // Thôi vuốt vẫn còn vui một lúc rồi mới tắt.
        run(&mut e, &mut p, sense(State::Idle, 40.0, 0.0), 1.0);
        assert!(p.happy > 0.9);
        run(&mut e, &mut p, sense(State::Idle, 40.0, 0.0), 3.0);
        assert!(p.happy < 0.2);
    }

    #[test]
    fn eating_shows_a_heart_bubble() {
        let (mut e, mut p) = (Emotion::default(), Pose::default());
        run(&mut e, &mut p, sense(State::Eat, 40.0, 0.0), 0.8);
        assert!(p.fed > 0.9 && p.happy > 0.9);
    }

    #[test]
    fn still_cursor_nearby_raises_a_question() {
        let (mut e, mut p) = (Emotion::default(), Pose::default());
        run(&mut e, &mut p, sense(State::Sit, 80.0, 1.0), 1.0);
        assert!(p.wonder < 0.05);
        run(&mut e, &mut p, sense(State::Sit, 80.0, 4.0), 1.0);
        assert!(p.wonder > 0.9 && p.curious > 0.9);
        // Con trỏ ở xa thì không thắc mắc.
        run(&mut e, &mut p, sense(State::Sit, 900.0, 4.0), 1.0);
        assert!(p.wonder < 0.05);
    }

    #[test]
    fn dragging_makes_it_sweat() {
        let (mut e, mut p) = (Emotion::default(), Pose::default());
        run(&mut e, &mut p, sense(State::Dragged, 10.0, 0.0), 1.0);
        assert!(p.sweat > 0.9);
        run(&mut e, &mut p, sense(State::Idle, 10.0, 0.0), 1.5);
        assert!(p.sweat < 0.05);
    }

    #[test]
    fn yawning_leaves_it_sleepy() {
        let (mut e, mut p) = (Emotion::default(), Pose::default());
        run(&mut e, &mut p, sense(State::Yawn, 80.0, 0.0), 0.5);
        run(&mut e, &mut p, sense(State::Sit, 80.0, 0.0), 2.0);
        assert!(p.sleepy > 0.9);
        run(&mut e, &mut p, sense(State::Sit, 80.0, 0.0), 6.0);
        assert!(p.sleepy < 0.1);
    }

    #[test]
    fn a_fond_pet_greets_the_returning_cursor() {
        let (mut e, mut p) = (Emotion::default(), Pose::default());
        e.set_affection(0.8);
        run(
            &mut e,
            &mut p,
            sense(State::Sit, 2000.0, 30.0),
            AWAY_LONG + 1.0,
        );
        e.update(DT, sense(State::Idle, 60.0, 0.0), &mut p);
        assert!(e.greeting());
        run(&mut e, &mut p, sense(State::Idle, 60.0, 0.0), 0.5);
        assert!(p.note > 0.9 && p.happy > 0.9);

        // Chưa thân thì không chào.
        let (mut e, mut p) = (Emotion::default(), Pose::default());
        e.set_affection(0.1);
        run(
            &mut e,
            &mut p,
            sense(State::Sit, 2000.0, 30.0),
            AWAY_LONG + 1.0,
        );
        e.update(DT, sense(State::Idle, 60.0, 0.0), &mut p);
        assert!(!e.greeting());
    }

    #[test]
    fn affection_decays_slowly_and_neglect_makes_it_expectant() {
        let (mut e, mut p) = (Emotion::default(), Pose::default());
        run(
            &mut e,
            &mut p,
            sense(State::Sit, 80.0, 0.0),
            NEGLECT_AFTER + 1.0,
        );
        assert!(e.affection() < START_AFFECTION && e.affection() > START_AFFECTION - 0.1);
        assert!(e.expectant());
        assert!(p.curious > 0.5);
        run(&mut e, &mut p, sense(State::Petted, 40.0, 0.0), 0.2);
        assert!(!e.expectant());
    }

    #[test]
    fn closer_following_only_when_fond() {
        let mut e = Emotion::default();
        assert_eq!(e.follow_scale(), 1.0);
        e.set_affection(1.0);
        assert!((e.follow_scale() - 0.75).abs() < 1e-6);
    }
}
