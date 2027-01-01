//! Texts on the diagram: labels, station name signs, and the names of blocks and platforms.

use crate::colors::{DiagramColors, fixed};
use crate::fonts;
use common::layout::{LabelStyle, Orientation};
use egui::epaint::TextShape;
use egui::{Align2, Color32, CornerRadius, FontId, Painter, Rect, Stroke, StrokeKind, Vec2};
use std::f32::consts::FRAC_PI_2;

/// Smaller text cannot be read: it is not drawn.
const MIN_FONT_SIZE: f32 = 5.0;

/// Draws a label that fills `rect`.
pub(crate) fn label(
    painter: &Painter,
    rect: Rect,
    orientation: Orientation,
    style: LabelStyle,
    text: &str,
    colors: &DiagramColors,
) {
    let tile = thickness(rect, orientation);
    let (background, font, color): (_, fn(f32) -> FontId, _) = match style {
        LabelStyle::Plain => {
            return centered(
                painter,
                rect,
                orientation,
                text,
                FontId::proportional,
                0.55,
                colors.text,
            );
        }
        LabelStyle::StationBlack => (fixed::SIGN_BLACK, FontId::proportional, fixed::SIGN_TEXT),
        LabelStyle::StationBlue => (fixed::SIGN_BLUE, fonts::sign, fixed::SIGN_TEXT),
    };
    let plate = rect.shrink(tile * 0.06);
    painter.rect_filled(plate, CornerRadius::ZERO, background);
    // The white line of the real signs, a little inside the edge.
    painter.rect_stroke(
        plate.shrink(tile * 0.06),
        CornerRadius::ZERO,
        Stroke::new(tile * 0.035, fixed::SIGN_TEXT),
        StrokeKind::Inside,
    );
    centered(painter, rect, orientation, text, font, 0.56, color);
}

/// Draws `text` in the middle of `rect`, smaller when it would not fit. `size` is a fraction of the
/// short side.
pub(crate) fn centered(
    painter: &Painter,
    rect: Rect,
    orientation: Orientation,
    text: &str,
    font: impl Fn(f32) -> FontId,
    size: f32,
    color: Color32,
) {
    let tile = thickness(rect, orientation);
    let available = match orientation {
        Orientation::Horizontal => rect.width(),
        Orientation::Vertical => rect.height(),
    } - tile * 0.4;
    let layout = |size: f32| {
        // Few different sizes, so that zooming does not fill the texture of the fonts.
        let size = (size * 2.0).floor() / 2.0;
        (size >= MIN_FONT_SIZE).then(|| painter.layout_no_wrap(text.to_owned(), font(size), color))
    };

    let wanted = tile * size;
    let Some(galley) = layout(wanted) else { return };
    let galley = if galley.size().x > available {
        match layout(wanted * available / galley.size().x) {
            Some(smaller) => smaller,
            None => return,
        }
    } else {
        galley
    };
    let angle = match orientation {
        Orientation::Horizontal => 0.0,
        Orientation::Vertical => -FRAC_PI_2,
    };
    let position = rect.center() - galley.size() / 2.0;
    painter.add(TextShape::new(position, galley, color).with_angle_and_anchor(angle, Align2::CENTER_CENTER));
}

fn thickness(rect: Rect, orientation: Orientation) -> f32 {
    let Vec2 { x: width, y: height } = rect.size();
    match orientation {
        Orientation::Horizontal => height,
        Orientation::Vertical => width,
    }
}
