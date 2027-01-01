//! The screen where the user draws the layout.

use crate::command::EditCommand;
use crate::grid_form::{self, GridDraft, Start};
use crate::history::History;
use crate::placement::{self, Placement, Refusal};
use crate::properties::{self, Draft};
use crate::template::Template;
use crate::toolbox;
use common::layout::{Cell, Element, ElementId, Layout, Piece, Rotation};
use common::name::LabelText;
use egui::{
    Align2, CentralPanel, CursorIcon, DragAndDrop, FontId, Frame, Id, Key, KeyboardShortcut, LayerId, Margin,
    Modifiers, Order, Panel, PointerButton, Pos2, Rect, ScrollArea, Stroke, Ui, Vec2, vec2,
};
use layout::colors::DiagramColors;
use layout::icons::{ButtonState, Icon, stacked_button};
use layout::panel::{Canvas, Dragging, PanelAction, PanelView, Scene, element_at};
use layout::pieces;
use layout::texts::Texts;

const COPY: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::D);
const DELETE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Delete);
const MIRROR: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::M);
const REDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);
const UNDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);

const GHOST_OPACITY: f32 = 0.65;
const PROPERTIES_WIDTH: f32 = 300.0;
/// Space for the scroll bar, which egui draws above the content.
const SCROLL_BAR_WIDTH: f32 = 8.0;
const TOOLBAR_BUTTON: Vec2 = vec2(58.0, 52.0);
const TOOLBAR_HEIGHT: f32 = 68.0;
const TOOLBOX_WIDTH: f32 = 240.0;

/// What the user asked for in the editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorAction {
    /// Change the layout.
    Edit(EditCommand),
    /// Operate a real turnout or a real signal, to check its address.
    Test(PanelAction),
}

/// What a click on the panel does.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Tool {
    Erase,
    Place(Template),
    #[default]
    Select,
}

/// What a drag on the panel moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Drag {
    Panel,
    Piece {
        /// The distance from the first tile of the piece to the one below the pointer.
        grabbed: (i32, i32),
        id: ElementId,
    },
}

/// The state of the editor: the tool, the selection, and the text that the user is typing.
#[derive(Debug, Default)]
pub struct Editor {
    drag: Option<Drag>,
    draft: Option<Draft>,
    grid: Option<GridDraft>,
    /// Whether the user started to draw, so that the size of the grid is already chosen.
    is_started: bool,
    layout_name: Option<String>,
    /// Decides the rotation of a new piece when the tracks around do not.
    preferred: Rotation,
    selected: Option<ElementId>,
    /// The rotation of the piece that is shown below the pointer.
    shown_rotation: Option<Rotation>,
    tool: Tool,
}

impl Editor {
    /// Selects a piece, for example the one that a command just added.
    pub fn select(&mut self, id: Option<ElementId>) {
        self.selected = id;
    }

    /// Returns the selected piece.
    pub fn selected(&self) -> Option<ElementId> {
        self.selected
    }

    /// Returns the changes that the user was typing. Call it before showing something else.
    pub fn finish(&mut self) -> Vec<EditCommand> {
        let draft = self.draft.take();
        draft.and_then(|draft| draft.commands().ok()).unwrap_or_default()
    }

