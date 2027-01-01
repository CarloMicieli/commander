//! The list of the pieces that can be added.

use crate::template::{Group, Template};
use common::id::{SignalId, TurnoutId};
use common::layout::{
    Cell, Element, ElementId, LabelStyle, Orientation, Piece, Rotation, Span, TrackKind, TurnoutKind,
};
use common::name::LabelText;
use common::signal::{SignalKind, SignalLights};
use egui::text::LayoutJob;
use egui::{
    Align, FontSelection, Painter, Pos2, Rect, Response, RichText, Role, ScrollArea, Sense, StrokeKind, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};
use layout::colors::DiagramColors;
use layout::pieces;
use layout::texts::Texts;
use layout::viewport::Transform;

const COLUMNS: usize = 2;
const GAP: f32 = 8.0;
const ICON_SIZE: f32 = 38.0;
const ITEM_HEIGHT: f32 = 92.0;
/// The length of the long pieces in the toolbox, in tiles.
const LONG_ICON: u16 = 3;

/// Shows the pieces. Each one can be dragged to the panel, or clicked and then placed with a click.
/// Returns the piece that was clicked.
pub(crate) fn show(ui: &mut Ui, selected: Option<Template>, text: &LabelText, texts: &dyn Texts) -> Option<Template> {
    let mut clicked = None;
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let width = (ui.available_width() - GAP) / COLUMNS as f32;
        for group in Group::ALL {
            ui.label(RichText::new(texts.text(group_key(group))).strong());
            for row in group.templates().chunks(COLUMNS) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    for template in row {
                        let response = item(ui, *template, selected == Some(*template), width, text, texts);
                        response.dnd_set_drag_payload(*template);
                        if response.clicked() {
                            clicked = Some(*template);
                        }
                    }
                });
            }
            ui.add_space(GAP);
        }
    });
    clicked
}

fn item(
    ui: &mut Ui,
    template: Template,
    is_selected: bool,
    width: f32,
    text: &LabelText,
    texts: &dyn Texts,
) -> Response {
    let name = texts.text(template_key(template));
    let (rect, response) = ui.allocate_exact_size(vec2(width, ITEM_HEIGHT), Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_selected, &name));
    if !ui.is_rect_visible(rect) {
        return response;
    }

    let visuals = ui.style().interact(&response);
    let stroke = if is_selected {
        egui::Stroke::new(2.5, ui.visuals().selection.bg_fill)
    } else {
        visuals.bg_stroke
    };
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        visuals.corner_radius,
        visuals.weak_bg_fill,
        stroke,
        StrokeKind::Inside,
    );
    let colors = DiagramColors::of(ui.ctx().theme());
    paint_icon(&painter, rect.center_top() + vec2(0.0, 32.0), template, text, colors);

    let mut job = LayoutJob::simple(
        name,
        FontSelection::Style(egui::TextStyle::Small).resolve(ui.style()),
        visuals.text_color(),
        width - GAP,
    );
    job.halign = Align::Center;
    let galley = painter.layout_job(job);
    // One line or two, in the middle of the space under the symbol.
    let top = rect.bottom() - 22.0 - galley.size().y / 2.0;
    painter.galley(pos2(rect.center().x, top), galley, visuals.text_color());
    response
}

/// Draws a piece as in the toolbox, around `center`.
pub(crate) fn paint_icon(
    painter: &Painter,
    center: Pos2,
    template: Template,
    text: &LabelText,
    colors: &DiagramColors,
) {
    // The same call as on the panel: the toolbox cannot show something else.
    let paint = |piece: Piece, tile: f32, offset: Vec2| {
        let size = vec2(f32::from(piece.span().length()), 1.0) * tile;
        let first = Rect::from_center_size(center + offset, size).min;
        let transform = Transform::single_tile(Rect::from_min_size(first, Vec2::splat(tile)));
        let element = Element {
            cell: Cell::new(0, 0),
            id: ElementId::new(0),
            piece,
        };
        pieces::paint(painter, &transform, &element, None, colors);
    };
    let rotation = Rotation::NONE;
    let long_tile = ICON_SIZE * 0.72;
    match template {
        Template::Block => paint(
            Piece::Block {
                name: None,
                span: icon_span(),
            },
            long_tile,
            Vec2::ZERO,
        ),
        Template::Label(style) => {
            let text = text.clone();
            let span = icon_span();
            paint(Piece::Label { span, style, text }, long_tile, Vec2::ZERO);
        }
        Template::Platform => paint(
            Piece::Platform {
                name: None,
                span: icon_span(),
            },
            long_tile,
            Vec2::ZERO,
        ),
        Template::Signal(kind, lights) => {
            // A signal stands beside a track.
            let side = match kind {
                SignalKind::MainRight => -1.0,
                SignalKind::Distant | SignalKind::Main | SignalKind::Shunting => 1.0,
            };
            let offset = vec2(0.0, side * ICON_SIZE * 0.25);
            let kind_of_track = TrackKind::Straight;
            paint(
                Piece::Track {
                    kind: kind_of_track,
                    rotation,
                },
                ICON_SIZE,
                offset,
            );
            let signal = SignalId::random();
            let piece = Piece::Signal {
                kind,
                lights,
                rotation,
                signal,
            };
            paint(piece, ICON_SIZE, offset);
        }
        Template::ThreeWay => {
            let (left, right) = (TurnoutId::random(), TurnoutId::random());
            paint(Piece::ThreeWay { left, right, rotation }, ICON_SIZE, Vec2::ZERO);
        }
        Template::Track(kind) => paint(Piece::Track { kind, rotation }, ICON_SIZE, Vec2::ZERO),
        Template::Turnout(kind) => {
            let turnout = TurnoutId::random();
            paint(
                Piece::Turnout {
                    kind,
                    rotation,
                    turnout,
                },
                ICON_SIZE,
                Vec2::ZERO,
            );
        }
    }
}

