//! The symbols of the pieces.
//!
//! The tracks are drawn from the same routes that connect them, so the drawing always shows the
//! real connections.

use crate::colors::{DiagramColors, fixed};
use crate::sign;
use crate::viewport::Transform;
use common::layout::{Cell, Element, Heading, Orientation, Piece, Rotation, Route, TrackKind, TurnoutKind};
use common::signal::{SignalAspect, SignalKind, SignalState};
use common::state::LayoutRuntimeState;
use common::turnout::{TurnoutPosition, TurnoutState};
use egui::{Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2};

/// Line widths and sizes, as fractions of a tile.
const DASH: f32 = 0.15;
const DASH_GAP: f32 = 0.1;
const INACTIVE_WIDTH: f32 = 0.093;
const LIGHT_RADIUS: f32 = 0.115;
const PLATE_RADIUS: f32 = 0.205;
const TRACK_WIDTH: f32 = 0.15;

const CURVE_SEGMENTS: u8 = 12;

/// The middle of a signal, with the trains going to the right of a tile with side 1.
const SIGNAL_CENTER: Vec2 = vec2(0.58, 0.02);
/// The light furthest from the foot is the top one of the real signal.
const SIGNAL_TOP_LIGHT: Vec2 = vec2(0.80, 0.02);
const SIGNAL_LOW_LIGHT: Vec2 = vec2(0.36, 0.02);

/// Draws one piece.
///
/// Without a `state`, as in the editor, turnouts are in their main position and signals at stop.
pub fn paint(
    painter: &Painter,
    transform: &Transform,
    element: &Element,
    state: Option<&LayoutRuntimeState>,
    colors: &DiagramColors,
) {
    let cell = element.cell;
    let bounds = transform.bounds(element.cells());
    match &element.piece {
        Piece::Block { name, span } => {
            let plate = bounds.shrink2(long_margin(span.orientation(), transform.tile()));
            painter.rect(
                plate,
                transform.tile() * 0.12,
                colors.block,
                Stroke::new(transform.tile() * 0.035, colors.track),
                StrokeKind::Inside,
            );
            if let Some(name) = name {
                let orientation = span.orientation();
                sign::centered(
                    painter,
                    bounds,
                    orientation,
                    name.as_str(),
                    FontId::proportional,
                    0.38,
                    colors.text,
                );
            }
        }
        Piece::Label { span, style, text } => {
            sign::label(painter, bounds, span.orientation(), *style, text.as_str(), colors);
        }
        Piece::Platform { name, span } => {
            let plate = bounds.shrink2(long_margin(span.orientation(), transform.tile()));
            painter.rect(
                plate,
                transform.tile() * 0.07,
                colors.platform,
                Stroke::new(transform.tile() * 0.03, colors.platform_border),
                StrokeKind::Inside,
            );
            if let Some(name) = name {
                let orientation = span.orientation();
                sign::centered(
                    painter,
                    bounds,
                    orientation,
                    name.as_str(),
                    FontId::proportional,
                    0.34,
                    colors.text_muted,
                );
            }
        }
        Piece::Signal { kind, rotation, signal } => {
            let state = match state {
                Some(state) => Shown::of_signal(state.signal(*signal)),
                None => Shown::Confirmed(SignalAspect::Stop),
            };
            paint_signal(painter, transform, cell, *kind, *rotation, state, colors);
        }
        Piece::Track { kind, rotation } => paint_track(painter, transform, cell, *kind, *rotation, colors),
        Piece::Turnout {
            kind,
            rotation,
            turnout,
        } => {
            let state = match state {
                Some(state) => Shown::of_turnout(state.turnout(*turnout)),
                None => Shown::Confirmed(TurnoutPosition::Closed),
            };
            paint_turnout(painter, transform, cell, *kind, *rotation, state, colors);
        }
    }
}

/// Returns where the lights of a signal are, which is on the edge of its tile.
pub fn signal_rect(transform: &Transform, cell: Cell, kind: SignalKind, rotation: Rotation) -> Rect {
    let center = SignalFrame::new(transform, cell, kind, rotation).point(SIGNAL_CENTER);
    Rect::from_center_size(center, Vec2::splat(transform.tile() * 0.85))
}

