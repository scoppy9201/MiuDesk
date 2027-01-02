use std::f32::consts::{PI, TAU};

use crate::emotion::{Emotion, Sense};
use crate::food::Food;
use crate::math::{Vec2, approach, ease};
use crate::math3::{Vec3, angle_diff};
use crate::pose::Pose;
use crate::rig::Rig;
use crate::spring::{Spring, SpringParams};
use crate::toy::{Toy, ToyKind};

/// Trạng thái hành vi của thú cưng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Walk,
    Run,
    Sit,
    Sleep,
    Startled,
    /// Ngáp dài khi rảnh.
    Yawn,
    /// Liếm chân rửa mặt.
    Groom,
    /// Phục người, ngoáy mông trước khi vồ.
    Crouch,
    /// Đang nhảy vồ con trỏ.
    Pounce,
    /// Được vuốt ve (bấm trái vào mèo): nhắm mắt, gừ gừ.
    Petted,
    /// Vả chân vào con trỏ (bấm phải vào mèo).
    Swat,
    /// Nằm lăn ngửa giơ chân (lăn chuột trên mèo).
    Rolling,
    /// Bị xách đi (giữ chuột trái và kéo).
    Dragged,
    /// Chóng mặt sau khi bị lắc mạnh.
    Dizzy,
    /// Vươn vai kiểu chổng mông, khi vừa thức dậy hoặc lúc rảnh.
    Stretch,
    /// Chơi một mình với đồ chơi (cuộn len, chuột, lông vũ) khi rảnh.
    Play,
    /// Ngồi ôm món ăn vặt của loài (`PetConfig::food`) gặm từng miếng nhỏ.
    Eat,
    /// Hứng lên chạy vòng vòng quanh con trỏ đang đứng yên.
    Zoom,
    /// Nhảy cẫng lên, vặn người giữa không trung vì vui (kiểu thỏ).
    Binky,
    /// Đứng thẳng trên hai chân sau, ngó nghiêng (kiểu gấu).
    Rear,
    /// Xoay vòng tại chỗ đuổi theo đuôi mình, rồi loạng choạng một chút (mèo, cún, hổ).
    ChaseTail,
    /// Ngồi nhồi bột: hai chân trước thay nhau ấn xuống, lim dim gừ gừ (mèo, hổ).
    Knead,
    /// Ngồi dựng lên, hai chân trước xoa mặt (thỏ, hamster).
    FaceWash,
    /// Đứng hai chân, ngả lưng ra sau và ngoáy hông gãi lưng (gấu, gấu trúc).
    BackScratch,
    /// Đứng im nghe ngóng: nghiêng đầu qua lại, dỏng tai (cáo, thỏ).
    Listen,
    /// Cúi mõm sát đất đánh hơi, dụi qua dụi lại như tìm đồ ăn (heo).
    Sniff,
    /// Điệu nhảy lắc của ong: lượn hình số 8, lắc mông thật nhanh ở đoạn giữa.
    Waggle,
    /// Ngồi chụm hai tay trước ngực xoa xoa như đang chà hòn sỏi (rái cá).
    PawRub,
    /// Ngồi ngửa cổ tru lên trời, mắt nhắm (sói).
    Howl,
    /// Ngẩng đầu giơ vòi phun một vòng tia nước (voi).
    Spray,
}

impl State {
    /// Các trạng thái ngồi bệt xuống.
    fn sits(self) -> bool {
        matches!(
            self,
            State::Sit
                | State::Petted
                | State::Dizzy
                | State::Eat
                | State::Knead
                | State::FaceWash
                | State::PawRub
                | State::Howl
        )
    }

    /// Đang mải làm việc riêng nên không nhìn theo con trỏ.
    fn looks_away(self) -> bool {
        matches!(
            self,
            State::Sleep
                | State::Groom
                | State::Yawn
                | State::Petted
                | State::Dizzy
                | State::ChaseTail
                | State::Knead
                | State::FaceWash
                | State::Listen
                | State::Sniff
                | State::PawRub
                | State::Howl
                | State::Spray
        )
    }

    /// Các trạng thái "nghỉ": mèo không đuổi theo, có thể chuyển sang hành động rảnh rỗi.
    fn is_resting(self) -> bool {
        matches!(
            self,
            State::Idle
                | State::Sit
                | State::Yawn
                | State::Groom
                | State::Stretch
                | State::Eat
                | State::Rear
                | State::Knead
                | State::FaceWash
                | State::BackScratch
                | State::Listen
                | State::Sniff
                | State::Waggle
                | State::PawRub
                | State::Howl
                | State::Spray
        )
    }
}

/// Động tác bảo nhân vật làm ngay, như nút thử trong cửa sổ cài đặt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trick {
    Sit,
    Sleep,
    Yawn,
    Groom,
    Stretch,
    Play,
    Pet,
    Roll,
    Startle,
    Dizzy,
    Eat,
    Zoom,
    Binky,
    Rear,
    ChaseTail,
    Knead,
    FaceWash,
    BackScratch,
    Listen,
    Sniff,
    Waggle,
    PawRub,
    Howl,
    Spray,
}

impl Trick {
    pub const ALL: [Trick; 24] = [
        Trick::Sit,
        Trick::Sleep,
        Trick::Yawn,
        Trick::Groom,
        Trick::Stretch,
        Trick::Play,
        Trick::Pet,
        Trick::Roll,
        Trick::Startle,
        Trick::Dizzy,
        Trick::Eat,
        Trick::Zoom,
        Trick::Binky,
        Trick::Rear,
        Trick::ChaseTail,
        Trick::Knead,
        Trick::FaceWash,
        Trick::BackScratch,
        Trick::Listen,
        Trick::Sniff,
        Trick::Waggle,
        Trick::PawRub,
        Trick::Howl,
        Trick::Spray,
    ];

    /// Động tác có hợp với loài này không: thỏ mới nhảy cẫng, gấu mới đứng hai chân…
    /// Cửa sổ cài đặt và trang web chỉ hiện các động tác hợp loài.
    pub fn available(self, c: &PetConfig) -> bool {
        match self {
            Trick::Binky => c.hop_gait,
            Trick::Rear => c.rears_up,
            Trick::Zoom => c.zoom_chance > 0.0,
            Trick::ChaseTail => c.chases_tail,
            Trick::Knead => c.kneads,
            Trick::FaceWash => c.washes_face,
            Trick::BackScratch => c.scratches_back,
            Trick::Listen => c.listens,
            Trick::Sniff => c.sniffs,
            Trick::Waggle => c.waggles,
            Trick::PawRub => c.rubs_paws,
            Trick::Howl => c.howls,
            Trick::Spray => c.sprays,
            _ => true,
        }
    }

    /// Tên hiển thị tiếng Việt.
    pub fn label(self) -> &'static str {
        match self {
            Trick::Sit => "Ngồi",
            Trick::Sleep => "Ngủ",
            Trick::Yawn => "Ngáp",
            Trick::Groom => "Liếm lông",
            Trick::Stretch => "Vươn vai",
            Trick::Play => "Chơi",
            Trick::Pet => "Vuốt ve",
            Trick::Roll => "Lăn ngửa",
            Trick::Startle => "Giật mình",
            Trick::Dizzy => "Chóng mặt",
            Trick::Eat => "Ăn vặt",
            Trick::Zoom => "Chạy vòng",
            Trick::Binky => "Nhảy cẫng",
            Trick::Rear => "Đứng hai chân",
            Trick::ChaseTail => "Đuổi đuôi",
            Trick::Knead => "Nhồi bột",
            Trick::FaceWash => "Rửa mặt",
            Trick::BackScratch => "Gãi lưng",
            Trick::Listen => "Nghe ngóng",
            Trick::Sniff => "Đánh hơi",
            Trick::Waggle => "Nhảy lắc",
            Trick::PawRub => "Xoa tay",
            Trick::Howl => "Tru",
            Trick::Spray => "Phun nước",
        }
    }
}

/// Sự kiện phát ra trong một bước cập nhật, dùng để phát âm thanh hay hiệu ứng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Startled,
    Woke,
    Yawned,
    /// Bắt đầu ăn vặt.
    Ate,
    /// Cắn một miếng món ăn vặt.
    Munched,
    Pounced,
    Petted,
    Swatted,
    Rolled,
    /// Vừa bị nhấc lên.
    Picked,
    /// Vừa được thả xuống.
    Dropped,
    Dizzy,
    /// Bắt đầu ngửa cổ tru (sói).
    Howled,
}

/// Đuổi đuôi xong loạng choạng thêm chừng này giây.
pub const CHASE_WOBBLE: f32 = 0.9;
/// Tốc độ xoay khi đuổi đuôi, radian mỗi giây (chừng 2,5 vòng trong 2,2 giây).
const CHASE_SPIN: f32 = 7.2;

/// Vòng chạy quanh con trỏ dẹt theo chiều dọc bấy nhiêu lần.
const ZOOM_SQUASH: f32 = 0.45;

/// Thông số hành vi. Khoảng cách tính bằng pixel màn hình, thời gian bằng giây.
#[derive(Clone, Debug)]
pub struct PetConfig {
    /// Khoảng cách tới con trỏ mà thú cưng dừng lại.
    pub follow_distance: f32,
    /// Vùng giảm tốc trước khi dừng.
    pub slow_radius: f32,
    pub max_speed: f32,
    pub accel: f32,
    /// Tốc độ bắt đầu chuyển sang chạy.
    pub run_speed: f32,
    /// Dưới tốc độ này coi như đứng yên.
    pub still_speed: f32,
    /// Độ dài một bước chân, quyết định nhịp chân theo tốc độ.
    pub stride: f32,
    pub sit_after: f32,
    pub sleep_after: f32,
    /// Chiều cao từ chân tới giữa thân, dùng để đo cú bấm chuột.
    pub body_height: f32,
    pub startle_radius: f32,
    pub startle_time: f32,
    /// Con trỏ phải di chuyển tổng quãng này mới đánh thức được.
    pub wake_distance: f32,
    /// Khoảng nghỉ giữa hai hành động rảnh rỗi (ngáp, liếm chân), giây.
    pub idle_action_every: (f32, f32),
    pub yawn_time: f32,
    pub groom_time: f32,
    pub stretch_time: f32,
    /// Gặm hết một món ăn vặt mất chừng này giây.
    pub eat_time: f32,
    /// Món ăn vặt của loài: mèo gặm cá khô, cún gặm xương, thỏ gặm cà rốt...
    pub food: Food,
    /// Tỉ lệ chọn ăn vặt trong các động tác rảnh rỗi, 0..1 (thỏ thích ăn).
    pub snack_chance: f32,
    /// Đi bằng cách nhảy cóc (thỏ) thay vì bước từng chân.
    pub hop_gait: bool,
    /// Vẫy đuôi tít khi ở gần con trỏ hay được vuốt ve, thở hổn hển sau khi chạy (cún).
    pub happy_wag: bool,
    /// Vồ chúi đầu như cáo bắt chuột dưới tuyết, và tự phục rình lúc rảnh.
    pub dive_pounce: bool,
    /// Lúc rảnh thỉnh thoảng đứng thẳng hai chân sau ngó nghiêng (gấu).
    pub rears_up: bool,
    /// Mỗi lần đứng hai chân kéo dài chừng này giây.
    pub rear_time: f32,
    /// Lúc rảnh thỉnh thoảng xoay vòng đuổi theo đuôi (mèo, cún, hổ).
    pub chases_tail: bool,
    /// Lúc rảnh thỉnh thoảng ngồi nhồi bột, gừ gừ (mèo, hổ).
    pub kneads: bool,
    /// Lúc rảnh thỉnh thoảng ngồi dựng lên xoa mặt (thỏ, hamster).
    pub washes_face: bool,
    /// Lúc rảnh thỉnh thoảng đứng lên gãi lưng (gấu, gấu trúc).
    pub scratches_back: bool,
    /// Lúc rảnh thỉnh thoảng đứng im nghe ngóng (cáo, thỏ).
    pub listens: bool,
    /// Lúc rảnh thỉnh thoảng cúi mõm đánh hơi dưới đất (heo).
    pub sniffs: bool,
    /// Lúc rảnh thỉnh thoảng nhảy điệu lắc hình số 8 (ong).
    pub waggles: bool,
    /// Giật mình thì cuộn tròn thành quả bóng thay vì nảy lên (nhím).
    pub curls_up: bool,
    /// Lúc rảnh thỉnh thoảng ngồi chụm tay xoa xoa trước ngực (rái cá).
    pub rubs_paws: bool,
    /// Lúc rảnh thỉnh thoảng ngồi ngửa cổ tru (sói).
    pub howls: bool,
    /// Lúc rảnh thỉnh thoảng ngẩng vòi phun nước (voi).
    pub sprays: bool,
    /// Đuổi đuôi: xoay chừng này giây, rồi loạng choạng thêm `CHASE_WOBBLE` giây.
    pub chase_tail_time: f32,
    pub knead_time: f32,
    pub wash_time: f32,
    pub scratch_time: f32,
    pub listen_time: f32,
    pub sniff_time: f32,
    pub waggle_time: f32,
    pub rub_time: f32,
    pub howl_time: f32,
    pub spray_time: f32,
    /// Tỉ lệ nổi hứng chạy vòng quanh con trỏ trong các động tác rảnh rỗi, 0..1.
    pub zoom_chance: f32,
    /// Mỗi lần chạy vòng kéo dài chừng này giây.
    pub zoom_time: f32,
    /// Một cú nhảy cẫng kéo dài chừng này giây, từ lúc bật tới lúc chạm đất.
    pub binky_time: f32,
    /// Thời gian con trỏ lắc lư gần mèo để mèo nổi hứng vồ.
    pub pounce_interest: f32,
    pub crouch_time: f32,
    pub pounce_time: f32,
    /// Con trỏ dời quá quãng này khi đang giữ chuột thì thành kéo mèo.
    pub drag_distance: f32,
    /// Giữ chuột trên mèo lâu thế này thì nhấc mèo lên dù chưa kéo.
    pub hold_to_pick: f32,
    pub pet_time: f32,
    pub swat_time: f32,
    /// Lăn chuột xong, mèo nằm ngửa thêm chừng này giây.
    pub roll_time: f32,
    pub dizzy_time: f32,
    /// Tốc độ ngang tối thiểu để một lần đổi chiều được tính là lắc.
    pub shake_speed: f32,
    /// Số lần lắc cần để mèo chóng mặt.
    pub shakes_to_dizzy: f32,
    /// Con trỏ lảng vảng gần mèo đang ngủ chừng này giây thì mèo thức.
    pub wake_near_time: f32,
    /// Đồ chơi khi rảnh; `None` là không chơi.
    pub toy: Option<ToyKind>,
    /// Bất ngờ: mỗi lần chơi bốc ngẫu nhiên một món thay cho `toy`.
    pub toy_mix: bool,
    /// Mỗi lần chơi kéo dài chừng này giây.
    pub play_time: f32,
    /// Con trỏ đứng yên trên nhân vật chừng này giây thì nhân vật bước sang bên,
    /// để không che thứ người dùng đang trỏ vào. `f32::INFINITY` là tắt.
    pub polite_after: f32,
}

