//! Xem bộ xương 3D chuyển động: mỗi tình huống xuất một dải ảnh nhiều khung hình.
//! `cargo run -p miu-render --example rig -- preview`
//!
//! Ngoài các dải chuyển động còn xuất `rig-coats.png` (nhiều bộ lông) và in thời gian vẽ
//! mỗi khung hình ở tỉ lệ 1.

use miu_core::{Input, Pet, PetConfig, Pose, Vec2};
use miu_render::{Appearance, CatRenderer, Palette};
use std::time::Instant;
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

const SCALE: f32 = 1.2;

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

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "preview".into());
    std::fs::create_dir_all(&dir).expect("tạo thư mục xuất ảnh");
    let dt = 1.0 / 120.0;
    let mut r = CatRenderer::new(SCALE, Palette::default());
    let (cw, ch) = r.size();
    let mut timer = CatRenderer::new(1.0, Palette::default());
    let mut times = Vec::new();
    for sc in SCENARIOS {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let cols = sc.shots.len() as u32;
        let mut sheet = Pixmap::new(cw * cols, ch).expect("kích thước ảnh");
        sheet.fill(Color::from_rgba8(251, 245, 236, 255));
        let mut t = 0.0_f32;
        let mut next = 0;
        let mut clicks = sc.clicks.iter().peekable();
        while next < sc.shots.len() {
            let clicked = clicks.next_if(|&&c| t >= c).is_some();
            let cursor = (sc.cursor)(t);
            pet.update(dt, Input { cursor, clicked });
            t += dt;
            let start = Instant::now();
            timer.render_rig(pet.rig().skeleton(), pet.pose(), 0.0, 0.0);
            times.push(start.elapsed().as_secs_f64() * 1000.0);
            if t >= sc.shots[next] {
                let pm = r.render_rig(pet.rig().skeleton(), pet.pose(), 0.0, 0.0);
                sheet.draw_pixmap(
                    (cw * next as u32) as i32,
                    0,
                    pm.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
                next += 1;
            }
        }
        let path = format!("{dir}/rig-{}.png", sc.name);
        sheet.save_png(&path).expect("ghi ảnh");
        println!("{path}  ({:?})", pet.state());
    }
    coats(&dir, &mut r);
    times.sort_by(f64::total_cmp);
    let avg = times.iter().sum::<f64>() / times.len() as f64;
    let p95 = times[times.len() * 95 / 100];
    println!(
        "thời gian vẽ ở tỉ lệ 1: trung bình {avg:.2} ms, p95 {p95:.2} ms, chậm nhất {:.2} ms ({} khung)",
        times[times.len() - 1],
        times.len()
    );
}

/// Một hàng mèo theo tên, đứng nghiêng và quay mặt ra.
fn coats(dir: &str, r: &mut CatRenderer) {
    let names = ["Miu", "Mun", "Bơ", "Sữa", "Gạo", "Tiêu", "Mochi", "Cam"];
    let (cw, ch) = r.size();
    let mut sheet = Pixmap::new(cw * names.len() as u32, ch * 2).expect("kích thước ảnh");
    sheet.fill(Color::from_rgba8(251, 245, 236, 255));
    for (i, name) in names.iter().enumerate() {
        r.set_appearance(Appearance::from_name(name));
        for (row, heading) in [0.0_f32, -0.82].iter().enumerate() {
            let pose = Pose {
                heading: *heading,
                ..Pose::default()
            };
            let skel = miu_core::rig::target_skeleton(&pose);
            let pm = r.render_rig(&skel, &pose, 0.0, 0.0);
            sheet.draw_pixmap(
                (cw * i as u32) as i32,
                (ch * row as u32) as i32,
                pm.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
        println!("{name}: {}", r.appearance().describe());
    }
    let path = format!("{dir}/rig-coats.png");
    sheet.save_png(&path).expect("ghi ảnh");
    println!("{path}");
}
