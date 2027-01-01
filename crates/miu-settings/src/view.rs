//! Nội dung cửa sổ cài đặt.
//!
//! Bố cục: thanh trên cùng (tên app, giao diện), sân khấu có nhân vật sống ở bên trái,
//! bảng thẻ cài đặt ở bên phải, dải chọn nhân vật ở dưới.
//!
//! Mọi thay đổi được ghi ngay vào tệp cấu hình; app nhân vật theo dõi tệp và áp dụng
//! liền. Thanh trượt chỉ ghi khi thả tay để khỏi ghi tệp liên tục lúc kéo.

use std::collections::HashMap;
use std::sync::Arc;

use gpui::prelude::*;
use gpui::{
    AnyElement, Context, Div, Entity, FontWeight, ObjectFit, RenderImage, SharedString, Stateful,
    Subscription, Window, div, img, px,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::slider::{Slider, SliderEvent, SliderState};
use gpui_component::switch::Switch;
use gpui_component::{Disableable, h_flex, v_flex};
use image::{Frame, RgbaImage};
use miu_config::{
    Config, DISTANCE_RANGE, HIDE_AFTER, SIZE_RANGE, SOUND_GROUPS, SPEED_RANGE, THEMES, TOYS,
    TYPING_OPACITY_RANGE,
};
use miu_core::{ToyKind, Trick};
use miu_render::Appearance;
use smallvec::SmallVec;

use crate::Hooks;
use crate::preview::{Portrait, portrait};
use crate::stage_view::StageView;
use crate::theme::{self, Palette, hsla};

/// Đổi ảnh RGBA sang `RenderImage` của GPUI (GPUI cần BGRA).
pub(crate) fn to_image(p: &Portrait) -> Option<Arc<RenderImage>> {
    let mut bgra = p.rgba.clone();
    for px in bgra.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buf = RgbaImage::from_raw(p.width, p.height, bgra)?;
    let mut frames = SmallVec::<[Frame; 1]>::new();
    frames.push(Frame::new(buf));
    Some(Arc::new(RenderImage::new(frames)))
}

/// Các thẻ của bảng cài đặt bên phải.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Look,
    Display,
    Sound,
    Toys,
    System,
}

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::Look => "Tên",
            Tab::Display => "Hiển thị",
            Tab::Sound => "Âm thanh",
            Tab::Toys => "Đồ chơi",
            Tab::System => "Hệ thống",
        }
    }
}

#[derive(Clone, Copy)]
enum Field {
    Size,
    Speed,
    Distance,
    Typing,
    Volume,
}

pub struct SettingsView {
    cfg: Config,
    saved: Config,
    hooks: Hooks,
    tab: Tab,
    name: Entity<InputState>,
    size: Entity<SliderState>,
    speed: Entity<SliderState>,
    distance: Entity<SliderState>,
    typing: Entity<SliderState>,
    volume: Entity<SliderState>,
    /// Ảnh nhân vật và đồ chơi, vẽ một lần rồi giữ lại.
    thumbs: HashMap<String, Arc<RenderImage>>,
    stage: Entity<StageView>,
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
        let distance = cx.new(|_| slider(DISTANCE_RANGE.0, DISTANCE_RANGE.1, cfg.distance, 0.1));
        let typing = cx.new(|_| {
            let (lo, hi) = TYPING_OPACITY_RANGE;
            slider(lo, hi, cfg.typing_opacity, 0.05)
        });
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
            (&distance, Field::Distance),
            (&typing, Field::Typing),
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
                    Field::Distance => this.cfg.distance = value,
                    Field::Typing => this.cfg.typing_opacity = value,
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
        let stage = cx.new(|cx| StageView::new(&cfg, window, cx));
        Self {
            cfg,
            saved,
            hooks,
            tab: Tab::Display,
            name,
            size,
            speed,
            distance,
            typing,
            volume,
            thumbs: HashMap::new(),
            stage,
            status: None,
            _subs: subs,
        }
    }

    fn pal(&self) -> &'static Palette {
        theme::palette(&self.cfg.theme)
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
            if cfg.theme != self.saved.theme {
                theme::apply(theme::palette(&cfg.theme), cx);
            }
            self.status = Some(match cfg.save() {
                Ok(()) => "Đã lưu, nhân vật đổi ngay.".into(),
                Err(e) => format!("Không lưu được: {e}").into(),
            });
            self.stage.update(cx, |s, cx| s.configure(&cfg, cx));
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

    /// Chọn ngẫu nhiên một nhân vật khác nhân vật đang dùng.
    fn surprise(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = Appearance::characters();
        let current = self.cfg.name.trim().to_lowercase();
        let others: Vec<_> = list
            .iter()
            .filter(|(n, _)| n.to_lowercase() != current)
            .collect();
        let seed = self.stage_seed() as usize;
        if let Some((name, _)) = others.get(seed % others.len().max(1)) {
            self.pick_name(name, window, cx);
        }
    }

    fn stage_seed(&self) -> u32 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos())
    }

    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let d = Config {
            autostart: self.cfg.autostart,
            theme: self.cfg.theme.clone(),
            ..Config::default()
        };
        self.name
            .update(cx, |s, cx| s.set_value(d.name.clone(), window, cx));
        for (state, v) in [
            (&self.size, d.size),
            (&self.speed, d.speed),
            (&self.distance, d.distance),
            (&self.typing, d.typing_opacity),
            (&self.volume, d.volume),
        ] {
            state.update(cx, |s, cx| s.set_value(v, window, cx));
        }
        self.cfg = d;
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

