use crate::food::Food;
use crate::math::Vec2;
use crate::toy::Toy;

/// Tư thế của nhân vật ở một khung hình. Mọi giá trị đã được làm mượt,
/// bộ vẽ chỉ việc đọc và vẽ theo.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// Hướng mặt: 1 là phải, -1 là trái; đi qua 0 khi quay người.
    pub facing: f32,
    /// Hướng mặt của bộ xương 3D, radian: 0 là sang phải, ±π là sang trái,
    /// -π/2 là quay mặt về phía người xem.
    pub heading: f32,
    /// Pha bước chân, tính bằng radian trong [0, 2π).
    pub gait_phase: f32,
    /// Mức đi bộ, 0..1.
    pub gait: f32,
    /// Mức chạy nhanh, 0..1.
    pub run: f32,
    /// Mức ngồi, 0..1.
    pub sit: f32,
    /// Mức ngủ, 0..1.
    pub sleep: f32,
    /// Mức giật mình, 0..1.
    pub startle: f32,
    /// Mí mắt khép, 0 là mở hẳn, 1 là nhắm.
    pub blink: f32,
    pub tail_phase: f32,
    /// Độ lệch đuôi do quán tính (lò xo), khoảng -1..1.
    pub tail_swing: f32,
    /// Góc nghiêng thân theo gia tốc, độ.
    pub lean: f32,
    pub breath: f32,
    /// Mức ngáp, 0..1 (miệng há to).
    pub yawn: f32,
    /// Mức liếm chân, 0..1.
    pub groom: f32,
    /// Mức phục người chuẩn bị vồ, 0..1.
    pub crouch: f32,
    /// Độ cao cú nhảy, 0..1 (1 là đỉnh).
    pub hop: f32,
    /// Mức được vuốt ve, 0..1 (nhắm mắt, ngửa đầu dụi vào tay).
    pub pet: f32,
    /// Tiến trình cú vả chân, 0..1 (0 là không vả).
    pub swat: f32,
    /// Mức nằm lăn ngửa giơ chân, 0..1.
    pub roll: f32,
    /// Mức bị xách lên, 0..1 (chân và đuôi buông thõng).
    pub dangle: f32,
    /// Mức chóng mặt, 0..1.
    pub dizzy: f32,
    /// Vươn vai kiểu chổng mông, 0..1.
    pub stretch: f32,
    /// Mức ngồi ôm món ăn vặt, 0..1.
    pub eat: f32,
    /// Phần món ăn đã gặm, 0..1.
    pub bite: f32,
    /// Món đang ăn, quyết định hình vẽ và dáng gặm.
    pub food: Food,
    /// Mức đi kiểu nhảy cóc của thỏ, 0..1: hai chân sau cùng đạp, cả người bật lên.
    pub bound: f32,
    /// Tiến trình cú nhảy cẫng, 0..1; 0 là không nhảy.
    pub binky: f32,
    /// Mức vẫy đuôi tít vì vui (cún), 0..1.
    pub wag: f32,
    /// Mức há miệng thè lưỡi thở hổn hển sau khi chạy (cún), 0..1.
    pub pant: f32,
    /// Vồ kiểu cáo bắt chuột, 0..1: bật cao hơn, chúi đầu xuống khi rơi.
    pub dive: f32,
    /// Mức đứng thẳng trên hai chân sau, 0..1.
    pub rear: f32,
    /// Mức xoay vòng đuổi đuôi, 0..1: đầu ngoái về sau, đuôi cong ra trước.
    pub chase_tail: f32,
    /// Mức ngồi nhồi bột, 0..1: hai chân trước thay nhau ấn xuống.
    pub knead: f32,
    /// Mức ngồi xoa mặt bằng hai chân trước, 0..1.
    pub wash: f32,
    /// Mức đứng ngoáy hông gãi lưng, 0..1.
    pub scratch: f32,
    /// Mức đứng im nghe ngóng, 0..1: nghiêng đầu qua lại, dỏng tai.
    pub listen: f32,
    /// Mức cúi mõm đánh hơi dưới đất, 0..1.
    pub sniff: f32,
    /// Mức nhảy lắc hình số 8 của ong, 0..1.
    pub waggle: f32,
    /// Mức cuộn tròn thành quả bóng khi giật mình (nhím), 0..1.
    pub curl: f32,
    /// Mức nằm ngửa thư giãn xoa tay trên ngực (rái cá), 0..1.
    pub paw_rub: f32,
    /// Mức ngửa cổ tru (sói), 0..1.
    pub howl: f32,
    /// Mức ngẩng vòi phun nước (voi), 0..1.
    pub spray: f32,
    /// Mức vui, 0..1: mắt cong hình ^ ^, má hồng đậm hơn.
    pub happy: f32,
    /// Mức tò mò, 0..1: mắt mở to tròn, con ngươi to.
    pub curious: f32,
    /// Mức buồn ngủ, 0..1: mí mắt sụp nửa chừng.
    pub sleepy: f32,
    /// Giọt mồ hôi khi bị xách lên, 0..1.
    pub sweat: f32,
    /// Bong bóng trái tim khi được cho ăn, 0..1.
    pub fed: f32,
    /// Bong bóng nốt nhạc khi vui hoặc đang chơi, 0..1.
    pub note: f32,
    /// Bong bóng dấu hỏi khi con trỏ đứng yên cạnh nhân vật, 0..1.
    pub wonder: f32,
    /// Đồ chơi đang chơi, nếu có. `x` tính từ điểm đứng của nhân vật, pixel.
    pub toy: Option<Toy>,
    /// Hướng nhìn theo toạ độ màn hình, độ dài tối đa 1.
    pub look: Vec2,
    /// Tổng thời gian đã chạy, giây.
    pub time: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            facing: 1.0,
            heading: 0.0,
            gait_phase: 0.0,
            gait: 0.0,
            run: 0.0,
            sit: 0.0,
            sleep: 0.0,
            startle: 0.0,
            blink: 0.0,
            tail_phase: 0.0,
            tail_swing: 0.0,
            lean: 0.0,
            breath: 0.0,
            yawn: 0.0,
            groom: 0.0,
            crouch: 0.0,
            hop: 0.0,
            pet: 0.0,
            swat: 0.0,
            roll: 0.0,
            dangle: 0.0,
            dizzy: 0.0,
            stretch: 0.0,
            eat: 0.0,
            bite: 0.0,
            food: Food::Carrot,
            bound: 0.0,
            binky: 0.0,
            wag: 0.0,
            pant: 0.0,
            dive: 0.0,
            rear: 0.0,
            chase_tail: 0.0,
            knead: 0.0,
            wash: 0.0,
            scratch: 0.0,
            listen: 0.0,
            sniff: 0.0,
            waggle: 0.0,
            curl: 0.0,
            paw_rub: 0.0,
            howl: 0.0,
            spray: 0.0,
            happy: 0.0,
            curious: 0.0,
            sleepy: 0.0,
            sweat: 0.0,
            fed: 0.0,
            note: 0.0,
            wonder: 0.0,
            toy: None,
            look: Vec2::ZERO,
            time: 0.0,
        }
    }
}
