//! The settings of the selected piece, and the list of what is left to finish.

use crate::command::EditCommand;
use crate::editor::EditorAction;
use crate::template::{Group, Template};
use crate::toolbox::{template_key, template_of};
use common::address::AccessoryAddress;
use common::equipment::Equipment;
use common::layout::{Element, ElementId, IssueKind, LabelStyle, Layout, Piece, Span};
use common::name::{BlockName, LabelText, LayoutName, NameError, PlatformName, SignalName, TurnoutName};
use common::signal::{Signal, SignalAspect, SignalKind, SignalLights};
use common::turnout::{Polarity, ThreeWayPosition, Turnout, TurnoutPosition};
use egui::{Button, ComboBox, Margin, Response, RichText, TextEdit, Ui, vec2};
use layout::panel::{PanelAction, Scene};
use layout::texts::Texts;

/// Puts the text in the middle of a field as high as a button.
const FIELD_MARGIN: Margin = Margin::symmetric(12, 11);
const LABEL_STYLES: [(LabelStyle, &str); 3] = [
    (LabelStyle::Plain, "editor-style-plain"),
    (LabelStyle::StationBlack, "editor-style-black"),
    (LabelStyle::StationBlue, "editor-style-blue"),
];

/// The settings of a turnout or of a signal. They are stored apart from the piece, on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Settings {
    Signal(Signal),
    Turnout(Turnout),
}

/// The settings that the user is typing for one turnout or signal.
#[derive(Debug)]
struct AccessoryDraft {
    address: String,
    name: String,
    polarity: Polarity,
    settings: Settings,
}

impl AccessoryDraft {
    fn new(settings: Settings) -> Self {
        let (name, address, polarity) = match &settings {
            Settings::Signal(signal) => (signal.name.to_string(), signal.address, signal.polarity),
            Settings::Turnout(turnout) => (turnout.name.to_string(), turnout.address, turnout.polarity),
        };
        Self {
            address: address.map(|address| address.value().to_string()).unwrap_or_default(),
            name,
            polarity,
            settings,
        }
    }

    fn command(&self) -> Result<Option<EditCommand>, &'static str> {
        let address = self.address()?;
        let name = self.name.trim();
        Ok(match &self.settings {
            Settings::Signal(signal) => {
                let changed = Signal {
                    address,
                    id: signal.id,
                    name: SignalName::new(name).map_err(name_error)?,
                    polarity: self.polarity,
                };
                (changed != *signal).then_some(EditCommand::SetSignal(changed))
            }
            Settings::Turnout(turnout) => {
                let changed = Turnout {
                    address,
                    id: turnout.id,
                    name: TurnoutName::new(name).map_err(name_error)?,
                    polarity: self.polarity,
                };
                (changed != *turnout).then_some(EditCommand::SetTurnout(changed))
            }
        })
    }

    fn address(&self) -> Result<Option<AccessoryAddress>, &'static str> {
        let error = "editor-error-address";
        optional(self.address.trim(), |address| {
            address
                .parse()
                .map_err(|_| error)
                .and_then(|number| AccessoryAddress::new(number).map_err(|_| error))
        })
    }

    fn has_saved_address(&self) -> bool {
        match &self.settings {
            Settings::Signal(signal) => signal.address.is_some(),
            Settings::Turnout(turnout) => turnout.address.is_some(),
        }
    }
}

/// What the user is typing for a piece. It becomes a command when the user leaves the field.
#[derive(Debug)]
pub(crate) struct Draft {
    /// One for a turnout or a signal, and two for a three-way turnout.
    accessories: Vec<AccessoryDraft>,
    element: ElementId,
    name: String,
    piece: Piece,
    span: Span,
    style: LabelStyle,
}

