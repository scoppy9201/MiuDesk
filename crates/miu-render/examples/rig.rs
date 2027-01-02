//! Xem bộ xương 3D chuyển động: mỗi tình huống xuất một dải ảnh nhiều khung hình.
//! `cargo run -p miu-render --example rig -- preview`
//!
//! Ngoài các dải chuyển động còn xuất `rig-coats.png` (nhiều bộ lông) và in thời gian vẽ
//! mỗi khung hình ở tỉ lệ 1.

use miu_core::{Button, Input, Pet, PetConfig, Pose, ToyKind, Trick, Vec2};
use miu_render::{Appearance, CatRenderer, Palette};
use std::time::Instant;
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

const SCALE: f32 = 1.2;

struct Scenario {
    name: &'static str,
    /// Dữ liệu vào theo thời gian; toạ độ tương đối với chỗ mèo đứng lúc bắt đầu.
    input: fn(f32) -> Input,
    /// Các thời điểm chụp, giây.
    shots: &'static [f32],
}

/// Đứng yên cạnh mèo, tại thời điểm `at` bấm nút `button`.
fn tap_at(t: f32, at: f32, button: Button) -> Input {
    let body = Vec2::new(0.0, -45.0);
    if (t - at).abs() < 0.004 {
        Input::tap(body, button)
    } else {
        Input::at(body)
    }
}

