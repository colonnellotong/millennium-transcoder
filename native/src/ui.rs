use crate::codec::Converter;
use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Id, Layout, Margin, Painter, Pos2, Rect,
    Response, Sense, Stroke, StrokeKind, TextBuffer, Ui, UiBuilder, Vec2, ViewportCommand, pos2,
    vec2,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

const BACKGROUND: Color32 = Color32::from_rgb(235, 231, 213);
const INK: Color32 = Color32::from_rgb(36, 36, 32);
const TEXT: Color32 = Color32::from_rgb(24, 24, 23);

pub struct TranscoderApp {
    converter: Converter,
    source: String,
    result: String,
    pending_conversion: Option<Instant>,
    table_count: usize,
    tables_open: bool,
    plain_file: Option<PathBuf>,
    coded_file: Option<PathBuf>,
    import_error: Option<String>,
    icon: egui::TextureHandle,
    focus_source: bool,
}

impl TranscoderApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::light();
        visuals.text_cursor.stroke = Stroke::new(1.0, Color32::BLACK);
        cc.egui_ctx.set_visuals(visuals);
        install_pixel_font(&cc.egui_ctx);
        let image = image::load_from_memory(include_bytes!("../../assets/tk-16.png"))
            .expect("bundled Tk icon is a valid PNG")
            .into_rgba8();
        let icon = cc.egui_ctx.load_texture(
            "original-tk-icon",
            egui::ColorImage::from_rgba_unmultiplied([16, 16], image.as_raw()),
            egui::TextureOptions::NEAREST,
        );
        Self {
            converter: Converter::new(),
            source: String::new(),
            result: String::new(),
            pending_conversion: None,
            table_count: 3755,
            tables_open: false,
            plain_file: None,
            coded_file: None,
            import_error: None,
            icon,
            focus_source: true,
        }
    }

    fn convert_now(&mut self) {
        self.result = self.converter.convert(&self.source);
        self.pending_conversion = None;
    }

    fn toggle_maximize(ctx: &egui::Context) {
        let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }

    fn titlebar(&self, ui: &mut Ui, rect: Rect) {
        let painter = ui.painter();
        paint_gradient(
            painter,
            rect,
            &[
                (0.0, rgb(0x3288ff)),
                (0.08, rgb(0x0c65ff)),
                (0.2, rgb(0x0051f4)),
                (0.7, rgb(0x0051f4)),
                (1.0, rgb(0x0061ff)),
            ],
            false,
            1.0,
            0.0,
        );
        painter.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, rgb(0xe8f0fa)),
        );
        let icon_rect = Rect::from_center_size(
            pos2(rect.left() + 17.0, rect.center().y - 1.0),
            vec2(22.0, 22.0),
        );
        painter.image(
            self.icon.id(),
            icon_rect,
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        let title_pos = pos2(rect.left() + 33.0, rect.center().y);
        let title_font = FontId::proportional(16.0);
        painter.text(
            title_pos + vec2(1.0, 1.0),
            Align2::LEFT_CENTER,
            "转码器",
            title_font.clone(),
            rgb(0x173a73),
        );
        painter.text(
            title_pos,
            Align2::LEFT_CENTER,
            "转码器",
            title_font.clone(),
            Color32::WHITE,
        );
        painter.text(
            title_pos + vec2(1.0, 0.0),
            Align2::LEFT_CENTER,
            "转码器",
            title_font,
            Color32::WHITE,
        );

        let button_top = rect.top() + 3.5;
        let close_rect =
            Rect::from_min_size(pos2(rect.right() - 34.0, button_top), vec2(30.0, 30.0));
        let max_rect = close_rect.translate(vec2(-32.0, 0.0));
        let min_rect = max_rect.translate(vec2(-32.0, 0.0));
        let drag_rect = Rect::from_min_max(rect.min, pos2(min_rect.left() - 2.0, rect.bottom()));
        let drag = ui.interact(drag_rect, Id::unique("title-drag"), Sense::click_and_drag());
        if drag.double_clicked() {
            Self::toggle_maximize(ui.ctx());
        } else if drag.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }

        let maximized = ui
            .ctx()
            .input(|input| input.viewport().maximized.unwrap_or(false));
        if window_button(ui, min_rect, "minimize", "最小化", WindowGlyph::Minimize).clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        if window_button(
            ui,
            max_rect,
            "maximize",
            if maximized { "还原" } else { "最大化" },
            if maximized {
                WindowGlyph::Restore
            } else {
                WindowGlyph::Maximize
            },
        )
        .clicked()
        {
            Self::toggle_maximize(ui.ctx());
        }
        if window_button(ui, close_rect, "close", "关闭", WindowGlyph::Close).clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }

    fn table_dialog(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let modal = egui::Modal::new(Id::unique("tables-dialog"))
            .frame(egui::Frame::new().fill(BACKGROUND).stroke(Stroke::new(2.0, rgb(0x264a75)))
                .corner_radius(4).inner_margin(14))
            .show(ctx, |ui| {
                ui.set_width(280.0_f32.min(ctx.content_rect().width() - 48.0));
                ui.heading("导入码表");
                ui.label("输入文字或粘贴乱码，自动双向转换。本次生成的乱码可按已知记录还原；未知的丢失部分标为［缺字］。");
                ui.label("两张码表按位置配对，每字用空格或换行分隔。支持 GBK 和 UTF-8，退出后清空。");
                ui.add_space(4.0);
                file_picker(ui, "常用字.txt", &mut self.plain_file);
                file_picker(ui, "a.txt", &mut self.coded_file);
                if let Some(error) = &self.import_error {
                    ui.colored_label(rgb(0x9a2820), error);
                }
                ui.add_space(4.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let ready = self.plain_file.is_some() && self.coded_file.is_some();
                    if ui.add_enabled(ready, egui::Button::new("导入")).clicked() {
                        let imported = (|| {
                            let plain = std::fs::read(self.plain_file.as_ref().unwrap())
                                .map_err(|_| "无法读取常用字.txt，请重新选择文件。".to_owned())?;
                            let coded = std::fs::read(self.coded_file.as_ref().unwrap())
                                .map_err(|_| "无法读取 a.txt，请重新选择文件。".to_owned())?;
                            self.converter.import_tables(&plain, &coded)
                        })();
                        match imported {
                            Ok(count) => {
                                self.table_count = count;
                                self.convert_now();
                                close = true;
                            }
                            Err(error) => self.import_error = Some(error),
                        }
                    }
                    if ui.button("取消").clicked() { close = true; }
                });
            });
        if close || modal.should_close() {
            self.tables_open = false;
            self.focus_source = true;
        }
    }
}

