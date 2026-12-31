//! The `commander` binary: opens the main window.

use anyhow::{Context as _, anyhow};
use app::APP_NAME;
use app::about::AppInfo;
use app::localization::{Locale, Localization};
use app::shell::CommanderApp;
#[cfg(target_os = "linux")]
use app::system_theme;
use app::theme;
use eframe::egui::ViewportBuilder;

/// Links the window to `commander.desktop`, so that the desktop shows its name and icon.
const APP_ID: &str = "commander";
const ICON: &[u8] = include_bytes!("../../../../assets/icons/commander-256.png");
const INITIAL_SIZE: [f32; 2] = [1280.0, 720.0];
const MINIMUM_SIZE: [f32; 2] = [1024.0, 600.0];

fn main() -> anyhow::Result<()> {
    let localization = Localization::new(Locale::from_system()).context("cannot load the translations")?;
    let icon = eframe::icon_data::from_png_bytes(ICON).context("cannot read the application icon")?;

    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id(APP_ID)
            .with_icon(icon)
            .with_inner_size(INITIAL_SIZE)
            .with_min_inner_size(MINIMUM_SIZE)
            .with_title(APP_NAME),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|creation| {
            theme::install(&creation.egui_ctx);
            #[cfg(target_os = "linux")]
            system_theme::follow(&creation.egui_ctx);
            Ok(Box::new(CommanderApp::new(localization, AppInfo::current())))
        }),
    )
    .map_err(|error| anyhow!("cannot open the window: {error}"))
}
