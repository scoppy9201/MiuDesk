//! Xem bộ xương 3D chuyển động: mỗi tình huống xuất một dải ảnh nhiều khung hình.
//! `cargo run -p miu-render --example rig -- preview`
//!
//! Đây chỉ là hình khối thô để soát chuyển động; hình mèo hoàn chỉnh do bộ vẽ đảm nhận.

use miu_core::rig::{BACK_LEFT, BACK_RIGHT, FRONT_LEFT};
use miu_core::{Camera, Input, Pet, PetConfig, Skeleton, Vec2, Vec3};
use tiny_skia::{Color, LineCap, Paint, PathBuilder, Pixmap, Stroke, Transform};

const CELL: (u32, u32) = (200, 170);
const SCALE: f32 = 1.6;

struct Scenario {
    name: &'static str,
    /// Vị trí con trỏ theo thời gian, tương đối với mèo lúc bắt đầu.
    cursor: fn(f32) -> Vec2,
    clicks: &'static [f32],
    /// Các thời điểm chụp, giây.
    shots: &'static [f32],
}

const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "walk",
        cursor: |t| Vec2::new(140.0 + 120.0 * t, 0.0),
        clicks: &[],
        shots: &[1.0, 1.08, 1.16, 1.24, 1.32, 1.4],
    },
    Scenario {
        name: "run",
        cursor: |t| Vec2::new(900.0 * t.min(1.5) + 200.0, 0.0),
        clicks: &[],
        shots: &[0.9, 0.95, 1.0, 1.05, 1.1, 1.15],
    },
    Scenario {
        name: "turn",
        cursor: |t| {
            if t < 1.0 {
                Vec2::new(600.0, 0.0)
            } else {
                Vec2::new(-600.0, 0.0)
            }
        },
        clicks: &[],
        shots: &[0.95, 1.05, 1.12, 1.2, 1.3, 1.5],
    },
    Scenario {
        name: "rest",
        cursor: |_| Vec2::new(60.0, -40.0),
        clicks: &[],
        shots: &[0.2, 0.6, 1.2, 3.0, 8.0, 30.0],
    },
    Scenario {
        name: "pounce",
        cursor: |t| {
            if t < 1.0 {
                Vec2::new(70.0, -20.0)
            } else {
                Vec2::new(
                    70.0 + (t * 25.0).sin() * 12.0,
                    -20.0 + (t * 31.0).cos() * 8.0,
                )
            }
        },
        clicks: &[],
        shots: &[2.0, 2.4, 2.5, 2.6, 2.7, 3.0],
    },
    Scenario {
        name: "startle",
        cursor: |_| Vec2::new(0.0, -45.0),
        clicks: &[0.5],
        shots: &[0.45, 0.52, 0.6, 0.75, 1.0, 1.6],
    },
];

fn paint(color: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(color);
    p.anti_alias = true;
    p
}

/// Một đoạn hình khối: hai đầu, độ dày và màu (tối hơn nếu ở phía xa).
struct Bone {
    a: Vec3,
    b: Vec3,
    width: f32,
    shade: f32,
}

fn bones(s: &Skeleton) -> Vec<Bone> {
    let mut out = Vec::new();
    let mut push = |a: Vec3, b: Vec3, width: f32, shade: f32| out.push(Bone { a, b, width, shade });
    for (i, leg) in s.legs.iter().enumerate() {
        let far = matches!(i, FRONT_LEFT | BACK_LEFT);
        let shade = if far { 0.78 } else { 1.0 };
        let w = if matches!(i, BACK_LEFT | BACK_RIGHT) {
            9.0
        } else {
            7.5
        };
        push(leg.root, leg.knee, w, shade);
        push(leg.knee, leg.paw, w * 0.8, shade);
        push(leg.paw, leg.paw, w * 1.05, shade);
    }
    push(s.hips, s.spine, 25.0, 0.95);
    push(s.spine, s.chest, 24.0, 0.95);
    push(s.chest, s.neck, 15.0, 0.97);
    for w in s.tail.windows(2).enumerate() {
        let k = w.0 as f32 / s.tail.len() as f32;
        push(w.1[0], w.1[1], 6.5 - 3.0 * k, 0.9);
    }
    push(s.head, s.head, 26.0, 1.0);
    push(s.head, s.snout, 10.0, 1.0);
    push(s.head + (s.ear_left - s.head) * 0.55, s.ear_left, 7.0, 0.9);
    push(
        s.head + (s.ear_right - s.head) * 0.55,
        s.ear_right,
        7.0,
        0.9,
    );
    out
}

