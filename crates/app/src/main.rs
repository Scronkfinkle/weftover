#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod blocks;
mod canvas;
mod clipboard;
mod cloth3d;
mod dialogs;
mod disk;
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
mod tour;
mod warp_plan;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
use eframe::egui;

fn build(cc: &eframe::CreationContext<'_>, path: Option<std::path::PathBuf>) -> app::App {
    theme::install(&cc.egui_ctx);
    let app = app::App::new(path, store::data_dir());
    app.apply_theme(&cc.egui_ctx);
    app
}

#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    files::listen_for_dialogs();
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
        Box::new(|cc| Ok(Box::new(build(cc, path)))),
    )
}
