//! The train controller: the strip with the trains, the throttle of the selected one, and the form
//! to add or to change a train.

mod form;
mod strip;
#[cfg(test)]
mod tests;
mod throttle;

use crate::control::{Operation, Snapshot};
use crate::localization::Localization;
use common::command::{DecoderFunction, FunctionState};
use common::equipment::Equipment;
use common::id::LocomotiveId;
use common::locomotive::Locomotive;
use common::speed::{Direction, Speed};
use common::state::LayoutRuntimeState;
use eframe::egui::{Key, Modifiers, Ui};
use form::{FormAction, LocomotiveForm};
use layout::rolling_stock::SymbolImages;

/// The steps of the slider. Decoders do not have more.
const SPEED_STEPS: u8 = 126;
/// How much one press of a key changes the speed.
const KEY_STEPS: i16 = 6;

/// The keys of the first functions. The lights also have their own one.
const FUNCTION_KEYS: [Key; 12] = [
    Key::F1,
    Key::F2,
    Key::F3,
    Key::F4,
    Key::F5,
    Key::F6,
    Key::F7,
    Key::F8,
    Key::F9,
    Key::F10,
    Key::F11,
    Key::F12,
];
const TRAIN_KEYS: [Key; 9] = [
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
];

/// What the user asked for from the train controller.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TrainAction {
    /// Open the form for a new train.
    Add,
    /// Open the form for this train.
    Edit(LocomotiveId),
    /// Do something on the railway.
    Operate(Operation),
    /// Stop a train, and forget it.
    Remove(LocomotiveId),
    /// Keep a new or a changed train.
    Save(Locomotive),
    /// Control this train.
    Select(LocomotiveId),
}

/// The state of the train controller.
#[derive(Default)]
pub(crate) struct TrainController {
    form: Option<LocomotiveForm>,
    images: SymbolImages,
    selected: Option<LocomotiveId>,
}

impl TrainController {
    /// Shows the strip and the throttle at the sides of the space that is left.
    pub(crate) fn show(&mut self, ui: &mut Ui, snapshot: &Snapshot, texts: &Localization) -> Vec<TrainAction> {
        let mut actions = Vec::new();
        let selected = self.selected(&snapshot.equipment);
        if self.form.is_none() {
            actions.extend(shortcuts(ui, snapshot, selected));
        }
        strip::show(ui, &mut self.images, snapshot, selected, texts, &mut actions);
        let train = selected.and_then(|id| snapshot.equipment.locomotive(id));
        throttle::show(ui, &mut self.images, snapshot, train, texts, &mut actions);

        if let Some(form) = &mut self.form {
            match form.show(ui.ctx(), &mut self.images, &snapshot.equipment, texts) {
                Some(FormAction::Close) => self.form = None,
                Some(FormAction::Remove(id)) => {
                    self.form = None;
                    actions.push(TrainAction::Remove(id));
                }
                Some(FormAction::Save(locomotive)) => {
                    self.form = None;
                    actions.push(TrainAction::Save(locomotive));
                }
                None => {}
            }
        }
        actions
    }

    /// Opens the form for a new train.
    pub(crate) fn add(&mut self) {
        self.form = LocomotiveForm::new_train();
    }

    /// Opens the form for a train.
    pub(crate) fn edit(&mut self, locomotive: &Locomotive) {
        self.form = Some(LocomotiveForm::edit(locomotive));
    }

    /// Chooses the train of the throttle.
    pub(crate) fn select(&mut self, id: LocomotiveId) {
        self.selected = Some(id);
    }

    /// Returns the chosen train, or the first one.
    fn selected(&self, equipment: &Equipment) -> Option<LocomotiveId> {
        self.selected
            .filter(|id| equipment.locomotive(*id).is_some())
            .or_else(|| equipment.locomotives().first().map(|first| first.id))
    }
}

/// Returns the closest step of a speed.
fn step_of(speed: Speed) -> u8 {
    (speed.value() * f32::from(SPEED_STEPS)).round() as u8
}

fn speed_of(step: u8) -> Speed {
    Speed::saturating(f32::from(step) / f32::from(SPEED_STEPS))
}

/// Reads the keys that control the trains. They never reach the widgets: an arrow would also move
/// the focus.
fn shortcuts(ui: &Ui, snapshot: &Snapshot, selected: Option<LocomotiveId>) -> Vec<TrainAction> {
    let mut actions = Vec::new();
    if ui.ctx().text_edit_focused() {
        return actions;
    }
    let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let trains = snapshot.equipment.locomotives();
    for (key, train) in TRAIN_KEYS.into_iter().zip(trains) {
        if pressed(key) {
            actions.push(TrainAction::Select(train.id));
        }
    }
    let Some(id) = selected else { return actions };
    let state = snapshot.state.locomotive(id);

    for (key, steps) in [(Key::ArrowUp, KEY_STEPS), (Key::ArrowDown, -KEY_STEPS)] {
        if pressed(key) {
            let step = i16::from(step_of(state.requested_speed())) + steps;
            let step = u8::try_from(step.clamp(0, i16::from(SPEED_STEPS))).unwrap_or(0);
            actions.push(TrainAction::Operate(Operation::Drive(id, speed_of(step))));
        }
    }
    for (key, direction) in [
        (Key::ArrowLeft, Direction::Reverse),
        (Key::ArrowRight, Direction::Forward),
    ] {
        // The same direction again would stop the train.
        if pressed(key) && state.direction() != direction {
            actions.push(TrainAction::Operate(Operation::ChangeDirection(id, direction)));
        }
    }
    let lights = std::iter::once((Key::L, DecoderFunction::ALL[0]));
    let others = FUNCTION_KEYS.into_iter().zip(DecoderFunction::ALL.into_iter().skip(1));
    for (key, function) in lights.chain(others) {
        if pressed(key) {
            actions.push(toggle(&snapshot.state, id, function));
        }
    }
    actions
}

fn toggle(state: &LayoutRuntimeState, id: LocomotiveId, function: DecoderFunction) -> TrainAction {
    let next: FunctionState = state.locomotive(id).function(function).toggled();
    TrainAction::Operate(Operation::SetFunction(id, function, next))
}

fn direction_key(direction: Direction) -> &'static str {
    match direction {
        Direction::Forward => "train-forward",
        Direction::Reverse => "train-reverse",
    }
}
