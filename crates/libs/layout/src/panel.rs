//! The track panel: the diagram, with zooming and panning, and the controls on it.

use crate::colors::DiagramColors;
use crate::pieces;
use crate::texts::Texts;
use crate::viewport::{Transform, Viewport};
use common::equipment::Equipment;
use common::id::{SignalId, TurnoutId};
use common::layout::{Cell, Element, GridSize, Layer, Layout, Piece};
use common::signal::{SignalAspect, SignalState};
use common::state::LayoutRuntimeState;
use common::turnout::{ThreeWayPosition, ThreeWayState, TurnoutPosition, TurnoutState};
use egui::{
    Align, Button, Key, Painter, PointerButton, Pos2, Rect, Response, Role, Sense, Ui, UiBuilder, WidgetInfo, vec2,
};

const CONTROL_MARGIN: f32 = 16.0;
const CONTROL_SIZE: f32 = 44.0;
/// How much one click on a zoom button enlarges the diagram.
const ZOOM_STEP: f32 = 1.25;
/// How much one point of scrolling enlarges the diagram.
const ZOOM_PER_POINT: f32 = 0.004;

/// What the panel shows.
#[derive(Debug, Clone, Copy)]
pub struct Scene<'a> {
    /// The names and the addresses.
    pub equipment: &'a Equipment,
    /// The diagram.
    pub layout: &'a Layout,
    /// What is happening on the railway, or `None` while the diagram is being drawn.
    pub state: Option<&'a LayoutRuntimeState>,
}

/// What the user asked for on the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelAction {
    /// Change the aspect of a signal.
    SetSignal(SignalId, SignalAspect),
    /// Open a route of a three-way turnout.
    MoveThreeWay {
        /// The motor of the route to the left.
        left: TurnoutId,
        /// The route to open.
        position: ThreeWayPosition,
        /// The motor of the route to the right.
        right: TurnoutId,
    },
    /// Move a turnout.
    MoveTurnout(TurnoutId, TurnoutPosition),
}

/// Which drags of the main button move the diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dragging {
    /// Every drag.
    Pans,
    /// Only the drags with the space bar held. The others belong to the editor.
    PansWithSpace,
}

/// The part of the panel that the user is looking at.
#[derive(Debug, Default)]
pub struct PanelView {
    /// What the last frame showed.
    shown: Option<Viewport>,
    /// `None` until the user moves the diagram: then it always fits, also when the window changes.
    viewport: Option<Viewport>,
}

/// The area where the diagram was drawn.
pub struct Canvas {
    /// Draws on the diagram, inside its area.
    pub painter: Painter,
    /// The clicks and the drags on the diagram.
    pub response: Response,
    /// Where the tiles are.
    pub transform: Transform,
}

impl PanelView {
    /// Shows the whole diagram again in the next frame.
    pub fn fit(&mut self) {
        self.viewport = None;
    }

    /// Brings a tile to the middle of the view.
    pub fn reveal(&mut self, cell: Cell) {
        if let Some(viewport) = &mut self.viewport {
            viewport.center_on(cell);
        }
    }

    /// Draws the diagram in the space that is left, and lets the user move it.
    pub fn show(&mut self, ui: &mut Ui, scene: &Scene<'_>, dragging: Dragging) -> Canvas {
        let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let grid = scene.layout.grid();
        let before = self
            .viewport
            .unwrap_or_else(|| Viewport::fit(grid, response.rect.shrink(CONTROL_MARGIN)));
        let mut viewport = before;
        move_viewport(ui, &mut viewport, &response, grid, dragging);
        if viewport != before {
            self.viewport = Some(viewport);
        }
        self.shown = Some(viewport);

        let transform = viewport.transform(response.rect);
        paint_diagram(&painter, &transform, scene, DiagramColors::of(ui.ctx().theme()));
        Canvas {
            painter,
            response,
            transform,
        }
    }

