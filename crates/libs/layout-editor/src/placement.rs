//! Where a piece goes when the user drops it.
//!
//! A piece turns by itself to meet the tracks around it. The same functions draw the preview and
//! make the change, so the piece always lands as it was shown.

use crate::template::Template;
use common::id::{SignalId, TurnoutId};
use common::layout::{
    Cell, Element, ElementId, Heading, Layer, Layout, LayoutError, Orientation, Piece, Rotation, Span,
};
use common::name::LabelText;
use thiserror::Error;

const BLOCK_LENGTH: u16 = 3;
const LABEL_LENGTH: u16 = 5;
const PLATFORM_LENGTH: u16 = 4;

/// Why a piece cannot go somewhere.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Refusal {
    /// The same track is already there.
    #[error("the same track is already there")]
    AlreadyThere,
    /// The layout refuses the piece.
    #[error(transparent)]
    Layout(#[from] LayoutError),
    /// Signals and blocks go on a track, and there is none in a suitable direction.
    #[error("there is no track for the piece")]
    NoTrack,
}

/// A piece with the place that it would have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    /// The piece. It is filled in also when it is refused, to show it.
    pub element: Element,
    /// Why it cannot go there.
    pub refusal: Option<Refusal>,
    /// The track that it takes the place of.
    pub replaces: Option<ElementId>,
}

/// Returns the place of a new piece at `cell`.
///
/// `preferred` decides between the rotations that meet the tracks around equally well.
pub fn place(layout: &Layout, template: Template, cell: Cell, preferred: Rotation, text: &LabelText) -> Placement {
    let id = layout.next_id();
    let long = |piece: &dyn Fn(Span) -> Piece, length, orientation| {
        longest(layout, id, cell, length, orientation, piece).unwrap_or_else(|| piece(Span::single(orientation)))
    };
    let (piece, has_track) = match template {
        Template::Block => {
            let track = [Orientation::Horizontal, Orientation::Vertical]
                .map(|orientation| (straight_track(layout, cell, orientation), orientation))
                .into_iter()
                .filter(|(length, _)| *length > 0)
                .max_by_key(|(length, _)| *length);
            let piece = |span| Piece::Block { name: None, span };
            match track {
                Some((length, orientation)) => (long(&piece, length, orientation), true),
                None => (piece(Span::single(Orientation::Horizontal)), false),
            }
        }
        Template::Label(style) => {
            let text = text.clone();
            let piece = move |span| Piece::Label {
                span,
                style,
                text: text.clone(),
            };
            (long(&piece, LABEL_LENGTH, Orientation::Horizontal), true)
        }
        Template::Platform => {
            let piece = |span| Piece::Platform { name: None, span };
            (long(&piece, PLATFORM_LENGTH, Orientation::Horizontal), true)
        }
        Template::Signal(kind, lights) => {
            let attached = signal_rotation(layout, cell, preferred, Rotation::STEP_RIGHT);
            let piece = Piece::Signal {
                kind,
                lights,
                rotation: attached.unwrap_or(preferred),
                signal: SignalId::random(),
            };
            (piece, attached.is_some())
        }
        Template::ThreeWay => {
            let (left, right) = (TurnoutId::random(), TurnoutId::random());
            let piece = |rotation| Piece::ThreeWay { left, right, rotation };
            (meeting_neighbours(layout, cell, preferred, piece), true)
        }
        Template::Track(kind) => {
            let piece = |rotation| Piece::Track { kind, rotation };
            (meeting_neighbours(layout, cell, preferred, piece), true)
        }
        Template::Turnout(kind) => {
            let turnout = TurnoutId::random();
            let piece = |rotation| Piece::Turnout {
                kind,
                rotation,
                turnout,
            };
            (meeting_neighbours(layout, cell, preferred, piece), true)
        }
    };

    let under = layout
        .element_at(Layer::Track, cell)
        .filter(|under| piece.layer() == Layer::Track && matches!(under.piece, Piece::Track { .. }));
    let is_same = under.is_some_and(|under| under.piece == piece);
    let element = Element { cell, id, piece };
    let refusal = if !has_track {
        Some(Refusal::NoTrack)
    } else if is_same {
        Some(Refusal::AlreadyThere)
    } else if under.is_some() {
        // It takes the same single tile.
        None
    } else {
        layout.check(&element).err().map(Refusal::from)
    };
    Placement {
        element,
        refusal,
        replaces: under.map(|under| under.id),
    }
}

