use anyhow::Result;
use gpui::*;

pub mod components;
pub mod views;
pub mod app;

use app::HelioVaultApp;
use gpui::{App, Application, WindowOptions};

/// Launch the GPUI-based GUI for HelioVault
pub fn run_gui() -> Result<()> {
    // Initialize logging system before starting GUI
    crate::logging::init_logging()
        .map_err(|e| anyhow::anyhow!("Failed to initialize logging: {}", e))?;

    log::info!("Starting HelioVault GUI application");

    // Clean up old logs (keep last 7 days)
    if let Err(e) = crate::logging::cleanup_old_logs(7) {
        log::warn!("Failed to clean up old logs: {}", e);
    }

    Application::new().run(|cx: &mut App| {
        log::debug!("Creating main application window");

        // Phone-width window (390x844 - iPhone 14 Pro dimensions)
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Point::default(),
                size: size(px(390.0), px(844.0)),
            })),
            ..Default::default()
        };

        cx.open_window(window_options, |_, cx| {
            cx.new(|cx| HelioVaultApp::new(cx))
        }).unwrap();
        cx.activate(true);
        log::info!("Application window created and activated");
    });

    log::info!("GUI application terminated");
    Ok(())
}