    /// Shows the buttons to zoom, in the corner of `area`. Call it after everything else on the
    /// diagram, so that they stay above it.
    pub fn controls(&mut self, ui: &mut Ui, area: Rect, texts: &dyn Texts) {
        let size = vec2(CONTROL_SIZE * 2.0 + 90.0, CONTROL_SIZE);
        let corner = area.max - vec2(CONTROL_MARGIN, CONTROL_MARGIN);
        let place = UiBuilder::new()
            .id_salt("panel-controls")
            .max_rect(Rect::from_min_max(corner - size, corner))
            .layout(egui::Layout::right_to_left(Align::Center));
        ui.scope_builder(place, |ui| {
            if ui
                .add(Button::new(texts.text("panel-fit")).min_size(vec2(0.0, CONTROL_SIZE)))
                .clicked()
            {
                self.fit();
            }
            for (symbol, key, factor) in [
                ("+", "panel-zoom-in", ZOOM_STEP),
                ("–", "panel-zoom-out", 1.0 / ZOOM_STEP),
            ] {
                let name = texts.text(key);
                let response = ui.add(Button::new(symbol).min_size(vec2(CONTROL_SIZE, CONTROL_SIZE)));
                response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
                if response.on_hover_text(&name).clicked()
                    && let Some(mut viewport) = self.shown
                {
                    viewport.zoom(factor, area.center(), area);
                    self.viewport = Some(viewport);
                }
            }
        });
    }
}

/// Lets the user operate the turnouts and the signals on the diagram.
///
/// Each one is a button for the keyboard and for screen readers too.
pub fn operate(ui: &Ui, canvas: &Canvas, scene: &Scene<'_>, texts: &dyn Texts) -> Option<PanelAction> {
    let state = scene.state?;
    let colors = DiagramColors::of(ui.ctx().theme());
    let mut action = None;
    // The signals come last, because they are drawn above the tracks of other tiles.
    for layer in [Layer::Track, Layer::Signal] {
        for element in scene.layout.elements().filter(|element| element.piece.layer() == layer) {
            let (rect, name, asked) = match &element.piece {
                Piece::Signal {
                    kind, rotation, signal, ..
                } => {
                    let current = state.signal(*signal);
                    let name = scene.equipment.signal(*signal).map(|known| known.name.to_string());
                    (
                        pieces::signal_rect(&canvas.transform, element.cell, *kind, *rotation),
                        describe(texts, "panel-signal", name, signal_state_key(current)),
                        PanelAction::SetSignal(*signal, current.next()),
                    )
                }
                Piece::ThreeWay { left, right, .. } => {
                    let current = state.three_way(*left, *right);
                    let names: Vec<_> = element
                        .piece
                        .turnouts()
                        .filter_map(|turnout| scene.equipment.turnout(turnout))
                        .map(|known| known.name.as_str())
                        .collect();
                    let name = (!names.is_empty()).then(|| names.join(", "));
                    (
                        canvas.transform.rect(element.cell),
                        describe(texts, "panel-turnout", name, three_way_state_key(current)),
                        PanelAction::MoveThreeWay {
                            left: *left,
                            position: current.next(),
                            right: *right,
                        },
                    )
                }
                Piece::Turnout { turnout, .. } => {
                    let current = state.turnout(*turnout);
                    let name = scene.equipment.turnout(*turnout).map(|known| known.name.to_string());
                    (
                        canvas.transform.rect(element.cell),
                        describe(texts, "panel-turnout", name, turnout_state_key(current)),
                        PanelAction::MoveTurnout(*turnout, current.next()),
                    )
                }
                Piece::Block { .. } | Piece::Label { .. } | Piece::Platform { .. } | Piece::Track { .. } => continue,
            };
            let visible = rect.intersect(canvas.painter.clip_rect());
            if !visible.is_positive() {
                continue;
            }
            let id = ui.scope_id().with(("panel-element", element.id));
            let response = ui.interact(visible, id, Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
            if response.has_focus() {
                pieces::paint_frame(&canvas.painter, rect, colors.selection);
            }
            if response.on_hover_text(name).clicked() {
                action = Some(asked);
            }
        }
    }
    action
}

/// Returns the topmost piece at a point of the screen.
pub fn element_at<'a>(layout: &'a Layout, transform: &Transform, point: Pos2) -> Option<&'a Element> {
    let on_signal = layout.elements().find(|element| match &element.piece {
        Piece::Signal { kind, rotation, .. } => {
            pieces::signal_rect(transform, element.cell, *kind, *rotation).contains(point)
        }
        Piece::Block { .. }
        | Piece::Label { .. }
        | Piece::Platform { .. }
        | Piece::ThreeWay { .. }
        | Piece::Track { .. }
        | Piece::Turnout { .. } => false,
    });
    on_signal.or_else(|| {
        let cell: Cell = transform.cell(point, layout.grid())?;
        [Layer::Label, Layer::Block, Layer::Track, Layer::Ground]
            .into_iter()
            .find_map(|layer| layout.element_at(layer, cell))
    })
}

