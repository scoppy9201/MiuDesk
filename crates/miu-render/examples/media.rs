//! Xuất ảnh cho README: bảng nhân vật và một ảnh động APNG vài cảnh chơi.
//! `cargo run --release -p miu-render --example media -- docs/media`

use miu_core::{Input, Pet, PetConfig, Pose, Trick, Vec2};
use miu_render::{Appearance, CatRenderer, Palette};
use std::fs::File;
use std::io::BufWriter;
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

const BG: (u8, u8, u8) = (251, 245, 236);
const FPS: u32 = 12;
const SECONDS: f32 = 5.0;

/// Một cảnh: nhân vật, điểm con trỏ theo thời gian, động tác lúc bắt đầu.
struct Scene {
    name: &'static str,
    cursor: fn(f32) -> Vec2,
    trick: Option<Trick>,
}

const SCENES: [Scene; 3] = [
    Scene {
        name: "Miu",
        // Con trỏ đi vòng quanh: nhân vật đi theo, đổi hướng, rồi ngồi chờ.
        cursor: |t| {
            if t < 3.5 {
                Vec2::new(160.0 * (t * 1.6).cos(), -10.0)
            } else {
                Vec2::new(40.0, -30.0)
            }
        },
        trick: None,
    },
    Scene {
        name: "Bánh Bao",
        cursor: |_| Vec2::new(60.0, -20.0),
        trick: Some(Trick::Eat),
    },
    Scene {
        name: "Cam Cam",
        cursor: |_| Vec2::new(70.0, -20.0),
        trick: Some(Trick::Play),
    },
];

fn main() {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "docs/media".into());
    std::fs::create_dir_all(&dir).expect("tạo thư mục");
    let mut r = CatRenderer::new(1.0, Palette::default());
    characters(&dir, &mut r);
    play(&dir, &mut r);
}

fn blank(w: u32, h: u32) -> Pixmap {
    let mut pm = Pixmap::new(w, h).expect("kích thước ảnh");
    pm.fill(Color::from_rgba8(BG.0, BG.1, BG.2, 255));
    pm
}

fn paste(sheet: &mut Pixmap, pm: &Pixmap, x: u32, y: u32) {
    sheet.draw_pixmap(
        x as i32,
        y as i32,
        pm.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
}

/// Nền đặc nên bỏ kênh alpha: dữ liệu premultiplied lúc này chính là RGB thường.
fn rgb(pm: &Pixmap) -> Vec<u8> {
    pm.data()
        .chunks_exact(4)
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect()
}

/// Ghi PNG, hoặc APNG khi có nhiều khung.
fn write_png(path: &str, pm: &Pixmap, frames: Option<&[Pixmap]>) {
    let file = BufWriter::new(File::create(path).expect("tạo tệp"));
    let mut enc = png::Encoder::new(file, pm.width(), pm.height());
    enc.set_color(png::ColorType::Rgb);
    enc.set_compression(png::Compression::Best);
    if let Some(f) = frames {
        enc.set_animated(f.len() as u32, 0).expect("apng");
        enc.set_frame_delay(1, FPS as u16).expect("nhịp khung");
    }
    let mut w = enc.write_header().expect("ghi đầu tệp");
    match frames {
        Some(f) => f
            .iter()
            .for_each(|pm| w.write_image_data(&rgb(pm)).expect("ghi khung")),
        None => w.write_image_data(&rgb(pm)).expect("ghi ảnh"),
    }
    w.finish().expect("đóng tệp");
    println!("{path}");
}

fn characters(dir: &str, r: &mut CatRenderer) {
    let all = Appearance::characters();
    let (cw, ch) = r.size();
    let cols = 9;
    let rows = all.len().div_ceil(cols) as u32;
    let mut sheet = blank(cw * cols as u32, ch * rows);
    for (i, (_, look)) in all.into_iter().enumerate() {
        r.set_appearance(look);
        let pose = Pose {
            heading: miu_render::PORTRAIT_HEADING,
            ..Pose::default()
        };
        let skel = miu_core::rig::target_skeleton(&pose);
        let pm = r.render_rig(&skel, &pose, 0.0, 0.0).clone();
        paste(
            &mut sheet,
            &pm,
            cw * (i % cols) as u32,
            ch * (i / cols) as u32,
        );
    }
    write_png(&format!("{dir}/characters.png"), &sheet, None);
}

fn play(dir: &str, r: &mut CatRenderer) {
    let (cw, ch) = r.size();
    let frames_n = (SECONDS * FPS as f32) as usize;
    let mut frames: Vec<Pixmap> = (0..frames_n)
        .map(|_| blank(cw * SCENES.len() as u32, ch))
        .collect();
    let dt = 1.0 / 120.0;
    let per_frame = 120 / FPS;
    for (col, sc) in SCENES.iter().enumerate() {
        r.set_appearance(Appearance::from_name(sc.name));
        let mut pet = Pet::new(PetConfig::default(), Vec2::ZERO);
        // Cho đứng yên một lúc để vào tư thế rồi mới bắt đầu quay.
        for _ in 0..240 {
            pet.update(dt, Input::at((sc.cursor)(0.0)));
        }
        if let Some(trick) = sc.trick {
            pet.perform(trick);
        }
        let mut t = 0.0;
        for frame in frames.iter_mut() {
            for _ in 0..per_frame {
                pet.update(dt, Input::at(pet.position() + (sc.cursor)(t)));
                t += dt;
            }
            let pm = r.render_rig(pet.rig().skeleton(), pet.pose(), 0.0, 0.0);
            paste(frame, pm, cw * col as u32, 0);
        }
    }
    write_png(&format!("{dir}/play.png"), &frames[0], Some(&frames));
}
