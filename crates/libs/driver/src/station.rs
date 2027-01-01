use crate::error::DriverError;
use common::command::RailwayCommand;
use common::event::DriverEvent;
use std::future::Future;

/// The operations of one command station. Each driver implements them for its protocol.
///
/// A driver never blocks the thread, and waits for no answer: the answers arrive as events. It
/// survives a transmission that is interrupted because it took too long.
pub trait CommandStation: Send + 'static {
    /// Transmits the message that keeps the connection open, if the protocol has one.
    fn keep_alive(&mut self) -> impl Future<Output = Result<(), DriverError>> + Send;

    /// Waits for the next event of the command station.
    ///
    /// Must be cancel safe: the actor drops this future whenever it has other work.
    ///
    /// # Errors
    /// Returns an error only when the connection is lost, because the error ends the driver.
    fn next_event(&mut self) -> impl Future<Output = Result<DriverEvent, DriverError>> + Send;

    /// Transmits a command, without waiting for the command station to answer.
    fn send(&mut self, command: &RailwayCommand) -> impl Future<Output = Result<(), DriverError>> + Send;

    /// Transmits an emergency stop for all trains.
    fn send_stop(&mut self) -> impl Future<Output = Result<(), DriverError>> + Send;
}
