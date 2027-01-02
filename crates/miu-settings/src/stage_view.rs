//! View riêng cho sân khấu: mỗi khung hình chỉ vẽ lại phần này, không dựng lại cả
//! cửa sổ cài đặt.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{
    Bounds, Context, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    RenderImage, Window, canvas, div, img, px,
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
    /// Đang giữ chuột: hoành độ lần trước và đã kéo đủ xa để tính là xoay chưa.
    press: Option<(f32, bool)>,
    /// Câu nhân vật nói khi được vuốt ve.
    says: String,
    /// Bong bóng câu nói hiện tới lúc này.
    bubble_until: Option<Instant>,
}

/// Bong bóng câu nói hiện bấy lâu.
const BUBBLE_FOR: Duration = Duration::from_millis(1800);

/// Dịch quá bấy nhiêu điểm ảnh thì là kéo xoay, không còn là bấm vuốt ve.
const DRAG_SLOP: f32 = 4.0;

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
            press: None,
            says: String::new(),
            bubble_until: None,
        }
    }

    pub fn configure(&mut self, cfg: &Config, cx: &mut Context<Self>) {
        self.stage.configure(cfg);
        // Nhân vật tự tạo đang dùng thì nói câu của nó; nhân vật dựng sẵn thì không.
        self.set_says(cfg.custom().map(|s| s.says.clone()).unwrap_or_default());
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

    /// Đặt câu nói khi được vuốt ve; trống là không nói.
    pub fn set_says(&mut self, says: String) {
        if says.is_empty() {
            self.bubble_until = None;
        }
        self.says = says;
    }

    /// Trả góc nhìn về ba phần tư.
    pub fn reset_view(&mut self, cx: &mut Context<Self>) {
        self.stage.reset_view();
        cx.notify();
    }

    /// Điểm `(x, y)` nằm trên hình nhân vật đang vẽ.
    fn over_pet(&self, x: f32, y: f32) -> bool {
        self.frame
            .as_ref()
            .is_some_and(|(_, (l, t, w, h))| x >= *l && x <= l + w && y >= *t && y <= t + h)
    }

    /// Câu nói đang hiện và chỗ đặt nhân vật, nếu bong bóng còn hạn.
    fn bubble(&self) -> Option<(String, Placed)> {
        let until = self.bubble_until?;
        if Instant::now() >= until {
            return None;
        }
        let (_, placed) = self.frame.as_ref()?;
        Some((self.says.clone(), *placed))
    }

    fn local(&self, p: gpui::Point<Pixels>) -> Option<(f32, f32)> {
        let b = self.bounds.get()?;
        Some((f32::from(p.x - b.origin.x), f32::from(p.y - b.origin.y)))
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
            .cursor(if self.press.is_some_and(|(_, d)| d) {
                gpui::CursorStyle::ClosedHand
            } else {
                gpui::CursorStyle::OpenHand
            })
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
            .children(self.bubble().map(|(text, (x, y, w, _))| {
                div()
                    .absolute()
                    .left(px((x + w * 0.5 - 80.0).clamp(4.0, stage::WIDTH - 164.0)))
                    .top(px((y - 34.0).max(4.0)))
                    .w(px(160.))
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .px(px(12.))
                            .py(px(5.))
                            .rounded(px(14.))
                            .bg(gpui::white())
                            .border_2()
                            .border_color(gpui::rgb(0x2e2c36))
                            .text_size(px(13.))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(gpui::rgb(0x2e2c36))
                            .child(text),
                    )
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, _| {
                    this.press = this.local(ev.position).map(|(x, _)| (x, false));
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                let Some((last, dragged)) = this.press else {
                    return;
                };
                if ev.pressed_button != Some(MouseButton::Left) {
                    this.press = None;
                    return;
                }
                let Some((x, _)) = this.local(ev.position) else {
                    return;
                };
                let dx = x - last;
                if dragged || dx.abs() > DRAG_SLOP {
                    this.stage.drag_turn(dx);
                    this.press = Some((x, true));
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseUpEvent, _, cx| {
                    // Thả mà chưa kéo là một lần bấm: trúng nhân vật thì vuốt ve.
                    if let Some((_, false)) = this.press.take()
                        && let Some((x, y)) = this.local(ev.position)
                    {
                        this.stage.tap(x, y);
                        if !this.says.is_empty() && this.over_pet(x, y) {
                            this.bubble_until = Some(Instant::now() + BUBBLE_FOR);
                        }
                        cx.notify();
                    }
                }),
            )
    }
}