impl Default for PetConfig {
    fn default() -> Self {
        Self {
            follow_distance: 70.0,
            slow_radius: 160.0,
            max_speed: 720.0,
            accel: 2400.0,
            run_speed: 360.0,
            still_speed: 20.0,
            // Khớp với rig::STRIDE_UNITS để chân không trượt.
            stride: 38.0,
            sit_after: 2.5,
            sleep_after: 25.0,
            body_height: 45.0,
            startle_radius: 60.0,
            startle_time: 0.8,
            wake_distance: 150.0,
            idle_action_every: (4.0, 9.0),
            yawn_time: 1.8,
            groom_time: 2.8,
            stretch_time: 1.8,
            eat_time: 5.0,
            food: Food::Carrot,
            snack_chance: 0.0,
            hop_gait: false,
            happy_wag: false,
            dive_pounce: false,
            rears_up: false,
            rear_time: 2.6,
            chases_tail: false,
            kneads: false,
            washes_face: false,
            scratches_back: false,
            listens: false,
            sniffs: false,
            waggles: false,
            curls_up: false,
            rubs_paws: false,
            howls: false,
            sprays: false,
            chase_tail_time: 2.2,
            knead_time: 3.6,
            wash_time: 2.6,
            scratch_time: 3.0,
            listen_time: 2.6,
            sniff_time: 3.2,
            waggle_time: 3.0,
            rub_time: 4.5,
            howl_time: 2.8,
            spray_time: 3.0,
            zoom_chance: 0.12,
            zoom_time: 3.5,
            binky_time: 0.75,
            pounce_interest: 0.7,
            crouch_time: 0.75,
            pounce_time: 0.38,
            drag_distance: 8.0,
            hold_to_pick: 0.4,
            pet_time: 1.8,
            swat_time: 0.55,
            roll_time: 1.8,
            dizzy_time: 2.8,
            shake_speed: 900.0,
            shakes_to_dizzy: 5.0,
            wake_near_time: 0.8,
            polite_after: 1.5,
            toy_mix: false,
            toy: Some(ToyKind::Yarn),
            play_time: 10.0,
        }
    }
}

impl PetConfig {
    /// Nhân mọi khoảng cách theo tỉ lệ DPI hoặc kích thước nhân vật.
    pub fn scaled(mut self, k: f32) -> Self {
        for v in [
            &mut self.follow_distance,
            &mut self.slow_radius,
            &mut self.max_speed,
            &mut self.accel,
            &mut self.run_speed,
            &mut self.still_speed,
            &mut self.stride,
            &mut self.body_height,
            &mut self.startle_radius,
            &mut self.wake_distance,
            &mut self.drag_distance,
            &mut self.shake_speed,
        ] {
            *v *= k;
        }
        self
    }
}

/// Nút chuột.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// Dữ liệu vào ở mỗi khung hình.
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub cursor: Vec2,
    /// Nút vừa bấm xuống ở khung hình này (mèo tự kiểm tra có trúng mình không).
    pub press: Option<Button>,
    /// Nút trái đang được giữ.
    pub held: bool,
    /// Số nấc lăn chuột ở khung hình này, dương là lăn lên.
    pub scroll: f32,
}

impl Input {
    /// Chỉ có vị trí con trỏ.
    pub fn at(cursor: Vec2) -> Self {
        Self {
            cursor,
            press: None,
            held: false,
            scroll: 0.0,
        }
    }

    /// Bấm rồi nhả ngay một nút tại `cursor`.
    pub fn tap(cursor: Vec2, button: Button) -> Self {
        Self {
            press: Some(button),
            ..Self::at(cursor)
        }
    }
}

/// Cú bấm trái đang chờ xem là vuốt ve hay kéo.
#[derive(Clone, Copy, Debug)]
struct Grab {
    start: Vec2,
    offset: Vec2,
    held_for: f32,
}

/// Một thú cưng: vị trí là điểm giữa hai chân trên mặt đất.
#[derive(Clone, Debug)]
pub struct Pet {
    cfg: PetConfig,
    pos: Vec2,
    vel: Vec2,
    facing: f32,
    state: State,
    state_time: f32,
    still_time: f32,
    /// Thời gian người dùng không động tới chuột; quyết định lúc nào buồn ngủ.
    /// Nhân vật tự đi lại (đuổi đồ chơi) không làm mất cơn buồn ngủ.
    quiet_time: f32,
    wake_accum: f32,
    last_cursor: Vec2,
    idle_action_timer: f32,
    /// Hai động tác rảnh rỗi gần nhất: 0 ngáp, 1 liếm chân, 2 vươn vai.
    last_actions: [u8; 2],
    interest: f32,
    pounce_from: Vec2,
    pounce_to: Vec2,
    blink_timer: f32,
    blink_t: Option<f32>,
    rng: u64,
    prev_vel: Vec2,
    accel_smooth: Vec2,
    /// Lò xo hất đuôi theo gia tốc, tích phân bước cố định nên không phụ thuộc nhịp khung.
    tail_swing: Spring,
    events: Vec<Event>,
    pose: Pose,
    rig: Rig,
    /// Vị trí ở khung hình trước, để tính quãng đường cho quán tính của bộ xương.
    rig_pos: Vec2,
    grab: Option<Grab>,
    /// Độ lệch từ con trỏ tới điểm đứng khi đang xách.
    drag_offset: Vec2,
    shake: f32,
    shake_dir: f32,
    roll_timer: f32,
    /// Đếm ngược lúc vừa được thả: rơi xuống rồi nhún bốn chân.
    land_timer: f32,
    near_time: f32,
    toy: Option<Toy>,
    /// Số động tác rảnh rỗi từ lần chơi đồ chơi gần nhất.
    since_play: u8,
    /// Góc hiện tại trên vòng chạy quanh con trỏ và chiều chạy (+1 hoặc -1).
    zoom_angle: f32,
    zoom_dir: f32,
    /// Miếng vừa cắn, -1 là chưa cắn miếng nào.
    last_bite: i32,
    /// Còn thở hổn hển bấy nhiêu giây sau lần chạy gần nhất.
    pant_timer: f32,
    /// Thời gian từ lúc bắt đầu vả đồ chơi, nếu đang vả.
    toy_swat: Option<f32>,
    /// Con trỏ đã đứng yên trên nhân vật bao lâu.
    cover_time: f32,
    /// Đang bước sang bên nhường chỗ cho con trỏ: toạ độ x cần tới.
    aside: Option<f32>,
    /// Chỗ con trỏ lúc nhường. Con trỏ còn ở đó thì không đi theo lại.
    made_room_for: Option<Vec2>,
    /// Cảm xúc và tình cảm với người dùng.
    emotion: Emotion,
}

const BLINK_DURATION: f32 = 0.16;
/// Kích thước thiết kế gốc của `body_height`; dùng để đổi pixel màn hình ra đơn vị bộ xương.
const DESIGN_BODY_HEIGHT: f32 = 45.0;
/// Hệ số co của mặt đất khi đổi chuyển động dọc màn hình thành đi vào sâu.
const GROUND_DEPTH: f32 = 0.62;
/// Góc quay mặt về phía người xem, lệch 3/4 sang trái hoặc phải.
const FACE_VIEWER_RIGHT: f32 = -1.2;
const FACE_VIEWER_LEFT: f32 = -1.94;

impl Pet {
    pub fn new(cfg: PetConfig, pos: Vec2) -> Self {
        let first_action = cfg.idle_action_every.0;
        Self {
            cfg,
            pos,
            vel: Vec2::ZERO,
            facing: 1.0,
            state: State::Idle,
            state_time: 0.0,
            still_time: 0.0,
            quiet_time: 0.0,
            wake_accum: 0.0,
            last_cursor: pos,
            idle_action_timer: first_action,
            last_actions: [0, 1],
            interest: 0.0,
            pounce_from: pos,
            pounce_to: pos,
            blink_timer: 2.0,
            blink_t: None,
            // Hạt giống theo chỗ xuất hiện: mỗi lần chạy một chuỗi động tác khác nhau,
            // còn kiểm thử (luôn xuất hiện ở cùng chỗ) vẫn lặp lại được.
            rng: 0x9E37_79B9_7F4A_7C15
                ^ (u64::from(pos.x.to_bits()) << 32)
                ^ u64::from(pos.y.to_bits()),
            prev_vel: Vec2::ZERO,
            accel_smooth: Vec2::ZERO,
            tail_swing: Spring::new(0.0),
            events: Vec::new(),
            pose: Pose::default(),
            rig: Rig::default(),
            rig_pos: pos,
            grab: None,
            drag_offset: Vec2::ZERO,
            shake: 0.0,
            shake_dir: 0.0,
            roll_timer: 0.0,
            land_timer: 0.0,
            near_time: 0.0,
            toy: None,
            since_play: 0,
            zoom_angle: 0.0,
            zoom_dir: 1.0,
            last_bite: -1,
            pant_timer: 0.0,
            toy_swat: None,
            cover_time: 0.0,
            aside: None,
            made_room_for: None,
            emotion: Emotion::default(),
        }
    }

    /// Bộ xương 3D đã qua lò xo, theo đơn vị thiết kế.
    pub fn rig(&self) -> &Rig {
        &self.rig
    }

    /// Số pixel màn hình cho một đơn vị bộ xương.
    pub fn scale(&self) -> f32 {
        self.cfg.body_height / DESIGN_BODY_HEIGHT * crate::rig::PIXELS_PER_UNIT
    }

    pub fn position(&self) -> Vec2 {
        self.pos
    }

    pub fn velocity(&self) -> Vec2 {
        self.vel
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn pose(&self) -> &Pose {
        &self.pose
    }

    pub fn config(&self) -> &PetConfig {
        &self.cfg
    }

    /// Đổi thông số (kích thước, tốc độ) mà không làm mất vị trí và trạng thái.
    pub fn set_config(&mut self, cfg: PetConfig) {
        self.cfg = cfg;
    }

    /// Mèo đang gừ gừ (khi ngủ hoặc được vuốt ve).
    pub fn is_purring(&self) -> bool {
        (self.state == State::Sleep && self.pose.sleep > 0.6)
            || matches!(self.state, State::Petted | State::Knead)
    }

    /// Điểm `p` có nằm trên mèo không (vùng elip bao quanh thân và đầu).
    pub fn hits(&self, p: Vec2) -> bool {
        let h = self.cfg.body_height;
        let lift = crate::rig::DANGLE_LIFT * self.scale() * 0.9 * self.pose.dangle;
        let center = self.pos + Vec2::new(0.0, -h * 0.9 - lift);
        let d = p - center;
        let (rx, ry) = (h * 1.7, h * 1.3);
        (d.x / rx).powi(2) + (d.y / ry).powi(2) <= 1.0
    }

    /// Giữ điểm đứng trong vùng chữ nhật (ví dụ vùng làm việc của màn hình).
    pub fn confine(&mut self, min: Vec2, max: Vec2) {
        let x = self.pos.x.clamp(min.x, max.x.max(min.x));
        let y = self.pos.y.clamp(min.y, max.y.max(min.y));
        if x != self.pos.x {
            self.vel.x = 0.0;
        }
        if y != self.pos.y {
            self.vel.y = 0.0;
        }
        self.pos = Vec2::new(x, y);
    }

    /// Đang giữ chuột trên mèo (chờ vuốt ve hoặc đang kéo): nền tảng nên bắt chuột.
    /// Đồ chơi đang chơi (toạ độ màn hình), nếu có.
    pub fn toy(&self) -> Option<&Toy> {
        self.toy.as_ref()
    }

    /// Cảm xúc và tình cảm hiện tại.
    pub fn emotion(&self) -> &Emotion {
        &self.emotion
    }

    /// Đặt tình cảm, 0..1 (ví dụ khôi phục từ lần chạy trước).
    pub fn set_affection(&mut self, v: f32) {
        self.emotion.set_affection(v);
    }

    pub fn is_held(&self) -> bool {
        self.grab.is_some() || self.state == State::Dragged
    }

    /// Lấy và xoá các sự kiện phát sinh từ lần gọi trước.
    pub fn drain_events(&mut self) -> std::vec::Drain<'_, Event> {
        self.events.drain(..)
    }

    /// Tiến một bước mô phỏng `dt` giây.
    /// Làm ngay một động tác, bỏ qua lúc đang bị xách.
    pub fn perform(&mut self, trick: Trick) {
        if self.state == State::Dragged {
            return;
        }
        self.vel = Vec2::ZERO;
        self.interest = 0.0;
        self.grab = None;
        let rested = self.cfg.sit_after + 0.1;
        match trick {
            Trick::Sit => {
                self.still_time = self.still_time.max(rested);
                self.enter(State::Sit);
            }
            Trick::Sleep => {
                self.still_time = self.still_time.max(rested);
                self.quiet_time = self.quiet_time.max(self.cfg.sleep_after + 0.1);
                self.enter(State::Sleep);
            }
            Trick::Yawn => {
                self.events.push(Event::Yawned);
                self.restart(State::Yawn);
            }
            Trick::Groom => self.restart(State::Groom),
            Trick::Stretch => self.restart(State::Stretch),
            Trick::Play => {
                let kind = self.pick_toy().unwrap_or(ToyKind::Yarn);
                self.start_play(kind);
            }
            Trick::Pet => self.pet(),
            Trick::Roll => {
                self.roll_timer = self.cfg.roll_time;
                self.events.push(Event::Rolled);
                self.enter(State::Rolling);
            }
            Trick::Startle => self.startle(),
            Trick::Dizzy => {
                self.events.push(Event::Dizzy);
                self.restart(State::Dizzy);
            }
            Trick::Eat => self.eat(),
            Trick::Zoom => self.start_zoom(self.last_cursor),
            Trick::Binky => self.restart(State::Binky),
            Trick::Rear => {
                self.still_time = self.still_time.max(self.cfg.sit_after + 0.1);
                self.restart(State::Rear);
            }
            Trick::ChaseTail => self.restart(State::ChaseTail),
            Trick::Knead => self.sit_and(State::Knead),
            Trick::FaceWash => self.sit_and(State::FaceWash),
            Trick::BackScratch => self.sit_and(State::BackScratch),
            Trick::Listen => self.restart(State::Listen),
            Trick::Sniff => self.restart(State::Sniff),
            Trick::Waggle => self.restart(State::Waggle),
            Trick::PawRub => self.sit_and(State::PawRub),
            Trick::Howl => self.sit_and(State::Howl),
            Trick::Spray => self.restart(State::Spray),
        }
    }

    /// Dừng hẳn rồi làm động tác tại chỗ: xong thì ngồi lại chứ không đứng dậy.
    fn sit_and(&mut self, state: State) {
        self.still_time = self.still_time.max(self.cfg.sit_after + 0.1);
        self.restart(state);
    }

