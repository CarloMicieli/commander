//! Connects the window to the railway: the commands go to the driver, and its events change the
//! state that the window shows.
//!
//! Nothing here blocks a frame. The window shares only the [`Railway`] with the background tasks,
//! and every lock on it is as short as one change.

use crate::message::{ImportFailure, Message, Notifier, Problem};
use crate::storage::{self, Change};
use common::command::{DecoderFunction, FunctionState, RailwayCommand};
use common::equipment::Equipment;
use common::id::{LocomotiveId, SignalId, TurnoutId};
use common::layout::Layout;
use common::locomotive::Locomotive;
use common::railway::{OperationError, Railway};
use common::signal::{Signal, SignalAspect};
use common::speed::{Direction, Speed};
use common::state::LayoutRuntimeState;
use common::turnout::{ThreeWayPosition, Turnout, TurnoutPosition};
use data::railway_file;
use driver::{CommandStationHandle, DriverError, EventReceiver, Ticket, command_station};
use simulator::{Simulator, SimulatorControl};
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::{sleep, timeout};

/// How long an accessory can take to confirm its new position.
const CONFIRMATION_TIME: Duration = Duration::from_secs(3);
/// How long closing the window can wait for the last stop and the last changes.
const SHUTDOWN_TIME: Duration = Duration::from_secs(2);
const WORKER_THREADS: usize = 2;

/// Something that the user does with the railway.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operation {
    /// Change the direction of a locomotive, which stops it.
    ChangeDirection(LocomotiveId, Direction),
    /// Change the speed of a locomotive.
    Drive(LocomotiveId, Speed),
    /// Open a route of a three-way turnout, with its left and its right motor.
    MoveThreeWay(TurnoutId, TurnoutId, ThreeWayPosition),
    /// Move a turnout.
    MoveTurnout(TurnoutId, TurnoutPosition),
    /// Allow driving again after a stop.
    Release,
    /// Switch a function of a locomotive.
    SetFunction(LocomotiveId, DecoderFunction, FunctionState),
    /// Change the aspect of a signal.
    SetSignal(SignalId, SignalAspect),
    /// Stop all trains.
    StopAll,
}

/// The railway as it is in one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// The configuration of the equipment.
    pub equipment: Equipment,
    /// What the railway is doing.
    pub state: LayoutRuntimeState,
}

/// A running driver.
struct Station {
    handle: CommandStationHandle,
    simulator: SimulatorControl,
}

/// The railway, and the background tasks that work on it.
pub struct Control {
    changes: Option<UnboundedSender<Change>>,
    notifier: Notifier,
    railway: Arc<Mutex<Railway>>,
    runtime: Runtime,
    station: Option<Station>,
    /// The driver and the storage. Closing the window waits for them.
    tasks: Vec<JoinHandle<()>>,
}

