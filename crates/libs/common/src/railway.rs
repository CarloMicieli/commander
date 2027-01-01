//! The rules for operating the railway.
//!
//! [`Railway`] turns what the user asks for into commands, and what the driver observes into the
//! runtime state. It sends nothing itself.

use crate::command::{DecoderFunction, FunctionState, RailwayCommand};
use crate::equipment::Equipment;
use crate::event::DriverEvent;
use crate::id::{LocomotiveId, SignalId, TurnoutId};
use crate::locomotive::Locomotive;
use crate::signal::SignalAspect;
use crate::speed::{Direction, Speed};
use crate::state::{ConnectionState, EmergencyStop, LayoutRuntimeState};
use crate::turnout::{ThreeWayPosition, TurnoutPosition};
use thiserror::Error;

/// Why the railway refuses an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum OperationError {
    /// No command station is connected.
    #[error("no command station is connected")]
    Disconnected,
    /// All the trains were stopped, and the user did not release the stop.
    #[error("the emergency stop is active")]
    EmergencyStopActive,
    /// The turnout or the signal has no address.
    #[error("the accessory has no address")]
    NoAddress,
    /// The equipment is not configured on this computer.
    #[error("the equipment is not known")]
    Unknown,
}

/// The equipment together with its runtime state.
#[derive(Debug, Default, Clone)]
pub struct Railway {
    equipment: Equipment,
    state: LayoutRuntimeState,
}

impl Railway {
    /// Creates a railway that is not connected.
    pub fn new(equipment: Equipment) -> Self {
        Self {
            equipment,
            state: LayoutRuntimeState::default(),
        }
    }

    /// Returns the configuration of the equipment.
    pub fn equipment(&self) -> &Equipment {
        &self.equipment
    }

    /// Returns the configuration of the equipment, to change it.
    pub fn equipment_mut(&mut self) -> &mut Equipment {
        &mut self.equipment
    }

    /// Returns the latest state.
    pub fn state(&self) -> &LayoutRuntimeState {
        &self.state
    }

    /// Notes that a driver is running.
    pub fn connected(&mut self) {
        self.state.connection = ConnectionState::Connected;
    }

    /// Notes that the driver ended. The last known state stays, but no train is expected to run.
    pub fn disconnected(&mut self) {
        self.state.connection = ConnectionState::Disconnected;
        self.forget_requested_speeds();
    }

    /// Changes the speed of a locomotive, and keeps its direction.
    ///
    /// # Errors
    /// Returns an error when the locomotive is unknown. Any speed but a stop also needs a
    /// connection and no active emergency stop.
    pub fn drive(&mut self, id: LocomotiveId, speed: Speed) -> Result<RailwayCommand, OperationError> {
        let address = self.known_locomotive(id)?.address;
        // A stop is never refused.
        if speed > Speed::STOPPED {
            self.check_connected()?;
            if self.state.emergency_stop == EmergencyStop::Active {
                return Err(OperationError::EmergencyStopActive);
            }
        }
        let state = self.state.locomotives.entry(id).or_default();
        state.requested_speed = speed;
        Ok(RailwayCommand::Drive {
            address,
            direction: state.direction,
            speed,
        })
    }

    /// Changes the direction of a locomotive. A moving one stops, and has to be started again.
    ///
    /// # Errors
    /// Returns an error when the locomotive is unknown, or there is no connection.
    pub fn change_direction(
        &mut self,
        id: LocomotiveId,
        direction: Direction,
    ) -> Result<RailwayCommand, OperationError> {
        let address = self.known_locomotive(id)?.address;
        self.check_connected()?;
        let state = self.state.locomotives.entry(id).or_default();
        state.direction = direction;
        state.requested_speed = Speed::STOPPED;
        Ok(RailwayCommand::Drive {
            address,
            direction,
            speed: Speed::STOPPED,
        })
    }

    /// Switches a function of a locomotive.
    ///
    /// # Errors
    /// Returns an error when the locomotive is unknown, or there is no connection.
    pub fn set_function(
        &mut self,
        id: LocomotiveId,
        function: DecoderFunction,
        function_state: FunctionState,
    ) -> Result<RailwayCommand, OperationError> {
        let address = self.known_locomotive(id)?.address;
        self.check_connected()?;
        let functions = &mut self.state.locomotives.entry(id).or_default().functions;
        match function_state {
            FunctionState::Off => functions.remove(&function),
            FunctionState::On => functions.insert(function),
        };
        Ok(RailwayCommand::SetFunction {
            address,
            function,
            state: function_state,
        })
    }

