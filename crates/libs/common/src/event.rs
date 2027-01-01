//! What a command station, or the simulator, observes on the railway.

use crate::address::{AccessoryAddress, LocomotiveAddress};
use crate::command::AccessoryOutput;
use crate::speed::{Direction, Speed};

/// An observation of a driver, in terms of addresses.
///
/// There is no event for a lost connection: the driver ends, and its channel closes.
#[derive(Debug, Clone, PartialEq)]
pub enum DriverEvent {
    /// An accessory moved, even when something else gave the command.
    AccessoryReported {
        /// The accessory.
        address: AccessoryAddress,
        /// The active output.
        output: AccessoryOutput,
    },
    /// All the trains were stopped, even when something else gave the command.
    EmergencyStopReported,
    /// A locomotive has a new speed or direction.
    LocomotiveReported {
        /// The locomotive.
        address: LocomotiveAddress,
        /// Its direction.
        direction: Direction,
        /// Its speed.
        speed: Speed,
    },
}
