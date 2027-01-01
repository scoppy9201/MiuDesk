//! Cửa sổ cài đặt (chạy bằng `miudesk --settings`). Mỗi thay đổi được lưu ngay vào
//! tệp cấu hình; app mèo đang chạy đọc lại và áp dụng tức thì.

use std::f32::consts::TAU;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, RichText, TextureHandle};
use miu_config::{Config, SIZE_RANGE, SPEED_RANGE, TOYS};
use miu_core::{Pose, Vec2};
use miu_render::{Appearance, CatRenderer, Palette};

const NAMES: [&str; 10] = [
    "Miu", "Mun", "Bơ", "Mochi", "Tiêu", "Xíu", "Sữa", "Đậu", "Bông", "Mít",
];
const CREAM: Color32 = Color32::from_rgb(251, 245, 236);
const PAPER: Color32 = Color32::from_rgb(255, 250, 243);
const INK: Color32 = Color32::from_rgb(43, 30, 22);
const MUTED: Color32 = Color32::from_rgb(122, 102, 90);
const GINGER: Color32 = Color32::from_rgb(239, 143, 60);

pub fn run() -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Cài đặt MiuDesk")
            .with_inner_size([420.0, 680.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(icon()),
        ..Default::default()
    };
    eframe::run_native(
        "Cài đặt MiuDesk",
        options,
        Box::new(|cc| {
            setup_style(&cc.egui_ctx);
            Ok(Box::new(SettingsApp::new()))
        }),
    )
    .map_err(|e| e.to_string())
}

fn icon() -> egui::IconData {
    let size = 64;
    egui::IconData {
        rgba: miu_render::icon_rgba(&Palette::default(), size),
        width: size,
        height: size,
    }
}

/// Dùng phông Segoe UI của Windows cho chữ tiếng Việt đẹp và đủ dấu.
fn setup_style(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (name, file) in [("segoe", "segoeui.ttf"), ("segoe-bold", "segoeuib.ttf")] {
        let path = std::path::Path::new("C:\\Windows\\Fonts").join(file);
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                name.into(),
                std::sync::Arc::new(FontData::from_owned(bytes)),
            );
        }
    }
    if fonts.font_data.contains_key("segoe") {
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".into());
    }
    if fonts.font_data.contains_key("segoe-bold") {
        fonts.families.insert(
            FontFamily::Name("bold".into()),
            vec!["segoe-bold".into(), "segoe".into()],
        );
    }
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = CREAM;
    visuals.window_fill = PAPER;
    visuals.extreme_bg_color = PAPER;
    visuals.selection.bg_fill = GINGER;
    visuals.widgets.inactive.corner_radius = 10.0.into();
    visuals.widgets.hovered.corner_radius = 10.0.into();
    visuals.widgets.active.corner_radius = 10.0.into();
    ctx.set_visuals(visuals);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10.0, 10.0);
        s.spacing.slider_width = 220.0;
        s.text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
        s.text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
    });
}

struct SettingsApp {
    cfg: Config,
    saved: Config,
    look: Appearance,
    renderer: CatRenderer,
    texture: Option<TextureHandle>,
    start: Instant,
    status: Option<(String, Instant)>,
}

impl SettingsApp {
    fn new() -> Self {
        let mut cfg = Config::load();
        // Tôn trọng trạng thái thật trong registry (người dùng có thể đã tắt ở Task Manager).
        cfg.autostart = miu_platform::autostart::is_enabled();
        let look = Appearance::from_name(&cfg.name);
        let mut renderer = CatRenderer::new(1.0, Palette::default());
        renderer.set_appearance(look.clone());
        Self {
            saved: cfg.clone(),
            cfg,
            look,
            renderer,
            texture: None,
            start: Instant::now(),
            status: None,
        }
    }

    fn preview(&mut self, ctx: &egui::Context) -> &TextureHandle {
        let t = self.start.elapsed().as_secs_f32();
        let blink = if (t % 4.0) < 0.15 {
            ((t % 4.0) / 0.15 * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        let pose = Pose {
            sit: 1.0,
            time: t,
            breath: (t * 2.4) % TAU,
            tail_phase: t * 1.8,
            blink,
            look: Vec2::new(0.4, -0.3),
            heading: -0.82,
            ..Pose::default()
        };
        let pm = self.renderer.render(&pose);
        let image = egui::ColorImage::from_rgba_premultiplied(
            [pm.width() as usize, pm.height() as usize],
            pm.data(),
        );
        match &mut self.texture {
            Some(tex) => tex.set(image, egui::TextureOptions::LINEAR),
            None => {
                self.texture = Some(ctx.load_texture("meo", image, egui::TextureOptions::LINEAR))
            }
        }
        self.texture.as_ref().expect("vừa tạo")
    }

    fn persist(&mut self) {
        if self.cfg == self.saved {
            return;
        }
        let mut message = match self.cfg.save() {
            Ok(()) => "Đã lưu".to_string(),
            Err(e) => format!("Không lưu được: {e}"),
        };
        if self.cfg.autostart != self.saved.autostart
            && let Err(e) = miu_platform::autostart::set_enabled(self.cfg.autostart)
        {
            message = format!("Không đặt được chạy cùng Windows: {e}");
            self.cfg.autostart = !self.cfg.autostart;
        }
        if self.cfg.name != self.saved.name {
            self.look = Appearance::from_name(&self.cfg.name);
            self.renderer.set_appearance(self.look.clone());
        }
        self.saved = self.cfg.clone();
        self.status = Some((message, Instant::now()));
    }
}

fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(PAPER)
        .corner_radius(14.0)
        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(234, 223, 207)))
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).color(MUTED).size(13.0));
            add(ui);
        });
}

