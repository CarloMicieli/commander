//! The diagram of a railway: pieces of track, signals and texts on a grid of square tiles.
//!
//! The model says where things are, and never what they are doing: see [`crate::state`]. The
//! connections between the tracks are not stored, because they follow from the pieces.

mod document;
mod grid;
mod issue;
mod piece;

pub use document::{Element, ElementId, Layout, LayoutError};
pub use grid::{
    Cell, ColumnSide, GridChange, GridError, GridSize, Heading, Orientation, Rotation, RotationError, RowSide, Span,
    SpanError,
};
pub use issue::{Issue, IssueKind};
pub use piece::{LabelStyle, Layer, Piece, Route, TrackKind, TurnoutKind, three_way_route};
