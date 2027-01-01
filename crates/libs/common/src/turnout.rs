//! Turnouts: their configuration, and the position that they have now.

use crate::address::AccessoryAddress;
use crate::command::AccessoryOutput;
use crate::id::TurnoutId;
use crate::name::TurnoutName;

/// The position of a turnout, as the user sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TurnoutPosition {
    /// Set for the main route.
    Closed,
    /// Set for the diverging route.
    Thrown,
}

impl TurnoutPosition {
    /// Returns the other position.
    pub fn opposite(self) -> Self {
        match self {
            Self::Closed => Self::Thrown,
            Self::Thrown => Self::Closed,
        }
    }
}

/// The route of a three-way turnout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThreeWayPosition {
    /// Set for the route to the left.
    Left,
    /// Set for the route to the right.
    Right,
    /// Set for the straight route.
    Straight,
}

impl ThreeWayPosition {
    /// Every route, in the order in which the user goes through them.
    pub const ALL: [Self; 3] = [Self::Straight, Self::Left, Self::Right];

    /// Returns the positions of the left and of the right motor.
    pub fn motors(self) -> (TurnoutPosition, TurnoutPosition) {
        match self {
            Self::Left => (TurnoutPosition::Thrown, TurnoutPosition::Closed),
            Self::Right => (TurnoutPosition::Closed, TurnoutPosition::Thrown),
            Self::Straight => (TurnoutPosition::Closed, TurnoutPosition::Closed),
        }
    }

    /// Returns the route that the left and the right motor open together, or `None` when both are
    /// thrown, which opens no route.
    pub fn from_motors(left: TurnoutPosition, right: TurnoutPosition) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|position| position.motors() == (left, right))
    }

    /// Returns the next route.
    pub fn next(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Straight,
            Self::Straight => Self::Left,
        }
    }
}

/// The runtime state of a three-way turnout, which follows from the one of its two motors.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ThreeWayState {
    /// The motor of the route to the left.
    pub left: TurnoutState,
    /// The motor of the route to the right.
    pub right: TurnoutState,
}

impl ThreeWayState {
    /// Returns the last route requested, or `None` when it is unknown.
    pub fn commanded(&self) -> Option<ThreeWayPosition> {
        ThreeWayPosition::from_motors(self.left.commanded()?, self.right.commanded()?)
    }

    /// Returns the last route that the command station reported.
    pub fn reported(&self) -> Option<ThreeWayPosition> {
        ThreeWayPosition::from_motors(self.left.reported()?, self.right.reported()?)
    }

    /// Whether a motor was told to move, and the command station did not confirm it yet.
    pub fn is_waiting(&self) -> bool {
        self.left.is_waiting() || self.right.is_waiting()
    }

    /// Returns the route to ask for when the user clicks the turnout, with the rules of
    /// [`TurnoutState::next`].
    pub fn next(&self) -> ThreeWayPosition {
        let route = if self.is_waiting() {
            self.commanded()
        } else {
            self.reported().map(ThreeWayPosition::next)
        };
        route.unwrap_or(ThreeWayPosition::Straight)
    }
}

/// How the two states of an accessory correspond to the outputs of its address.
///
/// This is the only place that knows about inverted wiring.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Polarity {
    /// Thrown, or stop, is the first output.
    #[default]
    Normal,
    /// Thrown, or stop, is the second output.
    Inverted,
}

impl Polarity {
    /// Returns the output that moves a turnout to `position`.
    pub fn output_for(self, position: TurnoutPosition) -> AccessoryOutput {
        match (self, position) {
            (Self::Normal, TurnoutPosition::Closed) | (Self::Inverted, TurnoutPosition::Thrown) => {
                AccessoryOutput::Second
            }
            (Self::Normal, TurnoutPosition::Thrown) | (Self::Inverted, TurnoutPosition::Closed) => {
                AccessoryOutput::First
            }
        }
    }

    /// Returns the position of a turnout when `output` is active.
    pub fn position_for(self, output: AccessoryOutput) -> TurnoutPosition {
        if self.output_for(TurnoutPosition::Closed) == output {
            TurnoutPosition::Closed
        } else {
            TurnoutPosition::Thrown
        }
    }
}

/// The configuration of a turnout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turnout {
    /// Its address, or `None` until the user sets it.
    pub address: Option<AccessoryAddress>,
    /// Its identifier.
    pub id: TurnoutId,
    /// Its name.
    pub name: TurnoutName,
    /// Its wiring.
    pub polarity: Polarity,
}

/// The runtime state of a turnout.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TurnoutState {
    pub(crate) commanded: Option<TurnoutPosition>,
    pub(crate) reported: Option<TurnoutPosition>,
}

