//! The `commander` binary: opens the main window.

use anyhow::{Context as _, anyhow};
use app::APP_NAME;
use app::about::AppInfo;
use app::control::Control;
use app::files::SystemDialogs;
use app::localization::{Locale, Localization};
use app::message::Notifier;
use app::shell::CommanderApp;
#[cfg(target_os = "linux")]
use app::system_theme;
use app::theme;
use eframe::egui::ViewportBuilder;
use std::env;
use std::path::PathBuf;
use std::sync::mpsc::channel;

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
            let (sender, messages) = channel();
            let ctx = creation.egui_ctx.clone();
            let notifier = Notifier::new(sender, move || ctx.request_repaint());
            let mut control = Control::start(data_folder(), notifier)?;
            // The only command station for now is the simulated one, where nothing can go wrong.
            control.connect();
            Ok(Box::new(CommanderApp::new(
                localization,
                AppInfo::current(),
                control,
                messages,
                Box::new(SystemDialogs),
            )))
        }),
    )
    .map_err(|error| anyhow!("cannot open the window: {error}"))
}

/// Returns the folder of the user for the data of the application, as each system defines it.
fn data_folder() -> Option<PathBuf> {
    let variable = |name| env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let parent = if cfg!(target_os = "windows") {
        variable("APPDATA")
    } else if cfg!(target_os = "macos") {
        variable("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        variable("XDG_DATA_HOME").or_else(|| variable("HOME").map(|home| home.join(".local/share")))
    };
    parent.map(|parent| parent.join(APP_ID))
}