fn percent(v: f64, _: std::ops::RangeInclusive<usize>) -> String {
    format!("{:.0}%", v * 100.0)
}

impl SettingsApp {
    /// Chọn đồ chơi nhân vật chơi khi rảnh.
    fn toy_picker(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Đồ chơi khi rảnh");
            let current = TOYS
                .iter()
                .find(|t| t.0 == self.cfg.toy)
                .map_or("Cuộn len", |t| t.1);
            egui::ComboBox::from_id_salt("toy")
                .selected_text(current)
                .show_ui(ui, |ui| {
                    for (id, label, _) in TOYS {
                        ui.selectable_value(&mut self.cfg.toy, id.to_string(), label);
                    }
                });
        });
    }
}

impl eframe::App for SettingsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let tex = self.preview(ctx).clone();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(CREAM).inner_margin(18.0))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add(egui::Image::new((tex.id(), egui::vec2(240.0, 200.0) * 0.9)));
                    let title = if self.cfg.name.trim().is_empty() {
                        "Mèo chưa có tên"
                    } else {
                        self.cfg.name.trim()
                    };
                    ui.label(
                        RichText::new(title)
                            .size(22.0)
                            .color(INK)
                            .family(FontFamily::Name("bold".into())),
                    );
                    ui.label(RichText::new(self.look.describe()).color(MUTED));
                });
                ui.add_space(6.0);

                section(ui, "Tên mèo", |ui| {
                    ui.horizontal(|ui| {
                        let edit = egui::TextEdit::singleline(&mut self.cfg.name)
                            .hint_text("Ví dụ: Miu")
                            .char_limit(40)
                            .desired_width(230.0);
                        ui.add(edit);
                        if ui.button("Ngẫu nhiên").clicked() {
                            let i =
                                (self.start.elapsed().as_nanos() % NAMES.len() as u128) as usize;
                            self.cfg.name =
                                format!("{} {}", NAMES[i], self.start.elapsed().as_millis() % 100);
                        }
                    });
                    ui.label(
                        RichText::new(
                            "Mỗi tên là một chú mèo riêng. Cùng tên luôn ra cùng một con.",
                        )
                        .color(MUTED)
                        .size(13.0),
                    );
                });

                section(ui, "Dáng và tốc độ", |ui| {
                    egui::Grid::new("dang")
                        .num_columns(2)
                        .spacing([14.0, 10.0])
                        .show(ui, |ui| {
                            ui.label("Kích thước");
                            ui.add(
                                egui::Slider::new(&mut self.cfg.size, SIZE_RANGE.0..=SIZE_RANGE.1)
                                    .custom_formatter(percent),
                            );
                            ui.end_row();
                            ui.label("Tốc độ chạy");
                            ui.add(
                                egui::Slider::new(
                                    &mut self.cfg.speed,
                                    SPEED_RANGE.0..=SPEED_RANGE.1,
                                )
                                .custom_formatter(percent),
                            );
                            ui.end_row();
                        });
                });

                section(ui, "Âm thanh", |ui| {
                    ui.add_enabled_ui(!self.cfg.muted, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Âm lượng");
                            ui.add(
                                egui::Slider::new(&mut self.cfg.volume, 0.0..=1.0)
                                    .custom_formatter(percent),
                            );
                        });
                    });
                    ui.checkbox(&mut self.cfg.muted, "Tắt tiếng mèo");
                });

                section(ui, "Chơi một mình", |ui| self.toy_picker(ui));

                section(ui, "Hệ thống", |ui| {
                    ui.checkbox(&mut self.cfg.autostart, "Chạy MiuDesk cùng Windows");
                });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if let Some((msg, at)) = &self.status
                        && at.elapsed() < Duration::from_secs(2)
                    {
                        ui.label(RichText::new(msg).color(MUTED));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Đặt lại mặc định").clicked() {
                            let autostart = self.cfg.autostart;
                            self.cfg = Config {
                                autostart,
                                ..Config::default()
                            };
                        }
                    });
                });
            });
        self.cfg = std::mem::take(&mut self.cfg).clamped();
        self.persist();
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}
