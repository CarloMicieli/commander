use super::grid::{Cell, Heading, Orientation, Rotation, Span};
use crate::id::{SignalId, TurnoutId};
use crate::name::{BlockName, LabelText, PlatformName};
use crate::signal::SignalKind;
use crate::turnout::TurnoutPosition;

/// A track inside one tile. Two tracks are connected when their ends meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Route {
    /// A track that ends at a buffer stop in the middle of the tile.
    DeadEnd(Heading),
    /// A track from one end to the other.
    Through(Heading, Heading),
}

impl Route {
    /// Returns the ends that can meet another track.
    pub fn ends(self) -> impl Iterator<Item = Heading> {
        let (first, second) = match self {
            Self::DeadEnd(end) => (end, None),
            Self::Through(first, second) => (first, Some(second)),
        };
        std::iter::once(first).chain(second)
    }

    /// Returns the route after a clockwise rotation.
    pub fn turned(self, rotation: Rotation) -> Self {
        match self {
            Self::DeadEnd(end) => Self::DeadEnd(end.turned(rotation)),
            Self::Through(first, second) => Self::Through(first.turned(rotation), second.turned(rotation)),
        }
    }
}

/// A piece of track without moving parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrackKind {
    /// The end of a track.
    BufferStop,
    /// Two tracks that cross at 45 degrees.
    Crossing,
    /// A curve of 45 degrees.
    Curve,
    /// A straight track.
    Straight,
    /// A curve of 90 degrees.
    TightCurve,
}

impl TrackKind {
    /// Returns the tracks of the piece before any rotation.
    pub fn routes(self) -> &'static [Route] {
        use Heading::{East, North, NorthEast, SouthWest, West};
        match self {
            Self::BufferStop => &[Route::DeadEnd(West)],
            Self::Crossing => &[Route::Through(West, East), Route::Through(SouthWest, NorthEast)],
            Self::Curve => &[Route::Through(West, NorthEast)],
            Self::Straight => &[Route::Through(West, East)],
            Self::TightCurve => &[Route::Through(West, North)],
        }
    }
}

/// A piece of track with moving parts and one address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TurnoutKind {
    /// A crossing where a train can also change track (`scambio inglese doppio`).
    DoubleSlip,
    /// The diverging route goes to the left.
    Left,
    /// The diverging route goes to the right.
    Right,
    /// Both routes are curved. The main one goes to the left.
    Wye,
}

impl TurnoutKind {
    /// Returns the tracks that a train can follow in `position`, before any rotation.
    pub fn routes(self, position: TurnoutPosition) -> &'static [Route] {
        use Heading::{East, NorthEast, SouthEast, SouthWest, West};
        match (self, position) {
            (Self::DoubleSlip, TurnoutPosition::Closed) => {
                &[Route::Through(West, East), Route::Through(SouthWest, NorthEast)]
            }
            (Self::DoubleSlip, TurnoutPosition::Thrown) => {
                &[Route::Through(West, NorthEast), Route::Through(SouthWest, East)]
            }
            (Self::Left | Self::Right, TurnoutPosition::Closed) => &[Route::Through(West, East)],
            (Self::Left, TurnoutPosition::Thrown) | (Self::Wye, TurnoutPosition::Closed) => {
                &[Route::Through(West, NorthEast)]
            }
            (Self::Right | Self::Wye, TurnoutPosition::Thrown) => &[Route::Through(West, SouthEast)],
        }
    }
}

/// The look of a label.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LabelStyle {
    /// Text without a background.
    #[default]
    Plain,
    /// An Italian station name sign: white text on black.
    StationBlack,
    /// An Italian station name sign: white text on blue, in the style of Futura.
    StationBlue,
}

/// Pieces of different layers can share a tile. The later ones are drawn above.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Layer {
    /// Platforms.
    Ground,
    /// Tracks and turnouts.
    Track,
    /// Blocks.
    Block,
    /// Signals.
    Signal,
    /// Labels.
    Label,
}

/// Something that can be placed on the diagram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    /// A section of straight track that a train can occupy.
    Block {
        /// The name to show.
        name: Option<BlockName>,
        /// The tiles that it covers.
        span: Span,
    },
    /// A text, such as the name of a station.
    Label {
        /// The tiles that it covers.
        span: Span,
        /// Its look.
        style: LabelStyle,
        /// The text.
        text: LabelText,
    },
    /// A platform.
    Platform {
        /// The name to show.
        name: Option<PlatformName>,
        /// The tiles that it covers.
        span: Span,
    },
    /// A signal for the trains that leave its tile in one direction.
    Signal {
        /// Its kind.
        kind: SignalKind,
        /// The direction of the trains, turned from the east.
        rotation: Rotation,
        /// The signal of this computer that it shows.
        signal: SignalId,
    },
    /// A track without moving parts.
    Track {
        /// Its kind.
        kind: TrackKind,
        /// Its rotation.
        rotation: Rotation,
    },
    /// A turnout.
    Turnout {
        /// Its kind.
        kind: TurnoutKind,
        /// Its rotation.
        rotation: Rotation,
        /// The turnout of this computer that it shows.
        turnout: TurnoutId,
    },
}