    /// Thời lượng các động tác tại chỗ, tính bằng giây.
    fn timed_length(&self) -> f32 {
        let c = &self.cfg;
        match self.state {
            State::Yawn => c.yawn_time,
            State::Stretch => c.stretch_time,
            State::Eat => c.eat_time,
            State::Rear => c.rear_time,
            State::ChaseTail => c.chase_tail_time + CHASE_WOBBLE,
            State::Knead => c.knead_time,
            State::FaceWash => c.wash_time,
            State::BackScratch => c.scratch_time,
            State::Listen => c.listen_time,
            State::Sniff => c.sniff_time,
            State::Waggle => c.waggle_time,
            State::PawRub => c.rub_time,
            State::Howl => c.howl_time,
            State::Spray => c.spray_time,
            _ => c.groom_time,
        }
    }

    fn eat(&mut self) {
        self.events.push(Event::Ate);
        self.still_time = self.still_time.max(self.cfg.sit_after + 0.1);
        self.restart(State::Eat);
    }

    /// Đang nhảy cẫng: trôi chậm lại, hết cú nhảy thì đáp bốn chân và nhún.
    fn binky(&mut self, dt: f32) {
        self.vel = self.vel * (-6.0 * dt).exp();
        if self.state_time >= self.cfg.binky_time {
            self.land_timer = LAND_TIME;
            self.enter(State::Idle);
        }
    }

    /// Bắt đầu chạy vòng quanh `cursor`, từ chỗ đang đứng, chiều ngẫu nhiên.
    fn start_zoom(&mut self, cursor: Vec2) {
        let from = self.pos - cursor;
        self.zoom_angle = from.y.atan2(from.x / ZOOM_SQUASH);
        self.zoom_dir = if self.next_random() < 0.5 { -1.0 } else { 1.0 };
        self.restart(State::Zoom);
    }

    /// Chạy theo một điểm trượt trên vòng bầu dục quanh con trỏ. Con trỏ động là thôi.
    fn zoom(&mut self, dt: f32, cursor: Vec2) {
        let c = &self.cfg;
        let moved = self.quiet_time < self.state_time.min(0.2);
        if moved || self.state_time >= c.zoom_time {
            self.still_time = 0.0;
            self.enter(State::Idle);
            return;
        }
        let radius = c.follow_distance * 1.9;
        let top = c.max_speed * 0.8;
        self.zoom_angle += self.zoom_dir * top / radius * dt;
        let spot = cursor
            + Vec2::new(
                self.zoom_angle.cos() * radius,
                self.zoom_angle.sin() * radius * ZOOM_SQUASH,
            );
        let desired = ((spot - self.pos) * 6.0).clamp_length(c.max_speed);
        self.vel += (desired - self.vel).clamp_length(c.accel * 1.5 * dt);
        if self.vel.x.abs() > c.still_speed {
            self.facing = self.vel.x.signum();
        }
        self.still_time = 0.0;
    }

    /// Tiếp đất sau khi được thả: hai phần ba cuối là cú nhún bốn chân cho đỡ lực rơi.
    fn landing(timer: &mut f32, dt: f32) -> f32 {
        *timer = (*timer - dt).max(0.0);
        let squash = LAND_TIME * 0.66;
        if *timer > 0.0 && *timer < squash {
            (PI * (1.0 - *timer / squash)).sin() * 0.7
        } else {
            0.0
        }
    }

    /// Vào trạng thái, làm lại từ đầu nếu đang ở sẵn trong đó.
    fn restart(&mut self, state: State) {
        self.enter(state);
        self.state_time = 0.0;
    }

    /// Đồ chơi cho lần chơi này: món đã chọn, hoặc bốc ngẫu nhiên khi chọn bất ngờ.
    fn pick_toy(&mut self) -> Option<ToyKind> {
        let kind = self.cfg.toy?;
        if !self.cfg.toy_mix {
            return Some(kind);
        }
        let all = ToyKind::ALL;
        let i = (self.next_random() * all.len() as f32) as usize;
        Some(all[i.min(all.len() - 1)])
    }

    /// Đặt đồ chơi ngay trước mặt rồi chơi.
    fn start_play(&mut self, kind: ToyKind) {
        self.since_play = 0;
        let size = self.cfg.body_height;
        self.toy = None;
        self.toy_swat = None;
        self.enter(State::Play);
        self.state_time = 0.0;
        self.toy = Some(Toy::new(kind, self.pos.x + self.facing * size * 1.1));
    }

    pub fn update(&mut self, dt: f32, input: Input) {
        let dt = dt.clamp(0.0, 0.1);
        let moved = (input.cursor - self.last_cursor).length();
        self.last_cursor = input.cursor;
        if moved > 0.5 || input.press.is_some() || input.held || input.scroll != 0.0 {
            self.quiet_time = 0.0;
        } else {
            self.quiet_time += dt.clamp(0.0, 0.1);
        }

        let to = input.cursor - self.pos;
        let dist = to.length();

        self.state_time += dt;
        if self.state == State::Dragged {
            self.drag(dt, input);
            self.update_pose(dt, to, dist);
            return;
        }
        self.handle_input(dt, input);
        if self.state == State::Dragged {
            self.update_pose(dt, to, dist);
            return;
        }
        self.make_room(dt, moved, input.cursor);
        if self.step_aside(dt, to) {
            self.pos += self.vel * dt;
            self.update_pose(dt, to, dist);
            return;
        }
        match self.state {
            State::Sleep => self.sleep(dt, moved, dist),
            State::Startled => {
                self.vel = self.vel * (-8.0 * dt).exp();
                if self.state_time >= self.cfg.startle_time {
                    self.still_time = 0.0;
                    self.enter(State::Idle);
                }
            }
            State::Crouch => {
                self.vel = self.vel * (-12.0 * dt).exp();
                self.face(to.x);
                if dist > self.cfg.follow_distance * 2.5 {
                    self.chase(dt, to, dist);
                } else if self.state_time >= self.cfg.crouch_time {
                    // Vồ tới ngay trước con trỏ, không đè lên nó.
                    let reach = (dist - self.cfg.follow_distance * 0.3).max(0.0);
                    self.pounce_from = self.pos;
                    self.pounce_to = self.pos + to * (reach / dist.max(1.0));
                    self.events.push(Event::Pounced);
                    self.enter(State::Pounce);
                }
            }
            State::Pounce => {
                let t = (self.state_time / self.cfg.pounce_time).min(1.0);
                let eased = 1.0 - (1.0 - t) * (1.0 - t);
                let next = self.pounce_from + (self.pounce_to - self.pounce_from) * eased;
                self.vel = if dt > 0.0 {
                    (next - self.pos) * (1.0 / dt)
                } else {
                    Vec2::ZERO
                };
                self.pos = next;
                if t >= 1.0 {
                    self.vel = Vec2::ZERO;
                    self.interest = 0.0;
                    self.still_time = 0.0;
                    self.enter(State::Idle);
                }
            }
            State::Petted | State::Swat | State::Rolling | State::Dizzy => self.play(dt, to),
            State::Play => self.play_with_toy(dt, to, dist),
            State::Zoom => self.zoom(dt, input.cursor),
            State::Binky => self.binky(dt),
            State::Dragged => {}
            State::Yawn
            | State::Groom
            | State::Stretch
            | State::Eat
            | State::Rear
            | State::ChaseTail
            | State::Knead
            | State::FaceWash
            | State::BackScratch
            | State::Listen
            | State::Sniff
            | State::Waggle
            | State::PawRub
            | State::Howl
            | State::Spray => self.timed_action(dt, moved, to, dist),
            _ => {
                // Vừa nhường chỗ mà con trỏ vẫn ở đó: đứng yên, không quay lại che.
                let dist = match self.made_room_for {
                    Some(_) => dist.min(self.cfg.follow_distance),
                    None => dist,
                };
                self.chase(dt, to, dist);
                if self.state.is_resting() {
                    self.wait_for_attention(to.x);
                    self.watch_for_play(dt, moved, dist);
                    self.maybe_idle_action(dt);
                }
            }
        }

        if self.state != State::Pounce {
            self.pos += self.vel * dt;
        }
        self.update_pose(dt, to, dist);
    }

    /// Các động tác tại chỗ có thời hạn: ngáp, liếm lông, vươn vai, ăn, động tác riêng của loài.
    fn timed_action(&mut self, dt: f32, moved: f32, to: Vec2, dist: f32) {
        self.vel = self.vel * (-10.0 * dt).exp();
        let length = self.timed_length();
        self.still_time += dt;
        // Đang vươn vai thì vươn gần xong rồi mới đi.
        // Đang gặm dở thì chỉ bỏ đi khi con trỏ đi thật xa.
        // Đang xoay đuổi đuôi thì xoay cho hết, không chạy đi giữa chừng.
        let busy = (self.state == State::Stretch && self.state_time < length * 0.7)
            || (self.state == State::Eat && dist < self.cfg.follow_distance * 4.0)
            || self.state == State::ChaseTail;
        if dist > self.cfg.follow_distance * 1.6 && !busy {
            self.chase(dt, to, dist);
        } else if self.sleepy() {
            self.enter(State::Sleep);
        } else if self.state_time >= length {
            let rest = self.resting_state();
            self.enter(rest);
        } else {
            self.watch_for_play(dt, moved, dist);
        }
    }

    fn enter(&mut self, state: State) {
        if self.state != state {
            if state != State::Play {
                // Thôi chơi là cất đồ chơi.
                self.toy = None;
                self.toy_swat = None;
            }
            if state == State::Howl {
                self.events.push(Event::Howled);
            }
            self.state = state;
            self.state_time = 0.0;
            self.wake_accum = 0.0;
            self.near_time = 0.0;
        }
    }

    /// Các trạng thái chơi với người: vuốt ve, vả, nằm ngửa, chóng mặt.
    fn play(&mut self, dt: f32, to: Vec2) {
        match self.state {
            State::Petted => {
                self.vel = self.vel * (-10.0 * dt).exp();
                if self.state_time >= self.cfg.pet_time {
                    self.still_time = self.still_time.max(self.cfg.sit_after + 0.1);
                    // Thỏ được vuốt xong thì sướng quá nhảy cẫng lên một cái.
                    let next = if self.cfg.hop_gait {
                        State::Binky
                    } else {
                        State::Sit
                    };
                    self.enter(next);
                }
            }
            State::Swat => {
                self.vel = self.vel * (-10.0 * dt).exp();
                self.face(to.x);
                if self.state_time >= self.cfg.swat_time {
                    self.enter(State::Idle);
                }
            }
            State::Rolling => {
                self.vel = Vec2::ZERO;
                self.roll_timer -= dt;
                if self.roll_timer <= 0.0 {
                    self.still_time = 0.0;
                    self.enter(State::Idle);
                }
            }
            State::Dizzy => {
                self.vel = Vec2::ZERO;
                if self.state_time >= self.cfg.dizzy_time {
                    self.still_time = 0.0;
                    self.enter(State::Idle);
                }
            }
            _ => {}
        }
    }

    /// Bấm chuột và lăn chuột trên mèo.
    fn handle_input(&mut self, dt: f32, input: Input) {
        let busy = matches!(self.state, State::Startled | State::Pounce);
        if let Some(button) = input.press
            && !busy
            && self.hits(input.cursor)
        {
            self.grab = None;
            match (self.state, button) {
                (State::Sleep, _) | (_, Button::Middle) => self.startle(),
                (_, Button::Right) => {
                    self.vel = Vec2::ZERO;
                    self.events.push(Event::Swatted);
                    self.state_time = 0.0;
                    self.enter(State::Swat);
                }
                (_, Button::Left) => {
                    self.grab = Some(Grab {
                        start: input.cursor,
                        offset: self.pos - input.cursor,
                        held_for: 0.0,
                    });
                }
            }
        }
        if let Some(mut g) = self.grab {
            g.held_for += dt;
            let dragged = (input.cursor - g.start).length() > self.cfg.drag_distance;
            if !input.held {
                self.grab = None;
                self.pet();
            } else if dragged || g.held_for >= self.cfg.hold_to_pick {
                self.grab = None;
                self.pick_up(g.offset);
            } else {
                self.grab = Some(g);
            }
        }
        if input.scroll != 0.0 && !busy && self.state != State::Sleep && self.hits(input.cursor) {
            self.roll_timer = self.cfg.roll_time;
            if self.state != State::Rolling {
                self.vel = Vec2::ZERO;
                self.events.push(Event::Rolled);
                self.enter(State::Rolling);
            }
        }
    }

    fn pet(&mut self) {
        self.vel = Vec2::ZERO;
        self.interest = 0.0;
        if self.state != State::Petted {
            self.events.push(Event::Petted);
        }
        // Vuốt tiếp thì kéo dài thêm.
        self.enter(State::Petted);
        self.state_time = 0.0;
    }

    fn pick_up(&mut self, offset: Vec2) {
        self.vel = Vec2::ZERO;
        self.interest = 0.0;
        self.shake = 0.0;
        self.shake_dir = 0.0;
        self.drag_offset = offset;
        self.events.push(Event::Picked);
        self.enter(State::Dragged);
    }

    /// Đang xách: mèo treo dưới con trỏ, lắc qua lại đủ mạnh thì chóng mặt.
    fn drag(&mut self, dt: f32, input: Input) {
        let lift = crate::rig::DANGLE_LIFT * self.scale() * 0.9 * self.pose.dangle;
        let target = input.cursor + self.drag_offset + Vec2::new(0.0, lift);
        let step = target - self.pos;
        self.vel = if dt > 0.0 {
            step * (1.0 / dt)
        } else {
            Vec2::ZERO
        };
        self.pos = target;
        let vx = self.vel.x;
        if vx.abs() > self.cfg.shake_speed {
            let dir = vx.signum();
            if self.shake_dir != 0.0 && dir != self.shake_dir {
                self.shake += 1.0;
            }
            self.shake_dir = dir;
        }
        self.shake = (self.shake - dt * 0.8).max(0.0);
        if !input.held {
            self.vel = Vec2::ZERO;
            self.still_time = 0.0;
            if self.shake >= self.cfg.shakes_to_dizzy {
                self.events.push(Event::Dizzy);
                self.enter(State::Dizzy);
            } else {
                self.events.push(Event::Dropped);
                self.land_timer = LAND_TIME;
                self.enter(State::Idle);
            }
        }
    }

    fn startle(&mut self) {
        self.vel = Vec2::ZERO;
        self.interest = 0.0;
        self.events.push(Event::Startled);
        self.enter(State::Startled);
    }

    fn face(&mut self, dx: f32) {
        if dx.abs() > 1.0 {
            self.facing = dx.signum();
        }
    }