impl Draft {
    fn new(element: &Element, equipment: &Equipment) -> Self {
        let piece = element.piece.clone();
        let name = match &piece {
            Piece::Block { name, .. } => name.as_ref().map(ToString::to_string),
            Piece::Label { text, .. } => Some(text.to_string()),
            Piece::Platform { name, .. } => name.as_ref().map(ToString::to_string),
            Piece::Signal { .. } | Piece::ThreeWay { .. } | Piece::Track { .. } | Piece::Turnout { .. } => None,
        };
        Self {
            accessories: settings(&piece, equipment).map(AccessoryDraft::new).collect(),
            element: element.id,
            name: name.unwrap_or_default(),
            span: piece.span(),
            style: match &piece {
                Piece::Label { style, .. } => *style,
                _ => LabelStyle::default(),
            },
            piece,
        }
    }

    /// Whether the piece is still the one that the draft started from.
    fn is_current(&self, element: &Element, equipment: &Equipment) -> bool {
        self.element == element.id
            && self.piece == element.piece
            && settings(&element.piece, equipment).eq(self.accessories.iter().map(|draft| draft.settings.clone()))
    }

    /// Returns the commands that save the draft. There are none when it has no changes.
    ///
    /// The error is the key of the text that explains it.
    pub(crate) fn commands(&self) -> Result<Vec<EditCommand>, &'static str> {
        let name = self.name.trim();
        let changed = match &self.piece {
            Piece::Block { .. } => Piece::Block {
                name: optional(name, BlockName::new).map_err(name_error)?,
                span: self.span,
            },
            Piece::Label { .. } => Piece::Label {
                span: self.span,
                style: self.style,
                text: LabelText::new(name).map_err(name_error)?,
            },
            Piece::Platform { .. } => Piece::Platform {
                name: optional(name, PlatformName::new).map_err(name_error)?,
                span: self.span,
            },
            Piece::Signal { .. } | Piece::ThreeWay { .. } | Piece::Track { .. } | Piece::Turnout { .. } => {
                let commands = self.accessories.iter().map(AccessoryDraft::command);
                return commands.filter_map(Result::transpose).collect();
            }
        };
        let command = (changed != self.piece).then_some(EditCommand::Change(self.element, changed));
        Ok(command.into_iter().collect())
    }
}

fn name_error(_: NameError) -> &'static str {
    "editor-error-name"
}

/// Returns the settings of the turnouts and of the signals that this computer knows.
fn settings(piece: &Piece, equipment: &Equipment) -> impl Iterator<Item = Settings> {
    let signal = match piece {
        Piece::Signal { signal, .. } => equipment.signal(*signal).cloned().map(Settings::Signal),
        _ => None,
    };
    let turnouts = piece.turnouts().filter_map(|id| equipment.turnout(id));
    signal.into_iter().chain(turnouts.cloned().map(Settings::Turnout))
}

fn optional<T, E>(text: &str, parse: impl Fn(&str) -> Result<T, E>) -> Result<Option<T>, E> {
    (!text.is_empty()).then(|| parse(text)).transpose()
}

/// Keeps the draft in step with the selection. Returns the commands of a draft that the user left
/// by selecting something else.
pub(crate) fn follow_selection(
    draft: &mut Option<Draft>,
    selected: Option<&Element>,
    equipment: &Equipment,
) -> Vec<EditCommand> {
    let is_current = match (&draft, selected) {
        (Some(draft), Some(element)) => draft.is_current(element, equipment),
        (None, None) => true,
        _ => false,
    };
    if is_current {
        return Vec::new();
    }
    let left = draft.take();
    *draft = selected.map(|element| Draft::new(element, equipment));
    // The same piece with other settings means that a command or an undo changed it.
    left.filter(|left| selected.is_none_or(|element| element.id != left.element))
        .and_then(|left| left.commands().ok())
        .unwrap_or_default()
}