/// What the diagram shows about something that the command station controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown<T> {
    /// The command station reported it.
    Confirmed(T),
    /// Nothing is known.
    Unknown,
    /// It was requested, and the command station did not confirm it yet.
    Waiting(T),
}

impl Shown<SignalAspect> {
    fn of_signal(state: SignalState) -> Self {
        match (state.commanded(), state.confirmed()) {
            (Some(aspect), _) if state.is_waiting() => Self::Waiting(aspect),
            (_, Some(aspect)) => Self::Confirmed(aspect),
            _ => Self::Unknown,
        }
    }
}

impl Shown<TurnoutPosition> {
    fn of_turnout(state: TurnoutState) -> Self {
        match (state.commanded(), state.reported()) {
            (Some(position), _) if state.is_waiting() => Self::Waiting(position),
            (_, Some(position)) => Self::Confirmed(position),
            _ => Self::Unknown,
        }
    }
}

/// The space beside a long piece, across its direction and along it.
fn long_margin(orientation: Orientation, tile: f32) -> Vec2 {
    let (along, across) = (tile * 0.08, tile * 0.17);
    match orientation {
        Orientation::Horizontal => vec2(along, across),
        Orientation::Vertical => vec2(across, along),
    }
}

/// Returns the point where a track leaves its tile.
fn end_point(rect: Rect, end: Heading) -> Pos2 {
    let (column, row) = end.step();
    rect.center() + vec2(column.into(), row.into()) * rect.width() / 2.0
}

fn route_points(rect: Rect, route: Route) -> Vec<Pos2> {
    match route {
        Route::DeadEnd(end) => vec![end_point(rect, end), rect.center()],
        Route::Through(first, second) if first.opposite() == second => {
            vec![end_point(rect, first), end_point(rect, second)]
        }
        Route::Through(first, second) => {
            let (start, control, end) = (end_point(rect, first), rect.center(), end_point(rect, second));
            (0..=CURVE_SEGMENTS)
                .map(|step| {
                    let along = f32::from(step) / f32::from(CURVE_SEGMENTS);
                    start.lerp(control, along).lerp(control.lerp(end, along), along)
                })
                .collect()
        }
    }
}

fn paint_route(painter: &Painter, rect: Rect, route: Route, width: f32, color: Color32) {
    let width = width * rect.width();
    // The ends are round, so that tracks with different angles join without a gap.
    // The smoothed border of a circle is wider than the one of a line.
    let radius = (width - 1.0 / painter.pixels_per_point()) / 2.0;
    for end in route.ends() {
        painter.circle_filled(end_point(rect, end), radius.max(0.0), color);
    }
    painter.line(route_points(rect, route), Stroke::new(width, color));
}

fn paint_track(
    painter: &Painter,
    transform: &Transform,
    cell: Cell,
    kind: TrackKind,
    rotation: Rotation,
    colors: &DiagramColors,
) {
    let rect = transform.rect(cell);
    for route in kind.routes() {
        let route = route.turned(rotation);
        paint_route(painter, rect, route, TRACK_WIDTH, colors.track);
        if let Route::DeadEnd(end) = route {
            let along = (end_point(rect, end) - rect.center()).normalized();
            let bar = along.rot90() * rect.width() * 0.27;
            painter.line_segment(
                [rect.center() - bar, rect.center() + bar],
                Stroke::new(TRACK_WIDTH * rect.width(), colors.track),
            );
        }
    }
}

fn paint_turnout(
    painter: &Painter,
    transform: &Transform,
    cell: Cell,
    kind: TurnoutKind,
    rotation: Rotation,
    state: Shown<TurnoutPosition>,
    colors: &DiagramColors,
) {
    let rect = transform.rect(cell);
    let routes = |position| kind.routes(position).iter().map(|route| route.turned(rotation));
    for position in [TurnoutPosition::Closed, TurnoutPosition::Thrown] {
        for route in routes(position) {
            paint_route(painter, rect, route, INACTIVE_WIDTH, colors.track_inactive);
        }
    }
    match state {
        Shown::Confirmed(position) => {
            for route in routes(position) {
                paint_route(painter, rect, route, TRACK_WIDTH, colors.track);
            }
        }
        Shown::Unknown => {}
        Shown::Waiting(position) => {
            let side = rect.width();
            for route in routes(position) {
                painter.extend(Shape::dashed_line(
                    &route_points(rect, route),
                    Stroke::new(TRACK_WIDTH * side, colors.waiting),
                    DASH * side,
                    DASH_GAP * side,
                ));
            }
        }
    }
}