    /// Chơi một mình: đi tới đồ chơi, vả cho nó lăn đi, rồi lại đuổi theo.
    fn play_with_toy(&mut self, dt: f32, to: Vec2, dist: f32) {
        let c = &self.cfg;
        let (size, swat_time, accel) = (c.body_height, c.swat_time, c.accel);
        let leave = self.state_time > c.play_time || dist > c.follow_distance * 1.6;
        let (Some(mut toy), false) = (self.toy, leave) else {
            // Hết giờ chơi hoặc con trỏ đi xa: cất đồ chơi, quay lại với người.
            self.still_time = 0.0;
            self.enter(State::Idle);
            self.chase(dt, to, dist);
            return;
        };
        self.still_time += dt;
        toy.step(dt, size, self.pos.x, size * 2.4);
        let dx = toy.x - self.pos.x;
        let reach = size * 0.9;
        let decay = (-10.0 * dt).exp();
        if let Some(t) = self.toy_swat {
            self.vel = self.vel * decay;
            let next = t + dt;
            // Chân vả chạm đồ chơi ở gần giữa động tác.
            let hit = swat_time * 0.45;
            if t < hit && next >= hit && dx.abs() < reach * 1.5 && toy.height < size {
                let r = self.next_random();
                toy.kick(self.facing, size, r);
            }
            self.toy_swat = (next < swat_time).then_some(next);
        } else if dx.abs() > reach {
            self.face(dx);
            let speed = ((dx.abs() - reach * 0.8) * 3.0).min(size * 5.0);
            let desired = Vec2::new(dx.signum() * speed, 0.0);
            self.vel += (desired - self.vel).clamp_length(accel * dt);
        } else {
            self.vel = self.vel * decay;
            self.face(dx);
            if toy.height < size * 0.6 {
                self.toy_swat = Some(0.0);
            }
        }
        self.toy = Some(toy);
    }

    /// Đang ngủ: con trỏ đi đủ xa, hoặc lảng vảng sát bên đủ lâu thì thức dậy.
    fn sleep(&mut self, dt: f32, moved: f32, dist: f32) {
        self.vel = Vec2::ZERO;
        self.wake_accum += moved;
        // Con trỏ lảng vảng sát bên cũng làm mèo thức.
        if dist < self.cfg.follow_distance * 1.3 && moved > 0.5 {
            self.near_time += dt;
        } else {
            self.near_time = (self.near_time - dt).max(0.0);
        }
        if self.wake_accum > self.cfg.wake_distance || self.near_time > self.cfg.wake_near_time {
            self.still_time = 0.0;
            self.events.push(Event::Woke);
            // Thức dậy là vươn vai một cái cho đã.
            self.enter(State::Stretch);
        }
    }

    /// Con trỏ đứng yên trên nhân vật đang nghỉ một lúc: chọn chỗ bên cạnh để bước tới,
    /// vẫn trong tầm theo (không bị kéo về lại) nhưng không còn che con trỏ.
    fn make_room(&mut self, dt: f32, moved: f32, cursor: Vec2) {
        if let Some(at) = self.made_room_for
            && (cursor - at).length() > 4.0
        {
            self.made_room_for = None;
            self.aside = None;
        }
        let resting = self.state.is_resting() && self.grab.is_none();
        if moved > 0.5 || !resting {
            self.cover_time = 0.0;
            return;
        }
        // Chỉ tính khi con trỏ nằm trên thân, không phải dưới chân.
        let on_body = cursor.y < self.pos.y - self.cfg.body_height * 0.3;
        if self.aside.is_some() || !on_body || !self.hits(cursor) {
            self.cover_time = 0.0;
            return;
        }
        self.cover_time += dt;
        if self.cover_time < self.cfg.polite_after {
            return;
        }
        self.cover_time = 0.0;
        // Ra hẳn ngoài vùng bấm trúng (hình bầu dục rộng 1,7 lần chiều cao thân).
        let dx = self.cfg.body_height * 1.7 * 1.15;
        // Lùi về phía đang đứng so với con trỏ; đứng ngay giữa thì lùi ra sau lưng.
        let side = match (self.pos.x - cursor.x).abs() > 1.0 {
            true => (self.pos.x - cursor.x).signum(),
            false => -self.facing,
        };
        self.aside = Some(cursor.x + side * dx);
        self.made_room_for = Some(cursor);
    }

    /// Đi tới chỗ nhường; trả `true` khi khung này đã lo xong việc di chuyển.
    fn step_aside(&mut self, dt: f32, to: Vec2) -> bool {
        let Some(target) = self.aside else {
            return false;
        };
        let dx = target - self.pos.x;
        if dx.abs() < 2.0 {
            self.aside = None;
            self.vel = Vec2::ZERO;
            // Tới nơi thì quay lại nhìn con trỏ.
            self.face(to.x);
            self.enter(State::Idle);
            return false;
        }
        let speed = (dx.abs() * 4.0).clamp(self.cfg.still_speed * 2.0, self.cfg.still_speed * 5.0);
        let desired = Vec2::new(dx.signum() * speed, 0.0);
        self.vel += (desired - self.vel).clamp_length(self.cfg.accel * dt);
        self.face(dx);
        self.still_time = 0.0;
        self.enter(State::Walk);
        true
    }

    /// Tiến độ động tác vả 0..1: vả con trỏ hoặc vả đồ chơi.
    fn swat_progress(&self) -> f32 {
        let t = if self.state == State::Swat {
            Some(self.state_time)
        } else {
            self.toy_swat
        };
        t.map_or(0.0, |t| (t / self.cfg.swat_time).min(1.0))
    }

    /// Người dùng để yên đủ lâu và nhân vật đang đứng yên: đi ngủ.
    fn sleepy(&self) -> bool {
        self.quiet_time > self.cfg.sleep_after && self.still_time > self.cfg.sit_after
    }

    fn resting_state(&self) -> State {
        if self.still_time > self.cfg.sit_after {
            State::Sit
        } else {
            State::Idle
        }
    }

    /// Con trỏ lắc lư ngay cạnh mèo đủ lâu thì mèo phục xuống chuẩn bị vồ.
    fn watch_for_play(&mut self, dt: f32, moved: f32, dist: f32) {
        let c = &self.cfg;
        let speed = if dt > 0.0 { moved / dt } else { 0.0 };
        let near = dist < c.follow_distance * 1.4;
        let jiggling = speed > c.still_speed * 3.0 && speed < c.max_speed * 2.0;
        if near && jiggling {
            self.interest += dt;
        } else {
            self.interest = (self.interest - dt * 0.5).max(0.0);
        }
        if self.interest >= c.pounce_interest {
            self.interest = 0.0;
            self.enter(State::Crouch);
        }
    }

    fn maybe_idle_action(&mut self, dt: f32) {
        self.idle_action_timer -= dt;
        if self.idle_action_timer > 0.0 || self.still_time < 1.5 {
            return;
        }
        let (lo, hi) = self.cfg.idle_action_every;
        self.idle_action_timer = lo + (hi - lo) * self.next_random();
        // Bốc ngẫu nhiên, nhưng không lặp một động tác quá hai lần liền.
        // Chơi đồ chơi chen giữa các động tác khác, chậm nhất là mỗi động tác thứ ba.
        let play = self.next_random() < 0.3 || self.since_play >= 2;
        if let Some(kind) = self.pick_toy()
            && play
        {
            self.start_play(kind);
            return;
        }
        self.since_play = self.since_play.saturating_add(1);
        // Không bốc thêm số ngẫu nhiên khi tắt, để nhịp động tác cũ giữ nguyên.
        if self.cfg.snack_chance > 0.0 && self.next_random() < self.cfg.snack_chance {
            self.eat();
            return;
        }
        // Gấu thỉnh thoảng đứng thẳng lên ngó xem xung quanh có gì.
        if self.cfg.rears_up && self.next_random() < 0.3 {
            self.enter(State::Rear);
            return;
        }
        // Cáo thỉnh thoảng phục xuống rình rồi vồ như nghe thấy chuột dưới tuyết.
        if self.cfg.dive_pounce && self.next_random() < 0.25 {
            self.interest = 0.0;
            self.enter(State::Crouch);
            return;
        }
        // Thỏ thỉnh thoảng nhảy cẫng một mình. Loài khác không bốc thêm số ngẫu nhiên.
        if self.cfg.hop_gait && self.next_random() < 0.2 {
            self.restart(State::Binky);
            return;
        }
        if let Some(state) = self.pick_species_trick() {
            self.enter(state);
            return;
        }
        // Chỉ chạy vòng khi con trỏ đã yên một lúc, để không chạy loạn lúc người dùng làm việc.
        if self.cfg.zoom_chance > 0.0
            && self.quiet_time > 2.0
            && self.next_random() < self.cfg.zoom_chance
        {
            let cursor = self.last_cursor;
            self.start_zoom(cursor);
            return;
        }
        let x = self.next_random();
        let mut action = if x < 0.4 {
            0
        } else if x < 0.75 {
            1
        } else {
            2
        };
        if self.last_actions == [action, action] {
            action = (action + 1) % 3;
        }
        self.last_actions = [self.last_actions[1], action];
        match action {
            0 => {
                self.events.push(Event::Yawned);
                self.enter(State::Yawn);
            }
            1 => self.enter(State::Groom),
            _ => self.enter(State::Stretch),
        }
    }

    /// Động tác riêng của loài lúc rảnh (đuổi đuôi, nhồi bột, rửa mặt, gãi lưng, nghe ngóng).
    /// Loài không có động tác riêng thì không bốc thêm số ngẫu nhiên.
    fn pick_species_trick(&mut self) -> Option<State> {
        let c = &self.cfg;
        let options: Vec<State> = [
            (c.chases_tail, State::ChaseTail),
            (c.kneads, State::Knead),
            (c.washes_face, State::FaceWash),
            (c.scratches_back, State::BackScratch),
            (c.listens, State::Listen),
            (c.sniffs, State::Sniff),
            (c.waggles, State::Waggle),
            (c.rubs_paws, State::PawRub),
            (c.howls, State::Howl),
            (c.sprays, State::Spray),
        ]
        .into_iter()
        .filter_map(|(on, s)| on.then_some(s))
        .collect();
        if options.is_empty() || self.next_random() >= 0.25 {
            return None;
        }
        let i = (self.next_random() * options.len() as f32) as usize;
        Some(options[i.min(options.len() - 1)])
    }

    fn chase(&mut self, dt: f32, to: Vec2, dist: f32) {
        let c = &self.cfg;
        let follow = c.follow_distance * self.emotion.follow_scale();
        let desired = if dist > follow {
            let k = ((dist - follow) / c.slow_radius).clamp(0.0, 1.0);
            to * (c.max_speed * k / dist)
        } else {
            Vec2::ZERO
        };
        self.vel += (desired - self.vel).clamp_length(c.accel * dt);

        let speed = self.vel.length();
        if self.vel.x.abs() > c.still_speed * 1.5 {
            self.facing = self.vel.x.signum();
        } else if speed < c.still_speed && to.x.abs() > c.follow_distance * 0.5 {
            self.facing = to.x.signum();
        }

        let next = if speed > c.run_speed {
            State::Run
        } else if speed > c.still_speed {
            State::Walk
        } else {
            State::Idle
        };
        if next == State::Idle {
            self.still_time += dt;
            let idle = if self.quiet_time > c.sleep_after && self.still_time > c.sit_after {
                State::Sleep
            } else if self.still_time > c.sit_after {
                State::Sit
            } else {
                State::Idle
            };
            // Đang ngáp hay liếm chân thì để hết động tác rồi mới đổi.
            if !matches!(self.state, State::Yawn | State::Groom | State::Stretch)
                || idle == State::Sleep
            {
                self.enter(idle);
            }
        } else {
            self.still_time = 0.0;
            self.enter(next);
        }
    }

