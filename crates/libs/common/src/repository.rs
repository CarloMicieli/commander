//! What the application needs from the place that stores the equipment.

use crate::address::LocomotiveAddress;
use crate::equipment::Equipment;
use crate::id::LocomotiveId;
use crate::locomotive::Locomotive;
use crate::signal::Signal;
use crate::turnout::Turnout;
use std::error::Error;
use std::future::Future;
use thiserror::Error;

/// Why the equipment cannot be stored or read.
#[derive(Debug, Error)]
pub enum RepositoryError {
    /// Another locomotive has the same address, so a command would drive both.
    #[error("the address {0} belongs to another locomotive")]
    AddressInUse(LocomotiveAddress),
    /// The storage contains something that is not valid.
    #[error("the stored equipment is not valid")]
    Corrupt(#[source] Box<dyn Error + Send + Sync>),
    /// The storage does not work.
    #[error("the storage is not available")]
    Unavailable(#[source] Box<dyn Error + Send + Sync>),
}

/// Stores the configuration of the equipment.
///
/// Saving adds the equipment, or replaces the one with the same identifier.
pub trait EquipmentRepository {
    /// Reads all the equipment. The locomotives are in the order in which they were added.
    fn load(&self) -> impl Future<Output = Result<Equipment, RepositoryError>> + Send;

    /// Removes a locomotive, if it is there.
    fn remove_locomotive(&self, id: LocomotiveId) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Saves a locomotive.
    fn save_locomotive(&self, locomotive: &Locomotive) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Saves a signal.
    fn save_signal(&self, signal: &Signal) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Saves a turnout.
    fn save_turnout(&self, turnout: &Turnout) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
