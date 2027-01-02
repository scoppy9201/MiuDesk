//! Mục "Tạo nhân vật": phối loài, kiểu lông, màu, mắt, phụ kiện và dáng người trên một
//! bản nháp, xem ngay trên sân khấu, đặt tên rồi lưu vào `styles` của cấu hình.
//!
//! Bản nháp không ghi tệp cho tới khi bấm Lưu; rời mục này thì sân khấu quay về nhân vật
//! đang dùng.

use gpui::prelude::*;
use gpui::{
    AnyElement, Context, Div, Entity, FontWeight, ObjectFit, SharedString, Window, div, img, px,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::slider::{Slider, SliderEvent, SliderState};
use gpui_component::switch::Switch;
use gpui_component::{h_flex, v_flex};
use miu_config::MAX_STYLES;
use miu_render::{
    Accessory, Appearance, EDGE_PAPER, EDGE_RANGE, EYE_SWATCHES, FUR_SWATCHES, Pattern, Rgb,
    SAYS_MAX, SHAPE_RANGE, Species, Style, TRIM_SWATCHES,
};
use std::time::{Duration, Instant};

use super::{CARD_RADIUS, SettingsView, Tab, group, row, seg, seg_track, tile};
use crate::theme::{Palette, hsla};
use miu_render::{to_saved, to_style};

/// Màu nào của bản nháp đang được chọn.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Paint {
    Fur,
    Trim,
    Eye,
    OddEye,
    Accessory,
    Edge,
}

/// Màu viền sticker: giấy trắng, kem, vài màu kẹo và mực.
const EDGE_SWATCHES: [(&str, Rgb); 8] = [
    ("giấy trắng", EDGE_PAPER),
    ("kem", [250, 236, 210]),
    ("hồng", [255, 214, 226]),
    ("vàng", [255, 234, 160]),
    ("xanh bạc hà", [196, 240, 222]),
    ("xanh trời", [200, 224, 255]),
    ("tím nhạt", [226, 212, 255]),
    ("mực", [46, 44, 54]),
];

/// Các nhóm chỉnh trong trình tạo nhân vật.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    Coat,
    Face,
    Shape,
    Extras,
    Sticker,
    Cursor,
}

impl Section {
    const ALL: [Section; 6] = [
        Section::Coat,
        Section::Face,
        Section::Shape,
        Section::Extras,
        Section::Sticker,
        Section::Cursor,
    ];

    fn label(self) -> &'static str {
        match self {
            Section::Coat => "Bộ lông",
            Section::Face => "Khuôn mặt",
            Section::Shape => "Dáng người",
            Section::Extras => "Phụ kiện",
            Section::Sticker => "Sticker",
            Section::Cursor => "Con trỏ",
        }
    }
}

/// Số bước hoàn tác giữ lại.
const HISTORY: usize = 60;
/// Các thay đổi sát nhau hơn khoảng này (kéo thanh trượt) gộp thành một bước hoàn tác.
const MERGE_WITHIN: Duration = Duration::from_millis(600);

/// Bốn thanh dáng người, theo thứ tự trong `Editor::shape`.
const SHAPES: [(&str, &str); 4] = [
    ("Mũm mĩm", "Thân gầy hay tròn trịa."),
    ("Cỡ tai", ""),
    ("Cỡ mắt", ""),
    ("Độ dài đuôi", ""),
];

/// Trạng thái riêng của trình tạo nhân vật.
pub(super) struct Editor {
    pub draft: Style,
    /// Màu phụ còn tự theo kiểu lông và màu lông (người dùng chưa chọn tay).
    trim_auto: bool,
    /// Tên kiểu đang sửa, để biết bấm Lưu là thay kiểu cũ.
    editing: Option<String>,
    name: Entity<InputState>,
    hex: Entity<InputState>,
    shape: [Entity<SliderState>; 4],
    /// Thanh độ dày viền sticker.
    edge: Entity<SliderState>,
    /// Ô câu nói khi được vuốt ve.
    says: Entity<InputState>,
    section: Section,
    /// Bản nháp đang hiện trên sân khấu, để biết lần đổi sau khác gì.
    shown: Style,
    undo: Vec<Style>,
    redo: Vec<Style>,
    last_change: Option<Instant>,
}

fn hex_of(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// Đọc "#rrggbb" hoặc "rrggbb".
fn parse_hex(s: &str) -> Option<Rgb> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 || !s.is_ascii() {
        return None;
    }
    let ch = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
    Some([ch(0)?, ch(2)?, ch(4)?])
}

fn rgb_hsla(c: Rgb) -> gpui::Hsla {
    hsla(u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2]))
}

/// Số giả ngẫu nhiên nhỏ cho nút Ngẫu nhiên.
struct Dice(u64);

impl Dice {
    fn now() -> Self {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        Dice(t | 1)
    }

    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[((self.next() * items.len() as f32) as usize).min(items.len() - 1)]
    }
}