fn describe(texts: &dyn Texts, key: &str, name: Option<String>, state_key: &str) -> String {
    let name = name.unwrap_or_else(|| texts.text("panel-no-name"));
    texts.text_with(key, &[("name", name), ("state", texts.text(state_key))])
}

fn signal_state_key(state: SignalState) -> &'static str {
    match state.confirmed() {
        _ if state.is_waiting() => "panel-state-waiting",
        Some(SignalAspect::Clear) => "panel-state-clear",
        Some(SignalAspect::Stop) => "panel-state-stop",
        None => "panel-state-unknown",
    }
}

fn three_way_state_key(state: ThreeWayState) -> &'static str {
    match state.reported() {
        _ if state.is_waiting() => "panel-state-waiting",
        Some(ThreeWayPosition::Left) => "panel-state-left",
        Some(ThreeWayPosition::Right) => "panel-state-right",
        Some(ThreeWayPosition::Straight) => "panel-state-closed",
        None => "panel-state-unknown",
    }
}

fn turnout_state_key(state: TurnoutState) -> &'static str {
    match state.reported() {
        _ if state.is_waiting() => "panel-state-waiting",
        Some(TurnoutPosition::Closed) => "panel-state-closed",
        Some(TurnoutPosition::Thrown) => "panel-state-thrown",
        None => "panel-state-unknown",
    }
}

fn move_viewport(ui: &Ui, viewport: &mut Viewport, response: &Response, grid: GridSize, dragging: Dragging) {
    let pans = response.dragged_by(PointerButton::Middle)
        || (response.dragged_by(PointerButton::Primary)
            && match dragging {
                Dragging::Pans => true,
                Dragging::PansWithSpace => ui.input(|input| input.key_down(Key::Space)),
            });
    if pans {
        viewport.pan(response.drag_delta(), grid);
    }
    // Also true over the turnouts and the signals, which take the pointer from the canvas.
    if !response.contains_pointer() {
        return;
    }
    let (scroll, pinch, touch, pointer) = ui.input(|input| {
        (
            input.smooth_scroll_delta().y,
            input.zoom_delta(),
            input.multi_touch().map(|touch| touch.translation_delta),
            input.pointer.latest_pos(),
        )
    });
    if let Some(delta) = touch {
        viewport.pan(delta, grid);
    }
    let factor = pinch * (scroll * ZOOM_PER_POINT).exp();
    if let Some(pointer) = pointer.filter(|_| factor != 1.0) {
        viewport.zoom(factor, pointer, response.rect);
    }
}

fn paint_diagram(painter: &Painter, transform: &Transform, scene: &Scene<'_>, colors: &DiagramColors) {
    painter.rect_filled(painter.clip_rect(), 0.0, colors.desk);
    pieces::paint_grid(painter, transform.grid(scene.layout.grid()), transform.tile(), colors);
    // A signal is drawn partly on the next tile.
    let visible = painter.clip_rect().expand(transform.tile());
    for layer in [Layer::Ground, Layer::Track, Layer::Block, Layer::Signal, Layer::Label] {
        for element in scene.layout.elements().filter(|element| element.piece.layer() == layer) {
            if transform.bounds(element.cells()).intersects(visible) {
                pieces::paint(painter, transform, element, scene.state, colors);
            }
        }
    }
}
