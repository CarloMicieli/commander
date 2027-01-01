//! The commands that the application sends to a command station.

use crate::address::{AccessoryAddress, LocomotiveAddress};
use crate::speed::{Direction, Speed};

/// One of the two outputs that an accessory address controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccessoryOutput {
    /// The output of a thrown turnout.
    First,
    /// The output of a closed turnout.
    Second,
}

/// A function of a locomotive decoder, such as its lights or horn.
#[rustfmt::skip]
#[expect(missing_docs, reason = "the names are the numbers of the functions")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DecoderFunction {
    F0, F1, F2, F3, F4, F5, F6, F7, F8, F9,
    F10, F11, F12, F13, F14, F15, F16, F17, F18, F19,
    F20, F21, F22, F23, F24, F25, F26, F27, F28,
}

impl DecoderFunction {
    /// Every function, in order.
    #[rustfmt::skip]
    pub const ALL: [Self; 29] = [
        Self::F0, Self::F1, Self::F2, Self::F3, Self::F4, Self::F5, Self::F6, Self::F7, Self::F8, Self::F9,
        Self::F10, Self::F11, Self::F12, Self::F13, Self::F14, Self::F15, Self::F16, Self::F17, Self::F18, Self::F19,
        Self::F20, Self::F21, Self::F22, Self::F23, Self::F24, Self::F25, Self::F26, Self::F27, Self::F28,
    ];
}

/// Whether a decoder function is active.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum FunctionState {
    /// The function is not active.
    #[default]
    Off,
    /// The function is active.
    On,
}

impl FunctionState {
    /// Returns the other state.
    pub fn toggled(self) -> Self {
        match self {
            Self::Off => Self::On,
            Self::On => Self::Off,
        }
    }
}

/// A command that does not depend on the protocol of the command station.
///
/// The emergency stop is not one of these commands, so that it cannot wait in their queue.
#[derive(Debug, Clone, PartialEq)]
pub enum RailwayCommand {
    /// Changes the speed and the direction of a locomotive.
    Drive {
        /// The locomotive.
        address: LocomotiveAddress,
        /// The direction to run in.
        direction: Direction,
        /// The speed to reach.
        speed: Speed,
    },
    /// Moves an accessory.
    SetAccessory {
        /// The accessory.
        address: AccessoryAddress,
        /// The output to activate.
        output: AccessoryOutput,
    },
    /// Switches a function of a locomotive decoder.
    SetFunction {
        /// The locomotive.
        address: LocomotiveAddress,
        /// The function to switch.
        function: DecoderFunction,
        /// The state to switch it to.
        state: FunctionState,
    },
}