fn draw(pm: &mut Pixmap, s: &Skeleton, squash: f32, ox: f32, oy: f32) {
    let cam = Camera::default();
    let to_screen = |p: Vec3| {
        let (x, y) = cam.project(p);
        (ox + x * SCALE, oy + y * SCALE)
    };
    // Bóng đổ mềm trên mặt đất.
    let spread = 1.0 - squash * 0.5;
    let shadow = PathBuilder::from_oval(
        tiny_skia::Rect::from_xywh(ox - 42.0 * spread, oy - 8.0, 84.0 * spread, 16.0).unwrap(),
    )
    .unwrap();
    pm.fill_path(
        &shadow,
        &paint(Color::from_rgba8(60, 40, 30, 50)),
        tiny_skia::FillRule::Winding,
        Transform::identity(),
        None,
    );

    let mut list = bones(s);
    list.sort_by(|x, y| {
        let dx = cam.depth((x.a + x.b) * 0.5);
        let dy = cam.depth((y.a + y.b) * 0.5);
        dy.total_cmp(&dx)
    });
    for bone in list {
        let (x0, y0) = to_screen(bone.a);
        let (x1, y1) = to_screen(bone.b);
        let mut pb = PathBuilder::new();
        pb.move_to(x0, y0);
        pb.line_to(x1 + 0.01, y1);
        let path = pb.finish().unwrap();
        let outline = Stroke {
            width: bone.width * SCALE + 3.0,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        let fill = Stroke {
            width: bone.width * SCALE,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        pm.stroke_path(
            &path,
            &paint(Color::from_rgba8(70, 50, 40, 255)),
            &outline,
            Transform::identity(),
            None,
        );
        let c = |v: f32| (v * bone.shade) as u8;
        pm.stroke_path(
            &path,
            &paint(Color::from_rgba8(c(246.0), c(176.0), c(110.0), 255)),
            &fill,
            Transform::identity(),
            None,
        );
    }
    // Mắt theo trục của đầu, để thấy đầu quay về đâu.
    let (forward, left, up) = s.head_basis();
    for side in [1.0, -1.0] {
        let eye = s.head + forward * 9.5 + left * (4.5 * side) + up * 2.5;
        if forward.dot(cam.toward_viewer()) > -0.2 || (left * side).dot(cam.toward_viewer()) > -0.1
        {
            let (x, y) = to_screen(eye);
            let dot = PathBuilder::from_circle(x, y, 2.2 * SCALE).unwrap();
            pm.fill_path(
                &dot,
                &paint(Color::from_rgba8(40, 30, 25, 255)),
                tiny_skia::FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "preview".into());
    std::fs::create_dir_all(&dir).expect("tạo thư mục xuất ảnh");
    let dt = 1.0 / 120.0;
    for sc in SCENARIOS {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let cols = sc.shots.len() as u32;
        let mut sheet = Pixmap::new(CELL.0 * cols, CELL.1).expect("kích thước ảnh");
        sheet.fill(Color::from_rgba8(251, 245, 236, 255));
        let mut t = 0.0_f32;
        let mut next = 0;
        let mut clicks = sc.clicks.iter().peekable();
        while next < sc.shots.len() {
            let clicked = clicks.next_if(|&&c| t >= c).is_some();
            let cursor = (sc.cursor)(t);
            pet.update(dt, Input { cursor, clicked });
            t += dt;
            if t >= sc.shots[next] {
                let ox = CELL.0 as f32 * (next as f32 + 0.5);
                draw(
                    &mut sheet,
                    pet.rig().skeleton(),
                    pet.rig().squash(),
                    ox,
                    CELL.1 as f32 - 22.0,
                );
                next += 1;
            }
        }
        let path = format!("{dir}/rig-{}.png", sc.name);
        sheet.save_png(&path).expect("ghi ảnh");
        println!("{path}  ({:?})", pet.state());
    }
}