impl eframe::App for TranscoderApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(deadline) = self.pending_conversion {
            if Instant::now() >= deadline {
                self.convert_now();
            } else {
                ctx.request_repaint_after(deadline.saturating_duration_since(Instant::now()));
            }
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let bounds = ui.max_rect();
        let maximized = ui
            .ctx()
            .input(|input| input.viewport().maximized.unwrap_or(false));
        ui.painter()
            .rect_filled(bounds, if maximized { 0 } else { 9 }, rgb(0x0755e9));
        let inside = bounds.shrink(4.0);
        ui.painter().rect_filled(inside, 0, BACKGROUND);
        let title = Rect::from_min_size(inside.min, vec2(inside.width(), 39.0));
        self.titlebar(ui, title);

        // Same box model as the reference: 4 px border, 39 px title,
        // fields padding 8 / 16 / 24 / 9, and rows 25 / 1fr / 39 / 1fr / 41.
        let field_left = inside.left() + 9.0;
        let field_width = (inside.width() - 25.0).max(1.0);
        let grid_top = title.bottom() + 8.0;
        let grid_bottom = inside.bottom() - 24.0;
        let text_height = ((grid_bottom - grid_top - 105.0) * 0.5).max(1.0);
        let source_rect = Rect::from_min_size(
            pos2(field_left, grid_top + 25.0),
            vec2(field_width, text_height),
        );
        let result_rect = Rect::from_min_size(
            pos2(field_left, source_rect.bottom() + 39.0),
            vec2(field_width, text_height),
        );
        let status_rect = Rect::from_min_size(
            pos2(field_left, grid_bottom - 29.0),
            vec2(field_width, 29.0),
        );

        ui.painter().text(
            pos2(field_left + 2.0, source_rect.top() - 4.0),
            Align2::LEFT_BOTTOM,
            "打字:",
            FontId::proportional(16.0),
            INK,
        );
        ui.painter().text(
            pos2(field_left + 2.0, result_rect.top() - 6.0),
            Align2::LEFT_BOTTOM,
            "结果:",
            FontId::proportional(16.0),
            INK,
        );
        let source_response = text_area(ui, source_rect, &mut self.source, "source-edit");
        if self.focus_source && !self.tables_open {
            source_response.request_focus();
            self.focus_source = false;
        }
        if source_response.changed() && self.pending_conversion.is_none() {
            self.pending_conversion = Some(Instant::now() + Duration::from_millis(300));
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        }
        // &str implements a read-only TextBuffer: selection and copying stay enabled.
        let mut output = self.result.as_str();
        text_area(ui, result_rect, &mut output, "result-edit");