    fn next_random(&mut self) -> f32 {
        // xorshift64*: đủ cho hoạt ảnh, lại cho kết quả lặp lại được khi kiểm thử.
        self.rng ^= self.rng >> 12;
        self.rng ^= self.rng << 25;
        self.rng ^= self.rng >> 27;
        (self.rng.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Dáng riêng theo loài: cún vẫy đuôi, thở hổn hển; cáo vồ chúi đầu; gấu đứng hai chân.
    fn mood(&mut self, dt: f32, dist: f32) {
        let c = &self.cfg;
        let (wag, pant) = if c.happy_wag {
            let near = dist < c.follow_distance * 2.2;
            let happy = matches!(self.state, State::Petted | State::Eat | State::Binky)
                || (near && matches!(self.state, State::Idle | State::Sit | State::Walk));
            if self.state == State::Run {
                self.pant_timer = 4.0;
            } else {
                self.pant_timer = (self.pant_timer - dt).max(0.0);
            }
            let panting = self.pant_timer > 0.0 && self.state != State::Run;
            (
                f32::from(happy),
                f32::from(panting && self.state != State::Sleep),
            )
        } else {
            (0.0, 0.0)
        };
        let dive = f32::from(c.dive_pounce);
        let rear = f32::from(matches!(self.state, State::Rear | State::BackScratch));
        let p = &mut self.pose;
        p.food = c.food;
        p.dive = dive;
        p.rear = approach(p.rear, rear, 5.0, dt);
        p.wag = approach(p.wag, wag, 4.0, dt);
        p.pant = approach(p.pant, pant, 5.0, dt);
        self.feel(dt, dist);
    }

    /// Lâu không được ngó ngàng: đứng yên thì quay về phía con trỏ, chờ đợi.
    fn wait_for_attention(&mut self, dx: f32) {
        if self.emotion.expectant() && self.vel.length() < self.cfg.still_speed {
            self.face(dx);
        }
    }

    /// Cảm xúc theo trạng thái và con trỏ: vui, tò mò, buồn ngủ, mồ hôi, bong bóng.
    fn feel(&mut self, dt: f32, dist: f32) {
        let sense = Sense {
            state: self.state,
            state_time: self.state_time,
            dist,
            follow_distance: self.cfg.follow_distance,
            quiet_time: self.quiet_time,
            sleep_after: self.cfg.sleep_after,
        };
        self.emotion.update(dt, sense, &mut self.pose);
    }

    /// Mỗi miếng cắn (lúc răng khép lại, xem `chew`) báo một tiếng rộp.
    fn count_bites(&mut self) {
        let bite = if self.state == State::Eat {
            ((self.state_time / self.cfg.eat_time) * BITES - 0.6).floor() as i32
        } else {
            -1
        };
        if bite > self.last_bite && (0..BITES as i32).contains(&bite) {
            self.events.push(Event::Munched);
        }
        self.last_bite = bite;
    }

    /// Nghiêng thân và hất đuôi theo gia tốc (đã làm mượt) dọc hướng mặt.
    fn sway(&mut self, dt: f32) {
        if dt > 0.0 {
            let a = (self.vel - self.prev_vel) * (1.0 / dt);
            self.accel_smooth.x = approach(self.accel_smooth.x, a.x, 10.0, dt);
            self.accel_smooth.y = approach(self.accel_smooth.y, a.y, 10.0, dt);
        }
        self.prev_vel = self.vel;
        let forward_accel = (self.accel_smooth.x * self.facing / self.cfg.accel).clamp(-1.0, 1.0);
        let p = &mut self.pose;
        p.lean = approach(p.lean, forward_accel * 7.0, 8.0, dt);
        // Lò xo tắt dần: đuôi bị hất ngược khi tăng tốc rồi đung đưa về chỗ cũ.
        p.tail_swing = self
            .tail_swing
            .step(-forward_accel, TAIL_SWING, dt)
            .clamp(-1.0, 1.0);
    }

    fn update_pose(&mut self, dt: f32, to: Vec2, dist: f32) {
        let speed = if matches!(self.state, State::Pounce | State::Dragged) {
            0.0
        } else {
            self.vel.length()
        };
        let c = &self.cfg;
        let (run_speed, stride) = (c.run_speed, c.stride);
        let walk_full = c.still_speed * 6.0;
        let state = self.state;
        let t = self.state_time;
        let startle_on = state == State::Startled && t < c.startle_time * 0.7;
        self.count_bites();
        self.mood(dt, dist);
        self.sway(dt);
        let c = &self.cfg;
        // Ngáp: há dần, giữ, rồi khép lại.
        let yawn_target = if state == State::Yawn {
            (PI * (t / c.yawn_time).min(1.0)).sin().powf(0.6)
        } else {
            0.0
        };
        let hop = if state == State::Pounce {
            (PI * (t / c.pounce_time).min(1.0)).sin()
        } else {
            0.0
        };

        let swat = self.swat_progress();
        let land = Self::landing(&mut self.land_timer, dt);
        let landing = self.land_timer > 0.0;
        let p = &mut self.pose;
        p.time += dt;
        p.facing = approach(p.facing, self.facing, 16.0, dt);
        let stride = stride * (1.0 + (crate::rig::RUN_STRIDE - 1.0) * p.run);
        p.gait_phase = (p.gait_phase + speed * dt / stride * TAU) % TAU;
        p.gait = approach(p.gait, (speed / walk_full).clamp(0.0, 1.0), 10.0, dt);
        let run_target = ((speed - run_speed * 0.8) / (run_speed * 0.6)).clamp(0.0, 1.0);
        p.run = approach(p.run, run_target, 6.0, dt);
        let sitting = state.sits() || (state == State::Groom && p.sit > 0.5);
        p.sit = approach(p.sit, f32::from(sitting), 5.0, dt);
        p.sleep = approach(p.sleep, f32::from(state == State::Sleep), 2.5, dt);
        // Giật mình bật lên tức thì nhưng hạ xuống từ tốn (khoảng 0,2 giây).
        // Nhím không nảy lên mà cuộn tròn, nằm im gần hết lúc giật mình rồi từ từ mở ra.
        let curl_on = state == State::Startled && c.curls_up && t < c.startle_time * 0.8;
        p.startle = ease(
            p.startle,
            f32::from(startle_on && !c.curls_up),
            18.0,
            9.0,
            dt,
        );
        p.curl = ease(p.curl, f32::from(curl_on), 16.0, 3.5, dt);
        p.yawn = approach(p.yawn, yawn_target, 12.0, dt);
        p.groom = approach(p.groom, f32::from(state == State::Groom), 6.0, dt);
        // Vươn: duỗi ra, giữ một nhịp, rồi thu về.
        let stretch_target = if state == State::Stretch {
            (PI * (t / c.stretch_time).min(1.0)).sin().powf(0.5)
        } else {
            0.0
        };
        p.stretch = approach(p.stretch, stretch_target, 6.0, dt);
        chew(p, (state == State::Eat).then_some(t / c.eat_time), dt);
        p.bound = approach(p.bound, f32::from(c.hop_gait), 4.0, dt);
        let release = if landing { 14.0 } else { 8.0 };
        p.crouch = ease(
            p.crouch,
            f32::from(state == State::Crouch).max(land),
            14.0,
            release,
            dt,
        );
        p.hop = hop;
        p.pet = approach(p.pet, f32::from(state == State::Petted), 8.0, dt);
        p.binky = if state == State::Binky {
            (t / c.binky_time).min(1.0)
        } else {
            0.0
        };
        p.swat = swat;
        p.toy = self.toy.map(|toy| Toy {
            x: toy.x - self.pos.x,
            ..toy
        });
        p.roll = approach(p.roll, f32::from(state == State::Rolling), 6.0, dt);
        // Vừa thả thì rơi nhanh xuống thay vì từ từ hạ chân.
        let drop_rate = if landing { 22.0 } else { 10.0 };
        p.dangle = approach(p.dangle, f32::from(state == State::Dragged), drop_rate, dt);
        species_pose(p, state, t > c.chase_tail_time, dt);
        p.tail_phase += dt
            * (1.8 + 4.0 * p.gait + 4.0 * p.startle + 6.0 * p.crouch + 2.0 * p.pet + 9.0 * p.wag)
            * (1.0 - 0.8 * p.sleep);
        p.tail_phase %= TAU * 8.0;
        p.breath = (p.breath + dt * (2.4 - 1.1 * p.sleep + 9.0 * p.pant)) % TAU;

        let look_target = if state.looks_away() {
            Vec2::ZERO
        } else {
            to * (1.0 / (dist + walk_full * 4.0))
        };
        p.look.x = approach(p.look.x, look_target.x, 8.0, dt);
        p.look.y = approach(p.look.y, look_target.y, 8.0, dt);

        self.update_blink(dt);

        self.update_heading(dt, to, speed);
        let scale = self.scale().max(1e-3);
        let moved = self.pos - self.rig_pos;
        self.rig_pos = self.pos;
        let ground = Vec3::new(moved.x / scale, -moved.y / (scale * GROUND_DEPTH), 0.0);
        self.rig.update(dt, &self.pose, self.state, ground);
    }

    /// Chớp mắt ngẫu nhiên mỗi 2–6 giây; nhắm hẳn khi ngủ, nheo khi ngáp, liếm, được vuốt.
    fn update_blink(&mut self, dt: f32) {
        let mut blink = 0.0;
        match self.blink_t {
            Some(t) if t < BLINK_DURATION => {
                blink = (PI * t / BLINK_DURATION).sin();
                self.blink_t = Some(t + dt);
            }
            Some(_) => self.blink_t = None,
            None => {
                self.blink_timer -= dt;
                if self.blink_timer <= 0.0 {
                    self.blink_t = Some(0.0);
                    self.blink_timer = 2.0 + 4.0 * self.next_random();
                }
            }
        }
        let p = &mut self.pose;
        let squint = (p.yawn * 1.3)
            .min(1.0)
            .max(p.groom * 0.9)
            .max(p.pet * 0.95)
            .max(p.knead * 0.6)
            .max(p.wash * 0.85)
            .max(p.paw_rub * 0.3);
        p.blink = blink.max(p.sleep).max(squint);
    }

    /// Hướng mặt 3D: quay theo hướng chạy như bị dắt dây, quay về phía người xem khi
    /// đứng yên, và khi phải quay ngược chiều thì luôn quay qua phía trước để thấy mặt.
    fn update_heading(&mut self, dt: f32, to: Vec2, speed: f32) {
        let c = &self.cfg;
        let toward = |d: Vec2| (-d.y / GROUND_DEPTH).atan2(d.x);
        let side = if to.x >= 0.0 {
            FACE_VIEWER_RIGHT
        } else {
            FACE_VIEWER_LEFT
        };
        // Đuổi đuôi: xoay tròn tại chỗ theo một chiều; hết vòng xoay thì quay mặt ra.
        if self.state == State::ChaseTail && self.state_time <= c.chase_tail_time {
            let spin = self.facing * CHASE_SPIN * dt;
            self.pose.heading = angle_diff(0.0, self.pose.heading + spin);
            return;
        }
        let target = match self.state {
            State::Crouch | State::Pounce => Some(toward(to)),
            // Chơi: nghiêng 3/4 về phía đồ chơi để thấy cả mặt lẫn chân vả.
            State::Play => Some(match self.toy {
                Some(toy) if toy.x < self.pos.x => -2.7,
                _ => -0.45,
            }),
            // Vả thì nghiêng 3/4 về phía con trỏ, không quay lưng dù con trỏ ở trên đầu.
            State::Swat if to.x.abs() < c.follow_distance * 0.8 => Some(side),
            State::Swat => Some(toward(Vec2::new(to.x, to.y.max(0.0)))),
            State::Sleep | State::Startled | State::Dragged | State::Rolling => None,
            State::Petted | State::Dizzy | State::ChaseTail => Some(side),
            // Tru: quay gần nghiêng cho thấy mõm chĩa lên trời.
            State::Howl => Some(if to.x >= 0.0 { -0.35 } else { -2.79 }),
            // Phun nước: quay nghiêng cho thấy cả vòi lẫn tia nước.
            State::Spray => Some(if to.x >= 0.0 { -0.3 } else { -2.84 }),
            _ if speed > c.still_speed * 1.5 => Some(toward(self.vel)),
            _ if self.still_time > 0.35 => Some(side),
            _ => None,
        };
        let Some(target) = target else { return };
        let current = self.pose.heading;
        let mut d = angle_diff(current, target);
        if d.abs() > 2.2 {
            // Đường ngắn mà đi qua phía sau lưng thì đổi sang đường vòng qua phía trước.
            let front = angle_diff(current, -std::f32::consts::FRAC_PI_2);
            let passes_front = front.signum() == d.signum() && front.abs() <= d.abs();
            if !passes_front {
                d -= d.signum() * std::f32::consts::TAU;
            }
        }
        let step = (d * (1.0 - (-9.0 * dt).exp())).clamp(-12.0 * dt, 12.0 * dt);
        self.pose.heading = angle_diff(0.0, current + step);
    }
}

/// Chóng mặt và các động tác riêng của loài. `spun` là đã xoay đuổi đuôi xong.
fn species_pose(p: &mut Pose, state: State, spun: bool, dt: f32) {
    let wobbling = state == State::ChaseTail && spun;
    p.dizzy = approach(
        p.dizzy,
        f32::from(state == State::Dizzy || wobbling),
        5.0,
        dt,
    );
    let spinning = state == State::ChaseTail && !spun;
    p.chase_tail = approach(p.chase_tail, f32::from(spinning), 8.0, dt);
    p.knead = approach(p.knead, f32::from(state == State::Knead), 6.0, dt);
    p.wash = approach(p.wash, f32::from(state == State::FaceWash), 7.0, dt);
    p.scratch = approach(p.scratch, f32::from(state == State::BackScratch), 5.0, dt);
    p.listen = approach(p.listen, f32::from(state == State::Listen), 8.0, dt);
    p.sniff = approach(p.sniff, f32::from(state == State::Sniff), 6.0, dt);
    p.waggle = approach(p.waggle, f32::from(state == State::Waggle), 6.0, dt);
    p.paw_rub = approach(p.paw_rub, f32::from(state == State::PawRub), 7.0, dt);
    p.howl = approach(p.howl, f32::from(state == State::Howl), 5.0, dt);
    p.spray = approach(p.spray, f32::from(state == State::Spray), 5.0, dt);
    // Tru thì há miệng tròn, mắt nhắm như đang ngáp dài.
    p.yawn = p.yawn.max(p.howl * 0.8);
}

/// Gặm món ăn vặt theo tiến trình `progress` (0..1), `None` là không ăn.
fn chew(p: &mut Pose, progress: Option<f32>, dt: f32) {
    let eating = progress.filter(|&x| x < 1.0);
    p.eat = approach(p.eat, f32::from(eating.is_some()), 7.0, dt);
    if let Some(x) = eating {
        // Gặm từng miếng: cắn nhanh rồi nhai một nhịp.
        let bites = BITES;
        let x = x * bites;
        let step = x.floor() + smoothstep_fast((x.fract() - 0.55) / 0.3);
        p.bite = (step / bites).min(1.0);
    } else if p.eat < 0.02 {
        p.bite = 0.0;
    }
}

/// Bước mềm 0..1 cho `x` trong 0..1.
fn smoothstep_fast(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Số miếng cắn hết một món ăn vặt.
const BITES: f32 = 7.0;

/// Thời gian từ lúc thả tới khi đứng vững, giây.
const LAND_TIME: f32 = 0.5;

/// Lò xo hất đuôi theo gia tốc: mềm, nảy quá đích một chút rồi lặng.
const TAIL_SWING: SpringParams = SpringParams::new(1.35, 0.42);

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn run(pet: &mut Pet, cursor: Vec2, seconds: f32) {
        let frames = (seconds / DT) as usize;
        for _ in 0..frames {
            pet.update(DT, Input::at(cursor));
        }
    }

    fn click(pet: &mut Pet, cursor: Vec2) {
        pet.update(DT, Input::tap(cursor, Button::Middle));
    }

    /// Chạy và ghi lại mọi trạng thái đã đi qua.
    fn states_seen(pet: &mut Pet, cursor: impl Fn(f32) -> Vec2, seconds: f32) -> Vec<State> {
        let mut seen = Vec::new();
        for i in 0..(seconds / DT) as usize {
            pet.update(DT, Input::at(cursor(i as f32 * DT)));
            if seen.last() != Some(&pet.state()) {
                seen.push(pet.state());
            }
        }
        seen
    }

    /// Chạy sang phải, dừng, rồi quay đầu chạy sang trái; con trỏ theo thời gian.
    fn run_stop_turn(t: f32) -> Vec2 {
        if t < 1.0 {
            Vec2::new(900.0, 0.0)
        } else if t < 1.8 {
            Vec2::new(300.0, 0.0)
        } else {
            Vec2::new(-600.0, 0.0)
        }
    }

    /// Chụp chóp tai, chóp đuôi (tính từ hông) và độ hất đuôi ở các thời điểm `shots`.
    fn springy_parts(fps: f32, shots: &[f32]) -> Vec<(Vec3, Vec3, f32)> {
        let dt = 1.0 / fps;
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let mut out = Vec::new();
        for i in 0.. {
            let t = i as f32 * dt;
            if out.len() == shots.len() {
                break;
            }
            pet.update(dt, Input::at(run_stop_turn(t)));
            // Sau lần cập nhật này, thời gian của nhân vật là t + dt.
            if t + dt * 1.5 >= shots[out.len()] {
                let s = pet.rig().skeleton();
                // Đưa về hệ toạ độ của thân để không tính phần xoay người.
                let body = |q: Vec3| q.rotate_z(-pet.pose().heading);
                out.push((
                    body(s.ear_left - s.head),
                    body(s.tail[crate::rig::TAIL_SEGMENTS] - s.hips),
                    pet.pose().tail_swing,
                ));
            }
        }
        out
    }

    #[test]
    fn ears_and_tail_springs_match_at_60_and_120_hz() {
        let shots = [0.3, 0.9, 1.2, 1.5, 1.9, 2.2, 2.6];
        let (a, b) = (springy_parts(60.0, &shots), springy_parts(120.0, &shots));
        for (t, (x, y)) in shots.iter().zip(a.iter().zip(&b)) {
            assert!(
                (x.0 - y.0).length() < 1.0,
                "tai lúc {t}s: {:?} / {:?}",
                x.0,
                y.0
            );
            // Đuôi dài chừng 40 đơn vị; giữa cú quay người được lệch tới 3 (khoảng 4°).
            assert!(
                (x.1 - y.1).length() < 3.0,
                "đuôi lúc {t}s: {:?} / {:?}",
                x.1,
                y.1
            );
            assert!(
                (x.2 - y.2).abs() < 0.1,
                "hất đuôi lúc {t}s: {} / {}",
                x.2,
                y.2
            );
        }
    }

    #[test]
    fn tail_swings_back_on_a_sudden_start_and_settles_when_still() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let mut low = 0.0_f32;
        for i in 0..30 {
            pet.update(DT, Input::at(run_stop_turn(i as f32 * DT)));
            low = low.min(pet.pose().tail_swing);
        }
        assert!(low < -0.2, "tăng tốc thì đuôi hất ngược: {low}");
        let here = pet.position();
        run(&mut pet, here, 4.0);
        assert!(pet.pose().tail_swing.abs() < 0.05);
    }

    #[test]
    fn chases_a_far_cursor_and_stops_near_it() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let cursor = Vec2::new(800.0, 0.0);
        pet.update(DT, Input::at(cursor));
        run(&mut pet, cursor, 0.3);
        assert!(matches!(pet.state(), State::Walk | State::Run));
        assert!(pet.velocity().x > 0.0);

        run(&mut pet, cursor, 3.0);
        let dist = (cursor - pet.position()).length();
        let follow = pet.config().follow_distance;
        assert!(dist > follow * 0.8 && dist < follow * 1.5, "dist = {dist}");
    }