impl Editor {
    pub fn new(window: &mut Window, cx: &mut Context<SettingsView>) -> Self {
        let draft = Style::default();
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("Tên nhân vật mới"));
        let hex = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("#f6a656")
                .default_value(hex_of(draft.fur))
        });
        let values = [
            draft.chubby,
            draft.ear_size,
            draft.eye_size,
            draft.tail_length,
        ];
        let shape = values.map(|v| {
            cx.new(|_| {
                SliderState::new()
                    .min(SHAPE_RANGE.0)
                    .max(SHAPE_RANGE.1)
                    .step(0.01)
                    .default_value(v)
            })
        });
        let edge = cx.new(|_| {
            SliderState::new()
                .min(EDGE_RANGE.0)
                .max(EDGE_RANGE.1)
                .step(0.05)
                .default_value(draft.edge)
        });
        let says = cx.new(|cx| InputState::new(window, cx).placeholder("Meo!"));
        Self {
            edge,
            says,
            draft: draft.clone(),
            trim_auto: true,
            editing: None,
            name,
            hex,
            shape,
            section: Section::Coat,
            shown: draft,
            undo: Vec::new(),
            redo: Vec::new(),
            last_change: None,
        }
    }

    /// Ghi bản nháp vừa đổi vào lịch sử hoàn tác.
    fn record(&mut self) {
        if self.draft == self.shown {
            return;
        }
        let now = Instant::now();
        let merge = self
            .last_change
            .is_some_and(|t| now.duration_since(t) < MERGE_WITHIN);
        if !merge {
            self.undo.push(self.shown.clone());
            if self.undo.len() > HISTORY {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.last_change = Some(now);
        self.shown = self.draft.clone();
    }

    /// Theo dõi ô mã màu và bốn thanh dáng người.
    pub fn subscribe(
        &self,
        window: &mut Window,
        cx: &mut Context<SettingsView>,
    ) -> Vec<gpui::Subscription> {
        let mut subs =
            vec![
                cx.subscribe_in(&self.hex, window, |this, input, ev: &InputEvent, _, cx| {
                    if matches!(ev, InputEvent::Change)
                        && let Some(c) = parse_hex(&input.read(cx).value())
                        && c != this.editor.draft.fur
                    {
                        this.editor.draft.fur = c;
                        this.editor.follow_fur();
                        this.show_draft(cx);
                    }
                }),
            ];
        for (i, state) in self.shape.iter().enumerate() {
            subs.push(cx.subscribe(state, move |this, _, ev: &SliderEvent, cx| {
                let v = match ev {
                    SliderEvent::Change(v) | SliderEvent::Release(v) => v.start(),
                };
                let d = &mut this.editor.draft;
                *[
                    &mut d.chubby,
                    &mut d.ear_size,
                    &mut d.eye_size,
                    &mut d.tail_length,
                ][i] = v;
                this.show_draft(cx);
            }));
        }
        subs.push(cx.subscribe(&self.edge, |this, _, ev: &SliderEvent, cx| {
            let v = match ev {
                SliderEvent::Change(v) | SliderEvent::Release(v) => v.start(),
            };
            this.editor.draft.edge = v;
            this.show_draft(cx);
        }));
        subs.push(
            cx.subscribe_in(&self.says, window, |this, input, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    let text: String = input.read(cx).value().chars().take(SAYS_MAX).collect();
                    if text != this.editor.draft.says {
                        this.editor.draft.says = text;
                        this.show_draft(cx);
                    }
                }
            }),
        );
        subs
    }

    /// Màu phụ tự động đi theo màu lông và kiểu lông.
    fn follow_fur(&mut self) {
        if self.trim_auto {
            self.draft.trim = Style::default_trim(self.draft.pattern, self.draft.fur);
        }
    }

    /// Đưa một kiểu vào bản nháp, cập nhật ô nhập và thanh trượt.
    fn load(
        &mut self,
        style: Style,
        name: Option<String>,
        window: &mut Window,
        cx: &mut Context<SettingsView>,
    ) {
        self.restore(style, window, cx);
        let label = name.clone().unwrap_or_default();
        self.name.update(cx, |s, cx| s.set_value(label, window, cx));
        self.editing = name;
    }

    /// Đưa một kiểu vào bản nháp và các ô điều khiển, giữ nguyên tên đang sửa.
    fn restore(&mut self, style: Style, window: &mut Window, cx: &mut Context<SettingsView>) {
        let values = [
            style.chubby,
            style.ear_size,
            style.eye_size,
            style.tail_length,
        ];
        for (state, v) in self.shape.iter().zip(values) {
            state.update(cx, |s, cx| s.set_value(v, window, cx));
        }
        let fur = hex_of(style.fur);
        self.hex.update(cx, |s, cx| s.set_value(fur, window, cx));
        let edge = style.edge;
        self.edge.update(cx, |s, cx| s.set_value(edge, window, cx));
        let says = style.says.clone();
        self.says.update(cx, |s, cx| s.set_value(says, window, cx));
        self.draft = style;
        self.trim_auto = false;
    }
}

