//! The icons of the buttons.
//!
//! They come from the "Commander screens" design, and are drawn with lines in the colour of the text
//! beside them, so they follow the theme and are sharp at every size.

use egui::{
    Align2, Atom, Color32, FontSelection, Painter, Pos2, Rect, Response, Role, Sense, Shape, Stroke, StrokeKind,
    TextStyle, Ui, Vec2, WidgetInfo, pos2, vec2,
};

/// The size of an icon beside a text, in points.
const SIZE: f32 = 20.0;
/// The side of the square in which the icons are designed.
const DESIGN_SIZE: f32 = 24.0;
const LINE_WIDTH: f32 = 1.8;
const ARC_SEGMENTS: u8 = 24;

const STACKED_GAP: f32 = 1.0;
const STACKED_PADDING: f32 = 8.0;

/// A picture for a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    /// The command station is connected.
    Connected,
    /// Copy a piece.
    Copy,
    /// Delete a piece.
    Delete,
    /// The command station is not connected.
    Disconnected,
    /// The mode to run the trains.
    Drive,
    /// The mode to draw the layout.
    Editor,
    /// The tool that removes pieces.
    Erase,
    /// Run with the front of the locomotive first.
    Forward,
    /// The lights of a locomotive.
    Lights,
    /// Swap the left and the right of a piece.
    Mirror,
    /// Do again what was undone.
    Redo,
    /// Run with the back of the locomotive first.
    Reverse,
    /// The tool that selects pieces.
    Select,
    /// Stop one train.
    Stop,
    /// Stop all trains.
    StopAll,
    /// Turn a piece to the left.
    TurnLeft,
    /// Turn a piece to the right.
    TurnRight,
    /// Undo the last change.
    Undo,
}

/// A part of an icon.
enum Part {
    /// A part of a circle, clockwise from the east, in degrees.
    Arc(Point, f32, f32, f32),
    Circle(Point, f32),
    Curve(Point, Point, Point),
    Disc(Point, f32),
    /// A convex shape without a border.
    Filled(&'static [Point]),
    Line(&'static [Point]),
    Outline(&'static [Point]),
}

type Point = (f32, f32);

impl Icon {
    fn parts(self) -> &'static [Part] {
        use Part::{Arc, Circle, Curve, Disc, Filled, Line, Outline};
        match self {
            Self::Connected => &[Disc((12.0, 12.0), 6.0)],
            Self::Copy => &[
                Outline(&[(8.0, 8.0), (20.0, 8.0), (20.0, 20.0), (8.0, 20.0)]),
                Line(&[(16.0, 8.0), (16.0, 4.0), (4.0, 4.0), (4.0, 16.0), (8.0, 16.0)]),
            ],
            Self::Delete => &[
                Line(&[(4.0, 7.0), (20.0, 7.0)]),
                Line(&[(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)]),
                Line(&[(6.0, 7.0), (7.0, 20.0), (17.0, 20.0), (18.0, 7.0)]),
                Line(&[(10.0, 11.0), (10.0, 16.0)]),
                Line(&[(14.0, 11.0), (14.0, 16.0)]),
            ],
            Self::Disconnected => &[Circle((12.0, 12.0), 6.0), Line(&[(5.0, 19.0), (19.0, 5.0)])],
            Self::Drive => &[
                Arc((12.0, 12.9), 9.0, 153.0, 387.0),
                Line(&[(12.0, 14.0), (16.0, 8.0)]),
                Disc((12.0, 14.0), 1.8),
            ],
            Self::Editor => &[
                Line(&[(3.0, 17.0), (21.0, 17.0)]),
                Curve((9.0, 17.0), (14.0, 17.0), (20.0, 7.0)),
            ],
            Self::Erase => &[
                Outline(&[(4.0, 15.0), (13.0, 6.0), (20.0, 13.0), (14.0, 19.0), (8.0, 19.0)]),
                Line(&[(9.0, 10.0), (16.0, 17.0)]),
            ],
            Self::Forward => &[Line(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)])],
            Self::Lights => &[
                Arc((10.0, 12.0), 6.0, 90.0, 270.0),
                Line(&[(10.0, 6.0), (10.0, 18.0)]),
                Line(&[(13.5, 8.0), (20.0, 6.0)]),
                Line(&[(14.0, 12.0), (21.0, 12.0)]),
                Line(&[(13.5, 16.0), (20.0, 18.0)]),
            ],
            Self::Mirror => &[
                Line(&[(12.0, 3.0), (12.0, 7.0)]),
                Line(&[(12.0, 10.0), (12.0, 14.0)]),
                Line(&[(12.0, 17.0), (12.0, 21.0)]),
                Outline(&[(8.5, 6.0), (8.5, 18.0), (2.5, 18.0)]),
                Filled(&[(15.0, 5.0), (22.0, 19.0), (15.0, 19.0)]),
            ],
            Self::Redo => &[
                Line(&[(16.0, 5.0), (20.0, 9.0), (16.0, 13.0)]),
                Line(&[(20.0, 9.0), (10.0, 9.0)]),
                Arc((10.0, 14.0), 5.0, 90.0, 270.0),
                Line(&[(10.0, 19.0), (15.0, 19.0)]),
            ],
            Self::Reverse => &[Line(&[(15.0, 5.0), (8.0, 12.0), (15.0, 19.0)])],
            Self::Select => &[Outline(&[
                (6.0, 3.0),
                (18.0, 13.0),
                (12.0, 14.0),
                (15.0, 20.0),
                (12.5, 21.0),
                (9.5, 15.0),
                (6.0, 18.0),
            ])],
            Self::Stop => &[Filled(&[(6.0, 6.0), (18.0, 6.0), (18.0, 18.0), (6.0, 18.0)])],
            Self::StopAll => &[Filled(&[
                (8.0, 2.0),
                (16.0, 2.0),
                (22.0, 8.0),
                (22.0, 16.0),
                (16.0, 22.0),
                (8.0, 22.0),
                (2.0, 16.0),
                (2.0, 8.0),
            ])],
            Self::TurnLeft => &[
                Arc((12.0, 12.0), 7.0, 244.5, 540.0),
                Line(&[(13.0, 3.0), (8.5, 5.7), (11.0, 10.0)]),
            ],
            Self::TurnRight => &[
                Arc((12.0, 12.0), 7.0, 0.0, 295.5),
                Line(&[(11.0, 3.0), (15.5, 5.7), (13.0, 10.0)]),
            ],
            Self::Undo => &[
                Line(&[(8.0, 5.0), (4.0, 9.0), (8.0, 13.0)]),
                Line(&[(4.0, 9.0), (14.0, 9.0)]),
                Arc((14.0, 14.0), 5.0, -90.0, 90.0),
                Line(&[(14.0, 19.0), (9.0, 19.0)]),
            ],
        }
    }

