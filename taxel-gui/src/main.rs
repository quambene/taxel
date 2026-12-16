// Release builds: no console window next to the app on Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::{egui::ViewportBuilder, Renderer};
use env_logger::{Builder, Env};
use log::{info, warn};
use std::cell::Cell;
use taxel_gui::TaxelApp;

fn main() -> Result<(), anyhow::Error> {
    // Init logging
    let env = Env::default().default_filter_or("info");
    Builder::from_env(env).init();

    // Use hot reload in debug mode
    #[cfg(debug_assertions)]
    dioxus_devtools::connect_subsecond();

    let persistence_path = dirs::config_dir().map(|path| path.join("taxel").join("settings.ron"));

    if let Some(path) = &persistence_path {
        info!("Persist settings at: {}", path.display());
    } else {
        warn!("No config directory found, settings will not be persisted");
    }

    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/taxel.png"))?;
    let options = |renderer| eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_maximized(true)
            .with_icon(icon.clone()),
        persistence_path: persistence_path.clone(),
        renderer,
        ..Default::default()
    };

    info!("Run app");

    // Prefer wgpu (Metal on macOS, Vulkan/DX12 elsewhere). Retry with OpenGL
    // (glow) if wgpu fails, which can fall back to software rendering. eframe
    // reuses its event loop, so a second run is possible.
    let app_started = Cell::new(false);
    let result = run(options(Renderer::Wgpu), &app_started);

    let result = match result {
        Err(eframe::Error::Wgpu(err)) if !app_started.get() => {
            warn!("Can't start with wgpu ({err}), falling back to OpenGL");
            run(options(Renderer::Glow), &app_started)
        }
        result => result,
    };

    result.map_err(|err| anyhow::anyhow!(err.to_string()))?;

    Ok(())
}

fn run(options: eframe::NativeOptions, app_started: &Cell<bool>) -> Result<(), eframe::Error> {
    eframe::run_native(
        "Taxel",
        options,
        Box::new(|ctx| {
            app_started.set(true);
            Ok(Box::new(TaxelApp::new(ctx)))
        }),
    )
}
