use crate::channel::{CommandRequest, CommandStationHandle, EmergencyStopRequest, Sequence, StopRequest};
use crate::error::DriverError;
use crate::station::CommandStation;
use common::address::LocomotiveAddress;
use common::command::RailwayCommand;
use common::event::DriverEvent;
use common::speed::Speed;
use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{MissedTickBehavior, interval, timeout};

const COMMAND_CAPACITY: usize = 100;
const KEEP_ALIVE_INTERVAL: Duration = Duration::from_secs(20);
const MAX_PENDING: usize = 100;
const SEND_TIMEOUT: Duration = Duration::from_millis(100);

/// Receives the events of a driver. It closes when the driver ends, for any reason.
pub type EventReceiver = mpsc::UnboundedReceiver<DriverEvent>;

/// Creates the driver of `station`, with the handle that sends it commands and the events that it
/// publishes.
///
/// The driver does nothing until [`DriverActor::run`] is spawned.
pub fn command_station<S: CommandStation>(station: S) -> (CommandStationHandle, DriverActor<S>, EventReceiver) {
    let (command_sender, commands) = mpsc::channel(COMMAND_CAPACITY);
    let (emergency_stop_sender, emergency_stops) = mpsc::unbounded_channel();
    let (event_sender, events) = mpsc::unbounded_channel();
    let (stop_sender, stops) = mpsc::unbounded_channel();

    let handle = CommandStationHandle {
        commands: command_sender,
        emergency_stops: emergency_stop_sender,
        sequences: Arc::default(),
        stops: stop_sender,
    };
    let actor = DriverActor {
        commands,
        emergency_stops,
        events: event_sender,
        last_emergency_stop: None,
        last_stops: HashMap::new(),
        pending: VecDeque::new(),
        station,
        stops,
    };

    (handle, actor, events)
}

/// Owns the connection to a command station: nothing else uses it.
pub struct DriverActor<S> {
    commands: mpsc::Receiver<CommandRequest>,
    emergency_stops: mpsc::UnboundedReceiver<EmergencyStopRequest>,
    events: mpsc::UnboundedSender<DriverEvent>,
    /// The latest emergency stop.
    last_emergency_stop: Option<Sequence>,
    /// The latest stop of each locomotive.
    last_stops: HashMap<LocomotiveAddress, Sequence>,
    pending: VecDeque<CommandRequest>,
    station: S,
    stops: mpsc::UnboundedReceiver<StopRequest>,
}

impl<S: CommandStation> DriverActor<S> {
    /// Runs until every handle is dropped or the connection fails.
    ///
    /// # Errors
    /// Returns an error when the connection to the command station fails.
    pub async fn run(mut self) -> Result<(), DriverError> {
        let mut keep_alive = interval(KEEP_ALIVE_INTERVAL);
        keep_alive.set_missed_tick_behavior(MissedTickBehavior::Delay);

        loop {
            tokio::select! {
                // Checks the branches from top to bottom, so the stops always come first.
                biased;

                stop = self.emergency_stops.recv() => match stop {
                    Some(request) => self.send_emergency_stop(request).await,
                    // Every handle was dropped.
                    None => break,
                },
                Some(request) = self.stops.recv() => self.send_stop(request).await,
                _ = keep_alive.tick() => in_time(self.station.keep_alive()).await?,
                Some(request) = self.commands.recv(), if self.pending.len() < MAX_PENDING => {
                    self.enqueue(request);
                }
                event = self.station.next_event() => {
                    // Fails only while the application is closing.
                    let _ = self.events.send(event?);
                }
                // Always ready, so it must stay last: the branches below it would never run.
                () = std::future::ready(()), if !self.pending.is_empty() => {
                    self.send_next().await;
                }
            }
        }

        // The application is closing: drop the pending commands and leave no train running.
        in_time(self.station.send_stop()).await
    }

    /// Adds a command, keeping only the newest pending speed of each locomotive.
    fn enqueue(&mut self, request: CommandRequest) {
        let same_drive = self
            .pending
            .iter_mut()
            .find(|pending| is_same_drive(&pending.command, &request.command));

        match same_drive {
            Some(pending) => {
                let older = if pending.sequence < request.sequence {
                    std::mem::replace(pending, request)
                } else {
                    request
                };
                let _ = older.reply.send(Err(DriverError::Superseded));
            }
            None => self.pending.push_back(request),
        }
    }

    /// Whether a stop was requested after the command.
    fn is_outdated(&self, request: &CommandRequest) -> bool {
        let last_stop = match &request.command {
            RailwayCommand::Drive { address, .. } => self.last_stops.get(address).copied(),
            RailwayCommand::SetAccessory { .. } | RailwayCommand::SetFunction { .. } => None,
        };

        last_stop
            .max(self.last_emergency_stop)
            .is_some_and(|stop| request.sequence < stop)
    }

    async fn send_emergency_stop(&mut self, request: EmergencyStopRequest) {
        // Before sending: the older commands must not run even if the transmission fails.
        self.last_emergency_stop = self.last_emergency_stop.max(Some(request.sequence));

        let result = in_time(self.station.send_stop()).await;
        let _ = request.reply.send(result);
    }

    async fn send_next(&mut self) {
        let Some(request) = self.pending.pop_front() else {
            return;
        };

        let result = if self.is_outdated(&request) {
            Err(DriverError::Superseded)
        } else {
            in_time(self.station.send(&request.command)).await
        };
        let _ = request.reply.send(result);
    }

    async fn send_stop(&mut self, request: StopRequest) {
        // Before sending, as for the emergency stop.
        self.last_stops
            .entry(request.address)
            .and_modify(|last| *last = request.sequence.max(*last))
            .or_insert(request.sequence);

        let command = RailwayCommand::Drive {
            address: request.address,
            direction: request.direction,
            speed: Speed::STOPPED,
        };
        let result = in_time(self.station.send(&command)).await;
        let _ = request.reply.send(result);
    }
}

fn is_same_drive(first: &RailwayCommand, second: &RailwayCommand) -> bool {
    matches!(
        (first, second),
        (
            RailwayCommand::Drive { address: first, .. },
            RailwayCommand::Drive { address: second, .. },
        ) if first == second
    )
}

async fn in_time(operation: impl Future<Output = Result<(), DriverError>>) -> Result<(), DriverError> {
    timeout(SEND_TIMEOUT, operation)
        .await
        .unwrap_or(Err(DriverError::Timeout))
}
