//! The pieces that the toolbox offers.

use common::layout::{LabelStyle, TrackKind, TurnoutKind};
use common::signal::{SignalKind, SignalLights};

/// A piece of the toolbox. It becomes a piece of the layout when it gets a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Template {
    /// A section of track that a train can occupy.
    Block,
    /// A text or a station name sign.
    Label(LabelStyle),
    /// A platform.
    Platform,
    /// A signal with its number of lights.
    Signal(SignalKind, SignalLights),
    /// A turnout with three routes.
    ThreeWay,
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
                Template::Signal(SignalKind::Main, SignalLights::One),
                Template::Signal(SignalKind::Main, SignalLights::Two),
                Template::Signal(SignalKind::Main, SignalLights::Three),
                Template::Signal(SignalKind::MainRight, SignalLights::One),
                Template::Signal(SignalKind::MainRight, SignalLights::Two),
                Template::Signal(SignalKind::MainRight, SignalLights::Three),
                Template::Signal(SignalKind::Distant, SignalLights::One),
                Template::Signal(SignalKind::Distant, SignalLights::Two),
                Template::Signal(SignalKind::Shunting, SignalLights::Three),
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
                Template::Turnout(TurnoutKind::CurvedLeft),
                Template::Turnout(TurnoutKind::CurvedRight),
                Template::Turnout(TurnoutKind::Wye),
                Template::ThreeWay,
                Template::Turnout(TurnoutKind::DoubleSlip),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_offer_every_signal_once() {
        use SignalKind::{Distant, Main, MainRight, Shunting};
        let mut expected: Vec<_> = [Distant, Main, MainRight, Shunting]
            .into_iter()
            .flat_map(|kind| kind.lights().iter().map(move |lights| Template::Signal(kind, *lights)))
            .collect();
        let mut offered = Group::Signals.templates().to_vec();
        let order = |template: &Template| format!("{template:?}");
        expected.sort_by_key(order);
        offered.sort_by_key(order);

        assert_eq!(expected, offered);
    }
}
