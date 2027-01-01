//! The controls of the selected train.

use super::{SPEED_STEPS, TrainAction, direction_key, speed_of, step_of, toggle};
use crate::control::{Operation, Snapshot};
use crate::localization::Localization;
use crate::theme::{self, Palette};
use common::command::{DecoderFunction, FunctionState};
use common::locomotive::Locomotive;
use common::speed::{Direction, Speed};
use common::state::{ConnectionState, EmergencyStop};
use eframe::egui::{Align, Button, Frame, Layout, Margin, Panel, RichText, ScrollArea, Sense, Slider, Ui, vec2};
use layout::icons::{ButtonState, Icon, stacked_button};
use layout::rolling_stock::SymbolImages;

const DRAWING_HEIGHT: f32 = 50.0;
const FUNCTIONS_IN_A_ROW: usize = 4;
const GAP: f32 = 8.0;
/// Space for the scroll bar, which egui draws above the content.
const SCROLL_BAR_WIDTH: f32 = 8.0;
const WIDTH: f32 = 300.0;

pub(super) fn show(
    ui: &mut Ui,
    images: &mut SymbolImages,
    snapshot: &Snapshot,
    train: Option<&Locomotive>,
    texts: &Localization,
    actions: &mut Vec<TrainAction>,
) {
    let frame = Frame::new()
        .fill(Palette::of(ui.ctx().theme()).surface)
        .inner_margin(Margin::same(theme::PADDING));
    Panel::right("throttle")
        .exact_size(WIDTH)
        .frame(frame)
        .resizable(false)
        .show(ui, |ui| match train {
            Some(train) => controls(ui, images, snapshot, train, texts, actions),
            None => {
                ui.heading(texts.text("train-none"));
                ui.label(texts.text("train-none-hint"));
                if ui.button(texts.text("train-add-first")).clicked() {
                    actions.push(TrainAction::Add);
                }
            }
        });
}

fn controls(
    ui: &mut Ui,
    images: &mut SymbolImages,
    snapshot: &Snapshot,
    train: &Locomotive,
    texts: &Localization,
    actions: &mut Vec<TrainAction>,
) {
    let (place, _) = ui.allocate_exact_size(vec2(ui.available_width(), DRAWING_HEIGHT), Sense::hover());
    images.paint_train(ui.painter(), std::iter::once(&train.symbol).chain(&train.cars), place);

    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(texts.text("train-edit")).clicked() {
                actions.push(TrainAction::Edit(train.id));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(eframe::egui::Label::new(RichText::new(train.name.as_str()).heading()).truncate());
            });
        });
    });

    let state = snapshot.state.locomotive(train.id);
    let is_connected = snapshot.state.connection() == ConnectionState::Connected;
    let can_drive = is_connected && snapshot.state.emergency_stop() == EmergencyStop::Inactive;
    let percentage = |speed: Speed| [("speed", speed.percentage().to_string())];

    ui.label(
        RichText::new(texts.text_with("train-speed", &percentage(state.reported_speed()))).font(theme::semi_bold(38.0)),
    );
    // Always there, so that the controls below never move.
    ui.label(
        RichText::new(texts.text_with("train-requested", &percentage(state.requested_speed())))
            .small()
            .weak(),
    );

    let mut step = step_of(state.requested_speed());
    ui.spacing_mut().slider_width = ui.available_width();
    let slider = Slider::new(&mut step, 0..=SPEED_STEPS).show_value(false);
    let slider = ui.add_enabled(can_drive, slider);
    let name = texts.text("train-slider");
    slider.widget_info(|| {
        let speed = f64::from(step_of(state.requested_speed()));
        eframe::egui::WidgetInfo::slider(can_drive, speed, &name)
    });
    if slider.changed() {
        actions.push(TrainAction::Operate(Operation::Drive(train.id, speed_of(step))));
    }

    let width = (ui.available_width() - GAP * 2.0) / 3.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        let size = vec2(width, theme::CONTROL_HEIGHT);
        let direction = |ui: &mut Ui, direction: Direction| {
            let is_current = state.direction() == direction;
            let icon = match direction {
                Direction::Forward => Icon::Forward,
                Direction::Reverse => Icon::Reverse,
            };
            let button = button_state(is_connected, is_current);
            // The same direction again would stop the train.
            (stacked_button(ui, icon, &texts.text(direction_key(direction)), button, size).clicked() && !is_current)
                .then_some(Operation::ChangeDirection(train.id, direction))
        };
        let reverse = direction(ui, Direction::Reverse);
        let stop = stacked_button(ui, Icon::Stop, &texts.text("train-stop"), ButtonState::Enabled, size)
            .clicked()
            .then_some(Operation::Drive(train.id, Speed::STOPPED));
        let forward = direction(ui, Direction::Forward);
        actions.extend([reverse, stop, forward].into_iter().flatten().map(TrainAction::Operate));
    });

    ui.add_space(GAP);
    ui.label(texts.text("train-functions"));
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let columns = FUNCTIONS_IN_A_ROW as f32;
        let width = (ui.available_width() - SCROLL_BAR_WIDTH - GAP * (columns - 1.0)) / columns;
        for (row, functions) in DecoderFunction::ALL.chunks(FUNCTIONS_IN_A_ROW).enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for (column, function) in functions.iter().enumerate() {
                    let is_on = state.function(*function) == FunctionState::On;
                    let size = vec2(width, theme::CONTROL_HEIGHT);
                    let response = match row * FUNCTIONS_IN_A_ROW + column {
                        0 => {
                            let button = button_state(is_connected, is_on);
                            stacked_button(ui, Icon::Lights, &texts.text("train-lights"), button, size)
                        }
                        number => {
                            let button = Button::new(format!("F{number}")).min_size(size).selected(is_on);
                            ui.add_enabled(is_connected, button)
                        }
                    };
                    if response.clicked() {
                        actions.push(toggle(&snapshot.state, train.id, *function));
                    }
                }
            });
        }
    });
}

fn button_state(is_enabled: bool, is_selected: bool) -> ButtonState {
    match (is_enabled, is_selected) {
        (false, _) => ButtonState::Disabled,
        (true, false) => ButtonState::Enabled,
        (true, true) => ButtonState::Selected,
    }
}
