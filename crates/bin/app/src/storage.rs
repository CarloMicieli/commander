//! Saves the changes in the background, one after the other.

use crate::message::{Message, Notifier, Problem};
use common::equipment::Equipment;
use common::id::LocomotiveId;
use common::layout::Layout;
use common::locomotive::Locomotive;
use common::repository::{EquipmentRepository as _, RepositoryError};
use common::signal::Signal;
use common::turnout::Turnout;
use data::database::SqliteEquipmentRepository;
use data::railway_file::{self, RailwayFileError};
use std::path::{Path, PathBuf};
use std::{fs, io};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::task::spawn_blocking;

const DAMAGED_LAYOUT_FILE: &str = "layout-damaged.railway";
const DATABASE_FILE: &str = "commander.sqlite";
const LAYOUT_FILE: &str = "layout.railway";

/// A change to save.
#[derive(Debug)]
pub(crate) enum Change {
    Layout(Box<Layout>),
    Locomotive(Locomotive),
    RemovedLocomotive(LocomotiveId),
    Signal(Signal),
    Turnout(Turnout),
}

/// Loads what was saved in `folder`, calls `loaded` with the equipment, and then saves every change
/// until the channel closes.
pub(crate) async fn run(
    folder: PathBuf,
    mut changes: UnboundedReceiver<Change>,
    notifier: Notifier,
    loaded: impl FnOnce(Equipment),
) {
    let repository = match open(&folder).await {
        Ok((repository, equipment)) => {
            loaded(equipment);
            Some(repository)
        }
        Err(_) => {
            notifier.report(Problem::NotSaved);
            None
        }
    };
    let layout_path = folder.join(LAYOUT_FILE);
    let layout = load_layout(&folder, &layout_path, &notifier).await;
    notifier.send(Message::Loaded(layout.map(Box::new)));

    while let Some(change) = changes.recv().await {
        if let Err(problem) = save(change, repository.as_ref(), &layout_path).await {
            notifier.report(problem);
        }
    }
    if let Some(repository) = repository {
        repository.close().await;
    }
}

async fn open(folder: &Path) -> Result<(SqliteEquipmentRepository, Equipment), RepositoryError> {
    let unavailable = |error: io::Error| RepositoryError::Unavailable(error.into());
    let path = folder.to_owned();
    spawn_blocking(move || fs::create_dir_all(path))
        .await
        .map_err(|error| unavailable(error.into()))?
        .map_err(unavailable)?;
    let repository = SqliteEquipmentRepository::open(&folder.join(DATABASE_FILE)).await?;
    let equipment = repository.load().await?;
    Ok((repository, equipment))
}

async fn load_layout(folder: &Path, path: &Path, notifier: &Notifier) -> Option<Layout> {
    let damaged = folder.join(DAMAGED_LAYOUT_FILE);
    let path = path.to_owned();
    let result = spawn_blocking(move || match railway_file::load(&path) {
        Err(RailwayFileError::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => {
            // The next change would overwrite the file, and the user may want to repair it.
            let _ = fs::rename(&path, damaged);
            Err(error)
        }
        Ok(layout) => Ok(Some(layout)),
    })
    .await;
    match result {
        Ok(Ok(layout)) => layout,
        Ok(Err(_)) | Err(_) => {
            notifier.report(Problem::LayoutDamaged);
            None
        }
    }
}

async fn save(change: Change, repository: Option<&SqliteEquipmentRepository>, path: &Path) -> Result<(), Problem> {
    if let Change::Layout(layout) = change {
        let path = path.to_owned();
        let saved = spawn_blocking(move || railway_file::save(&path, &layout)).await;
        return match saved {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) | Err(_) => Err(Problem::NotSaved),
        };
    }
    let repository = repository.ok_or(Problem::NotSaved)?;
    let saved = match &change {
        Change::Layout(_) => Ok(()),
        Change::Locomotive(locomotive) => repository.save_locomotive(locomotive).await,
        Change::RemovedLocomotive(id) => repository.remove_locomotive(*id).await,
        Change::Signal(signal) => repository.save_signal(signal).await,
        Change::Turnout(turnout) => repository.save_turnout(turnout).await,
    };
    saved.map_err(|error| match error {
        RepositoryError::AddressInUse(_) => Problem::AddressInUse,
        RepositoryError::Corrupt(_) | RepositoryError::Unavailable(_) => Problem::NotSaved,
    })
}