/// Places the parts of a signal beside its track.
struct SignalFrame {
    center: Pos2,
    /// The direction of the trains, as long as a tile.
    forward: Vec2,
    /// The side of the signal, as long as a tile.
    side: Vec2,
}

impl SignalFrame {
    fn new(transform: &Transform, cell: Cell, kind: SignalKind, rotation: Rotation) -> Self {
        let rect = transform.rect(cell);
        let heading = Heading::East.turned(rotation);
        let forward = (end_point(rect, heading) - rect.center()).normalized() * rect.width();
        // `rot90` turns a vector to the left.
        let side = match kind {
            SignalKind::Distant | SignalKind::Main | SignalKind::Shunting => forward.rot90(),
            SignalKind::MainRight => -forward.rot90(),
        };
        Self {
            center: rect.center(),
            forward,
            side,
        }
    }

    /// Converts a point of a tile with side 1, where the trains go to the right.
    fn point(&self, point: Vec2) -> Pos2 {
        self.center + self.forward * (point.x - 0.5) + self.side * (0.5 - point.y)
    }
}

fn paint_signal(
    painter: &Painter,
    transform: &Transform,
    cell: Cell,
    kind: SignalKind,
    rotation: Rotation,
    state: Shown<SignalAspect>,
    colors: &DiagramColors,
) {
    let tile = transform.tile();
    let frame = SignalFrame::new(transform, cell, kind, rotation);
    let (aspect, border) = match state {
        Shown::Confirmed(aspect) => (Some(aspect), fixed::PLATE_BORDER),
        Shown::Unknown => (None, fixed::PLATE_BORDER),
        Shown::Waiting(aspect) => (Some(aspect), colors.waiting),
    };
    let border = Stroke::new(tile * if border == colors.waiting { 0.07 } else { 0.035 }, border);

    if kind == SignalKind::Shunting {
        return paint_shunting_signal(painter, frame.point(SIGNAL_CENTER), tile, aspect, border);
    }

    let mast = [frame.point(vec2(0.02, 0.02)), frame.point(vec2(0.2, 0.02))];
    if kind == SignalKind::Distant {
        // The black and white stripes of the real mast.
        painter.line_segment(mast, Stroke::new(tile * 0.13, fixed::PLATE));
        painter.extend(Shape::dashed_line(
            &mast,
            Stroke::new(tile * 0.08, fixed::PLATE_BORDER),
            tile * 0.05,
            tile * 0.05,
        ));
    } else {
        let stroke = Stroke::new(tile * 0.05, colors.mast);
        painter.line_segment(mast, stroke);
        painter.line_segment([frame.point(vec2(0.02, -0.12)), frame.point(vec2(0.02, 0.16))], stroke);
    }

    let light = match (kind, aspect) {
        (_, None) => fixed::LIGHT_OFF,
        (_, Some(SignalAspect::Clear)) => fixed::LIGHT_GREEN,
        (SignalKind::Distant, Some(SignalAspect::Stop)) => fixed::LIGHT_YELLOW,
        (_, Some(SignalAspect::Stop)) => fixed::LIGHT_RED,
    };
    for (position, color) in [(SIGNAL_LOW_LIGHT, fixed::LIGHT_OFF), (SIGNAL_TOP_LIGHT, light)] {
        let center = frame.point(position);
        if kind == SignalKind::MainRight {
            let corners = [
                vec2(-PLATE_RADIUS, -PLATE_RADIUS),
                vec2(PLATE_RADIUS, -PLATE_RADIUS),
                vec2(PLATE_RADIUS, PLATE_RADIUS),
                vec2(-PLATE_RADIUS, PLATE_RADIUS),
            ];
            let plate = corners.map(|corner| frame.point(position + corner)).to_vec();
            painter.add(Shape::convex_polygon(plate, fixed::PLATE, border));
        } else {
            painter.circle(center, PLATE_RADIUS * tile, fixed::PLATE, border);
        }
        painter.circle_filled(center, LIGHT_RADIUS * tile, color);
    }
}

