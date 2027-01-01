//! The settings of the selected piece, and the list of what is left to finish.

use crate::command::EditCommand;
use crate::editor::EditorAction;
use crate::toolbox::{template_key, template_of};
use common::address::AccessoryAddress;
use common::equipment::Equipment;
use common::layout::{Element, ElementId, IssueKind, LabelStyle, Layout, Piece, Span};
use common::name::{BlockName, LabelText, LayoutName, PlatformName, SignalName, TurnoutName};
use common::signal::{Signal, SignalAspect};
use common::turnout::{Polarity, Turnout, TurnoutPosition};
use egui::{Button, Margin, Response, RichText, TextEdit, Ui, vec2};
use layout::panel::{PanelAction, Scene};
use layout::texts::Texts;

/// Puts the text in the middle of a field as high as a button.
const FIELD_MARGIN: Margin = Margin::symmetric(12, 11);
const LABEL_STYLES: [(LabelStyle, &str); 3] = [
    (LabelStyle::Plain, "editor-style-plain"),
    (LabelStyle::StationBlack, "editor-style-black"),
    (LabelStyle::StationBlue, "editor-style-blue"),
];

/// The name and the address are stored apart from the piece, on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Settings {
    None,
    Signal(Signal),
    Turnout(Turnout),
}

/// What the user is typing for a piece. It becomes a command when the user leaves the field.
#[derive(Debug)]
pub(crate) struct Draft {
    address: String,
    element: ElementId,
    name: String,
    piece: Piece,
    polarity: Polarity,
    settings: Settings,
    span: Span,
    style: LabelStyle,
}