impl Piece {
    /// Returns the layer of the piece.
    pub fn layer(&self) -> Layer {
        match self {
            Self::Block { .. } => Layer::Block,
            Self::Label { .. } => Layer::Label,
            Self::Platform { .. } => Layer::Ground,
            Self::Signal { .. } => Layer::Signal,
            Self::Track { .. } | Self::Turnout { .. } => Layer::Track,
        }
    }

    /// Returns the tiles that the piece covers from `first`. Some can be outside the grid.
    pub fn cells(&self, first: Cell) -> impl Iterator<Item = Cell> {
        self.span().cells(first)
    }

    /// Returns the size of the piece. Tracks and signals cover one tile.
    pub fn span(&self) -> Span {
        match self {
            Self::Block { span, .. } | Self::Label { span, .. } | Self::Platform { span, .. } => *span,
            Self::Signal { .. } | Self::Track { .. } | Self::Turnout { .. } => Span::single(Orientation::Horizontal),
        }
    }

    /// Returns every track of the piece, whatever its position. Other pieces have none.
    pub fn routes(&self) -> Vec<Route> {
        let (rotation, routes) = match self {
            Self::Block { .. } | Self::Label { .. } | Self::Platform { .. } | Self::Signal { .. } => return Vec::new(),
            Self::Track { kind, rotation } => (rotation, kind.routes().to_vec()),
            Self::Turnout { kind, rotation, .. } => (
                rotation,
                [TurnoutPosition::Closed, TurnoutPosition::Thrown]
                    .into_iter()
                    .flat_map(|position| kind.routes(position))
                    .copied()
                    .collect(),
            ),
        };
        routes.into_iter().map(|route| route.turned(*rotation)).collect()
    }

    /// Returns the ends of its tracks, each one once.
    pub fn ends(&self) -> Vec<Heading> {
        let mut ends: Vec<_> = self.routes().into_iter().flat_map(Route::ends).collect();
        ends.sort_unstable();
        ends.dedup();
        ends
    }

    /// Returns the piece after one more step: 45 degrees, or 90 for a long piece.
    pub fn turned(&self) -> Self {
        let mut piece = self.clone();
        match &mut piece {
            Self::Block { span, .. } | Self::Label { span, .. } | Self::Platform { span, .. } => *span = span.turned(),
            Self::Signal { rotation, .. } | Self::Track { rotation, .. } | Self::Turnout { rotation, .. } => {
                *rotation = rotation.next();
            }
        }
        piece
    }
}

#[cfg(test)]
mod tests {
    use super::Heading::{East, North, NorthEast, NorthWest, South, SouthEast, SouthWest, West};
    use super::*;
    use claims::assert_ok;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case(TrackKind::BufferStop, 0, &[West])]
    #[case(TrackKind::Straight, 0, &[East, West])]
    #[case(TrackKind::Straight, 45, &[SouthEast, NorthWest])]
    #[case(TrackKind::Curve, 0, &[West, NorthEast])]
    #[case(TrackKind::Curve, 180, &[East, SouthWest])]
    #[case(TrackKind::TightCurve, 90, &[East, North])]
    #[case(TrackKind::Crossing, 90, &[SouthEast, South, NorthWest, North])]
    fn it_should_turn_the_ends_of_a_track(#[case] kind: TrackKind, #[case] degrees: u16, #[case] expected: &[Heading]) {
        let rotation = assert_ok!(Rotation::from_degrees(degrees));

        assert_eq!(expected, Piece::Track { kind, rotation }.ends());
    }

    #[rstest]
    #[case(TurnoutKind::Left, &[East, West, NorthEast])]
    #[case(TurnoutKind::Right, &[East, SouthEast, West])]
    #[case(TurnoutKind::Wye, &[SouthEast, West, NorthEast])]
    #[case(TurnoutKind::DoubleSlip, &[East, SouthWest, West, NorthEast])]
    fn it_should_have_the_ends_of_both_positions(#[case] kind: TurnoutKind, #[case] expected: &[Heading]) {
        let turnout = TurnoutId::random();
        let rotation = Rotation::NONE;

        assert_eq!(
            expected,
            Piece::Turnout {
                kind,
                rotation,
                turnout
            }
            .ends()
        );
    }

    #[test]
    fn it_should_turn_a_long_piece_by_a_quarter() {
        let span = assert_ok!(Span::new(3, Orientation::Horizontal));
        let block = Piece::Block { name: None, span };

        assert_eq!(Orientation::Vertical, block.turned().span().orientation());
        assert_eq!(block, block.turned().turned());
    }
}
