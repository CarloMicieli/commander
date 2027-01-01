//! The pieces that the toolbox offers.

use common::layout::{LabelStyle, TrackKind, TurnoutKind};
use common::signal::SignalKind;

/// A piece of the toolbox. It becomes a piece of the layout when it gets a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Template {
    /// A section of track that a train can occupy.
    Block,
    /// A text or a station name sign.
    Label(LabelStyle),
    /// A platform.
    Platform,
    /// A signal.
    Signal(SignalKind),
    /// A track without moving parts.
    Track(TrackKind),
    /// A turnout.
    Turnout(TurnoutKind),
}

/// A group of the toolbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    /// Blocks, platforms and labels.
    Scenery,
    /// Signals.
    Signals,
    /// Tracks.
    Track,
    /// Turnouts.
    Turnouts,
}

impl Group {
    /// Every group, in the order of the toolbox.
    pub const ALL: [Self; 4] = [Self::Track, Self::Turnouts, Self::Signals, Self::Scenery];

    /// Returns the pieces of the group, in the order of the toolbox.
    pub fn templates(self) -> &'static [Template] {
        match self {
            Self::Scenery => &[
                Template::Platform,
                Template::Label(LabelStyle::Plain),
                Template::Label(LabelStyle::StationBlack),
                Template::Label(LabelStyle::StationBlue),
            ],
            Self::Signals => &[
                Template::Signal(SignalKind::Main),
                Template::Signal(SignalKind::MainRight),
                Template::Signal(SignalKind::Distant),
                Template::Signal(SignalKind::Shunting),
            ],
            Self::Track => &[
                Template::Track(TrackKind::Straight),
                Template::Track(TrackKind::Curve),
                Template::Track(TrackKind::TightCurve),
                Template::Track(TrackKind::BufferStop),
                Template::Track(TrackKind::Crossing),
                Template::Block,
            ],
            Self::Turnouts => &[
                Template::Turnout(TurnoutKind::Left),
                Template::Turnout(TurnoutKind::Right),
                Template::Turnout(TurnoutKind::Wye),
                Template::Turnout(TurnoutKind::DoubleSlip),
            ],
        }
    }
}