impl Control {
    /// Starts the background tasks. The layout arrives with [`Message::Loaded`].
    ///
    /// Without a `folder` nothing is read or saved.
    ///
    /// # Errors
    /// Returns an error when the system cannot start the threads.
    pub fn start(folder: Option<PathBuf>, notifier: Notifier) -> io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("commander-worker")
            .worker_threads(WORKER_THREADS)
            .build()?;
        let railway = Arc::new(Mutex::new(Railway::new(Equipment::default())));
        let mut control = Self {
            changes: None,
            notifier,
            railway,
            runtime,
            station: None,
            tasks: Vec::new(),
        };
        match folder {
            Some(folder) => {
                let (sender, receiver) = unbounded_channel();
                let railway = Arc::clone(&control.railway);
                let loaded = move |equipment| *lock(&railway).equipment_mut() = equipment;
                let worker = storage::run(folder, receiver, control.notifier.clone(), loaded);
                control.changes = Some(sender);
                control.tasks.push(control.runtime.spawn(worker));
            }
            None => control.notifier.send(Message::Loaded(None)),
        }
        Ok(control)
    }

    /// Returns a copy of the railway to draw.
    pub fn snapshot(&self) -> Snapshot {
        let railway = lock(&self.railway);
        Snapshot {
            equipment: railway.equipment().clone(),
            state: railway.state().clone(),
        }
    }

    /// Connects to the simulator, unless it is already connected.
    pub fn connect(&mut self) {
        if self.is_connected() {
            return;
        }
        let (station, simulator) = Simulator::new();
        let (handle, actor, events) = command_station(station);
        lock(&self.railway).connected();
        self.station = Some(Station { handle, simulator });

        let driver = self.runtime.spawn(actor.run());
        let railway = Arc::clone(&self.railway);
        let notifier = self.notifier.clone();
        self.tasks.retain(|task| !task.is_finished());
        self.tasks.push(self.runtime.spawn(async move {
            follow_events(events, &railway, &notifier).await;
            // The driver ends well only when this application closes the connection.
            let is_lost = !matches!(driver.await, Ok(Ok(())));
            if is_lost {
                lock(&railway).disconnected();
                notifier.report(Problem::StationLost);
            }
        }));
    }

    /// Stops all trains, and closes the connection.
    pub fn disconnect(&mut self) {
        let Some(station) = self.station.take() else {
            return;
        };
        // Nobody could stop the trains later. The driver sends it before it ends.
        if let Ok(ticket) = station.handle.emergency_stop() {
            self.watch_stop(ticket);
        }
        lock(&self.railway).disconnected();
    }

    /// Returns the simulated railway, to cause events on it.
    pub fn simulator(&self) -> Option<&SimulatorControl> {
        self.station.as_ref().map(|station| &station.simulator)
    }

    /// Does something on the railway. What goes wrong arrives with [`Message::Problem`].
    pub fn perform(&self, operation: Operation) {
        let handle = self.station.as_ref().map(|station| &station.handle);
        if operation == Operation::StopAll {
            // Before anything else, also before taking the lock.
            match handle.map(CommandStationHandle::emergency_stop) {
                Some(Ok(ticket)) => self.watch_stop(ticket),
                Some(Err(_)) => self.notifier.report(Problem::StopNotSent),
                None => {}
            }
        }

        let mut railway = lock(&self.railway);
        let one = |command: RailwayCommand| vec![command];
        let commands = match operation {
            Operation::ChangeDirection(id, direction) => railway.change_direction(id, direction).map(one),
            Operation::Drive(id, speed) => railway.drive(id, speed).map(one),
            Operation::MoveThreeWay(left, right, position) => {
                railway.move_three_way(left, right, position).map(Vec::from)
            }
            Operation::MoveTurnout(id, position) => railway.move_turnout(id, position).map(one),
            Operation::Release => {
                railway.release();
                return;
            }
            Operation::SetFunction(id, function, state) => railway.set_function(id, function, state).map(one),
            Operation::SetSignal(id, aspect) => railway.set_signal(id, aspect).map(one),
            Operation::StopAll => {
                railway.emergency_stop();
                return;
            }
        };
        let commands = match commands {
            Ok(commands) => commands,
            Err(error) => {
                drop(railway);
                match error {
                    OperationError::Disconnected => self.notifier.report(Problem::NotConnected),
                    OperationError::NoAddress => self.notifier.report(Problem::NoAddress),
                    // The window already shows the first one, and never asks for unknown equipment.
                    OperationError::EmergencyStopActive | OperationError::Unknown => {}
                }
                return;
            }
        };
        // Still under the lock, so that the driver gets the commands in the order of the state.
        let Some(handle) = handle else { return };
        let tickets: Vec<_> = commands.into_iter().map(|command| handle.submit(command)).collect();
        drop(railway);
        for ticket in tickets {
            self.watch_command(ticket);
        }
        self.watch_confirmation(operation);
    }

    /// Changes the configuration of the equipment.
    pub fn edit_equipment<T>(&self, edit: impl FnOnce(&mut Equipment) -> T) -> T {
        edit(lock(&self.railway).equipment_mut())
    }

    /// Saves the layout in the background.
    pub fn save_layout(&self, layout: &Layout) {
        self.save(Change::Layout(Box::new(layout.clone())));
    }

    /// Saves signals and turnouts in the background.
    pub fn save_accessories(&self, signals: Vec<Signal>, turnouts: Vec<Turnout>) {
        for change in signals
            .into_iter()
            .map(Change::Signal)
            .chain(turnouts.into_iter().map(Change::Turnout))
        {
            self.save(change);
        }
    }

    /// Adds a locomotive, or changes it, and saves it in the background.
    pub fn put_locomotive(&self, locomotive: Locomotive) {
        self.edit_equipment(|equipment| equipment.put_locomotive(locomotive.clone()));
        self.save(Change::Locomotive(locomotive));
    }

    /// Stops a locomotive, and removes it from the roster.
    pub fn remove_locomotive(&self, id: LocomotiveId) {
        self.perform(Operation::Drive(id, Speed::STOPPED));
        self.edit_equipment(|equipment| equipment.remove_locomotive(id));
        self.save(Change::RemovedLocomotive(id));
    }

    /// Reads a `.railway` file. The layout arrives with [`Message::Imported`].
    ///
    /// `path` waits for the choice of the user. It is `None` when there is no choice.
    pub fn import(&self, path: impl Future<Output = Option<PathBuf>> + Send + 'static) {
        let notifier = self.notifier.clone();
        self.runtime.spawn(async move {
            let Some(path) = path.await else { return };
            match spawn_blocking(move || railway_file::load(&path)).await {
                Ok(Ok(layout)) => notifier.send(Message::Imported(Box::new(layout))),
                Ok(Err(error)) => notifier.report(Problem::ImportFailed(ImportFailure::from(&error))),
                Err(_) => notifier.report(Problem::ImportFailed(ImportFailure::Access)),
            }
        });
    }

    /// Writes a `.railway` file, where the user chooses. It adds the extension when it is missing.
    pub fn export(&self, layout: Layout, path: impl Future<Output = Option<PathBuf>> + Send + 'static) {
        let notifier = self.notifier.clone();
        self.runtime.spawn(async move {
            let Some(mut path) = path.await else { return };
            if path.extension().is_none() {
                path.set_extension(railway_file::EXTENSION);
            }
            let written = spawn_blocking(move || railway_file::save(&path, &layout)).await;
            if !matches!(written, Ok(Ok(()))) {
                notifier.report(Problem::ExportFailed);
            }
        });
    }

    /// Stops all trains and waits for the last changes, for a limited time. Call it once the
    /// window is closed.
    pub fn shutdown(&mut self) {
        self.disconnect();
        self.changes = None;
        let tasks = std::mem::take(&mut self.tasks);
        self.runtime.block_on(async {
            let finished = async {
                for task in tasks {
                    let _ = task.await;
                }
            };
            // A driver that does not answer must not keep the application open.
            let _ = timeout(SHUTDOWN_TIME, finished).await;
        });
    }

    fn is_connected(&self) -> bool {
        self.station.is_some() && lock(&self.railway).state().connection() == common::state::ConnectionState::Connected
    }

    fn save(&self, change: Change) {
        if let Some(changes) = &self.changes
            && changes.send(change).is_err()
        {
            self.notifier.report(Problem::NotSaved);
        }
    }

    fn watch_command(&self, ticket: Result<Ticket, DriverError>) {
        let notifier = self.notifier.clone();
        self.runtime.spawn(async move {
            let outcome = match ticket {
                Ok(ticket) => ticket.outcome().await,
                Err(error) => Err(error),
            };
            match outcome {
                // A newer command did the work, or the end of the driver says it better.
                Ok(()) | Err(DriverError::Superseded | DriverError::Unavailable) => {}
                Err(DriverError::Busy | DriverError::Connection(_) | DriverError::Timeout) => {
                    notifier.report(Problem::CommandNotSent);
                }
            }
        });
    }

    fn watch_stop(&self, ticket: Ticket) {
        let notifier = self.notifier.clone();
        self.runtime.spawn(async move {
            if ticket.outcome().await.is_err() {
                notifier.report(Problem::StopNotSent);
            }
        });
    }

    /// Reports a turnout or a signal that does not confirm the command in time.
    fn watch_confirmation(&self, operation: Operation) {
        let problem = match operation {
            Operation::MoveThreeWay(left, right, position) => {
                let (left_position, right_position) = position.motors();
                self.watch_confirmation(Operation::MoveTurnout(left, left_position));
                return self.watch_confirmation(Operation::MoveTurnout(right, right_position));
            }
            Operation::MoveTurnout(id, position) => Problem::TurnoutNotConfirmed(id, position),
            Operation::SetSignal(id, aspect) => Problem::SignalNotConfirmed(id, aspect),
            Operation::ChangeDirection(..)
            | Operation::Drive(..)
            | Operation::Release
            | Operation::SetFunction(..)
            | Operation::StopAll => return,
        };
        let notifier = self.notifier.clone();
        let railway = Arc::clone(&self.railway);
        self.runtime.spawn(async move {
            sleep(CONFIRMATION_TIME).await;
            let is_waiting = {
                let railway = lock(&railway);
                let state = railway.state();
                match problem {
                    Problem::SignalNotConfirmed(id, aspect) => {
                        let signal = state.signal(id);
                        signal.is_waiting() && signal.commanded() == Some(aspect)
                    }
                    Problem::TurnoutNotConfirmed(id, position) => {
                        let turnout = state.turnout(id);
                        turnout.is_waiting() && turnout.commanded() == Some(position)
                    }
                    _ => false,
                }
            };
            if is_waiting {
                notifier.report(problem);
            }
        });
    }
}

async fn follow_events(mut events: EventReceiver, railway: &Mutex<Railway>, notifier: &Notifier) {
    while let Some(event) = events.recv().await {
        lock(railway).apply(&event);
        notifier.wake();
    }
}

/// Every change under the lock is complete when a thread panics, so the railway is still good.
fn lock(railway: &Mutex<Railway>) -> MutexGuard<'_, Railway> {
    railway.lock().unwrap_or_else(PoisonError::into_inner)
}
