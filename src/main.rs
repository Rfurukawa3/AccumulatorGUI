mod app;
mod domain;
mod state;

use app::App;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([500.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "数値加算器",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
