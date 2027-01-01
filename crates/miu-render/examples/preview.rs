//! Xuất ảnh PNG các tư thế để xem nhanh hình nhân vật:
//! `cargo run -p miu-render --example preview -- preview`
use miu_core::Pose;
use miu_render::{CatRenderer, Palette};

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "preview".into());
    std::fs::create_dir_all(&dir).expect("tạo thư mục");
    let mut r = CatRenderer::new(2.0, Palette::default());
    let poses = [
        (
            "1-dung",
            Pose {
                look: miu_core::Vec2::new(0.5, -0.3),
                ..Pose::default()
            },
        ),
        (
            "2-di",
            Pose {
                gait: 1.0,
                gait_phase: 0.9,
                tail_phase: 1.0,
                ..Pose::default()
            },
        ),
        (
            "3-chay",
            Pose {
                gait: 1.0,
                run: 1.0,
                gait_phase: 1.2,
                ..Pose::default()
            },
        ),
        (
            "4-ngoi",
            Pose {
                sit: 1.0,
                look: miu_core::Vec2::new(0.6, -0.6),
                ..Pose::default()
            },
        ),
        (
            "5-ngu",
            Pose {
                sleep: 1.0,
                blink: 1.0,
                time: 1.0,
                ..Pose::default()
            },
        ),
        (
            "6-giat-minh",
            Pose {
                startle: 1.0,
                ..Pose::default()
            },
        ),
        (
            "a-ngap",
            Pose {
                sit: 1.0,
                yawn: 1.0,
                blink: 1.0,
                ..Pose::default()
            },
        ),
        (
            "b-liem-chan",
            Pose {
                sit: 1.0,
                groom: 1.0,
                blink: 0.9,
                time: 0.2,
                ..Pose::default()
            },
        ),
        (
            "c-phuc",
            Pose {
                crouch: 1.0,
                tail_phase: 1.0,
                ..Pose::default()
            },
        ),
        (
            "d-vo",
            Pose {
                hop: 1.0,
                gait: 0.6,
                gait_phase: 1.0,
                ..Pose::default()
            },
        ),
    ];
    for (name, pose) in poses {
        r.render(&pose)
            .save_png(format!("{dir}/{name}.png"))
            .expect("ghi PNG");
    }
    for (name, pal) in [("7-xam", Palette::grey()), ("8-den", Palette::black())] {
        r.set_palette(pal);
        r.render(&Pose {
            sit: 1.0,
            ..Pose::default()
        })
        .save_png(format!("{dir}/{name}.png"))
        .unwrap();
    }
    // Bộ sưu tập mèo theo tên.
    let names = [
        "Miu", "Mun", "Bơ", "Sữa", "Cam", "Mochi", "Tiêu", "Đậu", "Na", "Bông", "Xíu", "Mít",
    ];
    for name in names {
        let look = miu_render::Appearance::from_name(name);
        println!("{name}: {}", look.describe());
        r.set_appearance(look);
        let file = format!("{dir}/ten-{}.png", name.to_lowercase());
        r.render(&Pose {
            sit: 1.0,
            look: miu_core::Vec2::new(0.5, -0.4),
            ..Pose::default()
        })
        .save_png(file)
        .unwrap();
    }
    // Biểu tượng khay ở hai cỡ thường gặp.
    for size in [32u32, 64] {
        let rgba = miu_render::icon_rgba(&Palette::default(), size);
        let mut pm = tiny_skia::Pixmap::new(size, size).expect("kích thước biểu tượng");
        for (dst, src) in pm.pixels_mut().iter_mut().zip(rgba.chunks(4)) {
            *dst = tiny_skia::ColorU8::from_rgba(src[0], src[1], src[2], src[3]).premultiply();
        }
        pm.save_png(format!("{dir}/icon-{size}.png")).unwrap();
    }
    println!("Đã xuất ảnh vào {dir}/");
}