impl Draft {
    fn new(element: &Element, equipment: &Equipment) -> Self {
        let piece = element.piece.clone();
        let settings = settings(&piece, equipment);
        let (name, address, polarity) = match (&settings, &piece) {
            (Settings::Signal(signal), _) => (signal.name.to_string(), signal.address, signal.polarity),
            (Settings::Turnout(turnout), _) => (turnout.name.to_string(), turnout.address, turnout.polarity),
            (Settings::None, Piece::Block { name: Some(name), .. }) => (name.to_string(), None, Polarity::Normal),
            (Settings::None, Piece::Platform { name: Some(name), .. }) => (name.to_string(), None, Polarity::Normal),
            (Settings::None, Piece::Label { text, .. }) => (text.to_string(), None, Polarity::Normal),
            (Settings::None, _) => (String::new(), None, Polarity::Normal),
        };
        Self {
            address: address.map(|address| address.value().to_string()).unwrap_or_default(),
            element: element.id,
            name,
            polarity,
            settings,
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
            && self.settings == settings(&element.piece, equipment)
    }

    /// Returns the command that saves the draft, or `None` when it has no changes.
    ///
    /// The error is the key of the text that explains it.
    pub(crate) fn command(&self) -> Result<Option<EditCommand>, &'static str> {
        let name_error = |_| "editor-error-name";
        let name = self.name.trim();
        let changed = match &self.settings {
            Settings::Signal(signal) => {
                let changed = Signal {
                    address: self.address()?,
                    id: signal.id,
                    name: SignalName::new(name).map_err(name_error)?,
                    polarity: self.polarity,
                };
                return Ok((changed != *signal).then_some(EditCommand::SetSignal(changed)));
            }
            Settings::Turnout(turnout) => {
                let changed = Turnout {
                    address: self.address()?,
                    id: turnout.id,
                    name: TurnoutName::new(name).map_err(name_error)?,
                    polarity: self.polarity,
                };
                return Ok((changed != *turnout).then_some(EditCommand::SetTurnout(changed)));
            }
            Settings::None => match &self.piece {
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
                Piece::Signal { .. } | Piece::Track { .. } | Piece::Turnout { .. } => return Ok(None),
            },
        };
        Ok((changed != self.piece).then_some(EditCommand::Change(self.element, changed)))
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
}

fn settings(piece: &Piece, equipment: &Equipment) -> Settings {
    match piece {
        Piece::Signal { signal, .. } => equipment.signal(*signal).cloned().map(Settings::Signal),
        Piece::Turnout { turnout, .. } => equipment.turnout(*turnout).cloned().map(Settings::Turnout),
        Piece::Block { .. } | Piece::Label { .. } | Piece::Platform { .. } | Piece::Track { .. } => None,
    }
    .unwrap_or(Settings::None)
}

fn optional<T, E>(text: &str, parse: impl Fn(&str) -> Result<T, E>) -> Result<Option<T>, E> {
    (!text.is_empty()).then(|| parse(text)).transpose()
}

/// Keeps the draft in step with the selection. Returns the command of a draft that the user left
/// by selecting something else.
pub(crate) fn follow_selection(
    draft: &mut Option<Draft>,
    selected: Option<&Element>,
    equipment: &Equipment,
) -> Option<EditCommand> {
    let is_current = match (&draft, selected) {
        (Some(draft), Some(element)) => draft.is_current(element, equipment),
        (None, None) => true,
        _ => false,
    };
    if is_current {
        return None;
    }
    let left = draft.take();
    *draft = selected.map(|element| Draft::new(element, equipment));
    // The same piece with other settings means that a command or an undo changed it.
    left.filter(|left| selected.is_none_or(|element| element.id != left.element))
        .and_then(|left| left.command().ok().flatten())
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
    let has_name = !matches!(draft.piece, Piece::Track { .. });
    if has_name {
        let key = if matches!(draft.piece, Piece::Label { .. }) {
            "editor-text"
        } else {
            "editor-name"
        };
        is_done |= field(ui, &texts.text(key), &mut draft.name).lost_focus();
    }
    if draft.settings != Settings::None {
        is_done |= field(ui, &texts.text("editor-address"), &mut draft.address).lost_focus();
        let mut is_inverted = draft.polarity == Polarity::Inverted;
        if ui.checkbox(&mut is_inverted, texts.text("editor-inverted")).changed() {
            draft.polarity = if is_inverted {
                Polarity::Inverted
            } else {
                Polarity::Normal
            };
            is_done = true;
        }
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

    match draft.command() {
        Ok(command) if is_done => actions.extend(command.map(EditorAction::Edit)),
        Ok(_) => {}
        Err(key) => {
            ui.label(RichText::new(texts.text(key)).color(ui.visuals().error_fg_color));
        }
    }

    test_buttons(ui, draft, scene, texts, actions);

    ui.horizontal_wrapped(|ui| {
        for (key, shortcut, command) in [
            ("editor-turn", "R", EditCommand::Turn(draft.element)),
            ("editor-copy", "Ctrl+D", EditCommand::Copy(draft.element)),
            ("editor-delete", "Del", EditCommand::Delete(draft.element)),
        ] {
            if ui.button(texts.text(key)).on_hover_text(shortcut).clicked() {
                actions.push(EditorAction::Edit(command));
            }
        }
    });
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
        Piece::Track { .. } => None,
        Piece::Turnout { turnout, .. } => equipment.turnout(*turnout).map(|known| known.name.to_string()),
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
    let choices = match &draft.settings {
        Settings::None => return,
        Settings::Signal(signal) => {
            let shown = scene.state.and_then(|state| state.signal(signal.id).confirmed());
            [SignalAspect::Stop, SignalAspect::Clear].map(|aspect| {
                let key = match aspect {
                    SignalAspect::Clear => "editor-test-clear",
                    SignalAspect::Stop => "editor-test-stop",
                };
                (key, shown == Some(aspect), PanelAction::SetSignal(signal.id, aspect))
            })
        }
        Settings::Turnout(turnout) => {
            let shown = scene.state.and_then(|state| state.turnout(turnout.id).reported());
            [TurnoutPosition::Closed, TurnoutPosition::Thrown].map(|position| {
                let key = match position {
                    TurnoutPosition::Closed => "editor-test-closed",
                    TurnoutPosition::Thrown => "editor-test-thrown",
                };
                (
                    key,
                    shown == Some(position),
                    PanelAction::MoveTurnout(turnout.id, position),
                )
            })
        }
    };
    let has_address = match &draft.settings {
        Settings::None => false,
        Settings::Signal(signal) => signal.address.is_some(),
        Settings::Turnout(turnout) => turnout.address.is_some(),
    };
    ui.label(texts.text("editor-test"));
    ui.horizontal(|ui| {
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
