//! The SQLite database: the configuration of locomotives, turnouts and signals.

mod rows;

use common::equipment::Equipment;
use common::id::LocomotiveId;
use common::locomotive::Locomotive;
use common::repository::{EquipmentRepository, RepositoryError};
use common::signal::Signal;
use common::turnout::Turnout;
use rows::{DbAccessoryRow, DbCarRow, DbLocomotiveRow};
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_CONNECTIONS: u32 = 4;

/// The equipment of this computer, in a SQLite database.
#[derive(Debug, Clone)]
pub struct SqliteEquipmentRepository {
    pool: SqlitePool,
}

impl SqliteEquipmentRepository {
    /// Uses a database that already has the current schema.
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Opens the database at `path`, and creates or updates it when needed.
    ///
    /// # Errors
    /// Returns an error when the file cannot be opened or updated.
    pub async fn open(path: &Path) -> Result<Self, RepositoryError> {
        let options = SqliteConnectOptions::new()
            .busy_timeout(BUSY_TIMEOUT)
            .create_if_missing(true)
            .filename(path)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal);
        let pool = SqlitePoolOptions::new()
            .max_connections(MAX_CONNECTIONS)
            .connect_with(options)
            .await
            .map_err(unavailable)?;
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|error| RepositoryError::Unavailable(error.into()))?;
        Ok(Self::new(pool))
    }

    /// Closes the connections, after the operations in progress.
    pub async fn close(&self) {
        self.pool.close().await;
    }
}

impl EquipmentRepository for SqliteEquipmentRepository {
    async fn load(&self) -> Result<Equipment, RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(unavailable)?;
        let locomotives = sqlx::query_as!(
            DbLocomotiveRow,
            "SELECT id, address, name, symbol, top_speed FROM locomotives ORDER BY position, id"
        )
        .fetch_all(&mut *transaction)
        .await
        .map_err(unavailable)?;
        let cars = sqlx::query_as!(
            DbCarRow,
            "SELECT locomotive_id, symbol FROM locomotive_cars ORDER BY locomotive_id, position"
        )
        .fetch_all(&mut *transaction)
        .await
        .map_err(unavailable)?;
        let signals = sqlx::query_as!(DbAccessoryRow, "SELECT id, address, name, polarity FROM signals")
            .fetch_all(&mut *transaction)
            .await
            .map_err(unavailable)?;
        let turnouts = sqlx::query_as!(DbAccessoryRow, "SELECT id, address, name, polarity FROM turnouts")
            .fetch_all(&mut *transaction)
            .await
            .map_err(unavailable)?;
        transaction.commit().await.map_err(unavailable)?;

        let mut cars_of: HashMap<i64, Vec<String>> = HashMap::new();
        for car in cars {
            cars_of.entry(car.locomotive_id).or_default().push(car.symbol);
        }
        let locomotives: Vec<_> = locomotives
            .into_iter()
            .map(|row| {
                let cars = cars_of.remove(&row.id).unwrap_or_default();
                rows::row_to_locomotive(&row, &cars)
            })
            .collect::<Result<_, _>>()?;
        let signals: Vec<_> = signals.iter().map(rows::row_to_signal).collect::<Result<_, _>>()?;
        let turnouts: Vec<_> = turnouts.iter().map(rows::row_to_turnout).collect::<Result<_, _>>()?;
        Ok(Equipment::new(locomotives, signals, turnouts))
    }

    async fn remove_locomotive(&self, id: LocomotiveId) -> Result<(), RepositoryError> {
        let id = rows::id_to_row(id.value())?;
        sqlx::query!("DELETE FROM locomotives WHERE id = ?", id)
            .execute(&self.pool)
            .await
            .map_err(unavailable)?;
        Ok(())
    }

    async fn save_locomotive(&self, locomotive: &Locomotive) -> Result<(), RepositoryError> {
        let id = rows::id_to_row(locomotive.id.value())?;
        let address = locomotive.address.value();
        let name = locomotive.name.as_str();
        let symbol = locomotive.symbol.as_str();
        let top_speed = locomotive.top_speed.km_per_hour();

        // It reads the last position before it writes.
        let mut transaction = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(unavailable)?;
        sqlx::query!(
            "INSERT INTO locomotives (id, address, name, position, symbol, top_speed)
             VALUES (?, ?, ?, (SELECT COALESCE(MAX(position), 0) + 1 FROM locomotives), ?, ?)
             ON CONFLICT (id) DO UPDATE SET
                 address = excluded.address,
                 name = excluded.name,
                 symbol = excluded.symbol,
                 top_speed = excluded.top_speed",
            id,
            address,
            name,
            symbol,
            top_speed
        )
        .execute(&mut *transaction)
        .await
        .map_err(|error| match error.as_database_error() {
            // The identifier cannot conflict, so only the address can.
            Some(cause) if cause.is_unique_violation() => RepositoryError::AddressInUse(locomotive.address),
            _ => unavailable(error),
        })?;
        sqlx::query!("DELETE FROM locomotive_cars WHERE locomotive_id = ?", id)
            .execute(&mut *transaction)
            .await
            .map_err(unavailable)?;
        for (position, car) in (0_i64..).zip(&locomotive.cars) {
            let symbol = car.as_str();
            sqlx::query!(
                "INSERT INTO locomotive_cars (locomotive_id, position, symbol) VALUES (?, ?, ?)",
                id,
                position,
                symbol
            )
            .execute(&mut *transaction)
            .await
            .map_err(unavailable)?;
        }
        transaction.commit().await.map_err(unavailable)
    }

    async fn save_signal(&self, signal: &Signal) -> Result<(), RepositoryError> {
        let id = rows::id_to_row(signal.id.value())?;
        let address = signal.address.map(|address| address.value());
        let name = signal.name.as_str();
        let polarity = rows::polarity_to_row(signal.polarity);
        sqlx::query!(
            "INSERT INTO signals (id, address, name, polarity) VALUES (?, ?, ?, ?)
             ON CONFLICT (id) DO UPDATE SET
                 address = excluded.address,
                 name = excluded.name,
                 polarity = excluded.polarity",
            id,
            address,
            name,
            polarity
        )
        .execute(&self.pool)
        .await
        .map_err(unavailable)?;
        Ok(())
    }

    async fn save_turnout(&self, turnout: &Turnout) -> Result<(), RepositoryError> {
        let id = rows::id_to_row(turnout.id.value())?;
        let address = turnout.address.map(|address| address.value());
        let name = turnout.name.as_str();
        let polarity = rows::polarity_to_row(turnout.polarity);
        sqlx::query!(
            "INSERT INTO turnouts (id, address, name, polarity) VALUES (?, ?, ?, ?)
             ON CONFLICT (id) DO UPDATE SET
                 address = excluded.address,
                 name = excluded.name,
                 polarity = excluded.polarity",
            id,
            address,
            name,
            polarity
        )
        .execute(&self.pool)
        .await
        .map_err(unavailable)?;
        Ok(())
    }
}

fn unavailable(error: sqlx::Error) -> RepositoryError {
    RepositoryError::Unavailable(error.into())
}
