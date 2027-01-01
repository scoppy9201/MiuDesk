//! Nội dung cửa sổ cài đặt: chọn nhân vật, kích thước, tốc độ, âm thanh, đồ chơi, hệ thống.
//!
//! Mọi thay đổi được ghi ngay vào tệp cấu hình; app nhân vật theo dõi tệp và áp dụng
//! liền. Thanh trượt chỉ ghi khi thả tay để khỏi ghi tệp liên tục lúc kéo.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{
    AnyElement, Bounds, Context, Div, Entity, FontWeight, Hsla, MouseButton, MouseDownEvent,
    ObjectFit, Pixels, RenderImage, SharedString, Stateful, Subscription, Window, canvas, div, img,
    px, rgb,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::slider::{Slider, SliderEvent, SliderState};
use gpui_component::switch::Switch;
use gpui_component::{h_flex, v_flex};
use image::{Frame, RgbaImage};
use miu_config::{Config, SIZE_RANGE, SPEED_RANGE, TOYS};
use miu_core::{ToyKind, Trick};
use miu_render::Appearance;
use smallvec::SmallVec;

use crate::Hooks;
use crate::preview::{Portrait, portrait};
use crate::stage::{self, Stage};

/// Bảng màu kiểu Windows 11: nền trung tính, thẻ trắng, màu cam chỉ cho lựa chọn.
mod color {
    pub const PAGE: u32 = 0xf3f3f3;
    pub const CARD: u32 = 0xffffff;
    pub const LINE: u32 = 0xe5e5e5;
    pub const TEXT: u32 = 0x1b1b1b;
    pub const MUTED: u32 = 0x5f5f5f;
    pub const SUBTLE: u32 = 0xf6f0e8;
    pub const ACCENT: u32 = 0xd9731f;
    pub const GROUND: u32 = 0xeee3d3;
}

fn hsla(c: u32) -> Hsla {
    rgb(c).into()
}

/// Đổi ảnh RGBA sang `RenderImage` của GPUI (GPUI cần BGRA).
fn to_image(p: &Portrait) -> Option<Arc<RenderImage>> {
    let mut bgra = p.rgba.clone();
    for px in bgra.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buf = RgbaImage::from_raw(p.width, p.height, bgra)?;
    let mut frames = SmallVec::<[Frame; 1]>::new();
    frames.push(Frame::new(buf));
    Some(Arc::new(RenderImage::new(frames)))
}

pub struct SettingsView {
    cfg: Config,
    saved: Config,
    hooks: Hooks,
    name: Entity<InputState>,
    size: Entity<SliderState>,
    speed: Entity<SliderState>,
    volume: Entity<SliderState>,
    /// Ảnh nhân vật theo tên, vẽ một lần rồi giữ lại.
    thumbs: HashMap<String, Arc<RenderImage>>,
    stage: Stage,
    /// Khung hình hiện tại của sân khấu và chỗ đặt nó.
    frame: Option<(Arc<RenderImage>, f32, f32)>,
    /// Vùng sân khấu trên cửa sổ, để đổi toạ độ chuột.
    stage_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    last_tick: Instant,
    status: Option<SharedString>,
    _subs: Vec<Subscription>,
}

