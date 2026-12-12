#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;
#[cfg(windows)]
mod window;

fn main() {
    if let Err(error) = start() {
        rfd::MessageDialog::new()
            .set_title("Makudon Shuttle")
            .set_description(format!("{error:#}"))
            .set_level(rfd::MessageLevel::Error)
            .show();
    }
}

fn start() -> anyhow::Result<()> {
    let (store, settings, warning) = makudon_shuttle::state::Store::open()?;
    let icon = eframe::icon_data::from_png_bytes(include_bytes!(
        "../assets/platform/windows/png/makudon-shuttle-256.png"
    ))?;
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Makudon Shuttle")
            .with_decorations(!cfg!(windows))
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([920.0, 640.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "Makudon Shuttle",
        options,
        Box::new(move |cc| Ok(Box::new(ui::Shuttle::new(cc, store, settings, warning)?))),
    )
    .map_err(|e| anyhow::anyhow!("无法启动窗口：{e}"))
}