    #[test]
    fn sits_then_sleeps_when_left_alone() {
        let cfg = still_config();
        let (sit, sleep) = (cfg.sit_after, cfg.sleep_after);
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        let cursor = Vec2::new(30.0, -40.0);
        run(&mut pet, cursor, sit + 0.5);
        assert_eq!(pet.state(), State::Sit);
        run(&mut pet, cursor, sleep - sit - 1.0);
        assert_ne!(pet.state(), State::Sleep, "chưa tới giờ ngủ");
        // Có thể đang chơi dở hoặc đi về chỗ cũ: cho thêm ít giây rồi phải ngủ.
        let mut waited = 0.0;
        while pet.state() != State::Sleep && waited < 15.0 {
            run(&mut pet, cursor, 0.5);
            waited += 0.5;
        }
        assert_eq!(pet.state(), State::Sleep, "để yên lâu phải ngủ");
        run(&mut pet, cursor, 3.0);
        assert!(pet.pose().sleep > 0.9 && pet.pose().blink > 0.9);
        assert!(pet.is_purring());
    }

    #[test]
    fn yawns_grooms_and_stretches_while_resting() {
        // Không cho ngủ để thấy đủ các động tác rảnh rỗi.
        let cfg = PetConfig {
            sleep_after: 1_000.0,
            toy: None,
            zoom_chance: 0.0,
            ..still_config()
        };
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        let seen = states_seen(&mut pet, |_| Vec2::new(30.0, -40.0), 60.0);
        assert!(seen.contains(&State::Yawn), "{seen:?}");
        assert!(seen.contains(&State::Groom), "{seen:?}");
        assert!(seen.contains(&State::Stretch), "{seen:?}");
        assert!(
            !seen.contains(&State::Walk),
            "không được tự đi lung tung: {seen:?}"
        );
        let events: Vec<_> = pet.drain_events().collect();
        assert!(events.contains(&Event::Yawned));
        assert_eq!(
            pet.drain_events().count(),
            0,
            "sự kiện chỉ lấy được một lần"
        );
    }

