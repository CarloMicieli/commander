//! The main window: the top bar with the application menu, and the area below it.

use crate::APP_NAME;
use crate::about::{AppInfo, about_dialog};
use crate::localization::Localization;
use crate::theme::{self, Palette};
use eframe::egui::{
    Align, Atom, AtomKind, AtomPaintArgs, Button, CentralPanel, Frame, IntoSizedResult, Key, KeyboardShortcut, Layout,
    Margin, Modifiers, Panel, RichText, Role, SizedAtomKind, Stroke, Ui, Vec2, ViewportCommand, WidgetInfo,
    containers::menu::MenuButton, vec2,
};
use std::sync::Arc;

const ICON_SIZE: Vec2 = vec2(18.0, 12.0);
const ICON_LINE_WIDTH: f32 = 2.0;
/// Shown in the menu. egui itself closes the window when this shortcut is pressed.
const QUIT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Q);
const MENU_WIDTH: f32 = 240.0;

/// What the user asked for from the main window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShellAction {
    OpenAbout,
    Quit,
}

/// The state of the main window.
pub struct CommanderApp {
    about_open: bool,
    info: AppInfo,
    localization: Localization,
}

impl CommanderApp {
    /// Creates the window with no dialog open.
    pub fn new(localization: Localization, info: AppInfo) -> Self {
        Self {
            about_open: false,
            info,
            localization,
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        let from_menu = top_bar(ui, &self.localization);
        CentralPanel::default()
            .frame(Frame::new().fill(Palette::of(ui.ctx().theme()).desk))
            .show(ui, |_| {});

        if self.about_open && about_dialog(ui.ctx(), &self.localization, &self.info) {
            self.about_open = false;
        }

        if let Some(action) = from_menu {
            self.perform(ui, action);
        }
    }

    fn perform(&mut self, ui: &Ui, action: ShellAction) {
        match action {
            ShellAction::OpenAbout => {
                self.about_open = true;
                ui.ctx().request_repaint();
            }
            ShellAction::Quit => ui.ctx().send_viewport_cmd(ViewportCommand::Close),
        }
    }
}

impl eframe::App for CommanderApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

fn top_bar(ui: &mut Ui, localization: &Localization) -> Option<ShellAction> {
    let frame = Frame::new()
        .fill(Palette::of(ui.ctx().theme()).surface)
        .inner_margin(Margin::symmetric(theme::PADDING, 0));
    Panel::top("top-bar")
        .exact_size(theme::TOP_BAR_HEIGHT)
        .frame(frame)
        .resizable(false)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(RichText::new(APP_NAME).font(theme::semi_bold(20.0)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| app_menu(ui, localization))
                    .inner
            })
            .inner
        })
        .inner
}

/// The menu opens from one button at the end of the top bar: the design has no menu bar.
fn app_menu(ui: &mut Ui, localization: &Localization) -> Option<ShellAction> {
    let button = Button::new(menu_icon()).min_size(Vec2::splat(theme::CONTROL_HEIGHT));
    let (response, menu) = MenuButton::from_button(button).ui(ui, |ui| {
        ui.set_min_width(MENU_WIDTH);
        let mut action = None;
        if ui.button(localization.text("menu-about")).clicked() {
            action = Some(ShellAction::OpenAbout);
        }
        ui.separator();
        let shortcut = ui.ctx().format_shortcut(&QUIT);
        let quit = Button::new(localization.text("menu-quit")).shortcut_text(shortcut);
        if ui.add(quit).clicked() {
            action = Some(ShellAction::Quit);
        }
        action
    });
    // The button has only an icon: the name is for the tooltip and for screen readers.
    let name = localization.text("menu-open");
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    if menu.is_none() {
        response.on_hover_text(name);
    }
    menu.and_then(|menu| menu.inner)
}

