//! Nội dung cửa sổ cài đặt.
//!
//! Bố cục như hộp Thiết lập của ZEXA: thanh danh mục bên trái, bên phải là tiêu đề mục
//! và các nhóm dòng (tên, mô tả ở trái; công tắc, thanh trượt ở phải). Mục Nhân vật và
//! Hiển thị có sân khấu với nhân vật sống ở trên cùng để thấy ngay thay đổi.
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
use gpui_component::{Disableable, TitleBar, h_flex, v_flex};
use image::{Frame, RgbaImage};
use miu_config::{
    Config, DISTANCE_RANGE, HIDE_AFTER, MAX_FPS, SIZE_RANGE, SOUND_GROUPS, SPEED_RANGE, THEMES,
    TOYS, TYPING_OPACITY_RANGE,
};
use miu_core::{ToyKind, Trick};
use miu_render::Appearance;
use smallvec::SmallVec;

mod editor;
pub(crate) use editor::bind_keys;

use crate::Hooks;
use crate::preview::{Portrait, portrait_of};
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
    Create,
    Display,
    Sound,
    Toys,
    System,
}

impl Tab {
    fn hint(self) -> &'static str {
        match self {
            Tab::Look => "Chọn bạn đồng hành, hoặc đặt tên để có một chú mèo riêng.",
            Tab::Create => "Tự phối loài, bộ lông, đôi mắt, phụ kiện và dáng người rồi lưu lại.",
            Tab::Display => "Cỡ, tốc độ và cách nhân vật đi theo con trỏ.",
            Tab::Sound => "Âm lượng và từng loại tiếng kêu.",
            Tab::Toys => "Để yên một lúc, nhân vật lấy đồ chơi ra chơi; động chuột là cất.",
            Tab::System => "Khởi động cùng hệ điều hành.",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Tab::Look => "Nhân vật",
            Tab::Create => "Tạo nhân vật",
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
    editor: editor::Editor,
    /// Đang là hộp nhỏ ở góc màn hình (tính lại mỗi lần vẽ theo bề rộng cửa sổ).
    compact: bool,
    /// Chỗ cũ của cửa sổ trước khi mở rộng cho trình tạo nhân vật.
    narrow: Option<gpui::Bounds<gpui::Pixels>>,
    /// Tiêu điểm của trình tạo, để phím tắt hoàn tác tới được.
    focus: gpui::FocusHandle,
    /// Nhóm đang lọc ở trang nhân vật; `None` là tất cả.
    char_group: Option<miu_render::Group>,
    /// Ô tìm nhân vật theo tên, loài hay câu giới thiệu.
    char_query: Entity<InputState>,
    /// Số thẻ đang hiện; "Xem thêm" mở thêm một đợt.
    char_limit: usize,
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
        let char_query = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Tìm theo tên hoặc loài, ví dụ: cáo, Mun")
        });
        subs.push(
            cx.subscribe_in(&char_query, window, |this, _, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.char_limit = CHAR_PAGE;
                    cx.notify();
                }
            }),
        );
        let saved = cfg.clone();
        let stage = cx.new(|cx| StageView::new(&cfg, window, cx));
        let editor = editor::Editor::new(window, cx);
        subs.extend(editor.subscribe(window, cx));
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
            editor,
            compact: true,
            narrow: None,
            focus: cx.focus_handle(),
            char_group: None,
            char_query,
            char_limit: CHAR_PAGE,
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

    /// Ảnh nhân vật ứng với tên: kiểu tự tạo trùng tên, nếu không thì theo tên.
    fn thumb(&mut self, name: &str) -> Option<Arc<RenderImage>> {
        let cfg = Config {
            name: name.to_string(),
            styles: self.cfg.styles.clone(),
            ..Config::default()
        };
        self.look_thumb(miu_render::appearance(&cfg))
    }

    /// Ảnh to cho thẻ nhân vật.
    fn card_thumb(&mut self, name: &str) -> Option<Arc<RenderImage>> {
        let cfg = Config {
            name: name.to_string(),
            styles: self.cfg.styles.clone(),
            ..Config::default()
        };
        self.scaled_thumb(miu_render::appearance(&cfg), 1.5)
    }

    /// Ảnh của một ngoại hình, vẽ một lần rồi giữ lại theo chính ngoại hình đó.
    fn look_thumb(&mut self, look: Appearance) -> Option<Arc<RenderImage>> {
        self.scaled_thumb(look, 1.0)
    }

    fn scaled_thumb(&mut self, look: Appearance, scale: f32) -> Option<Arc<RenderImage>> {
        let key = format!("{scale}:{look:?}");
        if let Some(t) = self.thumbs.get(&key) {
            return Some(t.clone());
        }
        // Trình tạo nhân vật sinh nhiều ảnh nháp; quá nhiều thì bỏ hết để vẽ lại.
        if self.thumbs.len() > 240 {
            self.thumbs.clear();
        }
        let t = to_image(&portrait_of(look, scale, 2))?;
        self.thumbs.insert(key, t.clone());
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

/// Cửa sổ hẹp hơn mức này thì dùng bố cục hộp nhỏ.
const COMPACT_BELOW: f32 = 720.0;

/// Bán kính nhóm dòng và sân khấu, theo ZEXA.
/// Nền nhạt của thẻ nhân vật: hồng, bạc hà, trời, bơ, đào, oải hương.
const CARD_BACKDROPS: [u32; 6] = [0xfbe4ea, 0xdcf1e8, 0xdfe9fa, 0xfaf0cf, 0xfde5d3, 0xebe3f7];

/// Nền sân khấu trong trình tạo nhân vật, cho khác hẳn trang chọn nhân vật.
const STUDIO_BACKDROP: u32 = 0xdcf1e8;

/// Số thẻ nhân vật hiện thêm mỗi lần bấm "Xem thêm".
const CHAR_PAGE: usize = 12;

const CARD_RADIUS: f32 = 12.0;

/// Một nút trong nhóm nút phân đoạn; `picked` là đang chọn.
fn seg(p: &Palette, id: &str, label: &str, picked: bool) -> Stateful<Div> {
    let soft = p.soft;
    div()
        .id(SharedString::from(format!("seg-{id}")))
        .h(px(28.))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(px(6.))
        .text_size(px(12.5))
        .when(picked, |d| {
            d.bg(hsla(p.accent))
                .text_color(hsla(p.on_accent))
                .font_weight(FontWeight::MEDIUM)
        })
        .when(!picked, |d| {
            d.text_color(hsla(p.text)).hover(move |s| s.bg(hsla(soft)))
        })
        .cursor_pointer()
        .child(label.to_string())
}

/// Rãnh chứa các nút phân đoạn.
fn seg_track(p: &Palette) -> Div {
    h_flex()
        .flex_wrap()
        .gap(px(2.))
        .p(px(3.))
        .rounded(px(8.))
        .bg(hsla(p.page))
        .border_1()
        .border_color(hsla(p.line))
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
        .border_2()
        .border_color(hsla(if picked { p.accent } else { p.card }))
        .bg(hsla(p.card))
        .text_color(hsla(p.text))
        .when(!picked, |d| {
            d.hover(move |s| s.bg(hsla(soft)).border_color(hsla(soft)))
        })
        .cursor_pointer()
}

/// Một nhóm dòng cài đặt có tiêu đề nhỏ phía trên.
fn group(p: &Palette, title: Option<&str>, rows: Vec<AnyElement>) -> Div {
    let mut card = v_flex()
        .rounded(px(CARD_RADIUS))
        .bg(hsla(p.card))
        .border_1()
        .border_color(hsla(p.line))
        .overflow_hidden();
    for (i, row) in rows.into_iter().enumerate() {
        card = card.child(
            div()
                .when(i > 0, |d| d.border_t_1().border_color(hsla(p.line)))
                .child(row),
        );
    }
    v_flex()
        .gap(px(8.))
        .children(title.map(|t| {
            div()
                .px(px(4.))
                .text_size(px(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(hsla(p.muted))
                .child(t.to_string())
        }))
        .child(card)
}

/// Dòng cài đặt: tên và mô tả bên trái, điều khiển bên phải.
fn row(p: &Palette, label: &str, hint: Option<&str>, control: impl IntoElement) -> AnyElement {
    // Cửa sổ hẹp thì điều khiển tự xuống dòng dưới tên.
    h_flex()
        .flex_wrap()
        .min_h(px(56.))
        .px(px(16.))
        .py(px(10.))
        .gap(px(16.))
        .items_center()
        .justify_between()
        .child(
            v_flex()
                .flex_1()
                .min_w(px(140.))
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .child(label.to_string()),
                )
                .children(hint.map(|h| {
                    div()
                        .text_size(px(12.))
                        .text_color(hsla(p.muted))
                        .child(h.to_string())
                })),
        )
        .child(control)
        .into_any_element()
}

/// Thanh trượt có số phần trăm đứng trước, rộng cố định cho các dòng thẳng hàng.
fn slider_control(
    p: &Palette,
    state: &Entity<SliderState>,
    value: f32,
    off: bool,
    width: f32,
) -> Div {
    h_flex()
        .w(px(width))
        .flex_none()
        .gap(px(12.))
        .items_center()
        .child(
            div()
                .w(px(40.))
                .text_size(px(12.5))
                .text_color(hsla(p.muted))
                .text_right()
                .child(percent(value)),
        )
        .child(div().flex_1().child(Slider::new(state).disabled(off)))
}

fn percent(v: f32) -> String {
    format!("{:.0}%", v * 100.0)
}

impl SettingsView {
    /// Chọn màu nhấn Gừng hoặc Trà xanh.
    fn accent_picker(&mut self, cx: &mut Context<Self>) -> Div {
        let p = self.pal();
        let mut themes = seg_track(p);
        for (id, label) in THEMES {
            themes = themes.child(
                seg(p, &format!("theme-{id}"), label, self.cfg.theme == id).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.cfg.theme = id.to_string();
                        this.save(cx);
                    },
                )),
            );
        }
        themes
    }

    fn tabs(&self) -> &'static [Tab] {
        if self.hooks.autostart_set.is_some() {
            &[
                Tab::Look,
                Tab::Create,
                Tab::Display,
                Tab::Sound,
                Tab::Toys,
                Tab::System,
            ]
        } else {
            &[Tab::Look, Tab::Create, Tab::Display, Tab::Sound, Tab::Toys]
        }
    }

    /// Bề rộng thanh trượt: hẹp lại khi cửa sổ là hộp nhỏ ở góc màn hình.
    fn slider_w(&self) -> f32 {
        if self.compact { 190.0 } else { 260.0 }
    }

    /// Thanh danh mục bên trái khi cửa sổ rộng.
    fn rail(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let mut nav = v_flex().gap(px(2.)).px(px(10.)).pt(px(12.));
        for &tab in self.tabs() {
            let on = self.tab == tab;
            let soft = p.soft;
            nav = nav.child(
                h_flex()
                    .id(SharedString::from(format!("tab-{}", tab.label())))
                    .h(px(36.))
                    .px(px(10.))
                    .gap(px(10.))
                    .items_center()
                    .rounded(px(8.))
                    .text_size(px(13.5))
                    .child(
                        div()
                            .w(px(3.))
                            .h(px(16.))
                            .rounded_full()
                            .when(on, |d| d.bg(hsla(p.accent))),
                    )
                    .child(tab.label())
                    .when(on, |d| d.bg(hsla(soft)).font_weight(FontWeight::MEDIUM))
                    .when(!on, |d| d.hover(move |s| s.bg(hsla(soft).opacity(0.6))))
                    .cursor_pointer()
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.open_tab(tab, window, cx)),
                    ),
            );
        }
        v_flex()
            .w(px(200.))
            .flex_none()
            .h_full()
            .bg(hsla(p.panel))
            .border_r_1()
            .border_color(hsla(p.line))
            .child(nav)
            .into_any_element()
    }

    /// Hàng tab trên cùng khi cửa sổ là hộp nhỏ; cuộn ngang được nếu không vừa.
    fn tab_strip(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let mut strip = h_flex()
            .id("tab-strip")
            .gap(px(2.))
            .px(px(10.))
            .overflow_x_scroll()
            .bg(hsla(p.panel))
            .border_b_1()
            .border_color(hsla(p.line));
        for &tab in self.tabs() {
            let on = self.tab == tab;
            let soft = p.soft;
            strip = strip.child(
                v_flex()
                    .id(SharedString::from(format!("strip-{}", tab.label())))
                    .flex_none()
                    .pt(px(9.))
                    .px(px(9.))
                    .gap(px(7.))
                    .items_center()
                    .text_size(px(13.))
                    .cursor_pointer()
                    .when(on, |d| d.font_weight(FontWeight::MEDIUM))
                    .when(!on, |d| {
                        d.text_color(hsla(p.muted))
                            .hover(move |s| s.bg(hsla(soft).opacity(0.6)))
                    })
                    .rounded_t(px(6.))
                    .child(tab.label())
                    .child(
                        div()
                            .h(px(3.))
                            .w_full()
                            .rounded_t(px(2.))
                            .when(on, |d| d.bg(hsla(p.accent))),
                    )
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.open_tab(tab, window, cx)),
                    ),
            );
        }
        strip.into_any_element()
    }

    /// Thanh tiêu đề tự vẽ: ảnh và tên nhân vật đang dùng; nút thu nhỏ, phóng to, đóng
    /// là của hệ điều hành (trên Windows rê vào nút phóng to có khung xếp cửa sổ).
    fn title_bar(&mut self) -> AnyElement {
        let p = self.pal();
        let current = self.cfg.name.trim().to_string();
        let icon = self.thumb(&current).or_else(|| self.thumb("Miu"));
        let look = miu_render::appearance(&self.cfg);
        let who = if current.is_empty() {
            "Miu".to_string()
        } else {
            current
        };
        TitleBar::new()
            .bg(hsla(p.panel))
            .border_b_1()
            .border_color(hsla(p.line))
            .child(
                h_flex()
                    .gap(px(8.))
                    .items_center()
                    .child(
                        div()
                            .size(px(22.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .children(
                                icon.map(|im| img(im).size(px(22.)).object_fit(ObjectFit::Contain)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("MiuDesk"),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(hsla(p.muted))
                            .truncate()
                            .child(format!("{who} · {}", look.species.name().to_lowercase())),
                    ),
            )
            .into_any_element()
    }

    /// Sân khấu có nhân vật sống và các động tác để thử.
    fn stage_card(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let stage = self.stage.clone();
        let mut tricks = seg_track(p).justify_center();
        tricks =
            tricks
                .child(seg(p, "walk", "Đi dạo", false).on_click(
                    cx.listener(|this, _, _, cx| this.stage.update(cx, |s, _| s.walk())),
                ));
        // Chỉ hiện động tác hợp loài: gấu không nhảy cẫng, thỏ không đuổi đuôi.
        let cfg = stage.read(cx).config().clone();
        let look = if self.tab == Tab::Create {
            Appearance::from_style(&self.editor.draft)
        } else {
            miu_render::appearance(&self.cfg)
        };
        for trick in Trick::ALL.into_iter().filter(|t| t.available(&cfg)) {
            // Nút ăn gọi theo món của loài: "Ăn cá", "Gặm xương"...
            let label = match trick {
                Trick::Eat => look.species.food().action_label(),
                _ => trick.label(),
            };
            tricks = tricks.child(seg(p, trick.label(), label, false).on_click(
                cx.listener(move |this, _, _, cx| this.stage.update(cx, |s, _| s.perform(trick))),
            ));
        }
        v_flex()
            .items_center()
            .gap(px(10.))
            .p(px(if self.compact { 10. } else { 16. }))
            .rounded(px(CARD_RADIUS))
            .bg(hsla(if self.tab == Tab::Create {
                STUDIO_BACKDROP
            } else {
                p.card
            }))
            .border_1()
            .border_color(hsla(p.line))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(hsla(p.muted))
                    .child(format!("{} · kéo để xoay", look.describe())),
            )
            .child(stage)
            .child(tricks)
            .child(
                seg_track(p).child(seg(p, "reset-view", "Đặt lại góc nhìn", false).on_click(
                    cx.listener(|this, _, _, cx| this.stage.update(cx, |s, cx| s.reset_view(cx))),
                )),
            )
            .into_any_element()
    }

    fn page_body(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        match self.tab {
            Tab::Look => vec![self.stage_card(cx), self.name_group(), self.characters(cx)],
            Tab::Create => self.editor_body(cx),
            Tab::Display => vec![
                self.stage_card(cx),
                self.display_group(cx),
                self.calm_group(cx),
                self.look_group(cx),
            ],
            Tab::Sound => vec![self.sound_group(cx), self.sound_groups(cx)],
            Tab::Toys => vec![self.toys(cx)],
            Tab::System => vec![self.system_group(cx)],
        }
    }

    fn look_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let picker = self.accent_picker(cx);
        group(
            p,
            Some("Cửa sổ cài đặt"),
            vec![row(
                p,
                "Màu nhấn",
                Some("Màu của mục đang chọn, công tắc, thanh trượt."),
                picker,
            )],
        )
        .into_any_element()
    }

    fn name_group(&mut self) -> AnyElement {
        let p = self.pal();
        group(
            p,
            None,
            vec![row(
                p,
                "Tên nhân vật",
                Some("Tên trong danh sách cho đúng nhân vật đó; tên khác cho một bộ lông riêng."),
                div().w(px(220.)).child(Input::new(&self.name)),
            )],
        )
        .into_any_element()
    }

    fn display_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let mut fps = seg_track(p);
        for rate in MAX_FPS {
            fps = fps.child(
                seg(
                    p,
                    &format!("fps-{rate}"),
                    &rate.to_string(),
                    self.cfg.max_fps == rate,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cfg.max_fps = rate;
                    this.save(cx);
                })),
            );
        }
        group(
            p,
            Some("Kích thước và chuyển động"),
            vec![
                row(
                    p,
                    "Kích thước",
                    None,
                    slider_control(p, &self.size, self.cfg.size, false, self.slider_w()),
                ),
                row(
                    p,
                    "Tốc độ chạy",
                    None,
                    slider_control(p, &self.speed, self.cfg.speed, false, self.slider_w()),
                ),
                row(
                    p,
                    "Khoảng cách tới con trỏ",
                    Some("Xa hơn thì nhân vật đứng chờ cách con trỏ một quãng."),
                    slider_control(p, &self.distance, self.cfg.distance, false, self.slider_w()),
                ),
                row(
                    p,
                    "Nhường chỗ cho con trỏ",
                    Some("Để con trỏ yên trên nhân vật một lúc, nó bước sang bên."),
                    Switch::new("polite")
                        .checked(self.cfg.polite)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.cfg.polite = *on;
                            this.save(cx);
                        })),
                ),
                row(
                    p,
                    "Nhịp khung hình tối đa",
                    Some("Thấp hơn thì nhẹ máy hơn."),
                    fps,
                ),
            ],
        )
        .into_any_element()
    }

    fn calm_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let mut hide = seg_track(p);
        for (secs, label) in HIDE_AFTER {
            hide = hide.child(
                seg(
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
        group(
            p,
            Some("Khi bạn đang làm việc"),
            vec![
                row(
                    p,
                    "Độ rõ khi gõ phím",
                    Some("Nhân vật mờ đi để không che chữ."),
                    slider_control(
                        p,
                        &self.typing,
                        self.cfg.typing_opacity,
                        false,
                        self.slider_w(),
                    ),
                ),
                row(p, "Tự ẩn khi để yên", None, hide),
            ],
        )
        .into_any_element()
    }

    fn sound_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let muted = self.cfg.muted;
        group(
            p,
            None,
            vec![
                row(
                    p,
                    "Tắt tiếng",
                    None,
                    Switch::new("muted").checked(muted).on_click(cx.listener(
                        |this, on: &bool, _, cx| {
                            this.cfg.muted = *on;
                            this.save(cx);
                        },
                    )),
                ),
                row(
                    p,
                    "Âm lượng",
                    None,
                    slider_control(p, &self.volume, self.cfg.volume, muted, self.slider_w()),
                ),
            ],
        )
        .into_any_element()
    }

    /// Bật tắt riêng từng nhóm tiếng, như chỉ giữ tiếng gừ gừ.
    fn sound_groups(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let muted = self.cfg.muted;
        let rows = SOUND_GROUPS
            .into_iter()
            .map(|(id, label)| {
                row(
                    p,
                    label,
                    None,
                    Switch::new(SharedString::from(format!("sound-{id}")))
                        .checked(self.cfg.sound_on(id))
                        .disabled(muted)
                        .on_click(cx.listener(move |this, on: &bool, _, cx| {
                            this.cfg.set_sound(id, *on);
                            this.save(cx);
                        })),
                )
            })
            .collect();
        group(p, Some("Từng loại tiếng"), rows).into_any_element()
    }

    fn system_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        group(
            p,
            None,
            vec![row(
                p,
                "Chạy MiuDesk cùng Windows",
                Some("Nhân vật có mặt ngay khi bạn đăng nhập."),
                Switch::new("autostart")
                    .checked(self.cfg.autostart)
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.cfg.autostart = *on;
                        this.save(cx);
                    })),
            )],
        )
        .into_any_element()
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
                    .border_color(hsla(p.muted))
                    .into_any_element(),
            };
            grid = grid.child(
                tile(p, format!("toy-{id}"), picked)
                    .w(px(134.))
                    .h(px(88.))
                    .justify_center()
                    .child(div().h(px(46.)).flex().items_center().child(art))
                    .child(div().text_size(px(12.)).child(label))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.cfg.toy = id.to_string();
                        this.save(cx);
                    })),
            );
        }
        grid.into_any_element()
    }

    /// Trang nhân vật: hàng lọc theo nhóm rồi lưới thẻ (ảnh, tên, loài, lời giới thiệu).
    fn characters(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let current = self.cfg.name.trim().to_lowercase();
        let roster = Appearance::roster();
        let total = roster.len();
        let query = fold(self.char_query.read(cx).value().trim());
        let found: Vec<_> = roster
            .into_iter()
            .filter(|c| query.is_empty() || matches_query(c, &query))
            .collect();
        let count = |g: Option<miu_render::Group>| {
            found
                .iter()
                .filter(|c| g.is_none_or(|g| g == c.group))
                .count()
        };
        let filter = self.char_group;
        let shown: Vec<_> = found
            .iter()
            .filter(|c| filter.is_none_or(|g| g == c.group))
            .cloned()
            .collect();
        let hidden = shown.len().saturating_sub(self.char_limit);
        let mut grid = div().flex().flex_wrap().gap(px(12.));
        for c in shown.iter().take(self.char_limit).cloned() {
            let picked = current == c.name.to_lowercase();
            grid = grid.child(self.character_card(p, c, picked, cx));
        }
        let mut chips = seg_track(p).flex_wrap().child(
            seg(
                p,
                "group-all",
                &format!("Tất cả {}", count(None)),
                self.char_group.is_none(),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.char_group = None;
                this.char_limit = CHAR_PAGE;
                cx.notify();
            })),
        );
        for g in miu_render::Group::ALL {
            chips = chips.child(
                seg(
                    p,
                    &format!("group-{g:?}"),
                    &format!("{} {}", g.name(), count(Some(g))),
                    self.char_group == Some(g),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.char_group = Some(g);
                    this.char_limit = CHAR_PAGE;
                    cx.notify();
                })),
            );
        }
        let footer =
            h_flex()
                .justify_center()
                .items_center()
                .gap(px(12.))
                .pt(px(4.))
                .child(div().text_size(px(12.5)).text_color(hsla(p.muted)).child(
                    if shown.is_empty() {
                        "Không có nhân vật nào khớp. Thử tên khác, hoặc tên loài như \"gấu\"."
                            .to_string()
                    } else {
                        format!("Đang hiện {} / {}", shown.len() - hidden, shown.len())
                    },
                ))
                .when(hidden > 0, |d| {
                    d.child(
                        seg_track(p).child(
                            seg(
                                p,
                                "more",
                                &format!("Xem thêm +{}", hidden.min(CHAR_PAGE)),
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.char_limit += CHAR_PAGE;
                                cx.notify();
                            })),
                        ),
                    )
                });
        v_flex()
            .gap(px(10.))
            .child(
                h_flex()
                    .px(px(4.))
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("Nhân vật dựng sẵn · {total}")),
                    )
                    .child(
                        seg_track(p).child(seg(p, "surprise", "Ngẫu nhiên", false).on_click(
                            cx.listener(|this, _, window, cx| this.surprise(window, cx)),
                        )),
                    ),
            )
            .child(Input::new(&self.char_query).cleanable(true))
            .child(chips)
            .child(grid)
            .child(footer)
            .into_any_element()
    }

    /// Một thẻ nhân vật: nền màu nhạt có ảnh to ở trên, tên, loài và một câu giới thiệu ở
    /// dưới. Mỗi nhân vật giữ một màu nền cố định theo tên để lưới đỡ đơn điệu.
    fn character_card(
        &mut self,
        p: &Palette,
        c: miu_render::Character,
        picked: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = c.name;
        let thumb = self.card_thumb(name);
        let backdrop =
            CARD_BACKDROPS[name.bytes().map(usize::from).sum::<usize>() % CARD_BACKDROPS.len()];
        let width = if self.compact { 190. } else { 208. };
        let (accent, line, soft) = (p.accent, p.line, p.soft);
        v_flex()
            .id(SharedString::from(format!("char-{name}")))
            .w(px(width))
            .rounded(px(14.))
            .overflow_hidden()
            .bg(hsla(p.card))
            .border_2()
            .border_color(hsla(if picked { accent } else { line }))
            .when(!picked, move |d| {
                d.hover(move |s| s.border_color(hsla(soft)))
            })
            .cursor_pointer()
            .child(
                div()
                    .h(px(122.))
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(hsla(backdrop))
                    .children(thumb.map(|im| {
                        img(im)
                            .max_h(px(112.))
                            .max_w(px(width - 24.))
                            .object_fit(ObjectFit::Contain)
                    })),
            )
            .child(
                v_flex()
                    .gap(px(3.))
                    .px(px(12.))
                    .pt(px(9.))
                    .pb(px(11.))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_baseline()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(14.5))
                                    .font_weight(FontWeight::BOLD)
                                    .truncate()
                                    .child(name),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(px(11.5))
                                    .text_color(hsla(p.muted))
                                    .child(c.look.species.name()),
                            ),
                    )
                    .child(
                        div()
                            .h(px(32.))
                            .overflow_hidden()
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(hsla(p.muted))
                            .child(c.note),
                    ),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.pick_name(name, window, cx);
            }))
            .into_any_element()
    }

    /// Tiêu đề mục, nội dung cuộn được, dòng trạng thái và nút đặt lại ở dưới.
    fn page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let body = self.page_body(cx);
        let pad = if self.compact { 14. } else { 28. };
        v_flex()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .child(
                v_flex()
                    .id("page")
                    .flex_1()
                    .overflow_y_scroll()
                    .px(px(pad))
                    .pt(px(if self.compact { 16. } else { 22. }))
                    .pb(px(20.))
                    .gap(px(18.))
                    .child(
                        v_flex()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(if self.compact { 17. } else { 20. }))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.tab.label()),
                            )
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(hsla(p.muted))
                                    .child(self.tab.hint()),
                            ),
                    )
                    .children(body),
            )
            .child(
                h_flex()
                    .h(px(52.))
                    .px(px(pad))
                    .justify_between()
                    .items_center()
                    .border_t_1()
                    .border_color(hsla(p.line))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(hsla(p.muted))
                            .children(self.status.clone()),
                    )
                    .child(
                        seg_track(p).child(
                            seg(p, "reset", "Đặt lại mặc định", false).on_click(
                                cx.listener(|this, _, window, cx| this.reset(window, cx)),
                            ),
                        ),
                    ),
            )
            .into_any_element()
    }
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.pal();
        // Hộp nhỏ ở góc thì tab nằm trên cùng; phóng to hay kéo rộng thì có thanh bên trái.
        self.compact = window.viewport_size().width < px(COMPACT_BELOW);
        let title = self.title_bar();
        let page = self.page(cx);
        let body = if self.compact {
            let strip = self.tab_strip(cx);
            v_flex()
                .flex_1()
                .min_h(px(0.))
                .child(strip)
                .child(page)
                .into_any_element()
        } else {
            let rail = self.rail(cx);
            h_flex()
                .flex_1()
                .min_h(px(0.))
                .child(rail)
                .child(page)
                .into_any_element()
        };
        let root = v_flex()
            .size_full()
            .bg(hsla(p.page))
            .text_color(hsla(p.text))
            .child(title)
            .child(body);
        self.studio_keys(root, cx)
    }
}