    /// Shows the toolbox, the panel and the settings in the space that is left.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        scene: &Scene<'_>,
        panel: &mut PanelView,
        history: &History,
        texts: &dyn Texts,
    ) -> Vec<EditorAction> {
        let mut actions = Vec::new();
        self.selected = self.selected.filter(|id| scene.layout.element(*id).is_some());
        self.is_started |= scene.layout.elements().next().is_some();
        self.shortcuts(ui, &mut actions);

        let side = Frame::new()
            .fill(ui.visuals().window_fill)
            .inner_margin(Margin::same(12));
        // Without this text a new label cannot exist, and the translations always have it.
        let Ok(text) = LabelText::new(&texts.text("editor-label-text")) else {
            return actions;
        };
        Panel::left("editor-toolbox")
            .exact_size(TOOLBOX_WIDTH)
            .frame(side)
            .resizable(false)
            .show(ui, |ui| {
                let armed = match self.tool {
                    Tool::Place(template) => Some(template),
                    Tool::Erase | Tool::Select => None,
                };
                if let Some(clicked) = toolbox::show(ui, armed, &text, texts) {
                    self.tool = if armed == Some(clicked) {
                        Tool::Select
                    } else {
                        Tool::Place(clicked)
                    };
                }
            });
        // The settings that the user is typing are saved before a button changes the piece.
        let mut from_toolbar = Vec::new();
        Panel::top("editor-toolbar")
            .exact_size(TOOLBAR_HEIGHT)
            .frame(side.inner_margin(Margin::same(8)))
            .resizable(false)
            .show(ui, |ui| {
                self.toolbar(ui, scene.layout, history, texts, &mut from_toolbar)
            });
        Panel::right("editor-properties")
            .exact_size(PROPERTIES_WIDTH)
            .frame(side)
            .resizable(false)
            .show(ui, |ui| {
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    ui.set_max_width(ui.available_width() - SCROLL_BAR_WIDTH);
                    self.properties(ui, scene, panel, texts, &mut actions);
                });
            });
        CentralPanel::no_frame().show(ui, |ui| {
            self.canvas(ui, scene, panel, &text, texts, &mut actions);
            let area = ui.min_rect();
            panel.controls(ui, area, texts);
            if !self.is_started {
                let start = grid_form::show_start(ui, area.center(), &mut self.grid, scene.layout.grid(), texts);
                if let Some(start) = start {
                    self.is_started = true;
                    if let Start::Resize(command) = start {
                        panel.fit();
                        actions.push(EditorAction::Edit(command));
                    }
                }
            }
        });
        actions.extend(from_toolbar);
        actions
    }

    fn shortcuts(&mut self, ui: &Ui, actions: &mut Vec<EditorAction>) {
        // The same keys edit the text of a field.
        if ui.ctx().text_edit_focused() {
            return;
        }
        // The longer shortcut comes first: the shorter one would take it too.
        for (shortcut, command) in [(REDO, EditCommand::Redo), (UNDO, EditCommand::Undo)] {
            if ui.input_mut(|input| input.consume_shortcut(&shortcut)) {
                actions.push(EditorAction::Edit(command));
            }
        }
        if let Some(id) = self.selected {
            for (shortcut, command) in [(COPY, EditCommand::Copy(id)), (MIRROR, EditCommand::Mirror(id))] {
                if ui.input_mut(|input| input.consume_shortcut(&shortcut)) {
                    actions.push(EditorAction::Edit(command));
                }
            }
            if ui.input_mut(|input| {
                input.consume_shortcut(&DELETE) || input.consume_key(Modifiers::NONE, Key::Backspace)
            }) {
                actions.push(EditorAction::Edit(EditCommand::Delete(id)));
            }
        }
        if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::R)) {
            match (self.shown_rotation, self.selected) {
                // The next rotation that also meets the tracks around.
                (Some(rotation), _) => self.preferred = rotation.next(),
                (None, Some(id)) => {
                    actions.push(EditorAction::Edit(EditCommand::Turn(id, Rotation::STEP_RIGHT)));
                }
                (None, None) => {}
            }
        }
    }

    fn properties(
        &mut self,
        ui: &mut Ui,
        scene: &Scene<'_>,
        panel: &mut PanelView,
        texts: &dyn Texts,
        actions: &mut Vec<EditorAction>,
    ) {
        let selected = self.selected.and_then(|id| scene.layout.element(id));
        let left = properties::follow_selection(&mut self.draft, selected, scene.equipment);
        actions.extend(left.into_iter().map(EditorAction::Edit));
        match &mut self.draft {
            Some(draft) => properties::show_piece(ui, draft, scene, texts, actions),
            None => {
                properties::show_layout(ui, &mut self.layout_name, scene.layout, texts, actions);
                if self.is_started {
                    ui.separator();
                    let resize = grid_form::show_resize(ui, &mut self.grid, scene.layout, texts);
                    if let Some(command) = resize {
                        panel.fit();
                        actions.push(EditorAction::Edit(command));
                    }
                }
            }
        }
        ui.separator();
        if let Some(id) = properties::show_issues(ui, scene, texts) {
            self.selected = Some(id);
            self.tool = Tool::Select;
            if let Some(element) = scene.layout.element(id) {
                panel.reveal(element.cell);
            }
        }
    }

    fn canvas(
        &mut self,
        ui: &mut Ui,
        scene: &Scene<'_>,
        panel: &mut PanelView,
        text: &LabelText,
        texts: &dyn Texts,
        actions: &mut Vec<EditorAction>,
    ) {
        let dragging = if self.drag == Some(Drag::Panel) {
            Dragging::Pans
        } else {
            Dragging::PansWithSpace
        };
        // While drawing, every turnout is straight and every signal is at stop.
        let still = Scene { state: None, ..*scene };
        let canvas = panel.show(ui, &still, dragging);
        let colors = DiagramColors::of(ui.ctx().theme());
        if self.is_started && scene.layout.elements().next().is_none() {
            canvas.painter.text(
                canvas.response.rect.center(),
                Align2::CENTER_CENTER,
                texts.text("editor-empty"),
                FontId::proportional(18.0),
                colors.text,
            );
        }
        if let Some(element) = self.selected.and_then(|id| scene.layout.element(id)) {
            pieces::paint_frame(&canvas.painter, piece_rect(&canvas, element), colors.selection);
        }

        self.shown_rotation = None;
        let pointer = ui.input(|input| input.pointer.latest_pos());
        let hovered = pointer.filter(|_| canvas.response.contains_pointer());
        if let Some(template) = DragAndDrop::payload::<Template>(ui.ctx()) {
            self.dragged_template(ui, &canvas, scene, *template, text, texts, actions);
            return;
        }
        if canvas.response.secondary_clicked() {
            self.tool = Tool::Select;
        }
        match self.tool {
            Tool::Erase => {
                let element = hovered.and_then(|point| element_at(scene.layout, &canvas.transform, point));
                if let Some(element) = element {
                    let rect = piece_rect(&canvas, element);
                    pieces::paint_frame(&canvas.painter, rect, colors.forbidden);
                    paint_cross(&canvas, rect, colors);
                    if canvas.response.clicked() {
                        actions.push(EditorAction::Edit(EditCommand::Delete(element.id)));
                    }
                }
            }
            Tool::Place(template) => {
                if let Some(point) = hovered {
                    let is_placed = canvas.response.clicked();
                    self.preview(&canvas, scene.layout, template, point, text, texts, is_placed, actions);
                }
            }
            Tool::Select => self.select_and_move(ui, &canvas, scene.layout, texts, actions),
        }
    }

    /// Follows a piece that the user is dragging from the toolbox.
    #[expect(clippy::too_many_arguments, reason = "it is one step of `canvas`")]
    fn dragged_template(
        &mut self,
        ui: &Ui,
        canvas: &Canvas,
        scene: &Scene<'_>,
        template: Template,
        text: &LabelText,
        texts: &dyn Texts,
        actions: &mut Vec<EditorAction>,
    ) {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        let Some(point) = ui.input(|input| input.pointer.latest_pos()) else {
            return;
        };
        if canvas.response.contains_pointer() {
            let is_dropped = canvas.response.dnd_release_payload::<Template>().is_some();
            if is_dropped {
                // A drop is a single piece: the next click selects.
                self.tool = Tool::Select;
            }
            self.preview(canvas, scene.layout, template, point, text, texts, is_dropped, actions);
        } else {
            let layer = LayerId::new(Order::Tooltip, Id::unique("editor-dragged-piece"));
            let colors = DiagramColors::of(ui.ctx().theme());
            toolbox::paint_icon(&ui.ctx().layer_painter(layer), point, template, text, colors);
        }
    }

    /// Shows where a new piece would go, and places it when `is_placed`.
    #[expect(clippy::too_many_arguments, reason = "it is one step of `canvas`")]
    fn preview(
        &mut self,
        canvas: &Canvas,
        layout: &Layout,
        template: Template,
        point: Pos2,
        text: &LabelText,
        texts: &dyn Texts,
        is_placed: bool,
        actions: &mut Vec<EditorAction>,
    ) {
        let Some(cell) = canvas.transform.cell(point, layout.grid()) else {
            return;
        };
        let placement = placement::place(layout, template, cell, self.preferred, text);
        self.shown_rotation = match &placement.element.piece {
            Piece::Signal { rotation, .. }
            | Piece::ThreeWay { rotation, .. }
            | Piece::Track { rotation, .. }
            | Piece::Turnout { rotation, .. } => Some(*rotation),
            Piece::Block { .. } | Piece::Label { .. } | Piece::Platform { .. } => None,
        };
        paint_ghost(canvas, &placement, texts);
        if is_placed && placement.refusal.is_none() {
            actions.push(EditorAction::Edit(EditCommand::Place {
                cell,
                preferred: self.preferred,
                template,
                text: text.clone(),
            }));
        }
    }

    fn select_and_move(
        &mut self,
        ui: &Ui,
        canvas: &Canvas,
        layout: &Layout,
        texts: &dyn Texts,
        actions: &mut Vec<EditorAction>,
    ) {
        let response = &canvas.response;
        let (pointer, pressed) = ui.input(|input| (input.pointer.latest_pos(), input.pointer.press_origin()));
        let found = |point| element_at(layout, &canvas.transform, point);
        if response.clicked() {
            self.selected = pointer.and_then(found).map(|element| element.id);
        }
        let is_panning = ui.input(|input| input.key_down(Key::Space));
        if response.drag_started_by(PointerButton::Primary) && !is_panning {
            self.drag = Some(Drag::Panel);
            if let Some(point) = pressed
                && let Some(element) = found(point)
                && let Some(cell) = canvas.transform.cell(point, layout.grid())
            {
                let distance = |from: u16, to: u16| i32::from(to) - i32::from(from);
                self.selected = Some(element.id);
                self.drag = Some(Drag::Piece {
                    grabbed: (
                        distance(element.cell.column, cell.column),
                        distance(element.cell.row, cell.row),
                    ),
                    id: element.id,
                });
            }
        }

        if let Some(Drag::Piece { grabbed, id }) = self.drag
            && let Some(element) = layout.element(id)
            && let Some(cell) = pointer.and_then(|point| canvas.transform.cell(point, layout.grid()))
        {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            let first = |at: u16, grabbed: i32| u16::try_from(i32::from(at) - grabbed).unwrap_or(0);
            let cell = Cell::new(first(cell.column, grabbed.0), first(cell.row, grabbed.1));
            if cell != element.cell {
                let placement = placement::relocate(layout, element, cell);
                paint_ghost(canvas, &placement, texts);
                if response.drag_stopped() && placement.refusal.is_none() {
                    actions.push(EditorAction::Edit(EditCommand::Move(id, cell)));
                }
            }
        }
        if !response.dragged() {
            self.drag = None;
        }
    }

    /// Shows the tools, the history, and what can be done with the selected piece.
    fn toolbar(
        &mut self,
        ui: &mut Ui,
        layout: &Layout,
        history: &History,
        texts: &dyn Texts,
        actions: &mut Vec<EditorAction>,
    ) {
        ui.horizontal(|ui| {
            for (icon, key, tool) in [
                (Icon::Select, "editor-select", Tool::Select),
                (Icon::Erase, "editor-erase", Tool::Erase),
            ] {
                let state = if self.tool == tool {
                    ButtonState::Selected
                } else {
                    ButtonState::Enabled
                };
                if stacked_button(ui, icon, &texts.text(key), state, TOOLBAR_BUTTON).clicked() {
                    self.tool = tool;
                }
            }

            let mut button = |ui: &mut Ui, icon, key, hint: String, command: Option<EditCommand>| {
                let state = match command {
                    Some(_) => ButtonState::Enabled,
                    None => ButtonState::Disabled,
                };
                let response = stacked_button(ui, icon, &texts.text(key), state, TOOLBAR_BUTTON)
                    .on_hover_text(&hint)
                    .on_disabled_hover_text(hint);
                if response.clicked() {
                    actions.extend(command.map(EditorAction::Edit));
                }
            };
            ui.separator();
            let shortcut = |ui: &Ui, shortcut| ui.ctx().format_shortcut(shortcut);
            let undo = history.can_undo().then_some(EditCommand::Undo);
            let redo = history.can_redo().then_some(EditCommand::Redo);
            let hint = shortcut(ui, &UNDO);
            button(ui, Icon::Undo, "editor-undo", hint, undo);
            let hint = shortcut(ui, &REDO);
            button(ui, Icon::Redo, "editor-redo", hint, redo);

            ui.separator();
            let selected = self.selected.and_then(|id| layout.element(id));
            // A command that changes nothing, or that the layout would refuse, is not offered.
            let changed = |piece: Option<Piece>, command: EditCommand| {
                let element = selected?;
                let after = Element {
                    piece: piece?,
                    ..element.clone()
                };
                (after != *element && layout.check(&after).is_ok()).then_some(command)
            };
            let turned = |by| {
                let element = selected?;
                changed(
                    Some(placement::turn(layout, element, by)),
                    EditCommand::Turn(element.id, by),
                )
            };
            let hint = texts.text("editor-turn-hint");
            let left = turned(Rotation::QUARTER_LEFT);
            button(ui, Icon::TurnLeft, "editor-turn-left", hint.clone(), left);
            let right = turned(Rotation::QUARTER_RIGHT);
            button(ui, Icon::TurnRight, "editor-turn-right", hint, right);
            let hint = shortcut(ui, &MIRROR);
            let mirror =
                selected.and_then(|element| changed(element.piece.mirrored(), EditCommand::Mirror(element.id)));
            button(ui, Icon::Mirror, "editor-mirror", hint, mirror);
            let hint = shortcut(ui, &COPY);
            let copy = selected.map(|element| EditCommand::Copy(element.id));
            button(ui, Icon::Copy, "editor-copy", hint, copy);
            let hint = shortcut(ui, &DELETE);
            let delete = selected.map(|element| EditCommand::Delete(element.id));
            button(ui, Icon::Delete, "editor-delete", hint, delete);
        });
    }
}