    /// Opens a route of a three-way turnout. The commands are in the order to send them: the motor
    /// of the old route closes before the other one is thrown.
    ///
    /// # Errors
    /// Returns the errors of [`Self::move_turnout`]. No motor moves then.
    pub fn move_three_way(
        &mut self,
        left: TurnoutId,
        right: TurnoutId,
        position: ThreeWayPosition,
    ) -> Result<[RailwayCommand; 2], OperationError> {
        for id in [left, right] {
            let turnout = self.equipment.turnout(id).ok_or(OperationError::Unknown)?;
            turnout.address.ok_or(OperationError::NoAddress)?;
        }
        let (left_position, right_position) = position.motors();
        let left = (left, left_position);
        let right = (right, right_position);
        let [first, second] = match position {
            ThreeWayPosition::Left => [right, left],
            ThreeWayPosition::Right | ThreeWayPosition::Straight => [left, right],
        };
        Ok([
            self.move_turnout(first.0, first.1)?,
            self.move_turnout(second.0, second.1)?,
        ])
    }

    /// Moves a turnout. Its state waits until the command station confirms the position.
    ///
    /// # Errors
    /// Returns an error when the turnout is unknown or has no address, or there is no connection.
    pub fn move_turnout(&mut self, id: TurnoutId, position: TurnoutPosition) -> Result<RailwayCommand, OperationError> {
        let turnout = self.equipment.turnout(id).ok_or(OperationError::Unknown)?;
        let address = turnout.address.ok_or(OperationError::NoAddress)?;
        let output = turnout.polarity.output_for(position);
        self.check_connected()?;
        self.state.turnouts.entry(id).or_default().commanded = Some(position);
        Ok(RailwayCommand::SetAccessory { address, output })
    }

    /// Changes the aspect of a signal. Its state waits until the command station confirms it.
    ///
    /// # Errors
    /// Returns an error when the signal is unknown or has no address, or there is no connection.
    pub fn set_signal(&mut self, id: SignalId, aspect: SignalAspect) -> Result<RailwayCommand, OperationError> {
        let signal = self.equipment.signal(id).ok_or(OperationError::Unknown)?;
        let address = signal.address.ok_or(OperationError::NoAddress)?;
        let output = aspect.output(signal.polarity);
        self.check_connected()?;
        self.state.signals.entry(id).or_default().commanded = Some(aspect);
        Ok(RailwayCommand::SetAccessory { address, output })
    }

    /// Notes that the user stopped all the trains. Driving needs [`Self::release`] first.
    pub fn emergency_stop(&mut self) {
        self.state.emergency_stop = EmergencyStop::Active;
        self.forget_requested_speeds();
    }

    /// Allows driving again. Every train stays stopped until it gets a new speed.
    pub fn release(&mut self) {
        self.state.emergency_stop = EmergencyStop::Inactive;
    }

    /// Updates the state with an observation of the driver.
    pub fn apply(&mut self, event: &DriverEvent) {
        match event {
            DriverEvent::AccessoryReported { address, output } => {
                for turnout in self
                    .equipment
                    .turnouts()
                    .filter(|known| known.address == Some(*address))
                {
                    let position = turnout.polarity.position_for(*output);
                    self.state.turnouts.entry(turnout.id).or_default().report(position);
                }
                for signal in self.equipment.signals().filter(|known| known.address == Some(*address)) {
                    let aspect = SignalAspect::from_output(signal.polarity, *output);
                    self.state.signals.entry(signal.id).or_default().report(aspect);
                }
            }
            DriverEvent::EmergencyStopReported => self.emergency_stop(),
            DriverEvent::LocomotiveReported {
                address,
                direction,
                speed,
            } => {
                let known = self.equipment.locomotives().iter();
                for locomotive in known.filter(|known| known.address == *address) {
                    let state = self.state.locomotives.entry(locomotive.id).or_default();
                    // Something else drives the locomotive: there is no request to wait for.
                    if state.requested_speed == state.reported_speed {
                        state.requested_speed = *speed;
                        state.direction = *direction;
                    }
                    state.reported_speed = *speed;
                }
            }
        }
    }

    fn check_connected(&self) -> Result<(), OperationError> {
        match self.state.connection {
            ConnectionState::Connected => Ok(()),
            ConnectionState::Disconnected => Err(OperationError::Disconnected),
        }
    }

    fn forget_requested_speeds(&mut self) {
        for state in self.state.locomotives.values_mut() {
            state.requested_speed = Speed::STOPPED;
        }
    }

    fn known_locomotive(&self, id: LocomotiveId) -> Result<&Locomotive, OperationError> {
        self.equipment.locomotive(id).ok_or(OperationError::Unknown)
    }
}
