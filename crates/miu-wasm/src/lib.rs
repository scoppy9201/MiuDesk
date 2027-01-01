//! Giao diện C tối giản cho trang web: JavaScript gọi các hàm `miu_*`,
//! rồi đọc ảnh RGBA (đã nhân trước alpha) từ bộ nhớ WebAssembly.
//!
//! Dùng cùng lõi hành vi và bộ vẽ với app desktop, nên chú mèo trên web giống hệt.

use std::cell::RefCell;

use miu_core::{Input, Pet, PetConfig, Vec2};
use miu_render::{CatRenderer, Palette};

struct Demo {
    pet: Pet,
    renderer: CatRenderer,
    scale: f32,
    straight: Vec<u8>,
}

thread_local! {
    static DEMO: RefCell<Option<Demo>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Demo) -> R) -> Option<R> {
    DEMO.with(|d| d.borrow_mut().as_mut().map(f))
}

fn palette(index: u32) -> Palette {
    match index {
        1 => Palette::grey(),
        2 => Palette::black(),
        _ => Palette::default(),
    }
}

/// Khởi tạo thú cưng tại (x, y) với tỉ lệ vẽ `scale` (thường là devicePixelRatio).
#[unsafe(no_mangle)]
pub extern "C" fn miu_init(scale: f32, x: f32, y: f32) {
    let demo = Demo {
        pet: Pet::new(PetConfig::default().scaled(scale), Vec2::new(x, y)),
        renderer: CatRenderer::new(scale, Palette::default()),
        scale,
        straight: Vec::new(),
    };
    DEMO.with(|d| *d.borrow_mut() = Some(demo));
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_set_palette(index: u32) {
    with(|d| d.renderer.set_palette(palette(index)));
}

/// Tiến một bước; toạ độ con trỏ cùng đơn vị với vị trí đã khởi tạo.
#[unsafe(no_mangle)]
pub extern "C" fn miu_update(dt: f32, cursor_x: f32, cursor_y: f32, clicked: u32) {
    with(|d| {
        let input = Input {
            cursor: Vec2::new(cursor_x, cursor_y),
            clicked: clicked != 0,
        };
        d.pet.update(dt, input);
    });
}

/// Vẽ khung hình, trả về con trỏ tới ảnh RGBA kích thước `miu_width` × `miu_height`.
#[unsafe(no_mangle)]
pub extern "C" fn miu_render() -> *const u8 {
    with(|d| d.renderer.render(d.pet.pose()).data().as_ptr()).unwrap_or(std::ptr::null())
}

/// Như `miu_render` nhưng alpha thường (không nhân trước), đúng định dạng `ImageData` của canvas.
#[unsafe(no_mangle)]
pub extern "C" fn miu_render_rgba() -> *const u8 {
    with(|d| {
        let pm = d.renderer.render(d.pet.pose());
        d.straight.clear();
        d.straight.extend(pm.pixels().iter().flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        }));
        d.straight.as_ptr()
    })
    .unwrap_or(std::ptr::null())
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_width() -> u32 {
    with(|d| d.renderer.size().0).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_height() -> u32 {
    with(|d| d.renderer.size().1).unwrap_or(0)
}

/// Vị trí góc trên trái của ảnh để chân mèo trùng vị trí thú cưng.
#[unsafe(no_mangle)]
pub extern "C" fn miu_left() -> f32 {
    with(|d| d.pet.position().x - d.renderer.origin_px().0).unwrap_or(0.0)
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_top() -> f32 {
    with(|d| d.pet.position().y - d.renderer.origin_px().1).unwrap_or(0.0)
}

/// Trạng thái hiện tại: 0 đứng, 1 đi, 2 chạy, 3 ngồi, 4 ngủ, 5 giật mình.
#[unsafe(no_mangle)]
pub extern "C" fn miu_state() -> u32 {
    use miu_core::State::*;
    with(|d| match d.pet.state() {
        Idle => 0,
        Walk => 1,
        Run => 2,
        Sit => 3,
        Sleep => 4,
        Startled => 5,
    })
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn miu_scale() -> f32 {
    with(|d| d.scale).unwrap_or(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_through_the_c_interface() {
        miu_init(1.0, 100.0, 200.0);
        for _ in 0..30 {
            miu_update(1.0 / 60.0, 500.0, 200.0, 0);
        }
        assert!(!miu_render().is_null());
        assert!(!miu_render_rgba().is_null());
        assert_eq!((miu_width(), miu_height()), (240, 190));
        assert!(matches!(miu_state(), 1 | 2));
        assert!(miu_left() > 100.0 - 120.0);
    }
}