/// Nút nhỏ bo tròn; `picked` là đang chọn.
fn chip(p: &Palette, id: &str, label: &str, picked: bool) -> Stateful<Div> {
    let (bg, fg) = if picked {
        (p.accent, p.on_accent)
    } else {
        (p.card, p.text)
    };
    let soft = p.soft;
    div()
        .id(SharedString::from(format!("chip-{id}")))
        .px_3()
        .py(px(5.))
        .text_sm()
        .rounded_full()
        .bg(hsla(bg))
        .text_color(hsla(fg))
        .when(!picked, |d| d.hover(move |s| s.bg(hsla(soft))))
        .cursor_pointer()
        .child(label.to_string())
}

/// Ô chọn có ảnh và nhãn, dùng cho nhân vật và đồ chơi.
fn tile(p: &Palette, id: String, picked: bool) -> Stateful<Div> {
    let soft = p.soft;
    v_flex()
        .id(SharedString::from(id))
        .items_center()
        .justify_end()
        .gap_1()
        .p_1()
        .rounded(px(10.))
        .bg(hsla(if picked { p.accent } else { p.card }))
        .text_color(hsla(if picked { p.on_accent } else { p.text }))
        .when(!picked, |d| d.hover(move |s| s.bg(hsla(soft))))
        .cursor_pointer()
}

/// Một hàng nhãn bên trên, điều khiển bên dưới.
fn field(p: &Palette, label: &str, value: Option<String>, control: impl IntoElement) -> Div {
    v_flex()
        .gap_2()
        .child(
            h_flex()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(label.to_string()),
                )
                .children(value.map(|v| div().text_xs().text_color(hsla(p.muted)).child(v))),
        )
        .child(control)
}

fn percent(v: f32) -> String {
    format!("{:.0}%", v * 100.0)
}

