//! The rows of the database, and their conversion to domain types.

use common::address::{AccessoryAddress, LocomotiveAddress};
use common::id::{IdError, LocomotiveId, SignalId, TurnoutId};
use common::locomotive::{Locomotive, SymbolId};
use common::name::{LocomotiveName, SignalName, TurnoutName};
use common::repository::RepositoryError;
use common::signal::Signal;
use common::speed::SpeedLimit;
use common::turnout::{Polarity, Turnout};
use std::error::Error;

const INVERTED: &str = "inverted";
const NORMAL: &str = "normal";

pub(super) struct DbLocomotiveRow {
    pub(super) id: i64,
    pub(super) address: i64,
    pub(super) name: String,
    pub(super) symbol: String,
    pub(super) top_speed: i64,
}

pub(super) struct DbCarRow {
    pub(super) locomotive_id: i64,
    pub(super) symbol: String,
}

/// A turnout or a signal: the two tables have the same columns.
pub(super) struct DbAccessoryRow {
    pub(super) id: i64,
    pub(super) address: Option<i64>,
    pub(super) name: String,
    pub(super) polarity: String,
}

pub(super) fn row_to_locomotive(row: &DbLocomotiveRow, cars: &[String]) -> Result<Locomotive, RepositoryError> {
    Ok(Locomotive {
        address: LocomotiveAddress::new(number(row.address)?).map_err(corrupt)?,
        cars: cars
            .iter()
            .map(|symbol| SymbolId::new(symbol).map_err(corrupt))
            .collect::<Result<_, _>>()?,
        id: LocomotiveId::new(number(row.id)?).map_err(corrupt)?,
        name: LocomotiveName::new(&row.name).map_err(corrupt)?,
        symbol: SymbolId::new(&row.symbol).map_err(corrupt)?,
        top_speed: SpeedLimit::from_km_per_hour(number(row.top_speed)?).map_err(corrupt)?,
    })
}

pub(super) fn row_to_signal(row: &DbAccessoryRow) -> Result<Signal, RepositoryError> {
    Ok(Signal {
        address: address(row)?,
        id: SignalId::new(number(row.id)?).map_err(corrupt)?,
        name: SignalName::new(&row.name).map_err(corrupt)?,
        polarity: polarity(row)?,
    })
}

pub(super) fn row_to_turnout(row: &DbAccessoryRow) -> Result<Turnout, RepositoryError> {
    Ok(Turnout {
        address: address(row)?,
        id: TurnoutId::new(number(row.id)?).map_err(corrupt)?,
        name: TurnoutName::new(&row.name).map_err(corrupt)?,
        polarity: polarity(row)?,
    })
}

pub(super) fn polarity_to_row(polarity: Polarity) -> &'static str {
    match polarity {
        Polarity::Inverted => INVERTED,
        Polarity::Normal => NORMAL,
    }
}

/// An identifier always fits: its maximum is below the one of SQLite.
pub(super) fn id_to_row(id: u64) -> Result<i64, RepositoryError> {
    i64::try_from(id).map_err(|_| corrupt(IdError(id)))
}

fn address(row: &DbAccessoryRow) -> Result<Option<AccessoryAddress>, RepositoryError> {
    row.address
        .map(|address| AccessoryAddress::new(number(address)?).map_err(corrupt))
        .transpose()
}

fn polarity(row: &DbAccessoryRow) -> Result<Polarity, RepositoryError> {
    match row.polarity.as_str() {
        INVERTED => Ok(Polarity::Inverted),
        NORMAL => Ok(Polarity::Normal),
        other => Err(RepositoryError::Corrupt(format!("unknown polarity `{other}`").into())),
    }
}

fn number<T>(value: i64) -> Result<T, RepositoryError>
where
    T: TryFrom<i64>,
    T::Error: Error + Send + Sync + 'static,
{
    T::try_from(value).map_err(corrupt)
}

fn corrupt(error: impl Error + Send + Sync + 'static) -> RepositoryError {
    RepositoryError::Corrupt(Box::new(error))
}
