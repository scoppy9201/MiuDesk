//! Vẽ thử bong bóng lời nói trên một nhân vật: `cargo run -p miu-render --features speech --example speech -- out.png`.

use miu_core::Pose;
use miu_render::speech::Speech;
use miu_render::{Appearance, CatRenderer, Palette};

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "speech.png".into());
    let font = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "C:/Windows/Fonts/segoeui.ttf",
    ]
    .iter()
    .find_map(|p| std::fs::read(p).ok())
    .expect("cần một font TrueType");
    let mut sp = Speech::new(font).expect("font hợp lệ");
    sp.say("Chào bạn nha!");
    sp.tick(0.5);
    let mut r = CatRenderer::new(2.0, Palette::default());
    r.set_appearance(Appearance::default());
    let pose = Pose {
        heading: miu_render::PORTRAIT_HEADING,
        ..Pose::default()
    };
    let skel = miu_core::rig::target_skeleton(&pose);
    r.render_rig(&skel, &pose, 0.0, 0.0);
    r.draw_speech(&sp, &skel, 0.0, 0.0)
        .save_png(&out)
        .expect("ghi ảnh");
}