/// Two white lights side by side for stop, and one above the other for proceed. It always stands
/// upright, because the position of the lights is what tells the two apart.
fn paint_shunting_signal(painter: &Painter, center: Pos2, tile: f32, aspect: Option<SignalAspect>, border: Stroke) {
    let size = tile * 0.72;
    let point = |left: f32, top: f32| center + (vec2(left, top) / 60.0 - Vec2::splat(0.5)) * size;
    let plate = [(6.0, 6.0), (32.0, 6.0), (54.0, 30.0), (54.0, 52.0), (6.0, 52.0)];
    painter.add(Shape::convex_polygon(
        plate.map(|(left, top)| point(left, top)).to_vec(),
        fixed::PLATE,
        border,
    ));
    let lit = |is_lit: bool| if is_lit { fixed::LIGHT_WHITE } else { fixed::LIGHT_OFF };
    for (position, color) in [
        (point(18.0, 40.0), lit(aspect.is_some())),
        (point(18.0, 18.0), lit(aspect == Some(SignalAspect::Clear))),
        (point(42.0, 40.0), lit(aspect == Some(SignalAspect::Stop))),
    ] {
        painter.circle_filled(position, size * 0.117, color);
    }
}

/// Draws the lines between the tiles.
pub(crate) fn paint_grid(painter: &Painter, grid: Rect, tile: f32, colors: &DiagramColors) {
    let visible = grid.intersect(painter.clip_rect());
    if !visible.is_positive() {
        return;
    }
    let stroke = Stroke::new((tile * 0.045).clamp(0.5, 2.0), colors.grid);
    let lines = |start: f32, from: f32, to: f32| {
        let first = ((from - start) / tile).ceil() as u32;
        let last = ((to - start) / tile).floor() as u32;
        (first..=last).map(move |index| start + index as f32 * tile)
    };
    for column in lines(grid.left(), visible.left(), visible.right()) {
        painter.vline(column, visible.y_range(), stroke);
    }
    for row in lines(grid.top(), visible.top(), visible.bottom()) {
        painter.hline(visible.x_range(), row, stroke);
    }
}

/// Draws a frame around a piece, for example because it is selected.
pub fn paint_frame(painter: &Painter, rect: Rect, color: Color32) {
    painter.rect_stroke(
        rect.expand(2.0),
        CornerRadius::same(4),
        Stroke::new(2.5, color),
        StrokeKind::Outside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_le, assert_ok};
    use egui::pos2;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    const TILE: Rect = Rect {
        min: pos2(0.0, 0.0),
        max: pos2(60.0, 60.0),
    };

    #[rstest]
    #[case(Route::Through(Heading::West, Heading::East), pos2(0.0, 30.0), pos2(60.0, 30.0))]
    #[case(Route::Through(Heading::West, Heading::NorthEast), pos2(0.0, 30.0), pos2(60.0, 0.0))]
    #[case(Route::DeadEnd(Heading::South), pos2(30.0, 60.0), pos2(30.0, 30.0))]
    fn it_should_draw_a_route_between_its_ends(#[case] route: Route, #[case] start: Pos2, #[case] end: Pos2) {
        let points = route_points(TILE, route);

        assert_eq!((Some(&start), Some(&end)), (points.first(), points.last()));
    }

    #[rstest]
    // The signal is to the left of the trains, which is above a track to the right.
    #[case(SignalKind::Main, 0, vec2(0.08, -0.48))]
    #[case(SignalKind::Main, 180, vec2(-0.08, 0.48))]
    #[case(SignalKind::Main, 90, vec2(0.48, 0.08))]
    #[case(SignalKind::MainRight, 0, vec2(0.08, 0.48))]
    fn it_should_put_a_signal_on_its_side_of_the_track(
        #[case] kind: SignalKind,
        #[case] degrees: u16,
        #[case] expected: Vec2,
    ) {
        let transform = Transform::single_tile(TILE);
        let rotation = assert_ok!(Rotation::from_degrees(degrees));

        let center = signal_rect(&transform, Cell::new(0, 0), kind, rotation).center();

        assert_le!(center.distance(TILE.center() + expected * 60.0), 0.01);
    }
}
