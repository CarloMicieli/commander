use thiserror::Error;

/// Why a command was not sent, or why a driver ended.
#[derive(Debug, Error)]
pub enum DriverError {
    /// The queue is full. The command was not accepted.
    #[error("the command queue is full")]
    Busy,
    /// The connection failed. The source is the error of the transport.
    #[error("the connection to the command station failed")]
    Connection(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// A newer speed or a stop replaced the command.
    #[error("the command was superseded")]
    Superseded,
    /// The command station did not accept the message in time.
    #[error("the command station did not accept the message in time")]
    Timeout,
    /// The driver is not running.
    #[error("the driver is not running")]
    Unavailable,
}
