//! What is happening on the railway now. It is never saved.

use crate::command::{DecoderFunction, FunctionState};
use crate::id::{LocomotiveId, SignalId, TurnoutId};
use crate::signal::SignalState;
use crate::speed::{Direction, Speed};
use crate::turnout::{ThreeWayState, TurnoutState};
use std::collections::{BTreeSet, HashMap};

/// Whether a command station is connected.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    /// A driver is running.
    Connected,
    /// No driver is running, or its connection was lost.
    #[default]
    Disconnected,
}

/// Whether all the trains were stopped. While it is active, no train can be driven.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum EmergencyStop {
    /// The user has to release the stop before driving.
    Active,
    /// The trains can run.
    #[default]
    Inactive,
}

/// The runtime state of a locomotive.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct LocomotiveState {
    pub(crate) direction: Direction,
    pub(crate) functions: BTreeSet<DecoderFunction>,
    pub(crate) reported_speed: Speed,
    pub(crate) requested_speed: Speed,
}

impl LocomotiveState {
    /// Returns the last direction requested or reported.
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// Returns the last state requested for `function`.
    pub fn function(&self, function: DecoderFunction) -> FunctionState {
        if self.functions.contains(&function) {
            FunctionState::On
        } else {
            FunctionState::Off
        }
    }

    /// Returns the last speed that the command station reported.
    pub fn reported_speed(&self) -> Speed {
        self.reported_speed
    }

    /// Returns the last speed requested, or reported when something else drives the locomotive.
    pub fn requested_speed(&self) -> Speed {
        self.requested_speed
    }

    /// Whether the locomotive moves, as far as the command station reports.
    pub fn is_moving(&self) -> bool {
        self.reported_speed > Speed::STOPPED
    }
}

/// The latest state of the whole railway.
///
/// Equipment that was neither commanded nor reported has its default state, which is unknown.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct LayoutRuntimeState {
    pub(crate) connection: ConnectionState,
    pub(crate) emergency_stop: EmergencyStop,
    pub(crate) locomotives: HashMap<LocomotiveId, LocomotiveState>,
    pub(crate) signals: HashMap<SignalId, SignalState>,
    pub(crate) turnouts: HashMap<TurnoutId, TurnoutState>,
}

impl LayoutRuntimeState {
    /// Returns the state of the connection.
    pub fn connection(&self) -> ConnectionState {
        self.connection
    }

    /// Returns whether all the trains were stopped.
    pub fn emergency_stop(&self) -> EmergencyStop {
        self.emergency_stop
    }

    /// Returns the state of a locomotive.
    pub fn locomotive(&self, id: LocomotiveId) -> LocomotiveState {
        self.locomotives.get(&id).cloned().unwrap_or_default()
    }

    /// Returns the state of a signal.
    pub fn signal(&self, id: SignalId) -> SignalState {
        self.signals.get(&id).copied().unwrap_or_default()
    }

    /// Returns the state of a three-way turnout from its two motors.
    pub fn three_way(&self, left: TurnoutId, right: TurnoutId) -> ThreeWayState {
        ThreeWayState {
            left: self.turnout(left),
            right: self.turnout(right),
        }
    }

    /// Returns the state of a turnout.
    pub fn turnout(&self, id: TurnoutId) -> TurnoutState {
        self.turnouts.get(&id).copied().unwrap_or_default()
    }
}
