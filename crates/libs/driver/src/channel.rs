use crate::error::DriverError;
use common::address::LocomotiveAddress;
use common::command::RailwayCommand;
use common::speed::{Direction, Speed};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::{mpsc, oneshot};

pub(crate) type Reply = oneshot::Sender<Result<(), DriverError>>;

/// The position of a request in the order of submission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Sequence(u64);

/// Numbers the requests of every handle.
#[derive(Debug, Default)]
pub(crate) struct SequenceCounter(AtomicU64);

impl SequenceCounter {
    fn next(&self) -> Sequence {
        Sequence(self.0.fetch_add(1, Ordering::SeqCst))
    }
}

#[derive(Debug)]
pub(crate) struct CommandRequest {
    pub(crate) command: RailwayCommand,
    pub(crate) reply: Reply,
    pub(crate) sequence: Sequence,
}

#[derive(Debug)]
pub(crate) struct EmergencyStopRequest {
    pub(crate) reply: Reply,
    pub(crate) sequence: Sequence,
}

#[derive(Debug)]
pub(crate) struct StopRequest {
    pub(crate) address: LocomotiveAddress,
    /// Sent with the speed, so that the lights do not change ends.
    pub(crate) direction: Direction,
    pub(crate) reply: Reply,
    pub(crate) sequence: Sequence,
}

/// The pending outcome of a command.
///
/// Dropping it does not cancel the command.
#[derive(Debug)]
pub struct Ticket(oneshot::Receiver<Result<(), DriverError>>);

impl Ticket {
    /// Waits until the command is sent to the command station or rejected.
    ///
    /// Sent is not confirmed: the command station reports the new state with an event.
    ///
    /// # Errors
    /// Returns an error when the command was not sent, or the driver ended.
    pub async fn outcome(self) -> Result<(), DriverError> {
        self.0.await.unwrap_or(Err(DriverError::Unavailable))
    }
}

/// Submits commands to a driver. Its clones reach the same driver.
///
/// The driver ends when every handle is dropped.
#[derive(Debug, Clone)]
pub struct CommandStationHandle {
    pub(crate) commands: mpsc::Sender<CommandRequest>,
    pub(crate) emergency_stops: mpsc::UnboundedSender<EmergencyStopRequest>,
    pub(crate) sequences: Arc<SequenceCounter>,
    pub(crate) stops: mpsc::UnboundedSender<StopRequest>,
}

impl CommandStationHandle {
    /// Stops all trains, ahead of everything queued.
    ///
    /// # Errors
    /// Returns an error when the driver is not running.
    pub fn emergency_stop(&self) -> Result<Ticket, DriverError> {
        let (reply, outcome) = oneshot::channel();
        let sequence = self.sequences.next();

        self.emergency_stops
            .send(EmergencyStopRequest { reply, sequence })
            .map_err(|_| DriverError::Unavailable)?;

        Ok(Ticket(outcome))
    }

    /// Stops one locomotive, ahead of every queued command.
    ///
    /// # Errors
    /// Returns an error when the driver is not running.
    pub fn stop(&self, address: LocomotiveAddress, direction: Direction) -> Result<Ticket, DriverError> {
        let (reply, outcome) = oneshot::channel();
        let sequence = self.sequences.next();

        self.stops
            .send(StopRequest {
                address,
                direction,
                reply,
                sequence,
            })
            .map_err(|_| DriverError::Unavailable)?;

        Ok(Ticket(outcome))
    }

    /// Submits a command without waiting.
    ///
    /// A `Drive` with [`Speed::STOPPED`] does not enter the queue: see [`Self::stop`].
    ///
    /// # Errors
    /// Returns an error when the queue is full or the driver is not running.
    pub fn submit(&self, command: RailwayCommand) -> Result<Ticket, DriverError> {
        if let RailwayCommand::Drive {
            address,
            direction,
            speed,
        } = &command
            && *speed == Speed::STOPPED
        {
            return self.stop(*address, *direction);
        }

        let (reply, outcome) = oneshot::channel();
        let sequence = self.sequences.next();

        self.commands
            .try_send(CommandRequest {
                command,
                reply,
                sequence,
            })
            .map_err(|error| match error {
                mpsc::error::TrySendError::Closed(_) => DriverError::Unavailable,
                mpsc::error::TrySendError::Full(_) => DriverError::Busy,
            })?;

        Ok(Ticket(outcome))
    }
}
