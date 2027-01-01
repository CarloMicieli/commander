//! Italian light signals: their configuration, and the aspect that they show now.
//!
//! An accessory address has two outputs, so a signal shows one of two aspects. Which two depends on
//! its kind.

use crate::address::AccessoryAddress;
use crate::command::AccessoryOutput;
use crate::id::SignalId;
use crate::name::SignalName;
use crate::turnout::Polarity;

/// The kind of an Italian light signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalKind {
    /// `Avviso`: announces the next main signal. It is never red.
    Distant,
    /// `Segnale di prima categoria`, to the left of its track.
    Main,
    /// A main signal to the right of its track, with a square plate.
    MainRight,
    /// `Marmotta`: for shunting movements, with white lights.
    Shunting,
}

impl SignalKind {
    /// Returns the numbers of lights that a signal of this kind can have.
    pub fn lights(self) -> &'static [SignalLights] {
        match self {
            // It is never red, so it has no third light.
            Self::Distant => &[SignalLights::One, SignalLights::Two],
            Self::Main | Self::MainRight => &[SignalLights::One, SignalLights::Two, SignalLights::Three],
            Self::Shunting => &[SignalLights::Three],
        }
    }
}

/// How many lights a signal has.
///
/// The top one shows the aspect. The others are for aspects that need more than one address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SignalLights {
    /// One light.
    One,
    /// Two lights.
    Two,
    /// Three lights.
    Three,
}

/// What a signal allows. The lights that show it depend on the [`SignalKind`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalAspect {
    /// `Via libera`. For a distant signal, the next one is clear.
    Clear,
    /// `Via impedita`. For a distant signal, the next one is at stop.
    Stop,
}

impl SignalAspect {
    /// Returns the other aspect.
    pub fn opposite(self) -> Self {
        match self {
            Self::Clear => Self::Stop,
            Self::Stop => Self::Clear,
        }
    }

    /// Returns the output that shows this aspect.
    pub fn output(self, polarity: Polarity) -> AccessoryOutput {
        match (polarity, self) {
            (Polarity::Normal, Self::Clear) | (Polarity::Inverted, Self::Stop) => AccessoryOutput::Second,
            (Polarity::Normal, Self::Stop) | (Polarity::Inverted, Self::Clear) => AccessoryOutput::First,
        }
    }

    /// Returns the aspect shown when `output` is active.
    pub fn from_output(polarity: Polarity, output: AccessoryOutput) -> Self {
        if Self::Clear.output(polarity) == output {
            Self::Clear
        } else {
            Self::Stop
        }
    }
}

/// The configuration of a signal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signal {
    /// Its address, or `None` until the user sets it.
    pub address: Option<AccessoryAddress>,
    /// Its identifier.
    pub id: SignalId,
    /// Its name.
    pub name: SignalName,
    /// Its wiring.
    pub polarity: Polarity,
}

/// The runtime state of a signal. An unknown aspect is not a stop: it is shown with the lights off.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SignalState {
    pub(crate) commanded: Option<SignalAspect>,
    pub(crate) confirmed: Option<SignalAspect>,
}

impl SignalState {
    /// Returns the aspect last sent to the command station.
    pub fn commanded(&self) -> Option<SignalAspect> {
        self.commanded
    }

    /// Returns the last aspect that the command station reported.
    pub fn confirmed(&self) -> Option<SignalAspect> {
        self.confirmed
    }

    /// Whether the command station did not confirm the last aspect yet.
    pub fn is_waiting(&self) -> bool {
        self.commanded.is_some() && self.commanded != self.confirmed
    }

    /// Returns the aspect to ask for when the user clicks the signal. The first one is a stop.
    pub fn next(&self) -> SignalAspect {
        match (self.commanded, self.confirmed) {
            (Some(commanded), confirmed) if confirmed != Some(commanded) => commanded,
            (_, Some(confirmed)) => confirmed.opposite(),
            (_, None) => SignalAspect::Stop,
        }
    }

    pub(crate) fn report(&mut self, aspect: SignalAspect) {
        if !self.is_waiting() {
            self.commanded = Some(aspect);
        }
        self.confirmed = Some(aspect);
    }
}

#[cfg(test)]
mod tests {
    use super::SignalAspect::{Clear, Stop};
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case(Polarity::Normal, Stop, AccessoryOutput::First)]
    #[case(Polarity::Normal, Clear, AccessoryOutput::Second)]
    #[case(Polarity::Inverted, Stop, AccessoryOutput::Second)]
    #[case(Polarity::Inverted, Clear, AccessoryOutput::First)]
    fn it_should_apply_the_polarity_in_both_directions(
        #[case] polarity: Polarity,
        #[case] aspect: SignalAspect,
        #[case] output: AccessoryOutput,
    ) {
        assert_eq!(output, aspect.output(polarity));
        assert_eq!(aspect, SignalAspect::from_output(polarity, output));
    }

    #[rstest]
    #[case::unknown(None, None, Stop)]
    #[case::at_stop(Some(Stop), Some(Stop), Clear)]
    #[case::clear(Some(Clear), Some(Clear), Stop)]
    #[case::not_confirmed(Some(Stop), Some(Clear), Stop)]
    fn it_should_choose_the_next_aspect(
        #[case] commanded: Option<SignalAspect>,
        #[case] confirmed: Option<SignalAspect>,
        #[case] expected: SignalAspect,
    ) {
        assert_eq!(expected, SignalState { commanded, confirmed }.next());
    }
}
