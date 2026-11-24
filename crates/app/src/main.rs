#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod blocks;
mod canvas;
mod clipboard;
mod cloth3d;
mod dialogs;
mod files;
mod gallery;
mod home;
mod huck;
mod icons;
mod panels;
mod scene;
mod store;
#[cfg(test)]
mod tests;
mod theme;

use eframe::egui;

fn main() -> eframe::Result {
    let path = std::env::args_os().nth(1).map(Into::into);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("weftover")
            .with_inner_size([1360.0, 900.0])
            .with_min_inner_size([1000.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Weftover",
        options,
        Box::new(|cc| {
            theme::install(&cc.egui_ctx);
            let app = app::App::new(path, store::data_dir());
            app.apply_theme(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}