/// Returns the place of a piece on the screen. A signal stands beside its tile.
fn piece_rect(canvas: &Canvas, element: &Element) -> Rect {
    match &element.piece {
        Piece::Signal { kind, rotation, .. } => pieces::signal_rect(&canvas.transform, element.cell, *kind, *rotation),
        Piece::Block { .. }
        | Piece::Label { .. }
        | Piece::Platform { .. }
        | Piece::ThreeWay { .. }
        | Piece::Track { .. }
        | Piece::Turnout { .. } => canvas.transform.bounds(element.cells()),
    }
}

fn paint_ghost(canvas: &Canvas, placement: &Placement, texts: &dyn Texts) {
    let colors = DiagramColors::of(canvas.response.ctx.theme());
    let mut painter = canvas.painter.clone();
    painter.multiply_opacity(GHOST_OPACITY);
    pieces::paint(&painter, &canvas.transform, &placement.element, None, colors);
    let rect = piece_rect(canvas, &placement.element);
    let Some(refusal) = &placement.refusal else {
        pieces::paint_frame(&canvas.painter, rect, colors.selection);
        return;
    };
    pieces::paint_frame(&canvas.painter, rect, colors.forbidden);
    paint_cross(canvas, rect, colors);
    let key = match refusal {
        Refusal::AlreadyThere => "editor-refused-same",
        Refusal::Layout(_) => "editor-refused-place",
        Refusal::NoTrack => "editor-refused-no-track",
    };
    canvas.response.show_tooltip_text(texts.text(key));
}

/// Draws a cross, so that the colour is not the only sign.
fn paint_cross(canvas: &Canvas, rect: Rect, colors: &DiagramColors) {
    let square = Rect::from_center_size(rect.center(), vec2(1.0, 1.0) * canvas.transform.tile() * 0.6);
    let stroke = Stroke::new(3.0, colors.forbidden);
    canvas
        .painter
        .line_segment([square.left_top(), square.right_bottom()], stroke);
    canvas
        .painter
        .line_segment([square.right_top(), square.left_bottom()], stroke);
}