/// Chữ thường, bỏ dấu tiếng Việt, để tìm "ca" ra cả "Cáo" lẫn "Cá".
fn fold(s: &str) -> String {
    const FROM: &str = "àáạảãâầấậẩẫăằắặẳẵèéẹẻẽêềếệểễìíịỉĩòóọỏõôồốộổỗơờớợởỡùúụủũưừứựửữỳýỵỷỹđ";
    const TO: &str = "aaaaaaaaaaaaaaaaaeeeeeeeeeeeiiiiiooooooooooooooooouuuuuuuuuuuyyyyyd";
    s.to_lowercase()
        .chars()
        .map(|ch| {
            FROM.chars()
                .position(|f| f == ch)
                .and_then(|i| TO.chars().nth(i))
                .unwrap_or(ch)
        })
        .collect()
}

fn matches_query(c: &miu_render::Character, query: &str) -> bool {
    [c.name, c.look.species.name(), c.group.name(), c.note]
        .iter()
        .any(|t| fold(t).contains(query))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_drops_vietnamese_marks() {
        assert_eq!(fold("Gấu Trúc Đỏ"), "gau truc do");
        assert_eq!(fold("Ưởng Ộ Ễ Ỹ"), "uong o e y");
    }

    #[test]
    fn search_finds_by_species_without_marks() {
        let roster = Appearance::roster();
        let foxes: Vec<_> = roster.iter().filter(|c| matches_query(c, "cao")).collect();
        assert!(!foxes.is_empty());
        assert!(roster.iter().any(|c| matches_query(c, &fold(c.name))));
        assert!(!roster.iter().any(|c| matches_query(c, "khongcoaiten")));
    }
}
