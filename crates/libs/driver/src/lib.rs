//! The interface shared by the command station drivers, and the channel that reaches them.
//!
//! `docs/command_channel.md` explains the design and its guarantees.

mod actor;
mod channel;
mod error;
mod station;

pub use actor::{DriverActor, EventReceiver, command_station};
pub use channel::{CommandStationHandle, Ticket};
pub use error::DriverError;
pub use station::CommandStation;