/// Một ô màu tròn; đang chọn thì có vòng màu nhấn bao ngoài.
fn swatch(p: &Palette, id: String, color: Rgb, picked: bool) -> gpui::Stateful<Div> {
    div()
        .id(SharedString::from(id))
        .size(px(30.))
        .p(px(3.))
        .rounded_full()
        .border_2()
        .border_color(hsla(if picked { p.accent } else { p.card }))
        .cursor_pointer()
        .child(
            div()
                .size_full()
                .rounded_full()
                .bg(rgb_hsla(color))
                .border_1()
                .border_color(hsla(p.line)),
        )
}

impl SettingsView {
    /// Cho sân khấu vẽ bản nháp.
    pub(super) fn show_draft(&mut self, cx: &mut Context<Self>) {
        self.editor.record();
        let look = Appearance::from_style(&self.editor.draft);
        let cfg = self.cfg.clone();
        let says = self.editor.draft.says.clone();
        self.stage.update(cx, |s, cx| {
            s.set_says(says);
            s.show(&cfg, look, cx)
        });
        cx.notify();
    }

    /// Phím tắt của trình tạo: Ctrl+Z hoàn tác, Ctrl+Y hoặc Ctrl+Shift+Z làm lại.
    /// Đang gõ trong ô tên thì ô tên nhận phím trước, hoàn tác chữ như thường.
    pub(super) fn studio_keys(&self, root: gpui::Div, cx: &mut Context<Self>) -> gpui::Div {
        if self.tab != Tab::Create {
            return root;
        }
        root.key_context(STUDIO_KEYS)
            .track_focus(&self.focus)
            .on_action(
                cx.listener(|this, _: &Undo, window, cx| this.step_history(true, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &Redo, window, cx| this.step_history(false, window, cx)),
            )
    }

    /// Đổi mục: vào trình tạo thì sân khấu vẽ bản nháp, rời đi thì về nhân vật đang dùng.
    pub(super) fn open_tab(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        let was = self.tab;
        self.tab = tab;
        self.fit_window(window, cx);
        if tab == Tab::Create {
            // Giữ tiêu điểm trong trình tạo để phím tắt hoàn tác tới được.
            window.focus(&self.focus, cx);
            self.show_draft(cx);
        } else if was == Tab::Create {
            let cfg = self.cfg.clone();
            self.stage.update(cx, |s, cx| s.configure(&cfg, cx));
        }
        cx.notify();
    }

    /// Trình tạo cần chỗ rộng: mở to cửa sổ khi vào, trả về cỡ cũ khi rời đi.
    fn fit_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use crate::place;
        if self.tab == Tab::Create {
            let now = window.bounds();
            if self.narrow.is_some() || now.size.width >= place::STUDIO.width * 0.9 {
                return;
            }
            if let Some(area) = place::work_area(window, cx) {
                self.narrow = Some(now);
                place::move_to(window, place::grown(now, place::STUDIO, area));
            }
        } else if let Some(old) = self.narrow.take() {
            place::move_to(window, old);
        }
    }

    fn paint(&mut self, which: Paint, c: Rgb, window: &mut Window, cx: &mut Context<Self>) {
        let e = &mut self.editor;
        match which {
            Paint::Fur => {
                e.draft.fur = c;
                e.follow_fur();
                let hex = hex_of(c);
                e.hex.update(cx, |s, cx| s.set_value(hex, window, cx));
            }
            Paint::Trim => {
                e.draft.trim = c;
                e.trim_auto = false;
            }
            Paint::Eye => e.draft.eye = c,
            Paint::OddEye => e.draft.odd_eye = Some(c),
            Paint::Accessory => e.draft.accessory_color = c,
            Paint::Edge => e.draft.edge_color = c,
        }
        self.show_draft(cx);
    }

    fn palette_row(
        &mut self,
        which: Paint,
        list: &[(&'static str, Rgb)],
        current: Rgb,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = self.pal();
        let mut wrap = h_flex().flex_wrap().gap(px(4.));
        for &(name, c) in list {
            let tip = name.to_string();
            wrap = wrap.child(
                swatch(p, format!("sw-{}-{name}", which as u8), c, c == current)
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.paint(which, c, window, cx)),
                    )
                    .tooltip(move |window, cx| {
                        gpui_component::tooltip::Tooltip::new(tip.clone()).build(window, cx)
                    }),
            );
        }
        wrap
    }