impl SettingsView {
    fn top_bar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let current = self.cfg.name.trim().to_string();
        let icon = self.thumb(&current).or_else(|| self.thumb("Miu"));
        let mut themes = h_flex().gap_1().p_1().rounded_full().bg(hsla(p.card));
        for (id, label) in THEMES {
            let picked = self.cfg.theme == id;
            let sw = theme::palette(id);
            themes = themes.child(
                h_flex()
                    .id(SharedString::from(format!("theme-{id}")))
                    .gap_2()
                    .items_center()
                    .px_3()
                    .py(px(4.))
                    .rounded_full()
                    .text_sm()
                    .when(picked, |d| d.bg(hsla(p.soft)))
                    .cursor_pointer()
                    .child(div().size(px(12.)).rounded_full().bg(hsla(sw.accent)))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.cfg.theme = id.to_string();
                        this.save(cx);
                    })),
            );
        }
        h_flex()
            .justify_between()
            .items_center()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .size(px(34.))
                            .rounded_full()
                            .overflow_hidden()
                            .bg(hsla(p.card))
                            .flex()
                            .items_center()
                            .justify_center()
                            .children(
                                icon.map(|im| img(im).size(px(30.)).object_fit(ObjectFit::Contain)),
                            ),
                    )
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .child("MiuDesk"),
                    ),
            )
            .child(themes)
            .into_any_element()
    }

    fn stage_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let stage = self.stage.clone();
        let mut tricks = div().flex().flex_wrap().gap_1().justify_center();
        tricks =
            tricks
                .child(chip(p, "walk", "Đi dạo", false).on_click(
                    cx.listener(|this, _, _, cx| this.stage.update(cx, |s, _| s.walk())),
                ));
        for trick in Trick::ALL {
            tricks = tricks.child(chip(p, trick.label(), trick.label(), false).on_click(
                cx.listener(move |this, _, _, cx| this.stage.update(cx, |s, _| s.perform(trick))),
            ));
        }
        let look = Appearance::from_name(&self.cfg.name);
        v_flex()
            .flex_1()
            .items_center()
            .gap_2()
            .child(
                v_flex()
                    .items_center()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .child(self.cfg.name.trim().to_string()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(hsla(p.muted))
                            .child(look.describe()),
                    ),
            )
            .child(stage)
            .child(
                div()
                    .text_xs()
                    .text_color(hsla(p.muted))
                    .child("Bấm vào nhân vật để vuốt ve, hoặc bảo nó làm một động tác:"),
            )
            .child(tricks)
            .into_any_element()
    }

    fn tab_bar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let mut bar = h_flex().gap_1().flex_wrap();
        let tabs: &[Tab] = if self.hooks.autostart_set.is_some() {
            &[Tab::Look, Tab::Display, Tab::Sound, Tab::Toys, Tab::System]
        } else {
            &[Tab::Look, Tab::Display, Tab::Sound, Tab::Toys]
        };
        for &tab in tabs {
            bar = bar.child(chip(p, tab.label(), tab.label(), self.tab == tab).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.tab = tab;
                    cx.notify();
                }),
            ));
        }
        bar.into_any_element()
    }

    fn tab_body(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        match self.tab {
            Tab::Look => v_flex()
                .gap_3()
                .child(field(p, "Tên nhân vật", None, Input::new(&self.name)))
                .child(div().text_xs().text_color(hsla(p.muted)).child(
                    "Tên trong danh sách bên dưới cho đúng nhân vật đó. \
                     Tên khác sẽ cho một chú mèo có bộ lông riêng theo tên.",
                ))
                .into_any_element(),
            Tab::Display => v_flex()
                .gap_5()
                .child(field(
                    p,
                    "Kích thước",
                    Some(percent(self.cfg.size)),
                    Slider::new(&self.size),
                ))
                .child(field(
                    p,
                    "Tốc độ chạy",
                    Some(percent(self.cfg.speed)),
                    Slider::new(&self.speed),
                ))
                .child(field(
                    p,
                    "Khoảng cách tới con trỏ",
                    Some(percent(self.cfg.distance)),
                    Slider::new(&self.distance),
                ))
                .child(
                    Switch::new("polite")
                        .checked(self.cfg.polite)
                        .label("Nhường chỗ cho con trỏ")
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.cfg.polite = *on;
                            this.save(cx);
                        })),
                )
                .child(field(
                    p,
                    "Độ rõ khi gõ phím",
                    Some(percent(self.cfg.typing_opacity)),
                    Slider::new(&self.typing),
                ))
                .child(self.hide_after_row(cx))
                .child(div().text_xs().text_color(hsla(p.muted)).child(
                    "Để con trỏ yên trên nhân vật một lúc, nó sẽ bước sang bên \
                     cho bạn thấy chỗ đang trỏ.",
                ))
                .into_any_element(),
            Tab::Sound => {
                let muted = self.cfg.muted;
                v_flex()
                    .gap_5()
                    .child(field(
                        p,
                        "Âm lượng",
                        Some(percent(self.cfg.volume)),
                        Slider::new(&self.volume).disabled(muted),
                    ))
                    .child(
                        Switch::new("muted")
                            .checked(muted)
                            .label("Tắt tiếng")
                            .on_click(cx.listener(|this, on: &bool, _, cx| {
                                this.cfg.muted = *on;
                                this.save(cx);
                            })),
                    )
                    .child(self.sound_groups(muted, cx))
                    .into_any_element()
            }
            Tab::Toys => self.toys(cx),
            Tab::System => Switch::new("autostart")
                .checked(self.cfg.autostart)
                .label("Chạy MiuDesk cùng Windows")
                .on_click(cx.listener(|this, on: &bool, _, cx| {
                    this.cfg.autostart = *on;
                    this.save(cx);
                }))
                .into_any_element(),
        }
    }

    /// Bật tắt riêng từng nhóm tiếng, như chỉ giữ tiếng gừ gừ.
    fn sound_groups(&mut self, muted: bool, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let mut list = v_flex().gap_2();
        for (id, label) in SOUND_GROUPS {
            list = list.child(
                Switch::new(SharedString::from(format!("sound-{id}")))
                    .checked(self.cfg.sound_on(id))
                    .disabled(muted)
                    .label(label)
                    .on_click(cx.listener(move |this, on: &bool, _, cx| {
                        this.cfg.set_sound(id, *on);
                        this.save(cx);
                    })),
            );
        }
        field(p, "Từng loại tiếng", None, list).into_any_element()
    }

    /// Chọn tự ẩn sau bao lâu không đụng tới máy.
    fn hide_after_row(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let mut row = h_flex().gap_1().flex_wrap();
        for (secs, label) in HIDE_AFTER {
            row = row.child(
                chip(
                    p,
                    &format!("hide-{secs}"),
                    label,
                    self.cfg.hide_after == secs,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cfg.hide_after = secs;
                    this.save(cx);
                })),
            );
        }
        field(p, "Tự ẩn khi để yên", None, row).into_any_element()
    }

    fn toys(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let mut grid = div().flex().flex_wrap().gap_2();
        for (id, label, kind) in TOYS {
            let picked = self.cfg.toy == id;
            let art = match kind.and_then(|k| self.toy_icon(k)) {
                // "Bất ngờ": cả bốn món nhỏ xếp cạnh nhau.
                Some(_) if id == miu_config::SURPRISE_TOY => {
                    let mut row = h_flex().gap(px(-6.));
                    for k in ToyKind::ALL {
                        if let Some(im) = self.toy_icon(k) {
                            row = row.child(img(im).size(px(28.)));
                        }
                    }
                    row.into_any_element()
                }
                Some(im) => img(im).size(px(44.)).into_any_element(),
                // "Không chơi": một vòng tròn trống.
                None => div()
                    .size(px(26.))
                    .rounded_full()
                    .border_2()
                    .border_color(hsla(if picked { p.on_accent } else { p.muted }))
                    .into_any_element(),
            };
            grid = grid.child(
                tile(p, format!("toy-{id}"), picked)
                    .w(px(134.))
                    .h(px(84.))
                    .justify_center()
                    .child(div().h(px(46.)).flex().items_center().child(art))
                    .child(div().text_xs().child(label))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.cfg.toy = id.to_string();
                        this.save(cx);
                    })),
            );
        }
        v_flex()
            .gap_3()
            .child(
                div()
                    .text_sm()
                    .text_color(hsla(p.muted))
                    .child("Để yên một lúc, nhân vật lấy đồ chơi ra chơi; động chuột là cất."),
            )
            .child(grid)
            .into_any_element()
    }

    fn side_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let tabs = self.tab_bar(cx);
        let body = self.tab_body(cx);
        v_flex()
            .w(px(340.))
            .flex_none()
            .gap_3()
            .child(tabs)
            .child(
                v_flex()
                    .flex_1()
                    .p_4()
                    .gap_3()
                    .rounded(px(14.))
                    .bg(hsla(p.card))
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .child(self.tab.label()),
                    )
                    .child(body),
            )
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(hsla(p.muted))
                            .children(self.status.clone()),
                    )
                    .child(
                        chip(p, "reset", "Đặt lại mặc định", false)
                            .on_click(cx.listener(|this, _, window, cx| this.reset(window, cx))),
                    ),
            )
            .into_any_element()
    }

    fn characters(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let current = self.cfg.name.trim().to_lowercase();
        let mut strip = h_flex().id("characters").gap_2().pb_2().overflow_x_scroll();
        for (name, look) in Appearance::characters() {
            let picked = current == name.to_lowercase();
            let thumb = self.thumb(name);
            let label = format!("{name}, {}", look.species.name().to_lowercase());
            strip = strip.child(
                tile(p, format!("char-{name}"), picked)
                    .w(px(84.))
                    .h(px(96.))
                    .flex_none()
                    .child(
                        div()
                            .h(px(66.))
                            .flex()
                            .items_end()
                            .justify_center()
                            .children(thumb.map(|im| {
                                img(im)
                                    .max_h(px(64.))
                                    .max_w(px(78.))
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
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .child("Nhân vật"),
                    )
                    .child(
                        chip(p, "surprise", "Ngẫu nhiên", false)
                            .on_click(cx.listener(|this, _, window, cx| this.surprise(window, cx))),
                    ),
            )
            .child(strip)
            .into_any_element()
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.pal();
        let top = self.top_bar(cx);
        let stage = self.stage_panel(cx);
        let side = self.side_panel(cx);
        let characters = self.characters(cx);
        v_flex()
            .id("settings")
            .size_full()
            .overflow_y_scroll()
            .bg(hsla(p.page))
            .text_color(hsla(p.text))
            .p_5()
            .gap_4()
            .child(top)
            .child(
                h_flex()
                    .gap_4()
                    .items_stretch()
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .p_4()
                            .rounded(px(18.))
                            .bg(hsla(p.panel))
                            .child(stage),
                    )
                    .child(side),
            )
            .child(
                div()
                    .p_4()
                    .rounded(px(18.))
                    .bg(hsla(p.panel))
                    .child(characters),
            )
    }
}
