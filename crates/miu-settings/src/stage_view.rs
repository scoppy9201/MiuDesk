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
use crate::theme::{self, hsla};
use crate::view::to_image;

pub struct StageView {
    stage: Stage,
    /// Khung hình hiện tại và chỗ đặt nó trong sân khấu.
    frame: Option<(Arc<RenderImage>, f32, f32)>,
    /// Vùng sân khấu trên cửa sổ, để đổi toạ độ chuột.
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    last_tick: Instant,
    floor: u32,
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
            floor: theme::palette(&cfg.theme).floor,
        }
    }

    pub fn configure(&mut self, cfg: &Config, cx: &mut Context<Self>) {
        self.stage.configure(cfg);
        self.floor = theme::palette(&cfg.theme).floor;
        cx.notify();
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
        let f = self.stage.step(dt);
        if let Some(im) = to_image(&f.image)
            && let Some((old, _, _)) = self.frame.replace((im, f.x, f.y))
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
        let floor_w = 300.0;
        let core_w = 190.0;
        div()
            .id("stage")
            .relative()
            .w(px(stage::WIDTH))
            .h(px(stage::HEIGHT))
            .flex_none()
            .overflow_hidden()
            .cursor_pointer()
            .child(
                canvas(move |b, _, _| bounds.set(Some(b)), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            // Bệ sàn bầu dục dẹt: vòng ngoài nhạt, lõi đậm hơn cho cảm giác bóng mềm.
            .child(
                div()
                    .absolute()
                    .left(px((stage::WIDTH - floor_w) * 0.5))
                    .top(px(stage::GROUND - 30.0))
                    .w(px(floor_w))
                    .h(px(60.))
                    .rounded_full()
                    .bg(hsla(self.floor).opacity(0.55)),
            )
            .child(
                div()
                    .absolute()
                    .left(px((stage::WIDTH - core_w) * 0.5))
                    .top(px(stage::GROUND - 19.0))
                    .w(px(core_w))
                    .h(px(38.))
                    .rounded_full()
                    .bg(hsla(self.floor)),
            )
            .children(
                self.frame
                    .clone()
                    .map(|(im, x, y)| img(im).absolute().left(px(x)).top(px(y))),
            )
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
