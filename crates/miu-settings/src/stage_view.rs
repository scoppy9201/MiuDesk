//! View riêng cho sân khấu: mỗi khung hình chỉ vẽ lại phần này, không dựng lại cả
//! cửa sổ cài đặt.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{
    Bounds, Context, MouseButton, MouseDownEvent, Pixels, RenderImage, Window, canvas, div, img, px,
};
use miu_config::Config;
use miu_core::Trick;

use crate::stage::{self, Stage};
use crate::view::to_image;

/// Chỗ đặt ảnh trong sân khấu: trái, trên, rộng, cao.
type Placed = (f32, f32, f32, f32);

pub struct StageView {
    stage: Stage,
    /// Khung hình hiện tại và chỗ đặt nó trong sân khấu.
    frame: Option<(Arc<RenderImage>, Placed)>,
    /// Vùng sân khấu trên cửa sổ, để đổi toạ độ chuột.
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    last_tick: Instant,
}

impl StageView {
    pub fn new(cfg: &Config, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Sân khấu tự hẹn giờ khung hình sau; cửa sổ không được chọn thì nghỉ để
        // không tốn CPU khi người dùng làm việc khác.
        cx.spawn_in(window, async move |this, cx| {
            loop {
                let wait = this
                    .update_in(cx, |this, window, cx| {
                        // Chưa có khung nào thì vẽ ngay, để sân khấu không trống khi cửa
                        // sổ mở ra mà chưa được chọn.
                        if window.is_window_active() || this.frame.is_none() {
                            this.tick(cx);
                            this.stage.frame_interval()
                        } else {
                            Duration::from_millis(250)
                        }
                    })
                    .ok();
                let Some(wait) = wait else { break };
                cx.background_executor().timer(wait).await;
            }
        })
        .detach();
        Self {
            stage: Stage::new(cfg),
            frame: None,
            bounds: Rc::default(),
            last_tick: Instant::now(),
        }
    }

    pub fn configure(&mut self, cfg: &Config, cx: &mut Context<Self>) {
        self.stage.configure(cfg);
        cx.notify();
    }

    pub fn show(&mut self, cfg: &Config, look: miu_render::Appearance, cx: &mut Context<Self>) {
        self.stage.show(cfg, look);
        cx.notify();
    }

    /// Thông số hành vi của nhân vật đang đứng trên sân khấu.
    pub fn config(&self) -> &miu_core::PetConfig {
        self.stage.config()
    }

    pub fn walk(&mut self) {
        self.stage.walk();
    }

    pub fn perform(&mut self, trick: Trick) {
        self.stage.perform(trick);
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let dt = (now - self.last_tick).as_secs_f32().min(0.1);
        self.last_tick = now;
        if let Some(b) = self.bounds.get() {
            self.stage.set_width(f32::from(b.size.width));
        }
        let f = self.stage.step(dt);
        if let Some(im) = to_image(&f.image)
            && let Some((old, _)) = self.frame.replace((im, f.placed()))
        {
            // Trả ảnh cũ khỏi bộ nhớ GPU ngay, không đợi dọn dẹp.
            cx.drop_image(old, None);
        }
        cx.notify();
    }
}

impl Render for StageView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bounds = self.bounds.clone();
        div()
            .id("stage")
            .relative()
            .w_full()
            .min_w(px(stage::WIDTH))
            .h(px(stage::HEIGHT))
            .flex_none()
            .overflow_hidden()
            .cursor_pointer()
            .child(
                canvas(move |b, _, _| bounds.set(Some(b)), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            .children(self.frame.clone().map(|(im, (x, y, w, h))| {
                img(im)
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w))
                    .h(px(h))
                    .object_fit(gpui::ObjectFit::Fill)
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                    if let Some(b) = this.bounds.get() {
                        let x = f32::from(ev.position.x - b.origin.x);
                        let y = f32::from(ev.position.y - b.origin.y);
                        this.stage.tap(x, y);
                        cx.notify();
                    }
                }),
            )
    }
}