/// Three horizontal lines. They are painted, because the fonts do not have this symbol.
fn menu_icon() -> Atom<'static> {
    AtomKind::closure(|_, _| IntoSizedResult {
        intrinsic_size: ICON_SIZE,
        sized: SizedAtomKind::Paint {
            paint: Arc::new(|ui: &Ui, args: AtomPaintArgs| {
                let rect = args.rect;
                let stroke = Stroke::new(ICON_LINE_WIDTH, args.fallback_text_color);
                for line_y in [rect.top(), rect.center().y, rect.bottom()] {
                    ui.painter().hline(rect.x_range(), line_y, stroke);
                }
            }),
            size: ICON_SIZE,
        },
    })
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::Locale;
    use claims::assert_ok;
    use eframe::egui::{Event, Theme};
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable as _;
    use rstest::rstest;

    fn window(locale: Locale) -> Harness<'static, CommanderApp> {
        window_with_theme(locale, Theme::Light)
    }

    fn window_with_theme(locale: Locale, theme: Theme) -> Harness<'static, CommanderApp> {
        let app = CommanderApp::new(assert_ok!(Localization::new(locale)), AppInfo::current());
        let mut harness = Harness::builder()
            .with_context_setup(theme::install)
            .with_size([1024.0, 600.0])
            .with_theme(theme)
            .build_ui_state(|ui, app: &mut CommanderApp| app.show(ui), app);
        harness.run();
        harness
    }

    fn open_menu(harness: &mut Harness<'_, CommanderApp>) {
        harness.get_by_label("Menu").click();
        harness.run();
    }

    fn open_about(harness: &mut Harness<'_, CommanderApp>, about: &str) {
        open_menu(harness);
        harness.get_by_label(about).click();
        harness.run();
        assert!(harness.state().about_open);
    }

    /// Sees only the commands of the last frame. The harness runs one frame for each input event.
    fn asks_to_close(harness: &mut Harness<'_, CommanderApp>) -> bool {
        harness.step();
        harness
            .output()
            .viewport_output
            .values()
            .any(|viewport| viewport.commands.contains(&ViewportCommand::Close))
    }

    #[rstest]
    #[case(Locale::EnUs, "About Commander", "Quit")]
    #[case(Locale::ItIt, "Informazioni su Commander", "Esci")]
    fn it_should_open_the_menu_from_its_button(
        #[case] locale: Locale,
        #[case] about: &str,
        #[case] quit: &str,
        #[values(Theme::Dark, Theme::Light)] theme: Theme,
    ) {
        let mut harness = window_with_theme(locale, theme);
        assert!(harness.query_by_label(about).is_none());

        open_menu(&mut harness);

        assert!(harness.query_by_label(about).is_some());
        assert!(harness.query_by_label_contains(quit).is_some());
    }

    #[rstest]
    #[case(Locale::EnUs, "About Commander", ["Version", "Author", "Licence", "Repository"])]
    #[case(Locale::ItIt, "Informazioni su Commander", ["Versione", "Autore", "Licenza", "Repository"])]
    fn it_should_show_the_information_about_the_application(
        #[case] locale: Locale,
        #[case] about: &str,
        #[case] labels: [&str; 4],
        #[values(Theme::Dark, Theme::Light)] theme: Theme,
    ) {
        let mut harness = window_with_theme(locale, theme);

        open_about(&mut harness, about);

        let values = [
            env!("CARGO_PKG_VERSION"),
            "CarloMicieli",
            env!("CARGO_PKG_LICENSE"),
            env!("CARGO_PKG_REPOSITORY"),
        ];
        for text in labels.into_iter().chain(values) {
            assert!(harness.query_by_label(text).is_some(), "{text} is missing");
        }
    }

    #[rstest]
    #[case(Locale::EnUs, "About Commander", "Close")]
    #[case(Locale::ItIt, "Informazioni su Commander", "Chiudi")]
    fn it_should_close_the_dialog_with_its_button(#[case] locale: Locale, #[case] about: &str, #[case] close: &str) {
        let mut harness = window(locale);
        open_about(&mut harness, about);

        harness.get_by_label(close).click();
        harness.run();

        assert!(!harness.state().about_open);
    }

    #[test]
    fn it_should_close_the_dialog_with_escape() {
        let mut harness = window(Locale::EnUs);
        open_about(&mut harness, "About Commander");

        harness.key_press(Key::Escape);
        harness.run();

        assert!(!harness.state().about_open);
    }

    #[test]
    fn it_should_quit_from_the_menu() {
        let mut harness = window(Locale::EnUs);
        open_menu(&mut harness);

        harness.get_by_label_contains("Quit").click();

        assert!(asks_to_close(&mut harness));
    }

    #[rstest]
    #[case(false)]
    #[case(true)]
    fn it_should_quit_with_the_shortcut(#[case] about_open: bool) {
        let mut harness = window(Locale::EnUs);
        harness.state_mut().about_open = about_open;
        harness.run();
        assert!(!asks_to_close(&mut harness));

        harness.event(Event::Key {
            key: QUIT.logical_key,
            modifiers: QUIT.modifiers,
            physical_key: None,
            pressed: true,
            repeat: false,
        });

        assert!(asks_to_close(&mut harness));
    }
}
