use super::grid::{Cell, Heading, Orientation, Rotation, Span};
use crate::id::{SignalId, TurnoutId};
use crate::name::{BlockName, LabelText, PlatformName};
use crate::signal::{SignalKind, SignalLights};
use crate::turnout::{ThreeWayPosition, TurnoutPosition};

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

    /// Returns the route as a mirror beside the diagram shows it.
    fn mirrored(self) -> Self {
        match self {
            Self::DeadEnd(end) => Self::DeadEnd(end.mirrored()),
            Self::Through(first, second) => Self::Through(first.mirrored(), second.mirrored()),
        }
    }

    /// Whether the two routes are the same track, also when they start from different ends.
    fn is_same_track(self, other: Self) -> bool {
        match (self, other) {
            (Self::Through(first, second), Self::Through(start, end)) => {
                (first, second) == (start, end) || (first, second) == (end, start)
            }
            _ => self == other,
        }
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
    /// Both routes curve to the left. The diverging one is tighter.
    CurvedLeft,
    /// Both routes curve to the right. The diverging one is tighter.
    CurvedRight,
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
        use Heading::{East, North, NorthEast, South, SouthEast, SouthWest, West};
        match (self, position) {
            (Self::CurvedLeft, TurnoutPosition::Thrown) => &[Route::Through(West, North)],
            (Self::CurvedRight, TurnoutPosition::Thrown) => &[Route::Through(West, South)],
            (Self::DoubleSlip, TurnoutPosition::Closed) => {
                &[Route::Through(West, East), Route::Through(SouthWest, NorthEast)]
            }
            (Self::DoubleSlip, TurnoutPosition::Thrown) => {
                &[Route::Through(West, NorthEast), Route::Through(SouthWest, East)]
            }
            (Self::Left | Self::Right, TurnoutPosition::Closed) => &[Route::Through(West, East)],
            (Self::CurvedLeft | Self::Wye, TurnoutPosition::Closed) | (Self::Left, TurnoutPosition::Thrown) => {
                &[Route::Through(West, NorthEast)]
            }
            (Self::CurvedRight, TurnoutPosition::Closed) | (Self::Right | Self::Wye, TurnoutPosition::Thrown) => {
                &[Route::Through(West, SouthEast)]
            }
        }
    }

    /// Returns the kind that a mirror shows.
    fn mirrored(self) -> Self {
        match self {
            Self::CurvedLeft => Self::CurvedRight,
            Self::CurvedRight => Self::CurvedLeft,
            Self::DoubleSlip => Self::DoubleSlip,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Wye => Self::Wye,
        }
    }
}

