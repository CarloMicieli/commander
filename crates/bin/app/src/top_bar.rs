//! The bar at the top of the window: the modes, the command station, the button that stops all
//! trains, and the application menu.

use crate::APP_NAME;
use crate::localization::Localization;
use crate::shell::Mode;
use crate::theme::{self, Palette};
use common::state::ConnectionState;
use eframe::egui::{
    Align, Atom, AtomKind, AtomPaintArgs, Button, Frame, IntoSizedResult, Key, KeyboardShortcut, Layout, Margin,
    Modifiers, Panel, RichText, Role, SizedAtomKind, Stroke, Ui, Vec2, WidgetInfo, containers::menu::MenuButton, vec2,
};
use layout::icons::Icon;
use std::sync::Arc;

const DOT_SIZE: f32 = 18.0;
const ICON_SIZE: Vec2 = vec2(18.0, 12.0);
const ICON_LINE_WIDTH: f32 = 2.0;
/// Shown in the menu. egui itself closes the window when this shortcut is pressed.
pub(crate) const QUIT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Q);
const MENU_WIDTH: f32 = 240.0;
const STOP_WIDTH: f32 = 140.0;

/// What the user asked for from the top bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TopBarAction {
    ChangeMode(Mode),
    Connect,
    Disconnect,
    Export,
    Import,
    OpenAbout,
    Quit,
    StopAll,
}

pub(crate) fn show(ui: &mut Ui, mode: Mode, connection: ConnectionState, texts: &Localization) -> Option<TopBarAction> {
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
                ui.add_space(f32::from(theme::PADDING));
                let chosen = modes(ui, mode, texts);
                let other = ui
                    .with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let from_menu = app_menu(ui, texts);
                        let stop = stop_button(ui, texts);
                        let from_station = station_button(ui, connection, texts);
                        stop.or(from_menu).or(from_station)
                    })
                    .inner;
                other.or(chosen)
            })
            .inner
        })
        .inner
}

fn modes(ui: &mut Ui, mode: Mode, texts: &Localization) -> Option<TopBarAction> {
    let mut chosen = None;
    for (icon, key, choice) in [
        (Icon::Drive, "mode-drive", Mode::Drive),
        (Icon::Editor, "mode-editor", Mode::Editor),
    ] {
        let button = Button::new((icon.atom(), texts.text(key))).selected(mode == choice);
        if ui.add(button).clicked() && mode != choice {
            chosen = Some(TopBarAction::ChangeMode(choice));
        }
    }
    chosen
}

/// It is in the same place in every mode.
fn stop_button(ui: &mut Ui, texts: &Localization) -> Option<TopBarAction> {
    let text = RichText::new(texts.text("stop-all"))
        .color(theme::ON_ALERT)
        .font(theme::semi_bold(17.0));
    let button = Button::new((Icon::StopAll.atom_in(theme::ON_ALERT), text))
        .fill(theme::STOP)
        .min_size(vec2(STOP_WIDTH, theme::CONTROL_HEIGHT));
    ui.add(button)
        .on_hover_text(texts.text("stop-all-keys"))
        .clicked()
        .then_some(TopBarAction::StopAll)
}

fn station_button(ui: &mut Ui, connection: ConnectionState, texts: &Localization) -> Option<TopBarAction> {
    let (icon, key, hint, action) = match connection {
        ConnectionState::Connected => (
            Icon::Connected,
            "station-connected",
            "station-disconnect",
            TopBarAction::Disconnect,
        ),
        ConnectionState::Disconnected => (
            Icon::Disconnected,
            "station-disconnected",
            "station-connect",
            TopBarAction::Connect,
        ),
    };
    let palette = Palette::of(ui.ctx().theme());
    let color = match connection {
        ConnectionState::Connected => palette.connected,
        ConnectionState::Disconnected => palette.text_muted,
    };
    let status = Atom::paint(Vec2::splat(DOT_SIZE), move |ui: &Ui, args: AtomPaintArgs| {
        icon.paint(ui.painter(), args.rect, color);
    });
    ui.button((status, texts.text(key)))
        .on_hover_text(texts.text(hint))
        .clicked()
        .then_some(action)
}

/// The menu opens from one button at the end of the top bar: the design has no menu bar.
fn app_menu(ui: &mut Ui, texts: &Localization) -> Option<TopBarAction> {
    let button = Button::new(menu_icon()).min_size(Vec2::splat(theme::CONTROL_HEIGHT));
    let (response, menu) = MenuButton::from_button(button).ui(ui, |ui| {
        ui.set_min_width(MENU_WIDTH);
        let mut action = None;
        for (key, choice) in [
            ("menu-import", TopBarAction::Import),
            ("menu-export", TopBarAction::Export),
            ("menu-about", TopBarAction::OpenAbout),
        ] {
            if ui.button(texts.text(key)).clicked() {
                action = Some(choice);
            }
        }
        ui.separator();
        let shortcut = ui.ctx().format_shortcut(&QUIT);
        let quit = Button::new(texts.text("menu-quit")).shortcut_text(shortcut);
        if ui.add(quit).clicked() {
            action = Some(TopBarAction::Quit);
        }
        action
    });
    // The button has only an icon: the name is for the tooltip and for screen readers.
    let name = texts.text("menu-open");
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