const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "walk",
        input: |t| Input::at(Vec2::new(140.0 + 120.0 * t, 0.0)),
        shots: &[1.0, 1.08, 1.16, 1.24, 1.32, 1.4],
    },
    Scenario {
        name: "run",
        input: |t| Input::at(Vec2::new(900.0 * t.min(1.5) + 200.0, 0.0)),
        shots: &[0.9, 0.95, 1.0, 1.05, 1.1, 1.15],
    },
    Scenario {
        name: "turn",
        input: |t| Input::at(Vec2::new(if t < 1.0 { 600.0 } else { -600.0 }, 0.0)),
        shots: &[0.95, 1.05, 1.12, 1.2, 1.3, 1.5],
    },
    Scenario {
        // Chạy, phanh, quay đầu: tai và đuôi trễ nhịp, nảy quá rồi lặng.
        name: "springs",
        input: |t| {
            let x = if t < 1.0 {
                900.0
            } else if t < 1.8 {
                300.0
            } else {
                -600.0
            };
            Input::at(Vec2::new(x, 0.0))
        },
        shots: &[0.9, 1.15, 1.25, 1.35, 1.45, 1.55, 1.7, 2.0],
    },
    Scenario {
        name: "rest",
        input: |_| Input::at(Vec2::new(60.0, -40.0)),
        shots: &[0.2, 0.6, 1.2, 3.0, 8.0, 30.0],
    },
    Scenario {
        // Ngủ say rồi con trỏ rê qua: thức dậy vươn vai.
        name: "stretch",
        input: |t| {
            let x = if t < 30.0 {
                60.0
            } else {
                60.0 + (t - 30.0) * 900.0
            };
            Input::at(Vec2::new(x.min(400.0), -40.0))
        },
        shots: &[30.1, 30.4, 30.7, 31.0, 31.3, 31.6],
    },
    Scenario {
        name: "pounce",
        input: |t| {
            Input::at(if t < 1.0 {
                Vec2::new(70.0, -20.0)
            } else {
                Vec2::new(
                    70.0 + (t * 25.0).sin() * 12.0,
                    -20.0 + (t * 31.0).cos() * 8.0,
                )
            })
        },
        shots: &[2.0, 2.4, 2.5, 2.6, 2.7, 3.0],
    },
    Scenario {
        name: "startle",
        input: |t| tap_at(t, 0.5, Button::Middle),
        shots: &[0.45, 0.52, 0.6, 0.75, 1.0, 1.6],
    },
    Scenario {
        name: "pet",
        input: |t| tap_at(t, 0.5, Button::Left),
        shots: &[0.45, 0.6, 0.8, 1.2, 1.8, 2.8],
    },
    Scenario {
        name: "swat",
        input: |t| tap_at(t, 0.5, Button::Right),
        shots: &[0.45, 0.6, 0.72, 0.82, 0.92, 1.2],
    },
    Scenario {
        name: "roll",
        input: |t| Input {
            scroll: if (0.5..1.0).contains(&t) { 1.0 } else { 0.0 },
            ..Input::at(Vec2::new(0.0, -45.0))
        },
        shots: &[0.45, 0.6, 0.8, 1.3, 2.0, 3.5],
    },
    Scenario {
        name: "carry",
        // Nắm ở 0,5 s, xách sang phải và lên cao, thả ở 2 s.
        input: |t| {
            let body = Vec2::new(0.0, -45.0);
            let k = ((t - 0.5) / 1.2).clamp(0.0, 1.0);
            let c = body + Vec2::new(160.0 * k, -40.0 * (k * 3.0).sin());
            Input {
                press: ((t - 0.5).abs() < 0.004).then_some(Button::Left),
                held: (0.49..2.0).contains(&t),
                ..Input::at(c)
            }
        },
        shots: &[1.2, 1.95, 2.05, 2.15, 2.25, 2.6],
    },
    Scenario {
        name: "dizzy",
        // Xách lên rồi lắc mạnh qua lại, thả ra thì chóng mặt.
        input: |t| {
            let body = Vec2::new(0.0, -45.0);
            let shake = if (0.7..1.8).contains(&t) {
                (t * 40.0).sin() * 90.0
            } else {
                0.0
            };
            Input {
                press: ((t - 0.5).abs() < 0.004).then_some(Button::Left),
                held: (0.49..1.8).contains(&t),
                ..Input::at(body + Vec2::new(shake, 0.0))
            }
        },
        shots: &[1.0, 1.3, 2.0, 2.4, 3.0, 4.5],
    },
];

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "preview".into());
    std::fs::create_dir_all(&dir).expect("tạo thư mục xuất ảnh");
    let dt = 1.0 / 120.0;
    closeup(&dir);
    let mut r = CatRenderer::new(SCALE, Palette::default());
    let (cw, ch) = r.size();
    let mut timer = CatRenderer::new(1.0, Palette::default());
    let mut times = Vec::new();
    let mut updates = Vec::new();
    for sc in SCENARIOS {
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        let cols = sc.shots.len() as u32;
        let mut sheet = Pixmap::new(cw * cols, ch).expect("kích thước ảnh");
        sheet.fill(Color::from_rgba8(251, 245, 236, 255));
        let mut t = 0.0_f32;
        let mut next = 0;
        while next < sc.shots.len() {
            let start = Instant::now();
            pet.update(dt, (sc.input)(t));
            updates.push(start.elapsed().as_secs_f64() * 1e6);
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
    characters(&dir, &mut r);
    toys(&dir, &mut r);
    toy_icons(&dir);
    carrot(&dir, &mut r);
    foods(&dir, &mut r);
    hop(&dir, &mut r);
    pant(&dir, &mut r);
    dive(&dir, &mut r);
    moods(&dir);
    let rear = [0.0, 0.3, 0.8, 1.4, 2.0, 2.6, 3.0, 3.4];
    trick_sheet(&dir, &mut r, "rig-rear.png", "Gấu Mật", Trick::Rear, &rear);
    species_tricks(&dir, &mut r);
    times.sort_by(f64::total_cmp);
    let avg = times.iter().sum::<f64>() / times.len() as f64;
    let p95 = times[times.len() * 95 / 100];
    println!(
        "thời gian vẽ ở tỉ lệ 1: trung bình {avg:.2} ms, p95 {p95:.2} ms, chậm nhất {:.2} ms ({} khung)",
        times[times.len() - 1],
        times.len()
    );
    let update = updates.iter().sum::<f64>() / updates.len() as f64;
    println!("cập nhật hành vi và bộ xương: trung bình {update:.1} µs mỗi khung");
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

/// Vài nhân vật vẽ cỡ lớn để soi chất lượng tô khối và viền.
fn closeup(dir: &str) {
    let mut r = CatRenderer::new(5.0, Palette::default());
    let picks = [0usize, 3, 8, 10, 11, 90];
    let all = Appearance::characters();
    let (cw, ch) = r.size();
    let mut sheet = Pixmap::new(cw * 3, ch * 2).expect("kích thước ảnh");
    sheet.fill(Color::from_rgba8(200, 236, 228, 255));
    for (slot, &i) in picks.iter().enumerate() {
        let Some((_, look)) = all.get(i).cloned() else {
            continue;
        };
        r.set_appearance(look);
        let pose = Pose {
            heading: miu_render::PORTRAIT_HEADING,
            ..Pose::default()
        };
        let skel = miu_core::rig::target_skeleton(&pose);
        let pm = r.render_rig(&skel, &pose, 0.0, 0.0);
        sheet.draw_pixmap(
            (cw * (slot % 3) as u32) as i32,
            (ch * (slot / 3) as u32) as i32,
            pm.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    sheet
        .save_png(format!("{dir}/rig-closeup.png"))
        .expect("ghi ảnh");
}

/// Bộ nhân vật dựng sẵn, mỗi con quay mặt ba phần tư, xếp 7 cột.
fn characters(dir: &str, r: &mut CatRenderer) {
    let all = Appearance::characters();
    let cols = 7;
    let rows = all.len().div_ceil(cols) as u32;
    let (cw, ch) = r.size();
    let mut sheet = Pixmap::new(cw * cols as u32, ch * rows).expect("kích thước ảnh");
    sheet.fill(Color::from_rgba8(251, 245, 236, 255));
    for (i, (name, look)) in all.into_iter().enumerate() {
        r.set_appearance(look);
        let pose = Pose {
            heading: miu_render::PORTRAIT_HEADING,
            ..Pose::default()
        };
        let skel = miu_core::rig::target_skeleton(&pose);
        let pm = r.render_rig(&skel, &pose, 0.0, 0.0);
        sheet.draw_pixmap(
            (cw * (i % cols) as u32) as i32,
            (ch * (i / cols) as u32) as i32,
            pm.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        println!("{name}: {}", r.appearance().describe());
    }
    let path = format!("{dir}/rig-characters.png");
    sheet.save_png(&path).expect("ghi ảnh");
    println!("{path}");
}

/// Mỗi loại đồ chơi một hàng: để mèo rảnh tới lúc chơi, chụp 6 khung cách nhau 0,3 giây.
fn toys(dir: &str, r: &mut CatRenderer) {
    r.set_appearance(Appearance::default());
    let kinds = ToyKind::ALL;
    let (cw, ch) = r.size();
    let mut sheet = Pixmap::new(cw * 6, ch * kinds.len() as u32).expect("kích thước ảnh");
    sheet.fill(Color::from_rgba8(251, 245, 236, 255));
    let dt = 1.0 / 120.0;
    for (row, kind) in kinds.into_iter().enumerate() {
        let cfg = PetConfig {
            toy: Some(kind),
            sleep_after: 1_000.0,
            ..PetConfig::default()
        };
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        let (mut shots, mut since) = (0, f32::MAX);
        for _ in 0..(120.0 / dt) as usize {
            pet.update(dt, Input::at(Vec2::new(30.0, -40.0)));
            if pet.state() != miu_core::State::Play {
                continue;
            }
            since += dt;
            if since >= 0.3 {
                since = 0.0;
                let pm = r.render_rig(pet.rig().skeleton(), pet.pose(), 0.0, 0.0);
                sheet.draw_pixmap(
                    (cw * shots) as i32,
                    (ch * row as u32) as i32,
                    pm.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
                shots += 1;
                if shots == 6 {
                    break;
                }
            }
        }
        println!("{kind:?}: {shots} khung");
    }
    let path = format!("{dir}/rig-toys.png");
    sheet.save_png(&path).expect("ghi ảnh");
    println!("{path}");
}

/// Biểu tượng đồ chơi cho cửa sổ cài đặt.
fn toy_icons(dir: &str) {
    let size = 96;
    let kinds = ToyKind::ALL;
    let mut sheet = Pixmap::new(size * kinds.len() as u32, size).expect("kích thước ảnh");
    sheet.fill(Color::WHITE);
    for (i, kind) in kinds.into_iter().enumerate() {
        let icon = miu_render::toy_icon(kind, size).expect("ảnh");
        sheet.draw_pixmap(
            (size * i as u32) as i32,
            0,
            icon.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    let path = format!("{dir}/rig-toy-icons.png");
    sheet.save_png(&path).expect("ghi ảnh");
    println!("{path}");
}

/// Thỏ nhảy cóc: hàng trên đi chậm, hàng giữa chạy, hàng dưới nhảy cẫng.
fn hop(dir: &str, r: &mut CatRenderer) {
    let shots: Vec<f32> = (0..8).map(|i| 1.2 + i as f32 * 0.05).collect();
    let (cw, ch) = r.size();
    let speeds = [120.0, 700.0, 0.0];
    let mut sheet =
        Pixmap::new(cw * shots.len() as u32, ch * speeds.len() as u32).expect("kích thước ảnh");
    sheet.fill(Color::from_rgba8(251, 245, 236, 255));
    let look = Appearance::from_name("Bánh Bao");
    let mut cfg = PetConfig::default();
    look.species.tune(&mut cfg);
    r.set_appearance(look);
    for (row, speed) in speeds.into_iter().enumerate() {
        let mut pet = Pet::new(cfg.clone(), Vec2::ZERO);
        if speed == 0.0 {
            // Đứng yên rồi nhảy cẫng: các khung rải đều qua cú nhảy.
            for _ in 0..144 {
                pet.update(1.0 / 120.0, Input::at(Vec2::new(60.0, 0.0)));
            }
            pet.perform(Trick::Binky);
            for (col, _) in shots.iter().enumerate() {
                let pm = r.render_rig(pet.rig().skeleton(), pet.pose(), 0.0, 0.0);
                sheet.draw_pixmap(
                    (cw * col as u32) as i32,
                    (ch * row as u32) as i32,
                    pm.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
                for _ in 0..12 {
                    pet.update(1.0 / 120.0, Input::at(Vec2::new(60.0, 0.0)));
                }
            }
            continue;
        }
        let mut t = 0.0;
        for (col, &at) in shots.iter().enumerate() {
            while t < at {
                pet.update(1.0 / 120.0, Input::at(Vec2::new(140.0 + speed * t, 0.0)));
                t += 1.0 / 120.0;
            }
            let pm = r.render_rig(pet.rig().skeleton(), pet.pose(), 0.0, 0.0);
            sheet.draw_pixmap(
                (cw * col as u32) as i32,
                (ch * row as u32) as i32,
                pm.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
    }
    let path = format!("{dir}/rig-hop.png");
    sheet.save_png(&path).expect("ghi ảnh");
    println!("{path}");
}

/// Cún chạy rồi dừng cạnh con trỏ: vẫy đuôi, thở hổn hển thè lưỡi.
fn pant(dir: &str, r: &mut CatRenderer) {
    let shots = [1.0, 2.2, 2.35, 2.5, 2.65, 2.8, 6.5, 7.0];
    let (cw, ch) = r.size();
    let mut sheet = Pixmap::new(cw * shots.len() as u32, ch).expect("kích thước ảnh");
    sheet.fill(Color::from_rgba8(251, 245, 236, 255));
    let look = Appearance::from_name("Bánh Mì");
    let mut cfg = PetConfig::default();
    look.species.tune(&mut cfg);
    r.set_appearance(look);
    let mut pet = Pet::new(cfg, Vec2::ZERO);
    // Con trỏ vọt xa rồi dừng: cún chạy theo, tới nơi thì đứng thở.
    let cursor = |t: f32| Vec2::new(if t < 0.6 { 0.0 } else { 700.0 }, -30.0);
    let mut t = 0.0;
    for (col, &at) in shots.iter().enumerate() {
        while t < at {
            pet.update(1.0 / 120.0, Input::at(cursor(t)));
            t += 1.0 / 120.0;
        }
        let pm = r.render_rig(pet.rig().skeleton(), pet.pose(), 0.0, 0.0);
        sheet.draw_pixmap(
            (cw * col as u32) as i32,
            0,
            pm.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    let path = format!("{dir}/rig-pant.png");
    sheet.save_png(&path).expect("ghi ảnh");
    println!("{path}");
}

/// Cáo vồ kiểu bắt chuột: cùng kịch bản "pounce" của mèo, chụp dày quanh cú nhảy.
fn dive(dir: &str, r: &mut CatRenderer) {
    let scenario = SCENARIOS
        .iter()
        .find(|s| s.name == "pounce")
        .expect("có kịch bản vồ");
    let look = Appearance::from_name("Cam Cam");
    let mut cfg = PetConfig::default();
    look.species.tune(&mut cfg);
    r.set_appearance(look);
    let (cw, ch) = r.size();
    let mut pet = Pet::new(cfg, Vec2::ZERO);
    let mut frames = Vec::new();
    let mut t = 0.0;
    // Chụp 8 khung đều nhau từ lúc bắt đầu bật lên.
    while t < 6.0 && frames.len() < 8 {
        pet.update(1.0 / 120.0, (scenario.input)(t));
        t += 1.0 / 120.0;
        let going = pet.state() == miu_core::State::Pounce || !frames.is_empty();
        if going && ((t * 120.0).round() as i32) % 6 == 0 {
            frames.push(
                r.render_rig(pet.rig().skeleton(), pet.pose(), 0.0, 0.0)
                    .clone(),
            );
        }
    }
    let mut sheet = Pixmap::new(cw * 8, ch).expect("kích thước ảnh");
    sheet.fill(Color::from_rgba8(251, 245, 236, 255));
    for (col, pm) in frames.iter().enumerate() {
        sheet.draw_pixmap(
            (cw * col as u32) as i32,
            0,
            pm.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    let path = format!("{dir}/rig-dive.png");
    sheet.save_png(&path).expect("ghi ảnh");
    println!("{path}");
}

/// Bảo một nhân vật làm động tác `trick` rồi chụp các khung tại `shots` giây.
/// Dải ảnh cho từng động tác riêng của loài.
fn species_tricks(dir: &str, r: &mut CatRenderer) {
    let chase = [0.1, 0.35, 0.6, 0.85, 1.1, 1.6, 2.4, 2.9];
    trick_sheet(
        dir,
        r,
        "rig-chase-tail.png",
        "Miu",
        Trick::ChaseTail,
        &chase,
    );
    let knead = [0.2, 0.6, 0.75, 0.9, 1.05, 1.2, 2.0, 3.4];
    trick_sheet(dir, r, "rig-knead.png", "Hổ Con", Trick::Knead, &knead);
    let wash = [0.2, 0.5, 0.65, 0.8, 0.95, 1.4, 2.2, 3.0];
    trick_sheet(
        dir,
        r,
        "rig-face-wash.png",
        "Bánh Bao",
        Trick::FaceWash,
        &wash,
    );
    trick_sheet(
        dir,
        r,
        "rig-face-wash-hamster.png",
        "Su Su",
        Trick::FaceWash,
        &wash,
    );
    let scratch = [0.2, 0.6, 0.9, 1.0, 1.1, 1.2, 2.2, 3.4];
    trick_sheet(
        dir,
        r,
        "rig-back-scratch.png",
        "Trúc",
        Trick::BackScratch,
        &scratch,
    );
    let listen = [0.2, 0.5, 0.8, 1.1, 1.4, 1.8, 2.4, 3.0];
    trick_sheet(dir, r, "rig-listen.png", "Cam Cam", Trick::Listen, &listen);
    let sniff = [0.2, 0.5, 0.8, 1.1, 1.4, 1.8, 2.4, 3.0];
    trick_sheet(dir, r, "rig-sniff.png", "Ủn Ỉn", Trick::Sniff, &sniff);
    let waggle = [0.2, 0.5, 0.8, 1.1, 1.4, 1.7, 2.0, 2.6];
    trick_sheet(dir, r, "rig-waggle.png", "Mật Ngọt", Trick::Waggle, &waggle);
    let curl = [0.0, 0.1, 0.3, 0.8, 1.4, 1.9, 2.4, 3.2];
    trick_sheet(dir, r, "rig-curl.png", "Gai Gai", Trick::Startle, &curl);
    trick_sheet(
        dir,
        r,
        "rig-curl-pale.png",
        "Sữa Chua",
        Trick::Startle,
        &curl,
    );
    let rub = [0.2, 0.6, 1.0, 1.5, 2.0, 2.8, 3.6, 4.4];
    trick_sheet(dir, r, "rig-paw-rub.png", "Rái Rái", Trick::PawRub, &rub);
    let howl = [0.2, 0.5, 0.9, 1.4, 1.9, 2.5, 3.0, 3.6];
    trick_sheet(dir, r, "rig-howl.png", "Trăng Rằm", Trick::Howl, &howl);
    let spray = [0.2, 0.5, 0.8, 1.1, 1.5, 1.9, 2.4, 2.9];
    trick_sheet(dir, r, "rig-spray.png", "Vòi Vòi", Trick::Spray, &spray);
    trick_sheet(
        dir,
        r,
        "rig-spray-pink.png",
        "Hồng Hồng",
        Trick::Spray,
        &spray,
    );
    trick_sheet(dir, r, "rig-howl-white.png", "Bắc Cực", Trick::Howl, &howl);
    trick_sheet(
        dir,
        r,
        "rig-paw-rub-dark.png",
        "Sò Điệp",
        Trick::PawRub,
        &rub,
    );
}

fn trick_sheet(
    dir: &str,
    r: &mut CatRenderer,
    file: &str,
    name: &str,
    trick: Trick,
    shots: &[f32],
) {
    let look = Appearance::from_name(name);
    let mut cfg = PetConfig::default();
    look.species.tune(&mut cfg);
    r.set_appearance(look);
    let (cw, ch) = r.size();
    let mut sheet = Pixmap::new(cw * shots.len() as u32, ch).expect("kích thước ảnh");
    sheet.fill(Color::from_rgba8(251, 245, 236, 255));
    // Con trỏ đứng ngoài tầm nhường chỗ, để động tác chạy trọn.
    let cursor = Vec2::new(110.0, -20.0);
    let mut pet = Pet::new(cfg, Vec2::ZERO);
    for _ in 0..144 {
        pet.update(1.0 / 120.0, Input::at(cursor));
    }
    pet.perform(trick);
    let mut t = 0.0;
    for (col, &at) in shots.iter().enumerate() {
        while t < at {
            pet.update(1.0 / 120.0, Input::at(cursor));
            t += 1.0 / 120.0;
        }
        let pm = r.render_rig(pet.rig().skeleton(), pet.pose(), 0.0, 0.0);
        sheet.draw_pixmap(
            (cw * col as u32) as i32,
            0,
            pm.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    let path = format!("{dir}/{file}");
    sheet.save_png(&path).expect("ghi ảnh");
    println!("{path}");
}

/// Thỏ, cáo, mèo gặm cà rốt (món mặc định): hàng giữa quay mặt sang trái.
fn carrot(dir: &str, r: &mut CatRenderer) {
    let looks = ["Bánh Bao", "Hạt Dẻ", "Miu"].map(|n| (Appearance::from_name(n), false));
    eat_sheet(dir, r, &looks, "rig-carrot.png");
}

/// Mỗi loài gặm món của mình: mỗi hàng một loài, hàng lẻ quay mặt sang trái.
fn foods(dir: &str, r: &mut CatRenderer) {
    let mut looks: Vec<(Appearance, bool)> = Vec::new();
    for (_, look) in Appearance::characters() {
        if !looks.iter().any(|(l, _)| l.species == look.species) {
            looks.push((look, true));
        }
    }
    eat_sheet(dir, r, &looks, "rig-foods.png");
}

/// Bảng ảnh ăn vặt theo thời gian cho từng dáng `looks`; `true` là chọn món theo loài.
fn eat_sheet(dir: &str, r: &mut CatRenderer, looks: &[(Appearance, bool)], file: &str) {
    let shots = [0.4, 1.2, 2.0, 3.0, 4.0, 4.8];
    let (cw, ch) = r.size();
    let mut sheet =
        Pixmap::new(cw * shots.len() as u32, ch * looks.len() as u32).expect("kích thước ảnh");
    sheet.fill(Color::from_rgba8(251, 245, 236, 255));
    for (row, (look, tune)) in looks.iter().enumerate() {
        let mut cfg = PetConfig::default();
        if *tune {
            look.species.tune(&mut cfg);
        }
        cfg.snack_chance = 0.0;
        cfg.toy = None;
        r.set_appearance(look.clone());
        let mut pet = Pet::new(cfg, Vec2::ZERO);
        let cursor = Vec2::new(if row % 2 == 1 { -60.0 } else { 60.0 }, -20.0);
        for _ in 0..240 {
            pet.update(1.0 / 120.0, Input::at(cursor));
        }
        pet.perform(Trick::Eat);
        let mut t = 0.0;
        for (col, &at) in shots.iter().enumerate() {
            while t < at {
                pet.update(1.0 / 120.0, Input::at(cursor));
                t += 1.0 / 120.0;
            }
            let pm = r.render_rig(pet.rig().skeleton(), pet.pose(), 0.0, 0.0);
            sheet.draw_pixmap(
                (cw * col as u32) as i32,
                (ch * row as u32) as i32,
                pm.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
    }
    let path = format!("{dir}/{file}");
    sheet.save_png(&path).expect("ghi ảnh");
    println!("{path}");
}

/// Tên cột và cách đặt tư thế cho cột đó.
type Mood = (&'static str, fn(&mut Pose));

/// Bảng biểu cảm: mỗi cột một cảm xúc hoặc bong bóng, hàng trên mèo, hàng dưới thỏ.
fn moods(dir: &str) {
    // Vẽ to gấp đôi để soi rõ nét mặt.
    let r = &mut CatRenderer::new(SCALE * 2.0, Palette::default());
    let cols: [Mood; 8] = [
        ("thường", |_| {}),
        ("vui", |p| p.happy = 1.0),
        ("tò mò", |p| p.curious = 1.0),
        ("buồn ngủ", |p| p.sleepy = 1.0),
        ("mồ hôi", |p| {
            p.sweat = 1.0;
            p.dangle = 1.0;
        }),
        ("được ăn", |p| {
            p.fed = 1.0;
            p.happy = 1.0;
        }),
        ("nốt nhạc", |p| {
            p.note = 1.0;
            p.happy = 1.0;
        }),
        ("dấu hỏi", |p| {
            p.wonder = 1.0;
            p.curious = 1.0;
        }),
    ];
    let cat = Appearance::from_name("Miu");
    let bunny = Appearance::characters()
        .into_iter()
        .map(|(_, look)| look)
        .find(|l| l.species == miu_render::Species::Bunny)
        .expect("có nhân vật thỏ");
    let (cw, ch) = r.size();
    let mut sheet = Pixmap::new(cw * cols.len() as u32, ch * 2).expect("kích thước ảnh");
    sheet.fill(Color::from_rgba8(251, 245, 236, 255));
    for (row, look) in [cat, bunny].into_iter().enumerate() {
        r.set_appearance(look);
        for (col, (label, set)) in cols.iter().enumerate() {
            let mut pose = Pose {
                heading: miu_render::PORTRAIT_HEADING,
                sit: 1.0,
                time: 0.3,
                ..Pose::default()
            };
            set(&mut pose);
            let skel = miu_core::rig::target_skeleton(&pose);
            let pm = r.render_rig(&skel, &pose, 0.0, 0.0);
            sheet.draw_pixmap(
                (cw * col as u32) as i32,
                (ch * row as u32) as i32,
                pm.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
            if row == 0 {
                print!("{label}  ");
            }
        }
    }
    let path = format!("{dir}/rig-moods.png");
    sheet.save_png(&path).expect("ghi ảnh");
    println!("\n{path}");
}