/// Shows the settings of the selected piece.
pub(crate) fn show_piece(
    ui: &mut Ui,
    draft: &mut Draft,
    scene: &Scene<'_>,
    texts: &dyn Texts,
    actions: &mut Vec<EditorAction>,
) {
    ui.label(RichText::new(texts.text(template_key(template_of(&draft.piece)))).heading());

    let mut is_done = false;
    if matches!(
        draft.piece,
        Piece::Block { .. } | Piece::Label { .. } | Piece::Platform { .. }
    ) {
        let key = if matches!(draft.piece, Piece::Label { .. }) {
            "editor-text"
        } else {
            "editor-name"
        };
        is_done |= field(ui, &texts.text(key), &mut draft.name).lost_focus();
    }
    if let Piece::Signal {
        kind,
        lights,
        rotation,
        signal,
    } = draft.piece
        && let Some((kind, lights)) = signal_type(ui, kind, lights, texts)
    {
        // Also saves what the user was typing.
        is_done = true;
        let piece = Piece::Signal {
            kind,
            lights,
            rotation,
            signal,
        };
        actions.push(EditorAction::Edit(EditCommand::Change(draft.element, piece)));
    }
    let routes = match &draft.piece {
        Piece::ThreeWay { .. } => [Some("editor-route-left"), Some("editor-route-right")],
        _ => [None, None],
    };
    for (accessory, route) in draft.accessories.iter_mut().zip(routes) {
        is_done |= ui
            .push_id(route, |ui| show_accessory(ui, accessory, route, texts))
            .inner;
    }
    if matches!(draft.piece, Piece::Label { .. }) {
        ui.horizontal_wrapped(|ui| {
            for (style, key) in LABEL_STYLES {
                is_done |= ui.selectable_value(&mut draft.style, style, texts.text(key)).changed();
            }
        });
    }
    if matches!(
        draft.piece,
        Piece::Block { .. } | Piece::Label { .. } | Piece::Platform { .. }
    ) {
        is_done |= length(ui, draft, scene.layout, texts);
    }

    match draft.commands() {
        Ok(commands) if is_done => actions.extend(commands.into_iter().map(EditorAction::Edit)),
        Ok(_) => {}
        Err(key) => {
            ui.label(RichText::new(texts.text(key)).color(ui.visuals().error_fg_color));
        }
    }

    test_buttons(ui, draft, scene, texts, actions);
}

/// Shows the kind of a signal with its lights. Returns the ones that the user chose instead.
fn signal_type(
    ui: &mut Ui,
    kind: SignalKind,
    lights: SignalLights,
    texts: &dyn Texts,
) -> Option<(SignalKind, SignalLights)> {
    let current = Template::Signal(kind, lights);
    let mut chosen = current;
    let label = ui.label(texts.text("editor-signal-type"));
    ComboBox::from_id_salt("editor-signal-type")
        .selected_text(texts.text(template_key(current)))
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for template in Group::Signals.templates() {
                ui.selectable_value(&mut chosen, *template, texts.text(template_key(*template)));
            }
        })
        .response
        .labelled_by(label.id);
    match chosen {
        Template::Signal(kind, lights) if chosen != current => Some((kind, lights)),
        _ => None,
    }
}

/// Shows the settings of one turnout or signal. `route` tells the motors of a three-way turnout
/// apart. Returns whether the user finished a change.
fn show_accessory(ui: &mut Ui, draft: &mut AccessoryDraft, route: Option<&str>, texts: &dyn Texts) -> bool {
    let label = |key| match route {
        Some(route) => {
            let values = [("field", texts.text(key)), ("route", texts.text(route))];
            texts.text_with("editor-field-of-route", &values)
        }
        None => texts.text(key),
    };
    let mut is_done = field(ui, &label("editor-name"), &mut draft.name).lost_focus();
    is_done |= field(ui, &label("editor-address"), &mut draft.address).lost_focus();
    let mut is_inverted = draft.polarity == Polarity::Inverted;
    if ui.checkbox(&mut is_inverted, label("editor-inverted")).changed() {
        draft.polarity = if is_inverted {
            Polarity::Inverted
        } else {
            Polarity::Normal
        };
        is_done = true;
    }
    is_done
}