/// Returns the track that a train can follow on a three-way turnout in `position`, before any
/// rotation.
pub fn three_way_route(position: ThreeWayPosition) -> Route {
    let end = match position {
        ThreeWayPosition::Left => Heading::NorthEast,
        ThreeWayPosition::Right => Heading::SouthEast,
        ThreeWayPosition::Straight => Heading::East,
    };
    Route::Through(Heading::West, end)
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
        /// How many lights it has. Only some numbers suit each kind: see [`SignalKind::lights`].
        lights: SignalLights,
        /// The direction of the trains, turned from the east.
        rotation: Rotation,
        /// The signal of this computer that it shows.
        signal: SignalId,
    },
    /// A turnout with three routes. It has two motors, and each one has its own address.
    ThreeWay {
        /// The turnout of this computer that opens the route to the left.
        left: TurnoutId,
        /// The turnout of this computer that opens the route to the right.
        right: TurnoutId,
        /// Its rotation.
        rotation: Rotation,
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
            Self::ThreeWay { .. } | Self::Track { .. } | Self::Turnout { .. } => Layer::Track,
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
            Self::Signal { .. } | Self::ThreeWay { .. } | Self::Track { .. } | Self::Turnout { .. } => {
                Span::single(Orientation::Horizontal)
            }
        }
    }

    /// Returns the turnouts of this computer that the piece shows.
    pub fn turnouts(&self) -> impl Iterator<Item = TurnoutId> + use<> {
        let (first, second) = match self {
            Self::Block { .. }
            | Self::Label { .. }
            | Self::Platform { .. }
            | Self::Signal { .. }
            | Self::Track { .. } => (None, None),
            Self::ThreeWay { left, right, .. } => (Some(*left), Some(*right)),
            Self::Turnout { turnout, .. } => (Some(*turnout), None),
        };
        first.into_iter().chain(second)
    }

    /// Returns every track of the piece, whatever its position. Other pieces have none.
    pub fn routes(&self) -> Vec<Route> {
        let (rotation, routes) = match self {
            Self::Block { .. } | Self::Label { .. } | Self::Platform { .. } | Self::Signal { .. } => return Vec::new(),
            Self::ThreeWay { rotation, .. } => (rotation, ThreeWayPosition::ALL.map(three_way_route).to_vec()),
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

    /// Returns the piece after one more rotation. A long piece has only two directions, so any
    /// rotation but half a turn changes it to the other one.
    pub fn turned(&self, by: Rotation) -> Self {
        let mut piece = self.clone();
        match &mut piece {
            Self::Block { span, .. } | Self::Label { span, .. } | Self::Platform { span, .. } => {
                if by != Rotation::NONE && by != Rotation::HALF {
                    *span = span.turned();
                }
            }
            Self::Signal { rotation, .. }
            | Self::ThreeWay { rotation, .. }
            | Self::Track { rotation, .. }
            | Self::Turnout { rotation, .. } => *rotation = rotation.turned(by),
        }
        piece
    }

    /// Returns the piece as a mirror beside the diagram shows it, with the left and the right
    /// swapped. It is `None` when the piece would look the same, or has no mirror image: a signal
    /// is always on the side of the track that its kind requires.
    pub fn mirrored(&self) -> Option<Self> {
        let image = match self {
            Self::Block { .. } | Self::Label { .. } | Self::Platform { .. } | Self::Signal { .. } => return None,
            // The motor that opened the route on one side still opens the same route.
            Self::ThreeWay { left, right, rotation } => Self::ThreeWay {
                left: *right,
                right: *left,
                rotation: *rotation,
            },
            Self::Track { .. } => self.clone(),
            Self::Turnout {
                kind,
                rotation,
                turnout,
            } => Self::Turnout {
                kind: kind.mirrored(),
                rotation: *rotation,
                turnout: *turnout,
            },
        };
        let wanted: Vec<_> = self.routes().into_iter().map(Route::mirrored).collect();
        Rotation::all()
            .map(|by| image.turned(by))
            .find(|piece| {
                let routes = piece.routes();
                wanted
                    .iter()
                    .all(|route| routes.iter().any(|other| other.is_same_track(*route)))
            })
            .filter(|piece| piece != self)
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
    #[case(TurnoutKind::CurvedLeft, &[West, North, NorthEast])]
    #[case(TurnoutKind::CurvedRight, &[SouthEast, South, West])]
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

        for by in [Rotation::QUARTER_LEFT, Rotation::QUARTER_RIGHT] {
            assert_eq!(Orientation::Vertical, block.turned(by).span().orientation());
            assert_eq!(block, block.turned(by).turned(by));
        }
    }

    fn every_turnout() -> Vec<Piece> {
        use TurnoutKind::{CurvedLeft, CurvedRight, DoubleSlip, Left, Right, Wye};
        let (left, right) = (TurnoutId::random(), TurnoutId::random());
        let rotation = Rotation::NONE;
        [CurvedLeft, CurvedRight, DoubleSlip, Left, Right, Wye]
            .into_iter()
            .map(|kind| Piece::Turnout {
                kind,
                rotation,
                turnout: left,
            })
            .chain([Piece::ThreeWay { left, right, rotation }])
            .collect()
    }

    #[test]
    fn it_should_mirror_the_ends_of_every_track() {
        use TrackKind::{BufferStop, Crossing, Curve, Straight, TightCurve};
        let rotation = Rotation::NONE;
        let tracks = [BufferStop, Crossing, Curve, Straight, TightCurve].map(|kind| Piece::Track { kind, rotation });
        for piece in tracks.into_iter().chain(every_turnout()) {
            for piece in Rotation::all().map(|by| piece.turned(by)) {
                let image = piece.mirrored().unwrap_or_else(|| piece.clone());
                let mut expected: Vec<_> = piece.ends().into_iter().map(Heading::mirrored).collect();
                expected.sort_unstable();

                assert_eq!(expected, image.ends(), "{piece:?}");
                let back = image.mirrored().unwrap_or(image);
                assert_eq!(piece.ends(), back.ends(), "{piece:?}");
            }
        }
    }

    #[test]
    fn it_should_mirror_a_left_turnout_into_a_right_one() {
        let turnout = TurnoutId::random();
        let left = Piece::Turnout {
            kind: TurnoutKind::Left,
            rotation: Rotation::NONE,
            turnout,
        };

        assert_eq!(
            Some(Piece::Turnout {
                kind: TurnoutKind::Right,
                rotation: Rotation::HALF,
                turnout,
            }),
            left.mirrored()
        );
    }

    #[test]
    fn it_should_keep_the_motor_of_each_route_in_the_mirror() {
        let (left, right) = (TurnoutId::random(), TurnoutId::random());
        let rotation = Rotation::NONE;

        assert_eq!(
            Some(Piece::ThreeWay {
                left: right,
                right: left,
                rotation: Rotation::HALF,
            }),
            Piece::ThreeWay { left, right, rotation }.mirrored()
        );
    }

    #[test]
    fn it_should_reach_every_curve_with_quarter_turns_and_the_mirror() {
        let curve = Piece::Track {
            kind: TrackKind::Curve,
            rotation: Rotation::NONE,
        };
        let mut reached = vec![curve];
        for index in 0..8 {
            let Some(piece) = reached.get(index).cloned() else {
                break;
            };
            let next = [Some(piece.turned(Rotation::QUARTER_RIGHT)), piece.mirrored()];
            for piece in next.into_iter().flatten() {
                if !reached.contains(&piece) {
                    reached.push(piece);
                }
            }
        }

        assert_eq!(8, reached.len());
    }

    #[test]
    fn it_should_not_mirror_what_would_look_the_same() {
        let straight = Piece::Track {
            kind: TrackKind::Straight,
            rotation: Rotation::NONE,
        };
        let span = Span::single(Orientation::Horizontal);

        assert_eq!(None, straight.mirrored());
        assert_eq!(None, Piece::Block { name: None, span }.mirrored());
    }
}