    #[test]
    fn jiggling_the_cursor_nearby_makes_it_pounce() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let rest = Vec2::new(60.0, -20.0);
        run(&mut pet, rest, 1.0);
        let jiggle = |t: f32| rest + Vec2::new((t * 25.0).sin() * 12.0, (t * 31.0).cos() * 8.0);
        let before = (rest - pet.position()).length();
        let seen = states_seen(&mut pet, jiggle, 2.5);
        assert!(seen.contains(&State::Crouch), "{seen:?}");
        assert!(seen.contains(&State::Pounce), "{seen:?}");
        assert!(pet.drain_events().any(|e| e == Event::Pounced));
        let after = (rest - pet.position()).length();
        assert!(
            after < before,
            "vồ phải tiến lại gần con trỏ: {before} → {after}"
        );
    }

    #[test]
    fn middle_click_on_the_pet_startles_it_but_a_far_click_does_not() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let on_body = Vec2::new(0.0, -45.0);
        run(&mut pet, on_body, 0.2);
        click(&mut pet, Vec2::new(400.0, 400.0));
        assert_ne!(pet.state(), State::Startled);

        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut pet, on_body, 0.2);
        click(&mut pet, on_body);
        assert_eq!(pet.state(), State::Startled);
        assert!(pet.drain_events().any(|e| e == Event::Startled));
        run(&mut pet, on_body, 1.0);
        assert_ne!(pet.state(), State::Startled);
    }

    #[test]
    fn plays_with_a_toy_when_idle_and_puts_it_away() {
        let cfg = PetConfig {
            sleep_after: 1_000.0,
            ..PetConfig::default()
        };
        let size = cfg.body_height;
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        let cursor = Vec2::new(30.0, -40.0);
        let mut played = false;
        let mut moved_toy = false;
        let mut first_x = None;
        for _ in 0..(90.0 / DT) as usize {
            pet.update(DT, Input::at(cursor));
            match (pet.state(), pet.toy()) {
                (State::Play, Some(toy)) => {
                    played = true;
                    let x0 = *first_x.get_or_insert(toy.x);
                    moved_toy |= (toy.x - x0).abs() > size;
                    let off = (toy.x - pet.position().x).abs();
                    assert!(off <= size * 2.4 + 1.0, "đồ chơi chạy quá xa: {off}");
                    assert!(pet.pose().toy.is_some());
                }
                (State::Play, None) => panic!("đang chơi mà không có đồ chơi"),
                (_, Some(_)) => panic!("không chơi thì phải cất đồ chơi"),
                _ => first_x = None,
            }
        }
        assert!(played, "rảnh lâu phải có lúc chơi");
        assert!(moved_toy, "phải vả cho đồ chơi lăn đi");
        // Bấm vào nhân vật đang chơi: thôi chơi, cất đồ chơi.
        let mut pet = Pet::new(
            PetConfig {
                sleep_after: 1_000.0,
                ..PetConfig::default()
            },
            Vec2::ZERO,
        );
        for _ in 0..(90.0 / DT) as usize {
            if pet.state() == State::Play {
                break;
            }
            pet.update(DT, Input::at(cursor));
        }
        assert_eq!(pet.state(), State::Play);
        let body = pet.position() + Vec2::new(0.0, -size * 0.6);
        pet.update(DT, Input::tap(body, Button::Left));
        assert_ne!(pet.state(), State::Play);
        assert!(pet.toy().is_none());
    }

    #[test]
    fn cursor_movement_wakes_a_sleeping_pet() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let here = Vec2::new(20.0, -30.0);
        run(&mut pet, here, 30.0);
        assert_eq!(pet.state(), State::Sleep);

        run(&mut pet, here + Vec2::new(40.0, 0.0), 0.1);
        assert_eq!(
            pet.state(),
            State::Sleep,
            "một cử động nhỏ chưa đủ đánh thức"
        );
        pet.drain_events().for_each(drop);
        run(&mut pet, here + Vec2::new(300.0, 0.0), 0.1);
        assert_eq!(pet.state(), State::Stretch, "thức dậy là vươn vai");
        assert!(pet.drain_events().any(|e| e == Event::Woke));
        run(&mut pet, here + Vec2::new(300.0, 0.0), 0.8);
        assert_eq!(pet.state(), State::Stretch, "vươn gần xong mới đi");
        run(&mut pet, here + Vec2::new(300.0, 0.0), 1.5);
        assert!(
            !matches!(pet.state(), State::Stretch | State::Sleep),
            "{:?}",
            pet.state()
        );
    }

    #[test]
    fn faces_the_direction_it_walks() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut pet, Vec2::new(-600.0, 0.0), 1.0);
        assert!(pet.pose().facing < -0.9);
    }

    fn heading_after(pet: &mut Pet, cursor: Vec2, seconds: f32) -> f32 {
        run(pet, cursor, seconds);
        pet.pose().heading
    }

    #[test]
    fn heading_follows_the_walking_direction() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let h = heading_after(&mut pet, Vec2::new(900.0, 0.0), 0.8);
        assert!(h.abs() < 0.3, "đi sang phải: {h}");
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let h = heading_after(&mut pet, Vec2::new(-900.0, 0.0), 0.8);
        assert!(h.abs() > std::f32::consts::PI - 0.3, "đi sang trái: {h}");
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let h = heading_after(&mut pet, Vec2::new(0.0, 900.0), 0.8);
        assert!(
            (h + std::f32::consts::FRAC_PI_2).abs() < 0.3,
            "đi xuống màn hình là đi về phía người xem: {h}"
        );
    }

    #[test]
    fn resting_cat_turns_to_face_the_viewer() {
        let mut pet = Pet::new(still_config(), Vec2::ZERO);
        let h = heading_after(&mut pet, Vec2::new(40.0, -30.0), 2.0);
        assert!(h.sin() < -0.6, "đứng yên phải quay mặt ra: {h}");
        assert!(h.cos() > 0.0, "nghiêng về phía con trỏ bên phải: {h}");
    }

    #[test]
    fn turning_around_goes_through_the_front() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut pet, Vec2::new(900.0, 0.0), 1.0);
        let mut most_front = 0.0_f32;
        let mut most_back = 0.0_f32;
        let here = pet.position();
        for _ in 0..90 {
            pet.update(DT, Input::at(here + Vec2::new(-900.0, 0.0)));
            let s = pet.pose().heading.sin();
            most_front = most_front.min(s);
            most_back = most_back.max(s);
        }
        assert!(pet.pose().heading.cos() < -0.8, "phải quay hẳn sang trái");
        assert!(most_front < -0.9, "phải quay qua phía trước: {most_front}");
        assert!(
            most_back < 0.3,
            "không được quay lưng lại người xem: {most_back}"
        );
    }

    #[test]
    fn rig_stays_finite_and_grounded_over_a_long_run() {
        let mut pet = Pet::new(PetConfig::default().scaled(1.5), Vec2::ZERO);
        for i in 0..4000 {
            let t = i as f32 * DT;
            let cursor = match (i / 500) % 3 {
                0 => Vec2::new((t * 0.9).sin() * 1200.0, (t * 1.7).cos() * 500.0),
                1 => pet.position() + Vec2::new(60.0 + (t * 25.0).sin() * 14.0, -25.0),
                _ => pet.position() + Vec2::new(40.0, -30.0),
            };
            pet.update(
                DT,
                Input {
                    press: (i % 900 == 450).then_some(Button::Middle),
                    ..Input::at(cursor)
                },
            );
            for p in pet.rig().skeleton().points() {
                assert!(p.is_finite(), "khớp NaN ở {:?}", pet.state());
                assert!(
                    p.z > -1.0 && p.z < 140.0,
                    "khớp bay khỏi khung: {p:?} ở {:?}",
                    pet.state()
                );
            }
        }
    }

    #[test]
    fn pose_values_stay_in_range() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        for i in 0..6000 {
            let t = i as f32 * DT;
            // Xen kẽ chạy xa, lắc lư gần và đứng yên để đi qua mọi trạng thái.
            let cursor = match (i / 600) % 3 {
                0 => Vec2::new((t * 0.7).sin() * 900.0, (t * 1.3).cos() * 300.0),
                1 => pet.position() + Vec2::new(50.0 + (t * 25.0).sin() * 12.0, -20.0),
                _ => pet.position() + Vec2::new(40.0, -30.0),
            };
            pet.update(
                DT,
                Input {
                    press: (i % 700 == 0).then_some(Button::Middle),
                    ..Input::at(cursor)
                },
            );
            let p = pet.pose();
            for v in [
                p.gait, p.run, p.sit, p.sleep, p.startle, p.blink, p.yawn, p.groom, p.crouch,
                p.hop, p.pet, p.swat, p.roll, p.dangle, p.dizzy, p.happy, p.curious, p.sleepy,
                p.sweat, p.fed, p.note, p.wonder,
            ] {
                assert!(
                    (0.0..=1.0).contains(&v),
                    "ra ngoài 0..1: {v} ở {:?}",
                    pet.state()
                );
            }
            assert!(p.look.length() <= 1.0);
            assert!(pet.position().x.is_finite());
        }
    }

    #[test]
    fn rig_scale_matches_the_pixels_per_unit() {
        let pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        assert!((pet.scale() - crate::rig::PIXELS_PER_UNIT).abs() < 1e-6);
        let big = Pet::new(PetConfig::default().scaled(2.0), Vec2::ZERO);
        assert!((big.scale() - 2.0 * crate::rig::PIXELS_PER_UNIT).abs() < 1e-5);
    }

    /// Bấm xuống tại `at`, giữ và dời con trỏ theo `path` (mỗi phần tử một khung hình), rồi nhả.
    fn drag_along(pet: &mut Pet, at: Vec2, path: &[Vec2]) {
        pet.update(
            DT,
            Input {
                press: Some(Button::Left),
                held: true,
                ..Input::at(at)
            },
        );
        for &c in path {
            pet.update(
                DT,
                Input {
                    held: true,
                    ..Input::at(c)
                },
            );
        }
        let end = path.last().copied().unwrap_or(at);
        pet.update(DT, Input::at(end));
    }

    /// Con trỏ được để yên ngay trên nhân vật: tắt nhường chỗ để thử ngồi, ngủ, quay mặt.
    fn still_config() -> PetConfig {
        PetConfig {
            polite_after: f32::INFINITY,
            ..PetConfig::default()
        }
    }

    fn settled(cursor: Vec2) -> Pet {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut pet, cursor, 0.5);
        pet.drain_events().for_each(drop);
        pet
    }

    #[test]
    fn snack_is_eaten_bite_by_bite_then_put_away() {
        let cursor = Vec2::new(0.0, 0.0);
        let mut pet = settled(cursor);
        pet.perform(Trick::Eat);
        assert_eq!(pet.pose().food, Food::Carrot, "mặc định vẫn là cà rốt");
        assert!(pet.drain_events().any(|e| e == Event::Ate));
        let mut last = 0.0;
        let mut t = 0.0;
        while t < pet.config().eat_time - 0.05 {
            pet.update(DT, Input::at(cursor));
            t += DT;
            assert!(pet.pose().bite >= last, "món ăn không mọc lại");
            last = pet.pose().bite;
        }
        assert!(pet.pose().eat > 0.9 && last > 0.8, "{last}");
        for _ in 0..240 {
            pet.update(DT, Input::at(cursor));
        }
        assert_ne!(pet.state(), State::Eat);
        assert!(pet.pose().eat < 0.05);
    }

    #[test]
    fn every_bite_of_every_food_makes_a_sound() {
        let cursor = Vec2::new(0.0, 0.0);
        for food in Food::ALL {
            let mut pet = settled(cursor);
            let mut cfg = pet.config().clone();
            cfg.food = food;
            pet.set_config(cfg);
            pet.perform(Trick::Eat);
            let mut bites = 0;
            for _ in 0..(pet.config().eat_time / DT) as usize + 60 {
                pet.update(DT, Input::at(cursor));
                bites += pet.drain_events().filter(|e| *e == Event::Munched).count();
                if pet.state() == State::Eat {
                    assert_eq!(pet.pose().food, food, "tư thế mang đúng món đang ăn");
                }
            }
            assert_eq!(bites, BITES as usize, "{food:?}");
        }
    }

    #[test]
    fn bunnies_snack_on_their_own_while_resting() {
        let cursor = Vec2::new(0.0, 0.0);
        let mut pet = settled(cursor);
        let mut cfg = pet.config().clone();
        cfg.snack_chance = 1.0;
        cfg.toy = None;
        pet.set_config(cfg);
        let ate = (0..120 * 30).any(|_| {
            pet.update(DT, Input::at(cursor));
            pet.state() == State::Eat
        });
        assert!(ate);
    }

    #[test]
    fn bears_stand_up_on_their_own_and_sit_back_down() {
        let cfg = PetConfig {
            rears_up: true,
            toy: None,
            ..PetConfig::default()
        };
        let cursor = Vec2::new(60.0, -20.0);
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        let seen = states_seen(&mut pet, |_| cursor, 60.0);
        let first = seen
            .iter()
            .position(|s| *s == State::Rear)
            .expect("gấu phải đứng lên");
        assert!(seen[first..].iter().any(|s| *s != State::Rear), "{seen:?}");
    }

    #[test]
    fn foxes_crouch_and_pounce_on_their_own() {
        let cfg = PetConfig {
            dive_pounce: true,
            toy: None,
            ..PetConfig::default()
        };
        let cursor = Vec2::new(60.0, -20.0);
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        let seen = states_seen(&mut pet, |_| cursor, 60.0);
        assert!(seen.contains(&State::Pounce), "{seen:?}");
        assert_eq!(pet.pose().dive, 1.0);
    }

    #[test]
    fn happy_puppy_wags_and_pants_after_a_run() {
        let cfg = PetConfig {
            happy_wag: true,
            ..PetConfig::default()
        };
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        run(&mut pet, Vec2::new(40.0, 0.0), 1.0);
        assert!(pet.pose().wag > 0.9, "gần con trỏ thì vẫy đuôi");
        run(&mut pet, Vec2::new(2000.0, 0.0), 1.5);
        assert!(pet.pose().pant < 0.1, "đang chạy thì chưa thở hổn hển");
        let stop = pet.position() + Vec2::new(40.0, 0.0);
        run(&mut pet, stop, 1.5);
        assert!(pet.pose().pant > 0.9, "chạy xong thì thở hổn hển");
        run(&mut pet, stop, 5.0);
        assert!(pet.pose().pant < 0.1, "nghỉ một lúc thì thôi");
        let mut cat = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut cat, Vec2::new(40.0, 0.0), 1.0);
        assert_eq!(cat.pose().wag, 0.0);
    }

    #[test]
    fn petted_bunny_binkies_then_lands() {
        let cursor = Vec2::new(0.0, 0.0);
        let mut pet = settled(cursor);
        let mut cfg = pet.config().clone();
        cfg.hop_gait = true;
        pet.set_config(cfg);
        pet.perform(Trick::Pet);
        let seen = states_seen(&mut pet, |_| cursor, 4.0);
        let at = seen.iter().position(|s| *s == State::Binky);
        assert!(at.is_some(), "{seen:?}");
        let mut top = 0.0_f32;
        let mut pet = settled(cursor);
        pet.perform(Trick::Binky);
        for _ in 0..(1.0 / DT) as usize {
            pet.update(DT, Input::at(cursor));
            top = top.max(pet.pose().binky);
        }
        assert!(top > 0.9);
        assert_ne!(pet.state(), State::Binky);
    }

    #[test]
    fn zoomies_circle_the_still_cursor_then_stop_when_it_moves() {
        let cursor = Vec2::new(400.0, 300.0);
        let mut pet = settled(cursor);
        pet.perform(Trick::Zoom);
        assert_eq!(pet.state(), State::Zoom);
        let follow = pet.config().follow_distance;
        let (mut left, mut right, mut above, mut below) = (false, false, false, false);
        let mut fastest = 0.0f32;
        for i in 0..(2.5 / DT) as usize {
            pet.update(DT, Input::at(cursor));
            assert_eq!(pet.state(), State::Zoom, "khung {i}");
            let d = pet.position() - cursor;
            if i > 30 {
                assert!(d.length() < follow * 3.0, "chạy lạc xa: {d:?}");
                assert!(d.length() > follow * 0.5, "đè lên con trỏ: {d:?}");
            }
            left |= d.x < -follow;
            right |= d.x > follow;
            above |= d.y < -follow * 0.3;
            below |= d.y > follow * 0.3;
            fastest = fastest.max(pet.velocity().length());
        }
        assert!(left && right && above && below, "chưa chạy hết một vòng");
        assert!(fastest > pet.config().run_speed, "phải chạy, không đi bộ");
        pet.update(DT, Input::at(cursor + Vec2::new(30.0, 0.0)));
        assert_ne!(pet.state(), State::Zoom);
    }

    #[test]
    fn zoomies_end_by_themselves_and_come_back_to_rest() {
        let cursor = Vec2::new(0.0, 0.0);
        let mut pet = settled(cursor);
        pet.perform(Trick::Zoom);
        let time = pet.config().zoom_time;
        run(&mut pet, cursor, time + 0.1);
        assert_ne!(pet.state(), State::Zoom);
        run(&mut pet, cursor, 4.0);
        let dist = pet.position().length();
        assert!(dist < pet.config().follow_distance * 1.6, "dist = {dist}");
    }

    #[test]
    fn zoomies_start_on_their_own_only_when_the_cursor_rests() {
        let cursor = Vec2::new(0.0, 0.0);
        let mut pet = settled(cursor);
        let mut cfg = pet.config().clone();
        cfg.zoom_chance = 1.0;
        cfg.toy = None;
        pet.set_config(cfg);
        let zoomed = (0..120 * 30).any(|_| {
            pet.update(DT, Input::at(cursor));
            pet.state() == State::Zoom
        });
        assert!(zoomed);
    }

    #[test]
    fn every_trick_starts_its_state_and_settles_back() {
        let cursor = Vec2::new(0.0, 0.0);
        for trick in Trick::ALL {
            let mut pet = settled(cursor);
            pet.perform(trick);
            let want = match trick {
                Trick::Sit => State::Sit,
                Trick::Sleep => State::Sleep,
                Trick::Yawn => State::Yawn,
                Trick::Groom => State::Groom,
                Trick::Stretch => State::Stretch,
                Trick::Play => State::Play,
                Trick::Pet => State::Petted,
                Trick::Roll => State::Rolling,
                Trick::Startle => State::Startled,
                Trick::Dizzy => State::Dizzy,
                Trick::Eat => State::Eat,
                Trick::Zoom => State::Zoom,
                Trick::Binky => State::Binky,
                Trick::Rear => State::Rear,
                Trick::ChaseTail => State::ChaseTail,
                Trick::Knead => State::Knead,
                Trick::FaceWash => State::FaceWash,
                Trick::BackScratch => State::BackScratch,
                Trick::Listen => State::Listen,
                Trick::Sniff => State::Sniff,
                Trick::Waggle => State::Waggle,
                Trick::PawRub => State::PawRub,
                Trick::Howl => State::Howl,
                Trick::Spray => State::Spray,
            };
            assert_eq!(pet.state(), want, "{trick:?}");
            pet.update(DT, Input::at(cursor));
            assert_eq!(pet.state(), want, "{trick:?} bỏ dở ngay khung sau");
            assert!(!trick.label().is_empty());
            // Ngồi và ngủ là trạng thái nghỉ, giữ tới khi người dùng động vào.
            if !matches!(trick, Trick::Sit | Trick::Sleep) {
                run(&mut pet, cursor, 12.0);
                assert_ne!(pet.state(), want, "{trick:?} không tự kết thúc");
            }
        }
    }

    #[test]
    fn hedgehog_curls_up_instead_of_jumping() {
        let cfg = PetConfig {
            curls_up: true,
            startle_time: 2.0,
            ..PetConfig::default()
        };
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        let cursor = Vec2::new(60.0, 0.0);
        run(&mut pet, cursor, 1.0);
        pet.perform(Trick::Startle);
        run(&mut pet, cursor, 0.5);
        assert!(pet.pose().curl > 0.9, "{}", pet.pose().curl);
        assert!(pet.pose().startle < 0.05);
        run(&mut pet, cursor, 0.8);
        assert!(pet.pose().curl > 0.9, "vẫn phải nằm cuộn");
        run(&mut pet, cursor, 2.5);
        assert!(pet.pose().curl < 0.1, "phải mở ra lại");

        let mut cat = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut cat, cursor, 1.0);
        cat.perform(Trick::Startle);
        run(&mut cat, cursor, 0.2);
        assert_eq!(cat.pose().curl, 0.0);
    }

    #[test]
    fn species_tricks_show_only_with_their_flag() {
        let plain = PetConfig::default();
        for t in [
            Trick::Binky,
            Trick::Rear,
            Trick::ChaseTail,
            Trick::Knead,
            Trick::FaceWash,
            Trick::BackScratch,
            Trick::Listen,
            Trick::Sniff,
            Trick::Waggle,
            Trick::PawRub,
            Trick::Howl,
            Trick::Spray,
        ] {
            assert!(!t.available(&plain), "{t:?}");
        }
        assert!(Trick::Eat.available(&plain) && Trick::Zoom.available(&plain));
        let no_zoom = PetConfig {
            zoom_chance: 0.0,
            ..PetConfig::default()
        };
        assert!(!Trick::Zoom.available(&no_zoom));
        let all = PetConfig {
            chases_tail: true,
            kneads: true,
            washes_face: true,
            scratches_back: true,
            listens: true,
            sniffs: true,
            waggles: true,
            ..PetConfig::default()
        };
        assert!(Trick::ChaseTail.available(&all) && Trick::Listen.available(&all));
        assert!(Trick::Sniff.available(&all) && Trick::Waggle.available(&all));
    }

    /// Nhân vật rảnh rất lâu, không đồ chơi, không chạy vòng: các trạng thái đã thấy.
    fn idle_states(cfg: PetConfig) -> Vec<State> {
        let cfg = PetConfig {
            toy: None,
            zoom_chance: 0.0,
            sleep_after: f32::INFINITY,
            ..cfg
        };
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        states_seen(&mut pet, |_| Vec2::new(40.0, 0.0), 240.0)
    }

    #[test]
    fn idle_picks_species_tricks_only_when_flagged() {
        let extra = [
            State::ChaseTail,
            State::Knead,
            State::FaceWash,
            State::BackScratch,
            State::Listen,
            State::Sniff,
            State::Waggle,
            State::PawRub,
            State::Howl,
            State::Spray,
        ];
        let plain = idle_states(PetConfig::default());
        assert!(!plain.iter().any(|s| extra.contains(s)), "{plain:?}");
        let cat = idle_states(PetConfig {
            chases_tail: true,
            kneads: true,
            ..PetConfig::default()
        });
        assert!(cat.contains(&State::ChaseTail), "{cat:?}");
        assert!(cat.contains(&State::Knead), "{cat:?}");
        assert!(!cat.contains(&State::FaceWash), "{cat:?}");
        let bear = idle_states(PetConfig {
            scratches_back: true,
            ..PetConfig::default()
        });
        assert!(bear.contains(&State::BackScratch), "{bear:?}");
        let pig = idle_states(PetConfig {
            sniffs: true,
            ..PetConfig::default()
        });
        assert!(pig.contains(&State::Sniff), "{pig:?}");
        let otter = idle_states(PetConfig {
            rubs_paws: true,
            ..PetConfig::default()
        });
        assert!(otter.contains(&State::PawRub), "{otter:?}");
        let wolf = idle_states(PetConfig {
            howls: true,
            ..PetConfig::default()
        });
        assert!(wolf.contains(&State::Howl), "{wolf:?}");
        let elephant = idle_states(PetConfig {
            sprays: true,
            ..PetConfig::default()
        });
        assert!(elephant.contains(&State::Spray), "{elephant:?}");
    }

    #[test]
    fn howling_calls_out_once_and_opens_the_mouth() {
        let cfg = PetConfig {
            howls: true,
            ..PetConfig::default()
        };
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        let cursor = Vec2::new(60.0, 0.0);
        run(&mut pet, cursor, 1.0);
        pet.drain_events().for_each(drop);
        pet.perform(Trick::Howl);
        run(&mut pet, cursor, 1.0);
        let howls = pet.drain_events().filter(|e| *e == Event::Howled).count();
        assert_eq!(howls, 1);
        assert!(pet.pose().howl > 0.9 && pet.pose().yawn > 0.7);
    }

    #[test]
    fn chasing_the_tail_spins_a_few_turns_then_wobbles() {
        let cursor = Vec2::new(0.0, 0.0);
        let mut pet = settled(cursor);
        pet.perform(Trick::ChaseTail);
        let mut turned = 0.0;
        let mut last = pet.pose().heading;
        let spin_frames = (pet.config().chase_tail_time / DT) as usize;
        for _ in 0..spin_frames {
            pet.update(DT, Input::at(cursor));
            turned += angle_diff(last, pet.pose().heading);
            last = pet.pose().heading;
        }
        let turns = turned.abs() / TAU;
        assert!((2.0..3.2).contains(&turns), "xoay {turns} vòng");
        assert!(pet.position().length() < 1.0, "phải xoay tại chỗ");
        run(&mut pet, cursor, CHASE_WOBBLE * 0.6);
        assert_eq!(pet.state(), State::ChaseTail);
        assert!(pet.pose().dizzy > 0.5, "xoay xong phải loạng choạng");
        run(&mut pet, cursor, 1.0);
        assert_ne!(pet.state(), State::ChaseTail);
    }

    #[test]
    fn kneading_sits_and_purrs() {
        let cursor = Vec2::new(0.0, 0.0);
        let mut pet = settled(cursor);
        pet.perform(Trick::Knead);
        run(&mut pet, cursor, 1.0);
        assert!(pet.is_purring());
        assert!(pet.pose().sit > 0.9 && pet.pose().knead > 0.9);
        assert!(pet.pose().blink > 0.5, "nhồi bột thì lim dim");
    }

    #[test]
    fn play_trick_brings_out_a_toy_even_when_toys_are_off() {
        let mut pet = Pet::new(
            PetConfig {
                toy: None,
                ..PetConfig::default()
            },
            Vec2::ZERO,
        );
        pet.perform(Trick::Play);
        assert_eq!(pet.toy().map(|t| t.kind), Some(ToyKind::Yarn));
    }

    #[test]
    fn steps_aside_when_the_cursor_rests_on_it() {
        let cursor = Vec2::new(0.0, 0.0);
        let mut pet = settled(cursor);
        run(&mut pet, cursor, 3.0);
        // Đưa con trỏ lên thân rồi để yên.
        let on = pet.position() + Vec2::new(0.0, -20.0);
        assert!(pet.hits(on));
        run(&mut pet, on, 0.5);
        assert!(pet.hits(on), "không được nhường ngay lập tức");
        run(&mut pet, on, 4.0);
        assert!(!pet.hits(on), "vẫn che con trỏ");
        // Nhường xong thì đứng yên, không bị kéo về lại.
        let x = pet.position().x;
        run(&mut pet, on, 3.0);
        assert!((pet.position().x - x).abs() < 3.0);
    }

    #[test]
    fn moving_over_it_or_turning_it_off_does_not_push_it() {
        let cursor = Vec2::new(0.0, 0.0);
        let mut pet = settled(cursor);
        run(&mut pet, cursor, 3.0);
        let start = pet.position();
        let on = start + Vec2::new(0.0, -20.0);
        for i in 0..240 {
            let wiggle = Vec2::new((i as f32 * 0.5).sin() * 6.0, 0.0);
            pet.update(DT, Input::at(on + wiggle));
        }
        assert!((pet.position() - start).length() < 20.0);

        let mut off = Pet::new(
            PetConfig {
                polite_after: f32::INFINITY,
                ..PetConfig::default()
            },
            Vec2::ZERO,
        );
        run(&mut off, cursor, 3.0);
        let on = off.position() + Vec2::new(0.0, -20.0);
        run(&mut off, on, 5.0);
        assert!(off.hits(on));
    }

    #[test]
    fn surprise_mode_brings_out_different_toys() {
        let mut pet = Pet::new(
            PetConfig {
                toy_mix: true,
                ..PetConfig::default()
            },
            Vec2::ZERO,
        );
        let mut seen = std::collections::HashSet::new();
        for _ in 0..40 {
            pet.perform(Trick::Play);
            seen.insert(pet.toy().map(|t| t.kind));
        }
        assert!(seen.len() >= 3, "chỉ thấy {seen:?}");
    }

    const ON_BODY: Vec2 = Vec2::new(0.0, -45.0);

    #[test]
    fn hit_area_covers_the_body_but_not_far_away() {
        let pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        assert!(pet.hits(ON_BODY));
        assert!(pet.hits(Vec2::new(50.0, -40.0)));
        assert!(!pet.hits(Vec2::new(200.0, -40.0)));
        assert!(!pet.hits(Vec2::new(0.0, 60.0)));
    }

    #[test]
    fn left_tap_pets_the_cat_and_it_purrs_then_sits() {
        let mut pet = settled(ON_BODY);
        pet.update(DT, Input::tap(ON_BODY, Button::Left));
        assert_eq!(pet.state(), State::Petted);
        assert!(pet.drain_events().any(|e| e == Event::Petted));
        run(&mut pet, ON_BODY, 0.5);
        assert!(pet.is_purring());
        assert!(pet.pose().pet > 0.9 && pet.pose().blink > 0.8);
        run(&mut pet, ON_BODY, 2.0);
        assert_eq!(pet.state(), State::Sit);
    }

    #[test]
    fn tapping_again_keeps_the_petting_going() {
        let mut pet = settled(ON_BODY);
        for _ in 0..4 {
            pet.update(DT, Input::tap(ON_BODY, Button::Left));
            run(&mut pet, ON_BODY, 1.2);
            assert_eq!(pet.state(), State::Petted);
        }
    }

    #[test]
    fn right_click_swats_and_a_far_click_does_nothing() {
        let mut pet = settled(ON_BODY);
        pet.update(DT, Input::tap(Vec2::new(500.0, 0.0), Button::Right));
        assert_ne!(pet.state(), State::Swat);
        pet.update(DT, Input::tap(ON_BODY, Button::Right));
        assert_eq!(pet.state(), State::Swat);
        assert!(pet.drain_events().any(|e| e == Event::Swatted));
        run(&mut pet, ON_BODY, 0.3);
        assert!(pet.pose().swat > 0.3);
        run(&mut pet, ON_BODY, 0.5);
        assert_ne!(pet.state(), State::Swat);
        assert_eq!(pet.pose().swat, 0.0);
    }

    #[test]
    fn scrolling_over_the_cat_rolls_it_until_scrolling_stops() {
        let mut pet = settled(ON_BODY);
        for _ in 0..30 {
            pet.update(
                DT,
                Input {
                    scroll: 1.0,
                    ..Input::at(ON_BODY)
                },
            );
        }
        assert_eq!(pet.state(), State::Rolling);
        let rolled = pet.drain_events().filter(|e| *e == Event::Rolled).count();
        assert_eq!(rolled, 1, "chỉ báo một lần khi bắt đầu lăn");
        run(&mut pet, ON_BODY, 1.0);
        assert_eq!(pet.state(), State::Rolling);
        assert!(pet.pose().roll > 0.9);
        run(&mut pet, ON_BODY, 1.2);
        assert_ne!(pet.state(), State::Rolling);
        // Lăn chuột ở xa thì không sao.
        let mut pet = settled(ON_BODY);
        pet.update(
            DT,
            Input {
                scroll: 1.0,
                ..Input::at(Vec2::new(600.0, 0.0))
            },
        );
        assert_ne!(pet.state(), State::Rolling);
    }

    #[test]
    fn dragging_carries_the_cat_and_drops_it_where_released() {
        let mut pet = settled(ON_BODY);
        let start = pet.position();
        let path: Vec<Vec2> = (1..=60)
            .map(|i| ON_BODY + Vec2::new(i as f32 * 5.0, i as f32 * 2.0))
            .collect();
        drag_along(&mut pet, ON_BODY, &path[..path.len() - 1]);
        // Vẫn đang giữ ở khung cuối của path[..n-1], nhả ở khung kế tiếp.
        let events: Vec<Event> = pet.drain_events().collect();
        assert!(events.contains(&Event::Picked), "{events:?}");
        assert!(events.contains(&Event::Dropped), "{events:?}");
        assert_eq!(pet.state(), State::Idle);
        let moved = pet.position() - start;
        assert!(moved.x > 250.0, "không theo con trỏ: {moved:?}");
        // Thả ra thì mèo hạ xuống và đứng yên tại chỗ.
        let here = pet.position();
        let cursor = pet.position() + Vec2::new(0.0, -45.0);
        run(&mut pet, cursor, 1.0);
        assert!((pet.position() - here).length() < 30.0);
        assert!(pet.pose().dangle < 0.05);
    }

    #[test]
    fn lands_on_four_paws_with_a_little_squash() {
        let mut pet = settled(ON_BODY);
        let path: Vec<Vec2> = (1..=30)
            .map(|i| ON_BODY + Vec2::new(i as f32 * 4.0, -(i as f32) * 3.0))
            .collect();
        drag_along(&mut pet, ON_BODY, &path);
        let cursor = pet.position() + Vec2::new(0.0, -45.0);
        let mut deepest: f32 = 0.0;
        let mut t = 0.0;
        while t < LAND_TIME {
            pet.update(DT, Input::at(cursor));
            deepest = deepest.max(pet.pose().crouch);
            t += DT;
        }
        assert!(deepest > 0.3, "không nhún khi chạm đất: {deepest}");
        assert!(pet.pose().dangle < 0.05, "chân vẫn còn buông");
        run(&mut pet, cursor, 0.6);
        assert!(pet.pose().crouch < 0.05, "nhún mãi không đứng dậy");
    }

    #[test]
    fn cat_hangs_under_the_cursor_while_carried() {
        let mut pet = settled(ON_BODY);
        let grab_offset = pet.position() - ON_BODY;
        pet.update(
            DT,
            Input {
                press: Some(Button::Left),
                held: true,
                ..Input::at(ON_BODY)
            },
        );
        let target = Vec2::new(300.0, -200.0);
        for _ in 0..60 {
            pet.update(
                DT,
                Input {
                    held: true,
                    ..Input::at(target)
                },
            );
        }
        assert_eq!(pet.state(), State::Dragged);
        assert!(pet.is_held());
        assert!(pet.pose().dangle > 0.95);
        // Điểm đứng thấp hơn độ lệch lúc nắm đúng bằng quãng thân được nhấc lên.
        let lift = crate::rig::DANGLE_LIFT * pet.scale() * 0.9 * pet.pose().dangle;
        let expect = target + grab_offset + Vec2::new(0.0, lift);
        assert!((pet.position() - expect).length() < 0.5);
        assert!(pet.hits(target), "vẫn nắm trúng mèo");
        let skel = pet.rig().skeleton();
        assert!(skel.legs.iter().all(|l| l.paw.z > 3.0), "chân phải lơ lửng");
    }

    #[test]
    fn holding_still_on_the_cat_picks_it_up() {
        let mut pet = settled(ON_BODY);
        pet.update(
            DT,
            Input {
                press: Some(Button::Left),
                held: true,
                ..Input::at(ON_BODY)
            },
        );
        for _ in 0..30 {
            pet.update(
                DT,
                Input {
                    held: true,
                    ..Input::at(ON_BODY)
                },
            );
        }
        assert_eq!(pet.state(), State::Dragged);
    }

    #[test]
    fn shaking_while_carried_makes_it_dizzy() {
        let mut pet = settled(ON_BODY);
        // Lắc qua lại 60 pixel mỗi khung (3600 px/s), đổi chiều mỗi 6 khung.
        let path: Vec<Vec2> = (0..72)
            .map(|i| {
                let phase = (i / 6) % 2;
                let x = if phase == 0 {
                    (i % 6) as f32
                } else {
                    6.0 - (i % 6) as f32
                };
                ON_BODY + Vec2::new(x * 60.0, 0.0)
            })
            .collect();
        drag_along(&mut pet, ON_BODY, &path);
        assert_eq!(pet.state(), State::Dizzy);
        assert!(pet.drain_events().any(|e| e == Event::Dizzy));
        let here = pet.position();
        run(&mut pet, here, 1.0);
        assert!(pet.pose().dizzy > 0.9);
        run(&mut pet, here, 2.5);
        assert_ne!(pet.state(), State::Dizzy);
    }

    #[test]
    fn gentle_carry_does_not_make_it_dizzy() {
        let mut pet = settled(ON_BODY);
        let path: Vec<Vec2> = (0..120)
            .map(|i| ON_BODY + Vec2::new((i as f32 * 0.2).sin() * 40.0, 0.0))
            .collect();
        drag_along(&mut pet, ON_BODY, &path);
        assert_eq!(pet.state(), State::Idle);
    }

    #[test]
    fn any_click_on_a_sleeping_cat_startles_it() {
        for button in [Button::Left, Button::Right, Button::Middle] {
            let mut pet = Pet::new(still_config(), Vec2::ZERO);
            run(&mut pet, Vec2::new(0.0, -45.0), 30.0);
            assert_eq!(pet.state(), State::Sleep);
            pet.update(DT, Input::tap(ON_BODY, button));
            assert_eq!(pet.state(), State::Startled, "{button:?}");
        }
    }

    #[test]
    fn hovering_next_to_a_sleeping_cat_wakes_it() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut pet, Vec2::new(0.0, -45.0), 30.0);
        assert_eq!(pet.state(), State::Sleep);
        // Lắc rất nhẹ ngay cạnh mèo: tổng quãng nhỏ hơn ngưỡng đánh thức cũ.
        for i in 0..60 {
            let c = Vec2::new(30.0 + (i % 2) as f32 * 1.0, -40.0);
            pet.update(DT, Input::at(c));
        }
        assert_eq!(pet.state(), State::Stretch, "thức dậy là vươn vai");
        // Con trỏ ở xa và đứng yên thì không đánh thức.
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        run(&mut pet, Vec2::new(0.0, -45.0), 30.0);
        run(&mut pet, Vec2::new(0.0, -45.0), 3.0);
        assert_eq!(pet.state(), State::Sleep);
    }

    #[test]
    fn confine_keeps_the_cat_inside_the_work_area() {
        let mut pet = Pet::new(PetConfig::default(), Vec2::new(500.0, 900.0));
        pet.confine(Vec2::new(0.0, 0.0), Vec2::new(400.0, 700.0));
        assert_eq!(pet.position(), Vec2::new(400.0, 700.0));
        pet.confine(Vec2::new(0.0, 0.0), Vec2::new(1000.0, 1000.0));
        assert_eq!(pet.position(), Vec2::new(400.0, 700.0));
    }

    #[test]
    fn every_interaction_keeps_the_rig_finite_and_grounded() {
        let mut pet = settled(ON_BODY);
        let mut t = 0.0_f32;
        for i in 0..3000 {
            t += DT;
            let c = ON_BODY + Vec2::new((t * 2.0).sin() * 20.0, 0.0);
            let input = match i % 600 {
                0 => Input::tap(c, Button::Left),
                100 => Input::tap(c, Button::Right),
                200..=260 => Input {
                    scroll: 1.0,
                    ..Input::at(c)
                },
                400 => Input {
                    press: Some(Button::Left),
                    held: true,
                    ..Input::at(c)
                },
                401..=480 => Input {
                    held: true,
                    ..Input::at(c + Vec2::new(((i % 8) as f32 - 4.0) * 80.0, 0.0))
                },
                _ => Input::at(c),
            };
            pet.update(DT, input);
            let s = pet.rig().skeleton();
            for p in s.points() {
                assert!(p.is_finite() && p.z >= 0.0, "{p:?} ở {:?}", pet.state());
            }
        }
    }

    #[test]
    fn swatting_a_cursor_above_the_head_still_shows_the_face() {
        let mut pet = settled(ON_BODY);
        pet.update(DT, Input::tap(ON_BODY, Button::Right));
        run(&mut pet, ON_BODY, 0.4);
        assert_eq!(pet.state(), State::Swat);
        // sin(heading) < 0 nghĩa là mặt quay về phía người xem.
        assert!(pet.pose().heading.sin() < -0.3, "{}", pet.pose().heading);
    }

    #[test]
    fn petting_and_feeding_make_it_happy_and_fond() {
        let mut pet = settled(Vec2::new(60.0, -20.0));
        let before = pet.emotion().affection();
        pet.perform(Trick::Pet);
        run(&mut pet, Vec2::new(60.0, -20.0), 1.0);
        assert!(pet.pose().happy > 0.8, "happy = {}", pet.pose().happy);
        pet.perform(Trick::Eat);
        run(&mut pet, Vec2::new(60.0, -20.0), 0.6);
        assert!(pet.pose().fed > 0.8);
        assert!(pet.emotion().affection() > before);
    }

    #[test]
    fn being_carried_makes_it_sweat() {
        let mut pet = settled(Vec2::new(60.0, -20.0));
        let hold = |c: Vec2, press: bool| Input {
            press: press.then_some(Button::Left),
            held: true,
            ..Input::at(c)
        };
        pet.update(DT, hold(ON_BODY, true));
        for i in 0..60 {
            pet.update(
                DT,
                hold(ON_BODY + Vec2::new(i as f32 * 2.0, -i as f32), false),
            );
        }
        assert_eq!(pet.state(), State::Dragged);
        assert!(pet.pose().sweat > 0.5, "sweat = {}", pet.pose().sweat);
    }

    #[test]
    fn a_still_cursor_beside_it_raises_a_question_mark() {
        let mut pet = settled(Vec2::new(90.0, -20.0));
        let mut most = 0.0f32;
        for _ in 0..(5.0 / DT) as usize {
            pet.update(DT, Input::at(Vec2::new(90.0, -20.0)));
            most = most.max(pet.pose().wonder);
        }
        assert!(most > 0.8, "wonder = {most}");
        // Chỉ hiện một lúc rồi tắt, không treo mãi.
        run(&mut pet, Vec2::new(90.0, -20.0), 3.0);
        assert!(pet.pose().wonder < 0.1);
    }

    #[test]
    fn a_fond_pet_follows_closer() {
        let rest_gap = |affection: f32| {
            let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
            pet.set_affection(affection);
            run(&mut pet, Vec2::new(600.0, 0.0), 6.0);
            600.0 - pet.position().x
        };
        assert!(rest_gap(1.0) < rest_gap(0.3) - 8.0);
    }
}