/// Shows the name of the layout. It is the one of the file too.
pub(crate) fn show_layout(
    ui: &mut Ui,
    draft: &mut Option<String>,
    layout: &Layout,
    texts: &dyn Texts,
    actions: &mut Vec<EditorAction>,
) {
    ui.label(RichText::new(texts.text("editor-layout")).heading());
    let text = draft.get_or_insert_with(|| layout.name().to_string());
    let response = field(ui, &texts.text("editor-name"), text);
    match LayoutName::new(text.trim()) {
        Ok(name) if response.lost_focus() && name != *layout.name() => {
            actions.push(EditorAction::Edit(EditCommand::Rename(name)));
        }
        Ok(_) => {}
        Err(_) => {
            ui.label(RichText::new(texts.text("editor-error-name")).color(ui.visuals().error_fg_color));
        }
    }
    if !response.has_focus() {
        // The next frame reads the name again, which an undo can have changed.
        *draft = None;
    }
    ui.weak(texts.text("editor-nothing-selected"));
}

/// Shows what is left to finish. Returns the piece that the user wants to see.
pub(crate) fn show_issues(ui: &mut Ui, scene: &Scene<'_>, texts: &dyn Texts) -> Option<ElementId> {
    let issues = scene.layout.issues(scene.equipment);
    let count = issues.len().to_string();
    ui.label(RichText::new(texts.text_with("editor-issues", &[("count", count)])).strong());
    if issues.is_empty() {
        ui.weak(texts.text("editor-issues-none"));
    }
    let mut chosen = None;
    for issue in issues {
        let Some(element) = scene.layout.element(issue.element) else {
            continue;
        };
        let name = element_name(element, scene.equipment)
            .unwrap_or_else(|| texts.text(template_key(template_of(&element.piece))));
        let text = match issue.kind {
            IssueKind::BlockOffTrack => texts.text("issue-block-off-track"),
            IssueKind::DuplicateAddress(address) => {
                texts.text_with("issue-duplicate-address", &[("address", address.value().to_string())])
            }
            IssueKind::MissingAddress => texts.text("issue-missing-address"),
            IssueKind::OpenTrack => texts.text("issue-open-track"),
            IssueKind::SignalOffTrack => texts.text("issue-signal-off-track"),
            IssueKind::UnknownReference => texts.text("issue-unknown-reference"),
        };
        let button = Button::new(format!("{name}: {text}"))
            .min_size(vec2(ui.available_width(), 0.0))
            .wrap();
        if ui.push_id(issue, |ui| ui.add(button)).inner.clicked() {
            chosen = Some(issue.element);
        }
    }
    chosen
}

fn element_name(element: &Element, equipment: &Equipment) -> Option<String> {
    match &element.piece {
        Piece::Block { name, .. } => name.as_ref().map(ToString::to_string),
        Piece::Label { text, .. } => Some(text.to_string()),
        Piece::Platform { name, .. } => name.as_ref().map(ToString::to_string),
        Piece::Signal { signal, .. } => equipment.signal(*signal).map(|known| known.name.to_string()),
        Piece::ThreeWay { .. } | Piece::Track { .. } | Piece::Turnout { .. } => {
            let known = element.piece.turnouts().filter_map(|id| equipment.turnout(id));
            let names: Vec<_> = known.map(|turnout| turnout.name.as_str()).collect();
            (!names.is_empty()).then(|| names.join(", "))
        }
    }
}

fn field(ui: &mut Ui, name: &str, text: &mut String) -> Response {
    let label = ui.label(name);
    ui.add(
        TextEdit::singleline(text)
            .desired_width(f32::INFINITY)
            .margin(FIELD_MARGIN),
    )
    .labelled_by(label.id)
}