/// Returns the place of a piece of the layout after moving it to `cell`.
pub fn relocate(layout: &Layout, element: &Element, cell: Cell) -> Placement {
    let mut moved = Element {
        cell,
        ..element.clone()
    };
    let mut refusal = None;
    if let Piece::Signal { rotation, .. } = &mut moved.piece {
        match signal_rotation(layout, cell, *rotation, Rotation::STEP_RIGHT) {
            Some(attached) => *rotation = attached,
            None => refusal = Some(Refusal::NoTrack),
        }
    }
    let refusal = refusal.or_else(|| layout.check(&moved).err().map(Refusal::from));
    Placement {
        element: moved,
        refusal,
        replaces: None,
    }
}

/// Returns the piece after a rotation. A signal on a track turns further, until it is along it.
pub fn turn(layout: &Layout, element: &Element, by: Rotation) -> Piece {
    let mut turned = element.piece.turned(by);
    if let Piece::Signal { rotation, .. } = &mut turned {
        let step = if by.is_to_the_left() {
            Rotation::STEP_LEFT
        } else {
            Rotation::STEP_RIGHT
        };
        *rotation = signal_rotation(layout, element.cell, *rotation, step).unwrap_or(*rotation);
    }
    turned
}

/// Returns the first rotation from `preferred` that follows the track of the tile. The others
/// follow one `step` at a time.
fn signal_rotation(layout: &Layout, cell: Cell, preferred: Rotation, step: Rotation) -> Option<Rotation> {
    let ends = layout.element_at(Layer::Track, cell)?.piece.ends();
    rotations_from(preferred, step).find(|rotation| {
        let heading = Heading::East.turned(*rotation);
        ends.contains(&heading) || ends.contains(&heading.opposite())
    })
}

/// Turns a track so that most of its ends meet the tracks around.
fn meeting_neighbours(layout: &Layout, cell: Cell, preferred: Rotation, piece: impl Fn(Rotation) -> Piece) -> Piece {
    let ends_at = |cell| {
        layout
            .element_at(Layer::Track, cell)
            .map(|element| element.piece.ends())
            .unwrap_or_default()
    };
    let replaced = ends_at(cell);
    let waiting: Vec<_> = Heading::ALL
        .into_iter()
        .filter(|heading| {
            cell.neighbour(*heading)
                .is_some_and(|next| ends_at(next).contains(&heading.opposite()))
        })
        .collect();

    let mut best = piece(preferred);
    let mut best_score = 0;
    for rotation in rotations_from(preferred, Rotation::STEP_RIGHT) {
        let candidate = piece(rotation);
        let ends = candidate.ends();
        let count = |wanted: &[Heading]| ends.iter().filter(|end| wanted.contains(end)).count();
        // A connection counts more than the direction of the track that was there.
        let score = count(&waiting) * Heading::ALL.len() + count(&replaced);
        if score > best_score {
            (best, best_score) = (candidate, score);
        }
    }
    best
}

fn rotations_from(first: Rotation, step: Rotation) -> impl Iterator<Item = Rotation> {
    std::iter::successors(Some(first), move |rotation| Some(rotation.turned(step))).take(Heading::ALL.len())
}

/// Returns how many tiles from `cell` have a straight track, up to the length of a new block.
fn straight_track(layout: &Layout, cell: Cell, orientation: Orientation) -> u16 {
    let heading = orientation.heading();
    let length = Span::new(BLOCK_LENGTH, orientation)
        .into_iter()
        .flat_map(|span| span.cells(cell))
        .take_while(|cell| {
            layout.element_at(Layer::Track, *cell).is_some_and(|track| {
                let ends = track.piece.ends();
                ends.contains(&heading) && ends.contains(&heading.opposite())
            })
        })
        .count();
    u16::try_from(length).unwrap_or(BLOCK_LENGTH)
}

/// Returns the longest piece that fits at `cell`, up to `length`.
fn longest(
    layout: &Layout,
    id: ElementId,
    cell: Cell,
    length: u16,
    orientation: Orientation,
    piece: &dyn Fn(Span) -> Piece,
) -> Option<Piece> {
    (1..=length)
        .rev()
        .filter_map(|length| Span::new(length, orientation).ok())
        .map(piece)
        .find(|piece| {
            let piece = piece.clone();
            layout.check(&Element { cell, id, piece }).is_ok()
        })
}