impl TurnoutState {
    /// Returns the last position requested, or `None` when it is unknown.
    pub fn commanded(&self) -> Option<TurnoutPosition> {
        self.commanded
    }

    /// Returns the last position that the command station reported.
    pub fn reported(&self) -> Option<TurnoutPosition> {
        self.reported
    }

    /// Whether the turnout was told to move, and the command station did not confirm it yet.
    pub fn is_waiting(&self) -> bool {
        self.commanded.is_some() && self.commanded != self.reported
    }

    /// Returns the position to ask for when the user clicks the turnout.
    ///
    /// While the turnout is waiting, it is the same position again. From an unknown position, it is
    /// the main route.
    pub fn next(&self) -> TurnoutPosition {
        match (self.commanded, self.reported) {
            (Some(commanded), reported) if reported != Some(commanded) => commanded,
            (_, Some(reported)) => reported.opposite(),
            (_, None) => TurnoutPosition::Closed,
        }
    }

    pub(crate) fn report(&mut self, position: TurnoutPosition) {
        // Something else moved the turnout: there is no command to wait for.
        if !self.is_waiting() {
            self.commanded = Some(position);
        }
        self.reported = Some(position);
    }
}

#[cfg(test)]
mod tests {
    use super::TurnoutPosition::{Closed, Thrown};
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case(Polarity::Normal, Closed, AccessoryOutput::Second)]
    #[case(Polarity::Normal, Thrown, AccessoryOutput::First)]
    #[case(Polarity::Inverted, Closed, AccessoryOutput::First)]
    #[case(Polarity::Inverted, Thrown, AccessoryOutput::Second)]
    fn it_should_apply_the_polarity_in_both_directions(
        #[case] polarity: Polarity,
        #[case] position: TurnoutPosition,
        #[case] output: AccessoryOutput,
    ) {
        assert_eq!(output, polarity.output_for(position));
        assert_eq!(position, polarity.position_for(output));
    }

    #[rstest]
    #[case::unknown(None, None, Closed)]
    #[case::confirmed(Some(Closed), Some(Closed), Thrown)]
    #[case::not_confirmed(Some(Thrown), Some(Closed), Thrown)]
    #[case::never_confirmed(Some(Thrown), None, Thrown)]
    fn it_should_choose_the_next_position(
        #[case] commanded: Option<TurnoutPosition>,
        #[case] reported: Option<TurnoutPosition>,
        #[case] expected: TurnoutPosition,
    ) {
        assert_eq!(expected, TurnoutState { commanded, reported }.next());
    }

    #[test]
    fn it_should_go_through_the_three_routes() {
        let mut state = ThreeWayState::default();
        let mut routes = Vec::new();
        for _ in 0..4 {
            let route = state.next();
            let (left, right) = route.motors();
            state.left.report(left);
            state.right.report(right);
            assert_eq!(Some(route), state.reported());
            routes.push(route);
        }

        use ThreeWayPosition::{Left, Right, Straight};
        assert_eq!(vec![Straight, Left, Right, Straight], routes);
    }

    #[test]
    fn it_should_ask_again_for_the_route_of_a_three_way_turnout_that_waits() {
        let moving = TurnoutState {
            commanded: Some(Thrown),
            reported: Some(Closed),
        };
        let still = TurnoutState {
            commanded: Some(Closed),
            reported: Some(Closed),
        };
        let state = ThreeWayState {
            left: moving,
            right: still,
        };

        assert!(state.is_waiting());
        assert_eq!(ThreeWayPosition::Left, state.next());
    }

    #[test]
    fn it_should_return_to_the_straight_route_when_both_motors_are_thrown() {
        let thrown = TurnoutState {
            commanded: Some(Thrown),
            reported: Some(Thrown),
        };
        let state = ThreeWayState {
            left: thrown,
            right: thrown,
        };

        assert_eq!(None, state.reported());
        assert_eq!(ThreeWayPosition::Straight, state.next());
    }

    #[test]
    fn it_should_keep_waiting_when_the_report_is_not_the_requested_position() {
        let mut state = TurnoutState {
            commanded: Some(Thrown),
            reported: Some(Closed),
        };

        state.report(Closed);
        assert!(state.is_waiting());

        state.report(Thrown);
        assert!(!state.is_waiting());
    }

    #[test]
    fn it_should_follow_a_turnout_moved_by_something_else() {
        let mut state = TurnoutState::default();

        state.report(Thrown);

        assert!(!state.is_waiting());
        assert_eq!(Some(Thrown), state.commanded());
    }
}
