//! Bộ vẽ trường khoảng cách (SDF) cho bộ xương 3D.
//!
//! Các khớp được chiếu lên màn hình rồi bọc bằng khối nón bo tròn. Mỗi điểm ảnh tính
//! khoảng cách tới hình, nên mép được khử răng cưa chính xác, các khối hoà mềm vào
//! nhau và có viền đều ở mọi tỉ lệ. Mặt và phụ kiện vẽ bằng hình vector đặt theo trục đầu.

mod face;
mod food;
mod fx;
mod geom;
mod raster;
mod shapes;
mod species;
pub(crate) mod toy;
mod wear;

use crate::Appearance;
use geom::V2;
use miu_core::{Camera, Pose, Skeleton, Vec3};
use raster::{Canvas, Surface};
use shapes::{Frame, LayerKind};
use tiny_skia::Pixmap;

/// Vẽ mèo lên `pm` (không xoá nền). `origin` là điểm gốc của bộ xương trên ảnh, pixel.
pub fn draw(
    pm: &mut Pixmap,
    skel: &Skeleton,
    pose: &Pose,
    look: &Appearance,
    origin: (f32, f32),
    scale: f32,
) {
    let ground = Frame {
        cam: Camera::default(),
        origin: V2::new(origin.0, origin.1),
        scale: scale * shapes::PLUMP,
        joint: scale,
    };
    // Loài biết bay lơ lửng trên bóng của mình, nhấp nhô nhẹ theo nhịp vỗ cánh.
    let hover = hover_height(look, pose);
    let tucked;
    let skel = if hover > 0.0 {
        tucked = tuck_legs(skel, (hover / 15.0).min(1.0));
        &tucked
    } else {
        skel
    };
    let frame = Frame {
        origin: V2::new(origin.0, origin.1 - hover * scale),
        ..ground
    };
    let shapes = shapes::build(skel, look, &frame);
    let (fwd, _, _) = skel.head_basis();
    let surf = Surface {
        look,
        spine: shapes.spine,
        scale,
        facing: fwd.dot(frame.cam.toward_viewer()),
        belly_up: pose.roll,
    };
    let (w, h) = (pm.width() as usize, pm.height() as usize);
    {
        let mut canvas = Canvas {
            data: pm.data_mut(),
            width: w,
            height: h,
        };
        ground_shadow(&mut canvas, skel, &ground, shapes.body_radius, hover);
        if let Some(t) = &pose.toy {
            toy::shadow(&mut canvas, t, ground.origin, scale);
        }
        raster::sticker(&mut canvas, &shapes.layers, &surf);
    }
    for layer in &shapes.layers {
        if layer.kind == LayerKind::Head {
            face::draw_neckwear(pm, skel, look, &frame);
        }
        if layer.kind == LayerKind::Body {
            species::draw_back(pm, skel, look, &frame, pose.time);
        }
        {
            let mut canvas = Canvas {
                data: pm.data_mut(),
                width: w,
                height: h,
            };
            raster::draw_layer(&mut canvas, layer, &surf);
        }
        if layer.kind == LayerKind::Body {
            species::draw_quill_coat(pm, skel, look, &frame);
        }
        if layer.kind == LayerKind::Head {
            face::draw(pm, skel, pose, look, &frame);
        }
    }
    species::draw_curled_ball(pm, skel, look, &frame, pose.curl);
    // Đồ chơi luôn nằm trước nhân vật: nó bị vả về phía người xem.
    if let Some(t) = &pose.toy {
        toy::draw(pm, t, ground.origin, scale);
    }
    fx::draw(pm, skel, pose, &frame);
}

/// Độ cao bay lơ lửng (đơn vị thiết kế): ong bay cách mặt đất, nhấp nhô theo thời gian;
/// ngủ thì đáp xuống.
fn hover_height(look: &Appearance, pose: &Pose) -> f32 {
    if look.species != crate::Species::Bee {
        return 0.0;
    }
    let awake = 1.0 - pose.sleep.clamp(0.0, 1.0);
    (15.0 + (pose.time * 2.6).sin() * 2.5) * awake
}

/// Chân co gọn dưới bụng khi bay: bàn chân kéo về gần gốc chân và lùi ra sau một chút,
/// như ong thu chân lúc lượn. `amount` 0 là chân đứng bình thường, 1 là co hẳn.
fn tuck_legs(s: &Skeleton, amount: f32) -> Skeleton {
    let mut t = *s;
    for leg in &mut t.legs {
        let reach = leg.paw - leg.root;
        let paw = leg.root + reach * (1.0 - 0.55 * amount) + Vec3::new(-3.0 * amount, 0.0, 0.0);
        leg.knee = leg.root.lerp(paw, 0.5) + Vec3::new(2.0 * amount, 0.0, 0.0);
        leg.paw = paw;
    }
    t
}

/// Bóng mềm dưới thân, nhạt và nhỏ lại khi mèo nhảy lên cao.
fn ground_shadow(canvas: &mut Canvas, s: &Skeleton, f: &Frame, body_r: f32, hover: f32) {
    let ground = |p: Vec3| f.to_screen(Vec3::new(p.x, p.y, 0.0));
    let (a, b) = (ground(s.hips), ground(s.chest));
    let center = a.lerp(b, 0.5);
    let lift = (s.hips.z.min(s.chest.z) - 30.0).max(0.0) + hover * 1.6;
    let fade = (1.0 - lift / 60.0).clamp(0.3, 1.0);
    let half = (b - a).length() * 0.5;
    let rx = (half + body_r * 1.5) * fade;
    let ry = (body_r * 0.55 + half * 0.35) * fade;
    raster::shadow(canvas, center, rx, ry.max(3.0 * f.scale), 0.22 * fade);
    // Bóng nhỏ đậm hơn dưới từng bàn chân đang chạm đất.
    for leg in &s.legs {
        if hover <= 0.0 && leg.paw.z < 3.0 {
            let c = ground(leg.paw);
            let a = 0.16 * (1.0 - leg.paw.z / 3.0);
            raster::shadow(canvas, c, 4.2 * f.scale, 1.6 * f.scale, a);
        }
    }
}
