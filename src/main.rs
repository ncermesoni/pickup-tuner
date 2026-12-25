// Release builds target the Windows GUI subsystem so no console window opens
// behind the app; debug builds keep the console for log output.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

fn main() -> eframe::Result {
    // eframe replaces the exe's embedded icon with its own default at runtime,
    // so the window icon has to be set separately. It gets the simplified
    // drawing because eframe scales this one image to every size it needs.
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon/window.png"))
        .expect("bundled window icon is a valid PNG");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 940.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "Pickup Tuner",
        options,
        Box::new(|cc| {
            pickup_tuner::ui::theme::apply(&cc.egui_ctx);
            Ok(Box::new(pickup_tuner::ui::app::App::new()))
        }),
    )
}
