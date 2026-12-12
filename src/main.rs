#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod core;
mod ui;
use eframe::egui;
fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    let ui = ui::Ui::new();
    let _ = eframe::run_native("Captofer-rs", options, Box::new(|_| Ok(Box::new(ui))));
}
