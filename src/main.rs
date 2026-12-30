#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod capture;
mod config;
mod detector;
mod discord;
mod engine;
mod model;
mod ui;

fn main() -> eframe::Result<()> {
    capture::init_dpi_awareness();
    let paths = config::AppPaths::discover();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1160.0, 720.0])
            .with_min_inner_size([1000.0, 680.0])
            .with_decorations(false)
            .with_resizable(true)
            .with_title(model::APP_NAME),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        model::APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(app::LauncherApp::new(cc, paths)))),
    )
}