/// Shows the length with two buttons. Returns whether it changed.
fn length(ui: &mut Ui, draft: &mut Draft, layout: &Layout, texts: &dyn Texts) -> bool {
    let length = draft.span.length();
    let fits = |length: u16| {
        let span = Span::new(length, draft.span.orientation()).ok()?;
        let element = layout.element(draft.element)?;
        let mut piece = element.piece.clone();
        if let Piece::Block { span: tiles, .. }
        | Piece::Label { span: tiles, .. }
        | Piece::Platform { span: tiles, .. } = &mut piece
        {
            *tiles = span;
        }
        layout
            .check(&Element {
                piece,
                ..element.clone()
            })
            .is_ok()
            .then_some(span)
    };
    let (shorter, longer) = (fits(length.saturating_sub(1)), fits(length + 1));
    let mut chosen = None;
    ui.horizontal(|ui| {
        ui.label(texts.text_with("editor-length", &[("count", length.to_string())]));
        for (key, span) in [("editor-shorter", shorter), ("editor-longer", longer)] {
            if ui.add_enabled(span.is_some(), Button::new(texts.text(key))).clicked() {
                chosen = span;
            }
        }
    });
    if let Some(span) = chosen {
        draft.span = span;
    }
    chosen.is_some()
}

/// Shows the buttons that operate the real turnout or signal, to find out whether the address is
/// right.
fn test_buttons(ui: &mut Ui, draft: &Draft, scene: &Scene<'_>, texts: &dyn Texts, actions: &mut Vec<EditorAction>) {
    let choices: Vec<_> = match (&draft.piece, draft.accessories.as_slice()) {
        (Piece::ThreeWay { left, right, .. }, [_, _]) => {
            let shown = scene.state.and_then(|state| state.three_way(*left, *right).reported());
            ThreeWayPosition::ALL
                .map(|position| {
                    let key = match position {
                        ThreeWayPosition::Left => "editor-test-left",
                        ThreeWayPosition::Right => "editor-test-right",
                        ThreeWayPosition::Straight => "editor-test-closed",
                    };
                    let (left, right) = (*left, *right);
                    (
                        key,
                        shown == Some(position),
                        PanelAction::MoveThreeWay { left, position, right },
                    )
                })
                .into()
        }
        (Piece::Signal { signal, .. }, [_]) => {
            let shown = scene.state.and_then(|state| state.signal(*signal).confirmed());
            [SignalAspect::Stop, SignalAspect::Clear]
                .map(|aspect| {
                    let key = match aspect {
                        SignalAspect::Clear => "editor-test-clear",
                        SignalAspect::Stop => "editor-test-stop",
                    };
                    (key, shown == Some(aspect), PanelAction::SetSignal(*signal, aspect))
                })
                .into()
        }
        (Piece::Turnout { turnout, .. }, [_]) => {
            let shown = scene.state.and_then(|state| state.turnout(*turnout).reported());
            [TurnoutPosition::Closed, TurnoutPosition::Thrown]
                .map(|position| {
                    let key = match position {
                        TurnoutPosition::Closed => "editor-test-closed",
                        TurnoutPosition::Thrown => "editor-test-thrown",
                    };
                    (
                        key,
                        shown == Some(position),
                        PanelAction::MoveTurnout(*turnout, position),
                    )
                })
                .into()
        }
        _ => return,
    };
    let has_address = draft.accessories.iter().all(AccessoryDraft::has_saved_address);
    ui.label(texts.text("editor-test"));
    ui.horizontal_wrapped(|ui| {
        for (key, is_shown, action) in choices {
            let button = Button::new(texts.text(key)).selected(is_shown);
            if ui
                .add_enabled(has_address, button)
                .on_disabled_hover_text(texts.text("editor-test-no-address"))
                .clicked()
            {
                actions.push(EditorAction::Test(action));
            }
        }
    });
}