impl SettingsView {
    pub fn new(hooks: Hooks, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut cfg = Config::load();
        if let Some(get) = hooks.autostart_get {
            cfg.autostart = get();
        }
        let name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Miu")
                .default_value(cfg.name.clone())
        });
        let slider = |min: f32, max: f32, value: f32, step: f32| {
            SliderState::new()
                .min(min)
                .max(max)
                .step(step)
                .default_value(value)
        };
        let size = cx.new(|_| slider(SIZE_RANGE.0, SIZE_RANGE.1, cfg.size, 0.05));
        let speed = cx.new(|_| slider(SPEED_RANGE.0, SPEED_RANGE.1, cfg.speed, 0.05));
        let volume = cx.new(|_| slider(0.0, 1.0, cfg.volume, 0.05));

        let mut subs =
            vec![
                cx.subscribe_in(&name, window, |this, input, ev: &InputEvent, _, cx| {
                    if matches!(ev, InputEvent::Change) {
                        this.cfg.name = input.read(cx).value().to_string();
                        this.save(cx);
                    }
                }),
            ];
        for (state, field) in [
            (&size, Field::Size),
            (&speed, Field::Speed),
            (&volume, Field::Volume),
        ] {
            subs.push(cx.subscribe(state, move |this, _, ev: &SliderEvent, cx| {
                let (value, release) = match ev {
                    SliderEvent::Change(v) => (v.start(), false),
                    SliderEvent::Release(v) => (v.start(), true),
                };
                match field {
                    Field::Size => this.cfg.size = value,
                    Field::Speed => this.cfg.speed = value,
                    Field::Volume => this.cfg.volume = value,
                }
                if release {
                    this.save(cx);
                } else {
                    cx.notify();
                }
            }));
        }
        let saved = cfg.clone();
        let stage = Stage::new(&cfg);
        // Khoảng 30 khung hình mỗi giây cho sân khấu.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(33))
                    .await;
                if this.update(cx, |this, cx| this.tick(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        Self {
            cfg,
            saved,
            hooks,
            name,
            size,
            speed,
            volume,
            thumbs: HashMap::new(),
            stage,
            frame: None,
            stage_bounds: Rc::default(),
            last_tick: Instant::now(),
            status: None,
            _subs: subs,
        }
    }

    /// Ghi cấu hình nếu có thay đổi.
    fn save(&mut self, cx: &mut Context<Self>) {
        let cfg = self.cfg.clone().clamped();
        if cfg != self.saved {
            if cfg.autostart != self.saved.autostart
                && let Some(set) = self.hooks.autostart_set
                && let Err(e) = set(cfg.autostart)
            {
                self.cfg.autostart = self.saved.autostart;
                self.status = Some(format!("Không đổi được chế độ chạy cùng Windows: {e}").into());
                cx.notify();
                return;
            }
            self.status = Some(match cfg.save() {
                Ok(()) => "Đã lưu. Nhân vật đổi ngay.".into(),
                Err(e) => format!("Không lưu được: {e}").into(),
            });
            self.stage.configure(&cfg);
            self.saved = cfg;
        }
        cx.notify();
    }

    fn pick_name(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.cfg.name = name.to_string();
        self.name
            .update(cx, |s, cx| s.set_value(name.to_string(), window, cx));
        self.save(cx);
    }

    fn thumb(&mut self, name: &str) -> Option<Arc<RenderImage>> {
        if let Some(t) = self.thumbs.get(name) {
            return Some(t.clone());
        }
        let t = to_image(&portrait(name, 1.0, 2))?;
        self.thumbs.insert(name.to_string(), t.clone());
        Some(t)
    }
}

#[derive(Clone, Copy)]
enum Field {
    Size,
    Speed,
    Volume,
}

/// Một khối có tiêu đề, nền trắng, viền mảnh.
fn card(title: &str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(hsla(color::TEXT))
                .child(title.to_string()),
        )
        .child(
            v_flex()
                .gap_3()
                .p_4()
                .rounded(px(8.))
                .bg(hsla(color::CARD))
                .border_1()
                .border_color(hsla(color::LINE))
                .child(body),
        )
}

/// Một hàng nhãn bên trái, điều khiển bên phải.
fn row(label: &str, hint: Option<String>, control: impl IntoElement) -> impl IntoElement {
    h_flex()
        .gap_4()
        .items_center()
        .justify_between()
        .child(
            v_flex()
                .child(div().text_sm().child(label.to_string()))
                .children(hint.map(|h| div().text_xs().text_color(hsla(color::MUTED)).child(h))),
        )
        .child(control)
}

/// Nút nhỏ dạng viên thuốc; `picked` là đang chọn.
fn chip(id: &str, label: &str, picked: bool) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("chip-{id}")))
        .px_3()
        .py_1()
        .text_sm()
        .rounded(px(6.))
        .border_1()
        .border_color(hsla(if picked { color::ACCENT } else { color::LINE }))
        .bg(hsla(if picked { color::SUBTLE } else { color::CARD }))
        .hover(|s| s.bg(hsla(color::SUBTLE)))
        .cursor_pointer()
        .child(label.to_string())
}

fn percent(v: f32) -> String {
    format!("{:.0}%", v * 100.0)
}