    /// Chọn loài: mỗi ô là bộ lông khởi đầu của loài đó; bấm vào là lấy bộ lông ấy làm
    /// nền, giữ phụ kiện đang chọn.
    fn species_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let compact = self.compact;
        // Ô cố định bề rộng, xuống dòng theo bề rộng cửa sổ.
        let mut grid = h_flex().flex_wrap().gap(px(6.));
        for species in Species::ALL {
            let thumb = self.look_thumb(Appearance::from_style(&starter(species)));
            let picked = self.editor.draft.species == species;
            grid = grid.child(
                tile(p, format!("species-{}", species.id()), picked)
                    .w(px(if compact { 92. } else { 100. }))
                    .h(px(96.))
                    .child(
                        div()
                            .h(px(64.))
                            .flex()
                            .items_end()
                            .justify_center()
                            .children(thumb.map(|im| {
                                img(im)
                                    .max_h(px(62.))
                                    .max_w(px(78.))
                                    .object_fit(ObjectFit::Contain)
                            })),
                    )
                    .child(div().text_size(px(12.)).child(short_name(species)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let d = &this.editor.draft;
                        let style = Style {
                            accessory: d.accessory,
                            accessory_color: d.accessory_color,
                            ..starter(species)
                        };
                        let name = this.editor.editing.clone();
                        this.editor.load(style, name, window, cx);
                        this.show_draft(cx);
                        // Vừa đổi loài thì khoe ngay động tác đặc trưng của loài đó.
                        this.stage.update(cx, |s, _| {
                            if let Some(t) = signature(s.config()) {
                                s.perform(t);
                            }
                        });
                    })),
            );
        }
        v_flex()
            .gap(px(8.))
            .child(section_title(p, "Loài"))
            .child(grid)
            .into_any_element()
    }

    fn coat_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let d = self.editor.draft.clone();
        let mut patterns = seg_track(p);
        for pattern in Pattern::ALL {
            patterns = patterns.child(
                seg(
                    p,
                    &format!("pattern-{}", pattern.id()),
                    pattern.name(),
                    d.pattern == pattern,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let e = &mut this.editor;
                    e.draft.pattern = pattern;
                    // Đổi kiểu lông thì màu phụ về mặc định của kiểu mới.
                    e.trim_auto = true;
                    e.follow_fur();
                    this.show_draft(cx);
                })),
            );
        }
        let fur = self.palette_row(Paint::Fur, &FUR_SWATCHES, d.fur, cx);
        let mut rows = vec![
            row(p, "Kiểu lông", None, patterns),
            stacked(
                p,
                "Màu lông",
                "Màu bóng, bụng và viền tự suy ra từ màu này.",
                h_flex()
                    .gap(px(12.))
                    .items_center()
                    .flex_wrap()
                    .child(fur)
                    .child(div().w(px(110.)).child(Input::new(&self.editor.hex))),
            ),
        ];
        if let Some(label) = d.pattern.trim_label() {
            let trim = self.palette_row(Paint::Trim, &TRIM_SWATCHES, d.trim, cx);
            rows.push(stacked(p, label, "", trim));
        }
        group(p, Some("Bộ lông"), rows).into_any_element()
    }

    fn eyes_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let d = self.editor.draft.clone();
        let eye = self.palette_row(Paint::Eye, &EYE_SWATCHES, d.eye, cx);
        let mut rows = vec![
            stacked(p, "Màu mắt", "", eye),
            row(
                p,
                "Hai mắt khác màu",
                Some("Mắt trái một màu riêng, như mèo \"mắt âm dương\"."),
                Switch::new("odd-eye")
                    .checked(d.odd_eye.is_some())
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        let d = &mut this.editor.draft;
                        d.odd_eye = on.then(|| {
                            // Mặc định chọn màu khác hẳn mắt phải.
                            EYE_SWATCHES
                                .iter()
                                .map(|e| e.1)
                                .find(|c| *c != d.eye && *c != EYE_SWATCHES[0].1)
                                .unwrap_or(EYE_SWATCHES[1].1)
                        });
                        this.show_draft(cx);
                    })),
            ),
        ];
        if let Some(odd) = d.odd_eye {
            let list = self.palette_row(Paint::OddEye, &EYE_SWATCHES, odd, cx);
            rows.push(stacked(p, "Màu mắt trái", "", list));
        }
        group(p, Some("Đôi mắt"), rows).into_any_element()
    }

    fn accessory_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let d = self.editor.draft.clone();
        let mut kinds = seg_track(p);
        for a in Accessory::ALL {
            kinds = kinds.child(
                seg(p, &format!("acc-{}", a.id()), a.name(), d.accessory == a).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.editor.draft.accessory = a;
                        this.show_draft(cx);
                    }),
                ),
            );
        }
        let mut rows = vec![row(p, "Đeo", None, kinds)];
        if d.accessory != Accessory::None {
            let colors = self.palette_row(Paint::Accessory, &TRIM_SWATCHES, d.accessory_color, cx);
            rows.push(stacked(p, "Màu phụ kiện", "", colors));
        }
        group(p, Some("Phụ kiện"), rows).into_any_element()
    }

    /// Viền sticker quanh nhân vật và câu nói khi được vuốt ve.
    fn sticker_group(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let d = self.editor.draft.clone();
        let width = h_flex()
            .w(px(self.slider_w()))
            .flex_none()
            .gap(px(12.))
            .items_center()
            .child(
                div()
                    .w(px(40.))
                    .text_size(px(12.5))
                    .text_color(hsla(p.muted))
                    .text_right()
                    .child(format!("{:.2}", d.edge)),
            )
            .child(div().flex_1().child(Slider::new(&self.editor.edge)));
        let colors = self.palette_row(Paint::Edge, &EDGE_SWATCHES, d.edge_color, cx);
        let says = div()
            .w(px(self.slider_w()))
            .child(Input::new(&self.editor.says));
        group(
            p,
            Some("Sticker"),
            vec![
                row(p, "Độ dày viền", Some("Kéo về 0 để bỏ viền."), width),
                stacked(p, "Màu viền", "", colors),
                row(
                    p,
                    "Câu nói",
                    Some("Hiện trong bong bóng khi bạn vuốt ve. Để trống là không nói."),
                    says,
                ),
            ],
        )
        .into_any_element()
    }

    fn shape_group(&mut self) -> AnyElement {
        let p = self.pal();
        let d = &self.editor.draft;
        let values = [d.chubby, d.ear_size, d.eye_size, d.tail_length];
        let rows = SHAPES
            .iter()
            .zip(self.editor.shape.iter())
            .zip(values)
            .map(|(((label, hint), state), v)| {
                row(
                    p,
                    label,
                    (!hint.is_empty()).then_some(*hint),
                    h_flex()
                        .w(px(self.slider_w()))
                        .flex_none()
                        .gap(px(12.))
                        .items_center()
                        .child(
                            div()
                                .w(px(40.))
                                .text_size(px(12.5))
                                .text_color(hsla(p.muted))
                                .text_right()
                                .child(format!("{:.0}%", v * 100.0)),
                        )
                        .child(div().flex_1().child(Slider::new(state))),
                )
            })
            .collect();
        group(p, Some("Dáng người"), rows).into_any_element()
    }

    /// Đặt tên, xáo ngẫu nhiên, lấy từ nhân vật đang dùng và lưu.
    /// Hộp đặt tên, nút ngẫu nhiên và nút lưu trong một thẻ; dùng khi cửa sổ hẹp.
    fn save_bar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let [name, tools, save] = self.save_parts(cx);
        h_flex()
            .gap(px(10.))
            .items_center()
            .p(px(12.))
            .rounded(px(CARD_RADIUS))
            .bg(hsla(p.card))
            .border_1()
            .border_color(hsla(p.line))
            .flex_wrap()
            .child(name)
            .child(tools)
            .child(div().flex_1())
            .child(save)
            .into_any_element()
    }

    /// Ba phần của thanh lưu: ô tên, nhóm nút phối nhanh, nút lưu.
    fn save_parts(&mut self, cx: &mut Context<Self>) -> [AnyElement; 3] {
        let p = self.pal();
        let saving_over = self.editor.editing.is_some();
        [
            div()
                .w(px(200.))
                .child(Input::new(&self.editor.name))
                .into_any_element(),
            seg_track(p)
                .child(
                    seg(p, "dice", "Ngẫu nhiên", false)
                        .on_click(cx.listener(|this, _, window, cx| this.roll_draft(window, cx))),
                )
                .child(
                    seg(p, "from-current", "Từ nhân vật đang dùng", false).on_click(
                        cx.listener(|this, _, window, cx| this.draft_from_current(window, cx)),
                    ),
                )
                .into_any_element(),
            div()
                .id("save-style")
                .h(px(34.))
                .px(px(16.))
                .flex()
                .items_center()
                .rounded(px(8.))
                .bg(hsla(p.accent))
                .text_color(hsla(p.on_accent))
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .hover(|s| s.opacity(0.92))
                .child(if saving_over {
                    "Lưu thay đổi"
                } else {
                    "Lưu và dùng"
                })
                .on_click(cx.listener(|this, _, window, cx| this.save_draft(window, cx)))
                .into_any_element(),
        ]
    }

    fn roll_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut dice = Dice::now();
        let fur = dice.pick(&FUR_SWATCHES).1;
        let pattern = dice.pick(&Pattern::ALL);
        let mut style = Style {
            species: self.editor.draft.species,
            pattern,
            fur,
            trim: Style::default_trim(pattern, fur),
            eye: dice.pick(&EYE_SWATCHES).1,
            odd_eye: None,
            accessory: dice.pick(&Accessory::ALL),
            accessory_color: dice.pick(&TRIM_SWATCHES).1,
            chubby: 0.9 + dice.next() * 0.25,
            ear_size: 0.9 + dice.next() * 0.25,
            eye_size: 0.92 + dice.next() * 0.2,
            tail_length: 0.9 + dice.next() * 0.25,
            edge: self.editor.draft.edge,
            edge_color: self.editor.draft.edge_color,
            says: self.editor.draft.says.clone(),
        };
        if dice.next() < 0.15 {
            style.odd_eye = Some(dice.pick(&EYE_SWATCHES).1);
        }
        let name = self.editor.editing.clone();
        self.editor.load(style, name, window, cx);
        self.editor.trim_auto = true;
        self.show_draft(cx);
    }

    fn draft_from_current(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let style = Style::from_appearance(&miu_render::appearance(&self.cfg));
        let name = self.cfg.custom().map(|s| s.name.clone());
        self.editor.load(style, name, window, cx);
        self.show_draft(cx);
    }

    fn save_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.editor.name.read(cx).value().trim().to_string();
        let key = name.to_lowercase();
        let taken_by_preset = Appearance::characters()
            .iter()
            .any(|(n, _)| n.to_lowercase() == key);
        let is_new = !self.cfg.styles.iter().any(|s| s.name.to_lowercase() == key);
        let problem = if name.is_empty() {
            Some("Đặt tên cho nhân vật trước khi lưu.".to_string())
        } else if name.chars().count() > 40 {
            Some("Tên dài quá, tối đa 40 ký tự.".to_string())
        } else if taken_by_preset {
            Some(format!(
                "\"{name}\" là tên một nhân vật dựng sẵn, hãy chọn tên khác."
            ))
        } else if is_new && self.cfg.styles.len() >= MAX_STYLES {
            Some(format!(
                "Đã đủ {MAX_STYLES} nhân vật tự tạo, xoá bớt một nhân vật để lưu."
            ))
        } else {
            None
        };
        if let Some(msg) = problem {
            self.status = Some(msg.into());
            cx.notify();
            return;
        }
        // Đổi tên kiểu đang sửa thì bỏ tên cũ.
        if let Some(old) = self.editor.editing.take()
            && old.to_lowercase() != key
        {
            self.cfg.remove_style(&old);
        }
        self.cfg.put_style(to_saved(&name, &self.editor.draft));
        self.editor.editing = Some(name.clone());
        self.pick_name(&name, window, cx);
        self.status = Some(format!("Đã lưu \"{name}\" và đổi sang nhân vật này.").into());
        self.show_draft(cx);
    }

    fn delete_style(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.cfg.remove_style(name);
        if self
            .editor
            .editing
            .as_deref()
            .is_some_and(|e| e.eq_ignore_ascii_case(name))
        {
            self.editor.editing = None;
        }
        if self.cfg.name.trim().to_lowercase() == name.to_lowercase() {
            self.pick_name("Miu", window, cx);
        } else {
            self.save(cx);
        }
        self.status = Some(format!("Đã xoá \"{name}\".").into());
        self.show_draft(cx);
    }

    /// Nhân vật đã lưu: bấm để dùng, có nút sửa và xoá.
    fn my_styles(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let current = self.cfg.name.trim().to_lowercase();
        let styles = self.cfg.styles.clone();
        let mut grid = div().flex().flex_wrap().gap(px(8.));
        for saved in &styles {
            let name = saved.name.clone();
            let style = to_style(saved);
            let thumb = self.look_thumb(Appearance::from_style(&style));
            let picked = current == name.to_lowercase();
            let (use_name, edit_name, del_name) = (name.clone(), name.clone(), name.clone());
            grid = grid.child(
                tile(p, format!("mine-{name}"), picked)
                    .w(px(104.))
                    .h(px(124.))
                    .child(
                        div()
                            .h(px(66.))
                            .flex()
                            .items_end()
                            .justify_center()
                            .children(thumb.map(|im| {
                                img(im)
                                    .max_h(px(64.))
                                    .max_w(px(90.))
                                    .object_fit(ObjectFit::Contain)
                            })),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .truncate()
                            .max_w(px(96.))
                            .child(name.clone()),
                    )
                    .child(
                        h_flex()
                            .gap(px(2.))
                            .child(small_action(p, format!("edit-{name}"), "Sửa").on_click(
                                cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    let style = style.clone();
                                    this.editor.load(style, Some(edit_name.clone()), window, cx);
                                    this.show_draft(cx);
                                }),
                            ))
                            .child(small_action(p, format!("del-{name}"), "Xoá").on_click(
                                cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.delete_style(&del_name, window, cx);
                                }),
                            )),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.pick_name(&use_name, window, cx);
                        this.show_draft(cx);
                    })),
            );
        }
        let body = if styles.is_empty() {
            div()
                .p(px(16.))
                .rounded(px(CARD_RADIUS))
                .border_1()
                .border_color(hsla(p.line))
                .text_size(px(12.5))
                .text_color(hsla(p.muted))
                .child("Chưa có nhân vật nào. Phối xong ở trên, đặt tên rồi bấm \"Lưu và dùng\".")
                .into_any_element()
        } else {
            grid.into_any_element()
        };
        v_flex()
            .gap(px(8.))
            .child(section_title(
                p,
                &format!("Nhân vật của bạn ({}/{MAX_STYLES})", styles.len()),
            ))
            .child(body)
            .into_any_element()
    }

    /// Lùi hoặc tiến một bước trong lịch sử bản nháp.
    fn step_history(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let e = &mut self.editor;
        let (from, to) = if back {
            (&mut e.undo, &mut e.redo)
        } else {
            (&mut e.redo, &mut e.undo)
        };
        let Some(style) = from.pop() else { return };
        to.push(e.draft.clone());
        e.restore(style.clone(), window, cx);
        e.shown = style.clone();
        e.last_change = None;
        let look = Appearance::from_style(&style);
        let cfg = self.cfg.clone();
        self.stage.update(cx, |s, cx| s.show(&cfg, look, cx));
        cx.notify();
    }

    /// Bản nháp đã trùng với kiểu đã lưu cùng tên chưa.
    fn draft_saved(&self) -> bool {
        let Some(name) = &self.editor.editing else {
            return false;
        };
        self.cfg
            .styles
            .iter()
            .find(|s| s.name.to_lowercase() == name.to_lowercase())
            .is_some_and(|s| to_style(s) == self.editor.draft)
    }

    /// Hàng trên cùng: hoàn tác, làm lại và trạng thái lưu.
    fn history_bar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let (can_undo, can_redo) = (!self.editor.undo.is_empty(), !self.editor.redo.is_empty());
        let status = if self.draft_saved() {
            "✓ Đã lưu"
        } else if self.editor.undo.is_empty() && !self.compact {
            ""
        } else if self.editor.undo.is_empty() {
            "Chọn loài rồi tô màu theo ý bạn"
        } else {
            "Chưa lưu"
        };
        let bar = h_flex()
            .gap(px(8.))
            .items_center()
            .child(
                small_action(p, "undo".into(), "↶ Hoàn tác")
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Ctrl+Z").build(window, cx)
                    })
                    .when(!can_undo, |d| d.opacity(0.4))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.step_history(true, window, cx)),
                    ),
            )
            .child(
                small_action(p, "redo".into(), "↷ Làm lại")
                    .tooltip(|window, cx| {
                        gpui_component::tooltip::Tooltip::new("Ctrl+Y").build(window, cx)
                    })
                    .when(!can_redo, |d| d.opacity(0.4))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.step_history(false, window, cx)),
                    ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(hsla(p.muted))
                    .child(status),
            );
        if self.compact {
            return bar.into_any_element();
        }
        // Cửa sổ rộng: đặt tên và lưu ngay trên thanh này, luôn trong tầm mắt.
        let [name, tools, save] = self.save_parts(cx);
        bar.p(px(10.))
            .rounded(px(CARD_RADIUS))
            .bg(hsla(p.card))
            .border_1()
            .border_color(hsla(p.line))
            .child(name)
            .child(div().flex_none().child(tools))
            .child(save)
            .into_any_element()
    }

    /// Hàng tab chọn nhóm chỉnh.
    fn section_tabs(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.pal();
        let mut track = seg_track(p);
        for sec in Section::ALL {
            let on = self.editor.section == sec;
            track = track.child(
                seg(p, &format!("sec-{}", sec.label()), sec.label(), on).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.editor.section = sec;
                        cx.notify();
                    },
                )),
            );
        }
        track.into_any_element()
    }

    fn section_body(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        match self.editor.section {
            Section::Coat => vec![self.species_group(cx), self.coat_group(cx)],
            Section::Face => vec![self.eyes_group(cx)],
            Section::Shape => vec![self.shape_group()],
            Section::Extras => vec![self.accessory_group(cx)],
            Section::Sticker => vec![self.sticker_group(cx)],
            // Con trỏ dùng chung các nhóm của mục Hiển thị và Đồ chơi: chỉnh ở đâu cũng là
            // một cấu hình.
            Section::Cursor => vec![self.display_group(cx), self.calm_group(cx), self.toys(cx)],
        }
    }

    /// Trình tạo kiểu xưởng: sân khấu bên trái, bảng chỉnh theo nhóm bên phải; hộp nhỏ
    /// thì xếp chồng.
    pub(super) fn editor_body(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let history = self.history_bar(cx);
        let stage = self.stage_card(cx);
        let save = self.compact.then(|| self.save_bar(cx));
        let tabs = self.section_tabs(cx);
        let body = self.section_body(cx);
        let mine = self.my_styles(cx);
        let panel = v_flex().gap(px(12.)).child(tabs).children(body);
        if self.compact {
            let mut out = vec![history, stage];
            out.extend(save);
            out.extend([panel.into_any_element(), mine]);
            return out;
        }
        let left = v_flex().flex_1().min_w(px(0.)).gap(px(12.)).child(stage);
        vec![
            history,
            h_flex()
                .items_start()
                .gap(px(16.))
                .child(left)
                .child(panel.w(px(460.)).flex_none())
                .into_any_element(),
            mine,
        ]
    }
}