        let status = ui
            .interact(status_rect, Id::unique("open-tables"), Sense::click())
            .on_hover_text("导入常用字.txt 和 a.txt 码表");
        status.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "导入码表"));
        paint_inset(
            ui.painter(),
            status_rect,
            if status.hovered() {
                rgb(0xf1eddf)
            } else {
                BACKGROUND
            },
            rgb(0xb7b3a5),
            rgb(0xf8f6ec),
        );
        ui.painter().text(
            status_rect.left_center() + vec2(6.0, 0.0),
            Align2::LEFT_CENTER,
            format!("码表: {} 字", self.table_count),
            FontId::proportional(16.0),
            INK,
        );
        if status.clicked() {
            self.plain_file = None;
            self.coded_file = None;
            self.import_error = None;
            self.tables_open = true;
        }
        if self.tables_open {
            self.table_dialog(&ui.ctx().clone());
        }
    }
}

fn text_area(ui: &mut Ui, rect: Rect, text: &mut dyn TextBuffer, id: &'static str) -> Response {
    paint_inset(
        ui.painter(),
        rect,
        Color32::WHITE,
        rgb(0x42423e),
        rgb(0xf5f2e7),
    );
    let inner = rect.shrink(2.0);
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::LEFT)),
    );
    child.set_clip_rect(inner);
    child.spacing_mut().item_spacing = Vec2::ZERO;
    let font = FontId::monospace(16.0);
    let mut layouter = |ui: &Ui, text: &dyn TextBuffer, width: f32| {
        let mut job =
            egui::text::LayoutJob::simple(text.as_str().to_owned(), font.clone(), TEXT, width);
        job.keep_trailing_whitespace = true;
        for section in &mut job.sections {
            section.format.line_height = Some(24.0);
        }
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    egui::ScrollArea::vertical()
        .id_salt((id, "scroll"))
        .auto_shrink([false, false])
        .max_height(inner.height())
        .min_scrolled_height(inner.height())
        .show(&mut child, |ui| {
            ui.add(
                egui::TextEdit::multiline(text)
                    .id(Id::unique(id))
                    .desired_rows(1)
                    .desired_width(inner.width())
                    .min_size(inner.size())
                    .frame(egui::Frame::NONE)
                    .margin(Margin::same(6))
                    .font(FontId::monospace(16.0))
                    .text_color(TEXT)
                    .layouter(&mut layouter),
            )
        })
        .inner
}

fn file_picker(ui: &mut Ui, title: &str, selected: &mut Option<PathBuf>) {
    ui.label(title);
    ui.horizontal(|ui| {
        if ui.button("选择文件…").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .set_title(title)
                .add_filter("文本文件", &["txt"])
                .pick_file()
            {
                *selected = Some(path);
            }
        }
        let name = selected
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "未选择文件".to_owned());
        ui.label(name);
    });
}

#[derive(Clone, Copy)]
enum WindowGlyph {
    Minimize,
    Maximize,
    Restore,
    Close,
}

