#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use millennium_transcoder::codec;
mod ui;

fn main() -> eframe::Result {
    let image = image::load_from_memory(include_bytes!("../../assets/tk-16.png"))
        .expect("embedded Tk icon").into_rgba8();
    let icon = eframe::egui::IconData { rgba: image.into_raw(), width: 16, height: 16 };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("转码器")
            .with_app_id("io.github.colonnellotong.millennium-transcoder")
            .with_inner_size([355.0, 666.0])
            .with_min_inner_size([320.0, 480.0])
            .with_decorations(false)
            .with_icon(icon),
        renderer: eframe::Renderer::Glow,
        centered: true,
        persist_window: false,
        system_font_fallback: true,
        dithering: false,
        ..Default::default()
    };
    eframe::run_native("千禧转码器", options, Box::new(|cc| Ok(Box::new(ui::TranscoderApp::new(cc)))))
}