/// Động tác đặc trưng nhất mà loài làm được: nhảy cẫng, đứng hai chân, nghe ngóng...
fn signature(c: &miu_core::PetConfig) -> Option<miu_core::Trick> {
    use miu_core::Trick;
    [
        Trick::Binky,
        Trick::Waggle,
        Trick::PawRub,
        Trick::Howl,
        Trick::Spray,
        Trick::Sniff,
        Trick::Rear,
        Trick::Listen,
        Trick::FaceWash,
        Trick::BackScratch,
        Trick::ChaseTail,
        Trick::Knead,
    ]
    .into_iter()
    .find(|t| t.available(c))
}

/// Bộ lông khởi đầu của một loài: nhân vật dựng sẵn đầu tiên thuộc loài đó, bỏ phụ kiện.
fn starter(species: Species) -> Style {
    let look = Appearance::characters()
        .into_iter()
        .map(|(_, a)| a)
        .find(|a| a.species == species)
        .unwrap_or_default();
    Style {
        species,
        accessory: Accessory::None,
        ..Style::from_appearance(&look)
    }
}

/// Tên ngắn cho ô chọn loài.
fn short_name(species: Species) -> &'static str {
    match species {
        Species::Hamster => "Hamster",
        Species::RedPanda => "Gấu đỏ",
        s => s.name(),
    }
}

