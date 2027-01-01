//! The About dialog.

use crate::localization::Localization;
use crate::theme::{self, Palette};
use eframe::egui::{Context, Frame, Grid, Id, Modal, RichText, Ui};

/// Names, which are the same in every language.
const DRAWINGS_CREDIT: &str = "Stagniweb, Rusty Shed (CC BY-SA 3.0)";
const DRAWINGS_SOURCE: &str = "https://www.stagniweb.it/mm_jlist.htm";
const WIDTH: f32 = 460.0;

/// What the About dialog says about the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppInfo {
    author: String,
    license: &'static str,
    repository: &'static str,
    version: &'static str,
}

impl AppInfo {
    /// Returns the information of this build, taken from the `Cargo.toml` of the workspace.
    pub fn current() -> Self {
        Self {
            author: author_names(env!("CARGO_PKG_AUTHORS")),
            license: env!("CARGO_PKG_LICENSE"),
            repository: env!("CARGO_PKG_REPOSITORY"),
            version: env!("CARGO_PKG_VERSION"),
        }
    }
}

/// Returns the names in a Cargo list of authors (`Name <email>`, separated by colons), without the
/// e-mail addresses.
fn author_names(authors: &str) -> String {
    authors
        .split(':')
        .map(|author| author.split('<').next().unwrap_or_default().trim())
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Shows the dialog above the rest of the window, and returns whether the user closed it.
pub fn about_dialog(ctx: &Context, localization: &Localization, info: &AppInfo) -> bool {
    let frame = Frame::popup(&ctx.global_style()).inner_margin(f32::from(theme::PADDING) * 1.5);
    let modal = Modal::new(Id::unique("about")).frame(frame).show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.heading(localization.text("about-title"));
        ui.label(localization.text("about-description"));
        ui.separator();
        details(ui, localization, info);
        ui.separator();
        ui.vertical_centered_justified(|ui| ui.button(localization.text("about-close")).clicked())
            .inner
    });
    modal.inner || modal.should_close()
}

fn details(ui: &mut Ui, localization: &Localization, info: &AppInfo) {
    let palette = Palette::of(ui.ctx().theme());
    let name = |ui: &mut Ui, key: &str| {
        ui.label(RichText::new(localization.text(key)).color(palette.text_muted));
    };
    // The rows hold text, not controls: they do not need the height of a button.
    ui.spacing_mut().interact_size.y = 0.0;
    Grid::new("about-details").num_columns(2).show(ui, |ui| {
        name(ui, "about-version");
        ui.label(info.version);
        ui.end_row();

        name(ui, "about-author");
        ui.label(&info.author);
        ui.end_row();

        name(ui, "about-license");
        ui.label(info.license);
        ui.end_row();

        name(ui, "about-repository");
        ui.hyperlink(info.repository);
        ui.end_row();

        // The licence of the drawings asks for the credit.
        name(ui, "about-drawings");
        ui.hyperlink_to(DRAWINGS_CREDIT, DRAWINGS_SOURCE);
        ui.end_row();
    });
    ui.reset_style();
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case("Ada <ada@example.com>", "Ada")]
    #[case("Ada", "Ada")]
    #[case("Ada <ada@example.com>:Grace Hopper", "Ada, Grace Hopper")]
    #[case("", "")]
    fn it_should_show_the_authors_without_their_email(#[case] authors: &str, #[case] expected: &str) {
        assert_eq!(expected, author_names(authors));
    }

    #[test]
    fn it_should_take_the_information_from_the_cargo_manifest() {
        let info = AppInfo::current();

        assert_eq!(env!("CARGO_PKG_VERSION"), info.version);
        assert_eq!("Apache-2.0", info.license);
        assert_eq!("https://github.com/CarloMicieli/commander", info.repository);
        assert!(!info.author.is_empty() && !info.author.contains('@'));
    }
}
