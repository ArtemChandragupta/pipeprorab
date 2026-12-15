#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod export;
mod model;
pub mod ui;

use app::HydroApp;

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Трубопровод",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            ui::theme::apply(&cc.egui_ctx, false);
            Ok(Box::<HydroApp>::default())
        }),
    )
}