fn section_title(p: &Palette, text: &str) -> Div {
    div()
        .px(px(4.))
        .text_size(px(12.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(hsla(p.muted))
        .child(text.to_string())
}

/// Dòng có tên ở trên và điều khiển rộng ở dưới, cho hàng ô màu.
fn stacked(p: &Palette, label: &str, hint: &str, control: impl IntoElement) -> AnyElement {
    v_flex()
        .px(px(16.))
        .py(px(12.))
        .gap(px(8.))
        .child(
            v_flex()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .child(label.to_string()),
                )
                .when(!hint.is_empty(), |d| {
                    d.child(
                        div()
                            .text_size(px(12.))
                            .text_color(hsla(p.muted))
                            .child(hint.to_string()),
                    )
                }),
        )
        .child(control)
        .into_any_element()
}

fn small_action(p: &Palette, id: String, label: &str) -> gpui::Stateful<Div> {
    let soft = p.soft;
    div()
        .id(SharedString::from(id))
        .px(px(8.))
        .py(px(2.))
        .rounded(px(6.))
        .text_size(px(11.5))
        .text_color(hsla(p.muted))
        .hover(move |s| s.bg(hsla(soft)))
        .cursor_pointer()
        .child(label.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_codes_are_read_with_or_without_the_hash() {
        assert_eq!(parse_hex("#f6a656"), Some([246, 166, 86]));
        assert_eq!(parse_hex(" F6A656 "), Some([246, 166, 86]));
        assert_eq!(parse_hex("#f6a65"), None);
        assert_eq!(parse_hex("#gggggg"), None);
        assert_eq!(parse_hex("#ắắắ"), None);
        assert_eq!(hex_of([246, 166, 86]), "#f6a656");
    }

    #[test]
    fn every_species_has_its_own_starter_coat() {
        for species in Species::ALL {
            assert_eq!(starter(species).species, species);
            assert_eq!(starter(species).accessory, Accessory::None);
        }
        assert_eq!(starter(Species::Panda).pattern, Pattern::Points);
    }

    #[test]
    fn dice_picks_stay_in_range() {
        let mut d = Dice(7);
        for _ in 0..1000 {
            let x = d.next();
            assert!((0.0..1.0).contains(&x));
            let _ = d.pick(&Pattern::ALL);
        }
    }
}

gpui::actions!(miu_settings, [Undo, Redo]);

/// Ngữ cảnh phím của trình tạo nhân vật.
pub(crate) const STUDIO_KEYS: &str = "Studio";

/// Phím tắt của trình tạo. GPUI bản này không hiểu "secondary", phải ghi rõ ctrl hay cmd;
/// ghi sai thì cửa sổ cài đặt sập ngay lúc mở.
#[cfg(target_os = "macos")]
const STUDIO_SHORTCUTS: [(&str, bool); 3] =
    [("cmd-z", true), ("cmd-shift-z", false), ("cmd-y", false)];
#[cfg(not(target_os = "macos"))]
const STUDIO_SHORTCUTS: [(&str, bool); 3] =
    [("ctrl-z", true), ("ctrl-y", false), ("ctrl-shift-z", false)];

/// Các phím tắt hoàn tác (`true`) và làm lại (`false`) của trình tạo nhân vật.
fn studio_bindings() -> Vec<gpui::KeyBinding> {
    use gpui::KeyBinding;
    STUDIO_SHORTCUTS
        .iter()
        .map(|&(keys, back)| {
            if back {
                KeyBinding::new(keys, Undo, Some(STUDIO_KEYS))
            } else {
                KeyBinding::new(keys, Redo, Some(STUDIO_KEYS))
            }
        })
        .collect()
}

/// Gắn phím tắt hoàn tác, làm lại cho trình tạo nhân vật.
pub(crate) fn bind_keys(cx: &mut gpui::App) {
    cx.bind_keys(studio_bindings());
}

#[cfg(test)]
mod key_tests {
    #[test]
    fn studio_shortcuts_parse() {
        // KeyBinding::new panic khi tên phím sai, như "secondary-z".
        assert_eq!(super::studio_bindings().len(), 3);
    }
}