    /// Draws the icon in a square.
    pub fn paint(self, painter: &Painter, square: Rect, color: Color32) {
        let scale = square.width() / DESIGN_SIZE;
        let at = |(x, y): Point| square.min + vec2(x, y) * scale;
        let all = |points: &[Point]| points.iter().copied().map(at).collect::<Vec<_>>();
        let stroke = Stroke::new(LINE_WIDTH * scale, color);
        for part in self.parts() {
            let shape = match part {
                Part::Arc(center, radius, from, to) => Shape::line(
                    steps()
                        .map(|along| {
                            at(*center) + Vec2::angled((from + (to - from) * along).to_radians()) * *radius * scale
                        })
                        .collect(),
                    stroke,
                ),
                Part::Circle(center, radius) => Shape::circle_stroke(at(*center), radius * scale, stroke),
                Part::Curve(start, control, end) => {
                    let (start, control, end) = (at(*start), at(*control), at(*end));
                    Shape::line(
                        steps()
                            .map(|along| start.lerp(control, along).lerp(control.lerp(end, along), along))
                            .collect::<Vec<Pos2>>(),
                        stroke,
                    )
                }
                Part::Disc(center, radius) => Shape::circle_filled(at(*center), radius * scale, color),
                Part::Filled(points) => Shape::convex_polygon(all(points), color, Stroke::NONE),
                Part::Line(points) => Shape::line(all(points), stroke),
                Part::Outline(points) => Shape::closed_line(all(points), stroke),
            };
            painter.add(shape);
        }
    }

    /// Returns the icon to put before the text of a button. It has the colour of the button text.
    pub fn atom(self) -> Atom<'static> {
        Atom::paint(Vec2::splat(SIZE), move |ui, args| {
            self.paint(ui.painter(), args.rect, args.fallback_text_color);
        })
    }

    /// Returns the icon as [`Self::atom`] does, always in the same colour.
    pub fn atom_in(self, color: Color32) -> Atom<'static> {
        Atom::paint(Vec2::splat(SIZE), move |ui, args| {
            self.paint(ui.painter(), args.rect, color);
        })
    }
}

fn steps() -> impl Iterator<Item = f32> {
    (0..=ARC_SEGMENTS).map(|step| f32::from(step) / f32::from(ARC_SEGMENTS))
}

/// Whether a [`stacked_button`] can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    /// It cannot be used now.
    Disabled,
    /// It can be used.
    Enabled,
    /// It is the current choice.
    Selected,
}

/// Shows a button with the icon above the text, where there is little space beside it. It gets
/// wider than `min_size` for a long text.
pub fn stacked_button(ui: &mut Ui, icon: Icon, text: &str, state: ButtonState, min_size: Vec2) -> Response {
    let (is_enabled, is_selected) = (state != ButtonState::Disabled, state == ButtonState::Selected);
    ui.add_enabled_ui(is_enabled, |ui| {
        let font = FontSelection::Style(TextStyle::Small).resolve(ui.style());
        let galley = ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
        let width = (galley.size().x + STACKED_PADDING * 2.0).max(min_size.x);
        let (rect, response) = ui.allocate_exact_size(vec2(width, min_size.y), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Button, is_enabled, is_selected, text));
        if ui.is_rect_visible(rect) {
            let visuals = ui.style().interact_selectable(&response, is_selected);
            let painter = ui.painter();
            painter.rect(
                rect,
                visuals.corner_radius,
                visuals.weak_bg_fill,
                visuals.bg_stroke,
                StrokeKind::Inside,
            );
            let center = {
                let content = SIZE + STACKED_GAP + galley.size().y;
                pos2(rect.center().x, rect.center().y - content / 2.0 + SIZE / 2.0)
            };
            icon.paint(
                painter,
                Rect::from_center_size(center, Vec2::splat(SIZE)),
                visuals.text_color(),
            );
            let below = center + vec2(0.0, SIZE / 2.0 + STACKED_GAP);
            let place = Align2::CENTER_TOP.anchor_size(below, galley.size());
            painter.galley(place.min, galley, visuals.text_color());
        }
        response
    })
    .inner
}