impl SettingsView {
    fn header(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let look = Appearance::from_name(&self.cfg.name);
        let bounds = self.stage_bounds.clone();
        let stage = div()
            .id("stage")
            .relative()
            .w(px(stage::WIDTH))
            .h(px(stage::HEIGHT))
            .flex_none()
            .overflow_hidden()
            .rounded(px(8.))
            .bg(hsla(color::SUBTLE))
            .cursor_pointer()
            .child(
                canvas(move |b, _, _| bounds.set(Some(b)), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            // Mặt đất: một dải đậm hơn ở đáy khung.
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(34.))
                    .bg(hsla(color::GROUND)),
            )
            .children(
                self.frame
                    .clone()
                    .map(|(im, x, y)| img(im).absolute().left(px(x)).top(px(y))),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                    if let Some(b) = this.stage_bounds.get() {
                        let x = f32::from(ev.position.x - b.origin.x);
                        let y = f32::from(ev.position.y - b.origin.y);
                        this.stage.tap(x, y);
                        cx.notify();
                    }
                }),
            );
        let mut tricks = div().flex().flex_wrap().gap_1();
        tricks = tricks.child(
            chip("walk", "Đi dạo", false).on_click(cx.listener(|this, _, _, _| this.stage.walk())),
        );
        for trick in Trick::ALL {
            tricks = tricks.child(
                chip(trick.label(), trick.label(), false)
                    .on_click(cx.listener(move |this, _, _, _| this.stage.perform(trick))),
            );
        }
        v_flex()
            .gap_3()
            .child(
                h_flex().gap_4().items_start().child(stage).child(
                    v_flex()
                        .flex_1()
                        .gap_2()
                        .child(
                            div()
                                .text_sm()
                                .text_color(hsla(color::MUTED))
                                .child("Tên nhân vật"),
                        )
                        .child(Input::new(&self.name))
                        .child(
                            div()
                                .text_xs()
                                .text_color(hsla(color::MUTED))
                                .child(look.describe()),
                        )
                        .child(
                            div()
                                .pt_2()
                                .text_xs()
                                .text_color(hsla(color::MUTED))
                                .child("Bấm vào nhân vật để vuốt ve."),
                        ),
                ),
            )
            .child(tricks)
            .into_any_element()
    }

    /// Chạy sân khấu thêm một khung hình.
    fn tick(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let dt = (now - self.last_tick).as_secs_f32().min(0.1);
        self.last_tick = now;
        let f = self.stage.step(dt);
        if let Some(im) = to_image(&f.image)
            && let Some((old, _, _)) = self.frame.replace((im, f.x, f.y))
        {
            cx.drop_image(old, None);
        }
        cx.notify();
    }

    fn characters(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.cfg.name.trim().to_lowercase();
        let list = Appearance::characters();
        let mut grid = div().flex().flex_wrap().gap_2();
        for (name, look) in list {
            let picked = current == name.to_lowercase();
            let thumb = self.thumb(name);
            let label = format!("{name} · {}", look.species.name());
            grid = grid.child(
                v_flex()
                    .id(SharedString::from(format!("char-{name}")))
                    .w(px(88.))
                    .items_center()
                    .gap_1()
                    .p_1()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(hsla(if picked { color::ACCENT } else { color::LINE }))
                    .bg(hsla(if picked { color::SUBTLE } else { color::CARD }))
                    .hover(|s| s.bg(hsla(color::SUBTLE)))
                    .cursor_pointer()
                    .child(
                        div()
                            .h(px(64.))
                            .flex()
                            .items_end()
                            .justify_center()
                            .children(thumb.map(|im| {
                                img(im)
                                    .max_h(px(62.))
                                    .max_w(px(80.))
                                    .object_fit(ObjectFit::Contain)
                            })),
                    )
                    .child(div().text_xs().child(name))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.pick_name(name, window, cx);
                    }))
                    .tooltip(move |window, cx| {
                        gpui_component::tooltip::Tooltip::new(label.clone()).build(window, cx)
                    }),
            );
        }
        grid.into_any_element()
    }

    fn toys(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut bar = h_flex().gap_2();
        for (id, label, kind) in TOYS {
            let picked = self.cfg.toy == id;
            let icon = kind.and_then(|k| self.toy_icon(k));
            let art = match icon {
                Some(im) => img(im).size(px(44.)).into_any_element(),
                // "Không chơi": một vòng tròn gạch chéo vẽ bằng khối.
                None => div()
                    .size(px(26.))
                    .rounded_full()
                    .border_2()
                    .border_color(hsla(color::MUTED))
                    .into_any_element(),
            };
            bar = bar.child(
                v_flex()
                    .id(SharedString::from(format!("toy-{id}")))
                    .w(px(92.))
                    .h(px(84.))
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(hsla(if picked { color::ACCENT } else { color::LINE }))
                    .bg(hsla(if picked { color::SUBTLE } else { color::CARD }))
                    .hover(|s| s.bg(hsla(color::SUBTLE)))
                    .cursor_pointer()
                    .child(div().h(px(46.)).flex().items_center().child(art))
                    .child(div().text_xs().child(label))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.cfg.toy = id.to_string();
                        this.save(cx);
                    })),
            );
        }
        bar.into_any_element()
    }

    fn toy_icon(&mut self, kind: ToyKind) -> Option<Arc<RenderImage>> {
        let key = format!("toy:{kind:?}");
        if let Some(t) = self.thumbs.get(&key) {
            return Some(t.clone());
        }
        let pm = miu_render::toy_icon(kind, 88)?;
        let t = to_image(&Portrait::from_premultiplied(
            pm.width(),
            pm.height(),
            pm.data(),
        ))?;
        self.thumbs.insert(key, t.clone());
        Some(t)
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = self.header(cx);
        let characters = self.characters(cx);
        let toys = self.toys(cx);
        let muted = self.cfg.muted;
        let autostart = self.cfg.autostart;
        let has_autostart = self.hooks.autostart_set.is_some();
        v_flex()
            .id("settings")
            .size_full()
            .overflow_y_scroll()
            .bg(hsla(color::PAGE))
            .text_color(hsla(color::TEXT))
            .p_5()
            .gap_5()
            .child(header)
            .child(card("Nhân vật", characters))
            .child(card(
                "Hiển thị",
                v_flex()
                    .gap_3()
                    .child(row(
                        "Kích thước",
                        Some(percent(self.cfg.size)),
                        div().w(px(220.)).child(Slider::new(&self.size)),
                    ))
                    .child(row(
                        "Tốc độ chạy",
                        Some(percent(self.cfg.speed)),
                        div().w(px(220.)).child(Slider::new(&self.speed)),
                    )),
            ))
            .child(card(
                "Âm thanh",
                v_flex()
                    .gap_3()
                    .child(row(
                        "Âm lượng",
                        Some(percent(self.cfg.volume)),
                        div()
                            .w(px(220.))
                            .child(Slider::new(&self.volume).disabled(muted)),
                    ))
                    .child(row(
                        "Tắt tiếng",
                        None,
                        Switch::new("muted").checked(muted).on_click(cx.listener(
                            |this, on: &bool, _, cx| {
                                this.cfg.muted = *on;
                                this.save(cx);
                            },
                        )),
                    )),
            ))
            .child(card(
                "Chơi một mình",
                v_flex()
                    .gap_3()
                    .child(
                        div()
                            .text_sm()
                            .text_color(hsla(color::MUTED))
                            .child("Để yên một lúc, nhân vật sẽ lấy đồ chơi ra chơi."),
                    )
                    .child(toys),
            ))
            .when(has_autostart, |this| {
                this.child(card(
                    "Hệ thống",
                    row(
                        "Chạy MiuDesk cùng Windows",
                        None,
                        Switch::new("autostart")
                            .checked(autostart)
                            .on_click(cx.listener(|this, on: &bool, _, cx| {
                                this.cfg.autostart = *on;
                                this.save(cx);
                            })),
                    ),
                ))
            })
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(hsla(color::MUTED))
                            .children(self.status.clone()),
                    )
                    .child(
                        div()
                            .id("reset")
                            .px_3()
                            .py_1()
                            .text_sm()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(hsla(color::LINE))
                            .bg(hsla(color::CARD))
                            .hover(|s| s.bg(hsla(color::SUBTLE)))
                            .cursor_pointer()
                            .child("Đặt lại mặc định")
                            .on_click(cx.listener(|this, _, window, cx| this.reset(window, cx))),
                    ),
            )
    }
}

impl SettingsView {
    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let d = Config {
            autostart: self.cfg.autostart,
            ..Config::default()
        };
        self.name
            .update(cx, |s, cx| s.set_value(d.name.clone(), window, cx));
        for (state, v) in [
            (&self.size, d.size),
            (&self.speed, d.speed),
            (&self.volume, d.volume),
        ] {
            state.update(cx, |s, cx| s.set_value(v, window, cx));
        }
        self.cfg = d;
        self.save(cx);
    }
}

/// Cho thanh trượt, công tắc và viền chọn dùng màu cam của MiuDesk.
pub fn apply_theme(cx: &mut gpui::App) {
    let theme = gpui_component::Theme::global_mut(cx);
    let accent = hsla(color::ACCENT);
    theme.primary = accent;
    theme.primary_hover = accent.opacity(0.9);
    theme.primary_active = accent;
    theme.tokens.slider_bar = accent.into();
    theme.ring = accent;
}
