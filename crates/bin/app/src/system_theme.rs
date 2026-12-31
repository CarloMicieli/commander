//! Follows the light or dark preference of the Linux desktop.
//!
//! `winit` does not report the system theme on Linux, so this module reads it from the
//! [settings portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html)
//! over D-Bus. The other platforms do not need it.

use eframe::egui::{Context, SystemTheme, Theme, ViewportCommand, ViewportId};
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::Duration;
use thiserror::Error;
use zbus::blocking::{Proxy, connection};
use zbus::zvariant::{OwnedValue, Value};

const DESTINATION: &str = "org.freedesktop.portal.Desktop";
const INTERFACE: &str = "org.freedesktop.portal.Settings";
const PATH: &str = "/org/freedesktop/portal/desktop";

const KEY: &str = "color-scheme";
const NAMESPACE: &str = "org.freedesktop.appearance";
/// The value of the setting for a dark theme. The others are "no preference" and "prefer light".
const PREFER_DARK: u32 = 1;

/// How long the portal can take to answer a call.
const CALL_TIMEOUT: Duration = Duration::from_secs(5);
/// How long the window can wait for the first value, so that it does not open in the wrong theme.
const STARTUP_TIMEOUT: Duration = Duration::from_millis(200);

/// Why the theme of the desktop is not available.
#[derive(Debug, Error)]
enum SystemThemeError {
    #[error("cannot start the thread that follows the desktop theme")]
    Thread(#[from] std::io::Error),
    #[error("cannot read the theme from the desktop portal")]
    Portal(#[from] zbus::Error),
}

/// Keeps the theme of `ctx` equal to the one of the desktop, from a background thread.
///
/// Call it before the first frame: it waits a short time for the current theme. Without a desktop
/// portal, the theme of `ctx` does not change.
pub fn follow(ctx: &Context) {
    let (ready, is_ready) = channel();
    let background = ctx.clone();
    let thread = thread::Builder::new().name("system-theme".to_owned()).spawn(move || {
        if let Err(error) = listen(&background, &ready) {
            report(&error);
        }
    });
    match thread {
        // Both a timeout and a failed thread leave the theme as it is.
        Ok(_) => drop(is_ready.recv_timeout(STARTUP_TIMEOUT)),
        Err(error) => report(&error.into()),
    }
}

fn report(error: &SystemThemeError) {
    let cause = std::error::Error::source(error)
        .map(ToString::to_string)
        .unwrap_or_default();
    eprintln!("warning: {error}: {cause}");
}

/// Applies the current theme, signals `ready`, and then applies every change.
fn listen(ctx: &Context, ready: &Sender<()>) -> Result<(), SystemThemeError> {
    let connection = connection::Builder::session()?.method_timeout(CALL_TIMEOUT).build()?;
    let portal = Proxy::new(&connection, DESTINATION, PATH, INTERFACE)?;
    // Before reading the value, so that no change is lost in between.
    let changes = portal.receive_signal_with_args("SettingChanged", &[(0, NAMESPACE), (1, KEY)])?;

    if let Some(theme) = theme_from(&read(&portal)?.into()) {
        apply(ctx, theme);
    }
    // Fails only when the window stopped waiting.
    let _ = ready.send(());

    for change in changes {
        let body = change.body();
        let (_, _, value): (&str, &str, Value<'_>) = body.deserialize()?;
        if let Some(theme) = theme_from(&value) {
            apply(ctx, theme);
        }
    }
    Ok(())
}

fn read(portal: &Proxy<'_>) -> zbus::Result<OwnedValue> {
    match portal.call("ReadOne", &(NAMESPACE, KEY)) {
        // Older portals have only `Read`.
        Err(zbus::Error::MethodError(..)) => portal.call("Read", &(NAMESPACE, KEY)),
        result => result,
    }
}

/// Returns `None` when `value` does not have the type of the setting.
fn theme_from(value: &Value<'_>) -> Option<Theme> {
    match value {
        Value::U32(PREFER_DARK) => Some(Theme::Dark),
        Value::U32(_) => Some(Theme::Light),
        // `Read` wraps the value twice.
        Value::Value(inner) => theme_from(inner),
        _ => None,
    }
}

fn apply(ctx: &Context, theme: Theme) {
    // egui uses the fallback because the platform reports no theme.
    ctx.options_mut(|options| options.fallback_theme = theme);
    // The title bar, where the application draws it. This also requests a repaint.
    let window_theme = match theme {
        Theme::Dark => SystemTheme::Dark,
        Theme::Light => SystemTheme::Light,
    };
    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::SetTheme(window_theme));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case::no_preference(Value::U32(0), Some(Theme::Light))]
    #[case::dark(Value::U32(1), Some(Theme::Dark))]
    #[case::light(Value::U32(2), Some(Theme::Light))]
    #[case::unknown(Value::U32(3), Some(Theme::Light))]
    #[case::nested(Value::Value(Box::new(Value::U32(1))), Some(Theme::Dark))]
    #[case::wrong_type(Value::from("dark"), None)]
    fn it_should_read_the_theme_from_the_setting(#[case] value: Value<'_>, #[case] expected: Option<Theme>) {
        assert_eq!(expected, theme_from(&value));
    }

    #[test]
    fn it_should_apply_the_theme_of_the_desktop() {
        let ctx = Context::default();
        theme::install(&ctx);
        assert_eq!(Theme::Light, ctx.theme());

        apply(&ctx, Theme::Dark);
        assert_eq!(Theme::Dark, ctx.theme());

        apply(&ctx, Theme::Light);
        assert_eq!(Theme::Light, ctx.theme());
    }
}
