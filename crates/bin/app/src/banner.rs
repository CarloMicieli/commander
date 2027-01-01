//! The messages above the panel. Each one says what happened, and offers one thing to do.

use crate::control::{Operation, Snapshot};
use crate::localization::Localization;
use crate::message::{ImportFailure, Problem};
use crate::theme;
use common::state::EmergencyStop;
use eframe::egui::{Align, Color32, Frame, Label, Layout, Margin, Panel, RichText, Ui};

/// What the user answered.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum BannerAction {
    /// Connect to the command station again.
    Connect,
    /// Hide the problem.
    Dismiss,
    /// Hide the problem, and do this.
    Perform(Operation),
}

/// Shows that the trains are stopped, and the latest problem.
pub(crate) fn show(
    ui: &mut Ui,
    snapshot: &Snapshot,
    problem: Option<Problem>,
    texts: &Localization,
) -> Option<BannerAction> {
    let mut action = None;
    if snapshot.state.emergency_stop() == EmergencyStop::Active {
        let (text, button) = (texts.text("banner-stopped"), texts.text("banner-release"));
        if row(ui, "banner-stopped", theme::STOP, &text, &button) {
            action = Some(BannerAction::Perform(Operation::Release));
        }
    }
    if let Some(problem) = problem {
        let (button, answer) = match problem {
            Problem::NotConnected | Problem::StationLost => ("banner-connect", BannerAction::Connect),
            Problem::SignalNotConfirmed(id, aspect) => {
                let again = Operation::SetSignal(id, aspect);
                ("banner-try-again", BannerAction::Perform(again))
            }
            Problem::TurnoutNotConfirmed(id, position) => {
                let again = Operation::MoveTurnout(id, position);
                ("banner-try-again", BannerAction::Perform(again))
            }
            _ => ("banner-dismiss", BannerAction::Dismiss),
        };
        let fill = match problem {
            Problem::StationLost | Problem::StopNotSent => theme::STOP,
            _ => theme::WARNING,
        };
        let text = describe(problem, snapshot, texts);
        if row(ui, "banner-problem", fill, &text, &texts.text(button)) {
            action = Some(answer);
        }
    }
    action
}

fn row(ui: &mut Ui, id: &str, fill: Color32, text: &str, button: &str) -> bool {
    let frame = Frame::new()
        .fill(fill)
        .inner_margin(Margin::symmetric(theme::PADDING, 6));
    Panel::top(id.to_owned())
        .frame(frame)
        .resizable(false)
        .show(ui, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let is_clicked = ui.button(button).clicked();
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(Label::new(RichText::new(text).color(theme::ON_ALERT).strong()).wrap());
                });
                is_clicked
            })
            .inner
        })
        .inner
}

fn describe(problem: Problem, snapshot: &Snapshot, texts: &Localization) -> String {
    let key = match problem {
        Problem::AddressInUse => "problem-address-in-use",
        Problem::CommandNotSent => "problem-command-not-sent",
        Problem::EditRefused => "problem-edit-refused",
        Problem::ExportFailed => "problem-export-failed",
        Problem::ImportFailed(ImportFailure::Access) => "problem-import-access",
        Problem::ImportFailed(ImportFailure::Damaged) => "problem-import-damaged",
        Problem::ImportFailed(ImportFailure::Invalid) => "problem-import-invalid",
        Problem::ImportFailed(ImportFailure::Version) => "problem-import-version",
        Problem::LayoutDamaged => "problem-layout-damaged",
        Problem::NoAddress => "problem-no-address",
        Problem::NotConnected => "problem-not-connected",
        Problem::NotSaved => "problem-not-saved",
        Problem::SignalNotConfirmed(id, _) => {
            let signal = snapshot.equipment.signal(id);
            let name = signal.map(|known| known.name.to_string()).unwrap_or_default();
            return texts.text_with("problem-signal-not-confirmed", &[("name", name)]);
        }
        Problem::StationLost => "problem-station-lost",
        Problem::StopNotSent => "problem-stop-not-sent",
        Problem::TurnoutNotConfirmed(id, _) => {
            let turnout = snapshot.equipment.turnout(id);
            let name = turnout.map(|known| known.name.to_string()).unwrap_or_default();
            return texts.text_with("problem-turnout-not-confirmed", &[("name", name)]);
        }
    };
    texts.text(key)
}