fn window_button(ui: &mut Ui, rect: Rect, id: &str, label: &str, glyph: WindowGlyph) -> Response {
    let response = ui
        .interact(rect, Id::unique(id), Sense::click())
        .on_hover_text(label);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let close = matches!(glyph, WindowGlyph::Close);
    let painter = ui.painter();
    // One 1 px border; the inset gradient follows the same rounded outline.
    painter.rect_filled(rect, 4, if close { rgb(0xf4b790) } else { rgb(0xadc9f5) });
    let stops = if close {
        [
            (0.0, rgb(0xf8bfa2)),
            (0.38, rgb(0xdf7c45)),
            (0.75, rgb(0xc24a0d)),
            (1.0, rgb(0xa63809)),
        ]
    } else {
        [
            (0.0, rgb(0x7aabf5)),
            (0.4, rgb(0x377de8)),
            (0.75, rgb(0x0755ce)),
            (1.0, rgb(0x0748a8)),
        ]
    };
    let shade = if response.is_pointer_button_down_on() {
        0.6
    } else if response.hovered() {
        0.7333
    } else {
        1.0
    };
    paint_gradient(painter, rect.shrink(1.0), &stops, true, shade, 3.0);
    let origin = rect.min;
    let white = Stroke::new(2.0, Color32::WHITE);
    match glyph {
        WindowGlyph::Minimize => {
            painter.rect_filled(
                Rect::from_min_size(origin + vec2(8.0, 20.0), vec2(11.0, 3.0)),
                0,
                Color32::WHITE,
            );
        }
        WindowGlyph::Maximize => {
            let window = Rect::from_min_size(origin + vec2(7.0, 8.0), vec2(16.0, 14.0));
            painter.rect_stroke(window, 0, white, StrokeKind::Inside);
            painter.hline(
                window.x_range(),
                window.top() + 1.5,
                Stroke::new(3.0, Color32::WHITE),
            );
        }
        WindowGlyph::Restore => {
            let front = Rect::from_min_size(origin + vec2(7.0, 12.0), vec2(12.0, 11.0));
            let back = front.translate(vec2(4.0, -4.0));
            painter.rect_stroke(back, 0, white, StrokeKind::Inside);
            painter.rect_filled(front, 0, rgb(0x3274db));
            painter.rect_stroke(front, 0, white, StrokeKind::Inside);
            painter.hline(
                front.x_range(),
                front.top() + 1.5,
                Stroke::new(3.0, Color32::WHITE),
            );
        }
        WindowGlyph::Close => {
            painter.line_segment(
                [origin + vec2(9.0, 8.0), origin + vec2(21.0, 20.0)],
                Stroke::new(3.0, Color32::WHITE),
            );
            painter.line_segment(
                [origin + vec2(21.0, 8.0), origin + vec2(9.0, 20.0)],
                Stroke::new(3.0, Color32::WHITE),
            );
        }
    }
    response
}

fn paint_inset(painter: &Painter, rect: Rect, fill: Color32, dark: Color32, light: Color32) {
    painter.rect_filled(rect, 0, fill);
    painter.line_segment(
        [rect.left_bottom(), rect.left_top()],
        Stroke::new(2.0, dark),
    );
    painter.line_segment([rect.left_top(), rect.right_top()], Stroke::new(2.0, dark));
    painter.line_segment(
        [rect.right_top(), rect.right_bottom()],
        Stroke::new(2.0, light),
    );
    painter.line_segment(
        [rect.right_bottom(), rect.left_bottom()],
        Stroke::new(2.0, light),
    );
    let inset = rect.shrink(2.0);
    painter.line_segment(
        [inset.left_bottom(), inset.left_top()],
        Stroke::new(1.0, rgb(0xc5c4ba)),
    );
    painter.line_segment(
        [inset.left_top(), inset.right_top()],
        Stroke::new(1.0, rgb(0xc5c4ba)),
    );
}

fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

fn paint_gradient(
    painter: &Painter,
    rect: Rect,
    stops: &[(f32, Color32)],
    diagonal: bool,
    shade: f32,
    radius: f32,
) {
    let columns = if diagonal { 8 } else { 1 };
    let rows = if radius > 0.0 { 64 } else { 16 };
    let mut mesh = egui::Mesh::default();
    for row in 0..=rows {
        let y = row as f32 / rows as f32;
        let edge_distance = y.min(1.0 - y) * rect.height();
        let inset = if edge_distance < radius {
            radius - (radius * radius - (radius - edge_distance).powi(2)).sqrt()
        } else {
            0.0
        };
        for column in 0..=columns {
            let x = (inset + column as f32 / columns as f32 * (rect.width() - inset * 2.0))
                / rect.width();
            let t = if diagonal { (x + y) * 0.5 } else { y };
            let pair = stops.windows(2).find(|pair| t <= pair[1].0).unwrap();
            let fraction = ((t - pair[0].0) / (pair[1].0 - pair[0].0)).clamp(0.0, 1.0);
            let color = |component: usize| {
                ((pair[0].1[component] as f32 * (1.0 - fraction)
                    + pair[1].1[component] as f32 * fraction)
                    * shade)
                    .round() as u8
            };
            mesh.colored_vertex(
                pos2(
                    rect.left() + x * rect.width(),
                    rect.top() + y * rect.height(),
                ),
                Color32::from_rgb(color(0), color(1), color(2)),
            );
        }
    }
    for row in 0..rows {
        for column in 0..columns {
            let top = row * (columns + 1) + column;
            let bottom = top + columns + 1;
            mesh.add_triangle(top, top + 1, bottom);
            mesh.add_triangle(top + 1, bottom + 1, bottom);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn install_pixel_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "xp-unifont".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/unifont.otf"
        ))),
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "xp-unifont".into());
    }
    ctx.set_fonts(fonts);
}
