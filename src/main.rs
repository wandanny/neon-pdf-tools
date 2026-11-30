mod gui;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Neon PDF Tools")
            .with_inner_size([1120.0, 780.0])
            .with_min_inner_size([860.0, 640.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Neon PDF Tools",
        options,
        Box::new(|cc| {
            gui::install_style(&cc.egui_ctx);
            Ok(Box::new(gui::PdfApp::new()))
        }),
    )
}