fn icon_span() -> Span {
    let orientation = Orientation::Horizontal;
    Span::new(LONG_ICON, orientation).unwrap_or(Span::single(orientation))
}

fn group_key(group: Group) -> &'static str {
    match group {
        Group::Scenery => "editor-group-scenery",
        Group::Signals => "editor-group-signals",
        Group::Track => "editor-group-track",
        Group::Turnouts => "editor-group-turnouts",
    }
}

pub(crate) fn template_key(template: Template) -> &'static str {
    match template {
        Template::Block => "piece-block",
        Template::Label(LabelStyle::Plain) => "piece-label",
        Template::Label(LabelStyle::StationBlack) => "piece-station-black",
        Template::Label(LabelStyle::StationBlue) => "piece-station-blue",
        Template::Platform => "piece-platform",
        Template::Signal(SignalKind::Distant, SignalLights::One) => "piece-signal-distant-1",
        Template::Signal(SignalKind::Distant, SignalLights::Two | SignalLights::Three) => "piece-signal-distant-2",
        Template::Signal(SignalKind::Main, SignalLights::One) => "piece-signal-main-1",
        Template::Signal(SignalKind::Main, SignalLights::Two) => "piece-signal-main-2",
        Template::Signal(SignalKind::Main, SignalLights::Three) => "piece-signal-main-3",
        Template::Signal(SignalKind::MainRight, SignalLights::One) => "piece-signal-main-right-1",
        Template::Signal(SignalKind::MainRight, SignalLights::Two) => "piece-signal-main-right-2",
        Template::Signal(SignalKind::MainRight, SignalLights::Three) => "piece-signal-main-right-3",
        Template::Signal(SignalKind::Shunting, _) => "piece-signal-shunting",
        Template::ThreeWay => "piece-turnout-three-way",
        Template::Track(TrackKind::BufferStop) => "piece-buffer-stop",
        Template::Track(TrackKind::Crossing) => "piece-crossing",
        Template::Track(TrackKind::Curve) => "piece-curve",
        Template::Track(TrackKind::Straight) => "piece-straight",
        Template::Track(TrackKind::TightCurve) => "piece-tight-curve",
        Template::Turnout(TurnoutKind::CurvedLeft) => "piece-turnout-curved-left",
        Template::Turnout(TurnoutKind::CurvedRight) => "piece-turnout-curved-right",
        Template::Turnout(TurnoutKind::DoubleSlip) => "piece-double-slip",
        Template::Turnout(TurnoutKind::Left) => "piece-turnout-left",
        Template::Turnout(TurnoutKind::Right) => "piece-turnout-right",
        Template::Turnout(TurnoutKind::Wye) => "piece-turnout-wye",
    }
}

/// Returns the piece of the toolbox that creates `piece`.
pub(crate) fn template_of(piece: &Piece) -> Template {
    match piece {
        Piece::Block { .. } => Template::Block,
        Piece::Label { style, .. } => Template::Label(*style),
        Piece::Platform { .. } => Template::Platform,
        Piece::Signal { kind, lights, .. } => Template::Signal(*kind, *lights),
        Piece::ThreeWay { .. } => Template::ThreeWay,
        Piece::Track { kind, .. } => Template::Track(*kind),
        Piece::Turnout { kind, .. } => Template::Turnout(*kind),
    }
}
