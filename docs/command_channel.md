# Command Channel

The application sends normalized commands to a command station driver through a Tokio `mpsc` channel. The driver runs independently: it executes the commands, listens to the command station, and publishes what it observes through a second channel.

```mermaid
flowchart TD
    UI["UI (egui)"] -->|submit| COMMON["common"]
    COMMON -->|commands| COMMANDS["Tokio mpsc, bounded"]
    COMMON -->|emergency stop| STOPS["Tokio mpsc, stops only"]
    COMMANDS --> DRIVER["DCC driver<br/>simulator or z21"]
    STOPS -->|always first| DRIVER
    DRIVER -->|events| EVENTS["Tokio mpsc"]
    EVENTS --> RECEIVER["common"]
    RECEIVER -->|latest state| STATE["Tokio watch"]
    STATE --> VIEW["UI (egui)"]
```

The design is an actor: **one task owns each command station connection**. It guarantees that:

1. An emergency stop goes ahead of everything queued. It waits at most for the message being sent, which is capped at 100 ms.
2. A command submitted before an emergency stop never runs after it.
3. Submitting a command never blocks an `egui` frame.
4. Only the latest pending speed of each locomotive is sent.
5. A busy command queue does not delay the events of the command station.
6. When the driver ends, for any reason, the application finds out.

[Section 7](#7-invariants) explains why each guarantee holds and what enforces it. [Section 8](#8-test-requirements) lists the tests that the implementation must have.

The types are divided between two crates, so that `common` depends on no other crate of the workspace:

| Crate | Contents |
|---|---|
| `common` | Addresses, speeds, commands, events and `CommandError` |
| `driver` | `DriverError`, the handle, the `CommandStation` trait and the actor |
| `simulator`, `z21` | One implementation of `CommandStation` each |
| `app` | Creation of the driver, supervision and shutdown |

When a service of `common` has to submit commands, `common` defines the trait that it needs and `app` connects it to the handle, as it does for the repositories.

## 1. Commands and events

`Speed` and `LocomotiveAddress` cannot hold an invalid value. See [Addresses](addresses.md) for the address range.

```rust
/// The DCC address of a locomotive decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocomotiveAddress(u16);

impl LocomotiveAddress {
    pub const MAX: u16 = 10_239;

    /// # Errors
    /// Returns an error when `value` is outside `1..=10_239`.
    pub fn new(value: u16) -> Result<Self, CommandError> {
        match value {
            1..=Self::MAX => Ok(Self(value)),
            _ => Err(CommandError::AddressOutOfRange(value)),
        }
    }
}

/// A normalized speed, from `0.0` (stopped) to `1.0` (full speed).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Speed(f32);

impl Speed {
    pub const STOPPED: Self = Self(0.0);

    /// # Errors
    /// Returns an error when `value` is outside `0.0..=1.0` or is not a number.
    pub fn new(value: f32) -> Result<Self, CommandError> {
        if (0.0..=1.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(CommandError::SpeedOutOfRange(value))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Reverse,
}

/// A function of a locomotive decoder, such as its lights or horn.
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DecoderFunction {
    F0, F1, F2, F3, F4, F5, F6, F7, F8, F9,
    F10, F11, F12, F13, F14, F15, F16, F17, F18, F19,
    F20, F21, F22, F23, F24, F25, F26, F27, F28,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionState {
    Off,
    On,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RailwayCommand {
    Drive {
        address: LocomotiveAddress,
        speed: Speed,
        direction: Direction,
    },
    SetFunction {
        address: LocomotiveAddress,
        function: DecoderFunction,
        state: FunctionState,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum DriverEvent {
    // The events of sensors and turnouts are described in the Events document.
    LocomotiveReported {
        address: LocomotiveAddress,
        speed: Speed,
        direction: Direction,
    },
    EmergencyStopReported,
}
```

- `Drive` carries speed and direction together, because the Z21 sends both in one message. With separate commands, a driver would have to guess the missing half.
- The emergency stop is not a `RailwayCommand`, so it cannot be put in the ordinary queue by mistake.
- `DecoderFunction` lists the functions that every supported command station can control. An invalid function number cannot be expressed.
- See [Events](events.md) for how `common` turns driver events into application events.

## 2. Errors

Each variant is a case that a caller handles differently. The errors carry data, and the UI chooses the localized message.

```rust
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum CommandError {
    #[error("locomotive address {0} is out of range")]
    AddressOutOfRange(u16),
    #[error("speed {0} is out of range")]
    SpeedOutOfRange(f32),
}

#[derive(Debug, thiserror::Error)]
pub enum DriverError {
    /// The queue is full. The command was not accepted.
    #[error("the command queue is full")]
    Busy,
    /// A newer speed or an emergency stop replaced the command.
    #[error("the command was superseded")]
    Superseded,
    /// The command station did not accept the message in time.
    #[error("the command station did not accept the message in time")]
    Timeout,
    /// The connection failed. The source is the error of the transport.
    #[error("the connection to the command station failed")]
    Connection(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// The driver is not running.
    #[error("the driver is not running")]
    Unavailable,
}
```

## 3. Sending commands

The caller does not need to know whether the command station is a simulator or a Z21.

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::sync::{mpsc, oneshot};

type Reply = oneshot::Sender<Result<(), DriverError>>;

struct CommandRequest {
    command: RailwayCommand,
    /// The number of emergency stops requested before this command.
    epoch: u64,
    reply: Reply,
}

/// The pending outcome of a command.
///
/// Dropping it does not cancel the command.
#[derive(Debug)]
pub struct Ticket(oneshot::Receiver<Result<(), DriverError>>);

impl Ticket {
    /// Waits until the command is sent to the command station or rejected.
    ///
    /// # Errors
    /// Returns an error when the command was not sent, or the driver ended.
    pub async fn outcome(self) -> Result<(), DriverError> {
        self.0.await.unwrap_or(Err(DriverError::Unavailable))
    }
}

#[derive(Debug, Clone)]
pub struct CommandStationHandle {
    commands: mpsc::Sender<CommandRequest>,
    epoch: Arc<AtomicU64>,
    stops: mpsc::UnboundedSender<Reply>,
}

impl CommandStationHandle {
    /// Queues a command without waiting.
    ///
    /// # Errors
    /// Returns an error when the queue is full or the driver is not running.
    pub fn submit(&self, command: RailwayCommand) -> Result<Ticket, DriverError> {
        let (reply, outcome) = oneshot::channel();
        let epoch = self.epoch.load(Ordering::SeqCst);

        self.commands
            .try_send(CommandRequest { command, epoch, reply })
            .map_err(|error| match error {
                mpsc::error::TrySendError::Full(_) => DriverError::Busy,
                mpsc::error::TrySendError::Closed(_) => DriverError::Unavailable,
            })?;

        Ok(Ticket(outcome))
    }

    /// Stops all trains, ahead of every queued command.
    ///
    /// # Errors
    /// Returns an error when the driver is not running.
    pub fn emergency_stop(&self) -> Result<Ticket, DriverError> {
        let (reply, outcome) = oneshot::channel();

        // Before sending: the commands submitted until now must not run after the stop.
        self.epoch.fetch_add(1, Ordering::SeqCst);
        self.stops
            .send(reply)
            .map_err(|_| DriverError::Unavailable)?;

        Ok(Ticket(outcome))
    }
}
```

For example:

```rust
let ticket = command_station.submit(RailwayCommand::Drive {
    address: LocomotiveAddress::new(3)?,
    speed: Speed::new(0.5)?,
    direction: Direction::Forward,
})?;

// In a background task, never in an egui frame.
ticket.outcome().await?;
```

- `submit` and `emergency_stop` are not `async`, so the UI can call them directly. Do not spawn a task for each command instead: tasks can run in any order, and "stop" could arrive before "half speed".
- Handle `Busy`. A control that ignores it shows a speed that the train does not have.
- To replace a command that is still waiting, submit a newer one. Giving up on a `Ticket` does not cancel anything.
- The channel of the stops is unbounded, so a stop is never refused because a queue is full.

## 4. The driver contract

Each concrete driver implements the operations of one command station. The simulator updates its simulated state; the Z21 driver encodes and transmits protocol messages.

```rust
use std::future::Future;

pub trait CommandStation: Send + 'static {
    /// Transmits a command, without waiting for the command station to answer.
    fn send(
        &mut self,
        command: &RailwayCommand,
    ) -> impl Future<Output = Result<(), DriverError>> + Send;

    /// Transmits an emergency stop for all trains.
    fn send_stop(&mut self) -> impl Future<Output = Result<(), DriverError>> + Send;

    /// Transmits the message that keeps the connection open, if the protocol has one.
    fn keep_alive(&mut self) -> impl Future<Output = Result<(), DriverError>> + Send;

    /// Waits for the next event of the command station.
    ///
    /// Must be cancel safe: the actor drops this future whenever it has other work.
    ///
    /// # Errors
    /// Returns an error only when the connection is lost, because the error ends the driver.
    fn next_event(&mut self) -> impl Future<Output = Result<DriverEvent, DriverError>> + Send;
}
```

- **Send without waiting for the answer.** The answer arrives later through `next_event`. A slow command station then delays neither the next command nor a stop.
- **Never block the thread.** `SEND_TIMEOUT` can only interrupt a future that yields. A blocking write would hold back a stop for as long as it lasts.
- **Detect a silent connection.** UDP does not report that the other side is gone. `next_event` must return an error when the command station stops answering the keep-alive messages.
- **Skip what is not understood.** A malformed or unknown message is logged and ignored. It is not a lost connection.
- **Survive a timeout.** The actor drops a transmission that takes too long. Over a serial connection this can leave a partial message, so the driver must make sure that the next one, which may be a stop, is still understood.

## 5. The driver actor

```rust
use std::collections::VecDeque;
use std::time::Duration;

use tokio::time::{MissedTickBehavior, interval, timeout};

const KEEP_ALIVE_INTERVAL: Duration = Duration::from_secs(20);
const MAX_PENDING: usize = 100;
const SEND_TIMEOUT: Duration = Duration::from_millis(100);

pub struct DriverActor<S> {
    commands: mpsc::Receiver<CommandRequest>,
    epoch: Arc<AtomicU64>,
    events: mpsc::UnboundedSender<DriverEvent>,
    pending: VecDeque<CommandRequest>,
    station: S,
    stops: mpsc::UnboundedReceiver<Reply>,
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
                // Checks the branches from top to bottom, so a stop always comes first.
                biased;

                stop = self.stops.recv() => match stop {
                    Some(reply) => {
                        let result = in_time(self.station.send_stop()).await;
                        let _ = reply.send(result);
                    }
                    // Every handle was dropped.
                    None => break,
                },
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

    /// Adds a command, replacing the pending speed of the same locomotive.
    fn enqueue(&mut self, request: CommandRequest) {
        let replaced = self
            .pending
            .iter_mut()
            .find(|pending| is_same_drive(&pending.command, &request.command));

        match replaced {
            Some(pending) => {
                let old = std::mem::replace(pending, request);
                let _ = old.reply.send(Err(DriverError::Superseded));
            }
            None => self.pending.push_back(request),
        }
    }

    async fn send_next(&mut self) {
        let Some(request) = self.pending.pop_front() else {
            return;
        };

        let result = if request.epoch == self.epoch.load(Ordering::SeqCst) {
            in_time(self.station.send(&request.command)).await
        } else {
            Err(DriverError::Superseded)
        };
        let _ = request.reply.send(result);
    }
}

fn is_same_drive(a: &RailwayCommand, b: &RailwayCommand) -> bool {
    matches!(
        (a, b),
        (
            RailwayCommand::Drive { address: a, .. },
            RailwayCommand::Drive { address: b, .. },
        ) if a == b
    )
}

async fn in_time(
    operation: impl Future<Output = Result<(), DriverError>>,
) -> Result<(), DriverError> {
    timeout(SEND_TIMEOUT, operation)
        .await
        .unwrap_or(Err(DriverError::Timeout))
}
```

The order of the branches is part of the design:

1. **Stops** come first. The same branch notices that every handle was dropped, so closing does not wait for the queue either.
2. **Keep-alive** messages are rare, and skipping them would lose the connection.
3. **New commands** move to `pending`, where a newer speed can replace an older one.
4. **Events** come before sending, so a long queue does not hide a sensor.
5. **Sending** handles one command, then the loop starts again from the stops.

## 6. Creating and starting the driver

The channels are created together, so they cannot be wired incorrectly.

```rust
pub type EventReceiver = mpsc::UnboundedReceiver<DriverEvent>;

const COMMAND_CAPACITY: usize = 100;

pub fn command_station<S: CommandStation>(
    station: S,
) -> (CommandStationHandle, DriverActor<S>, EventReceiver) {
    let (command_sender, commands) = mpsc::channel(COMMAND_CAPACITY);
    let (event_sender, events) = mpsc::unbounded_channel();
    let (stop_sender, stops) = mpsc::unbounded_channel();
    let epoch = Arc::new(AtomicU64::new(0));

    let handle = CommandStationHandle {
        commands: command_sender,
        epoch: Arc::clone(&epoch),
        stops: stop_sender,
    };
    let actor = DriverActor {
        commands,
        epoch,
        events: event_sender,
        pending: VecDeque::new(),
        station,
        stops,
    };

    (handle, actor, events)
}
```

`app` is the composition root. It connects to the command station and starts the actor on the Tokio runtime:

```rust
let (command_station, actor, mut events) = command_station(station);
let driver = runtime.spawn(actor.run());
```

The actor owns the only sender of the events. When it ends, even because of a panic, `events.recv()` returns `None`: `common` then reports the connection as lost. The result of `driver` tells why it ended, and must be logged. To reconnect, create a new driver.

When the application closes, drop every handle and wait for `driver` before the runtime shuts down. Otherwise the final stop may not be sent.

## 7. Invariants

| Invariant | Why it holds | Enforced by |
|---|---|---|
| Addresses, speeds and function numbers are valid. | Private fields with a validating constructor, and an enum for the functions. | Types; tests for the limits |
| A stop is never queued with the commands. | The stop is not a `RailwayCommand`, and has its own channel. | Types |
| A stop is never refused because a queue is full. | The channel of the stops is unbounded. | Types |
| A stop waits at most for one transmission. | The `biased` `select!` checks the stops first, the actor sends one message at a time, and `SEND_TIMEOUT` limits each one. | Tests |
| A command submitted before a stop never runs after it. | Each command records the epoch, and each stop increases it before it is queued. The actor rejects a command with an older epoch just before sending it. | Tests |
| Submitting never blocks. | `submit` and `emergency_stop` are not `async`, and neither waits for space in a queue. | Types; test with a full queue |
| Only the latest pending speed of a locomotive is sent. | `enqueue` replaces the pending `Drive` with the same address. | Tests |
| Only one task uses the connection. | The actor owns the `CommandStation`, and its operations take `&mut self`. | Types |
| Events arrive while commands are pending. | The actor checks for events before it sends each command. | Tests |
| Every `Ticket` gets an outcome. | The actor replies to each request. If it ends first, the reply is dropped and the outcome is `Unavailable`. | Tests |
| The end of the driver is visible. | The actor owns the only sender of the events, so the channel closes when it ends or panics. | Types; test with a panic |
| Closing leaves no train running. | When every handle is dropped, the actor discards the pending commands and sends a stop. | Tests |

Some limits are deliberate:

- **Order.** Commands are sent in the order in which they were submitted, with one exception: a newer `Drive` takes the place in the queue of the one it replaces, so it can overtake a function submitted between the two.
- **A stop can fail.** If the connection is lost or the transmission times out, no software can stop the trains. The `Ticket` of the stop returns the error, and the UI must show it. The commands submitted before the stop are discarded anyway.
- **Lost connections and panics.** The final stop is sent only when the application closes, because after a failure there may be no connection to send it on.

## 8. Test requirements

The tests use a fake `CommandStation` that records what it receives, and the paused clock of Tokio (`start_paused = true`). They never use real hardware and never wait for real time.

| Test | Expected result |
|---|---|
| `it_should_send_a_stop_before_the_queued_commands` | With a full queue and a transmission in progress, the stop is the next message sent, within 100 ms. |
| `it_should_reject_the_commands_submitted_before_a_stop` | They end with `Superseded` and are never sent. A command submitted after the stop is sent. |
| `it_should_time_out_a_transmission_that_hangs` | The command ends with `Timeout`, and the driver continues with the next one. |
| `it_should_refuse_a_command_when_the_queue_is_full` | `submit` returns `Busy` at once, and `emergency_stop` still works. |
| `it_should_send_only_the_latest_speed_of_a_locomotive` | The older speeds end with `Superseded`. Other locomotives and functions are not affected. |
| `it_should_deliver_events_while_commands_are_pending` | An event waits at most for the transmission in progress. |
| `it_should_report_that_the_driver_panicked` | The event channel closes, and pending and new commands end with `Unavailable`. |
| `it_should_report_that_the_connection_is_lost` | `run` returns the error and the event channel closes. |
| `it_should_send_only_a_stop_when_closing` | With a full queue, dropping the handles discards every pending command and sends one stop. |
| `it_should_reject_values_out_of_range` | The smallest and largest addresses and speeds are accepted. The first invalid values on each side, and a speed that is not a number, are rejected. |

Each concrete driver must also have tests for the contract of [section 4](#4-the-driver-contract), against a fake transport: `next_event` is cancel safe, a silent connection is detected, and a stop is understood after an interrupted transmission.

## 9. Design considerations

1. **Sent is not confirmed.** A successful outcome means that the driver transmitted the command. The state of the locomotive is known only when the command station reports it with an event.
2. **After an emergency stop**, new commands are accepted again. The application must wait for an explicit action of the user before it sends any.
3. **Events are not limited.** The actor must never wait for `common`, because a stop would wait too, and a lost sensor event would leave the wrong state. `common` must therefore only update its state when it receives an event, and do slow work elsewhere.
4. **The UI reads the latest state**, including the state of the connection, from a `watch` channel, as described in [Events](events.md). A view that opens late still sees the current state.

Use `mpsc` for commands, stops and driver events, `oneshot` for the outcome of a command, and `watch` for the state shown by the UI. Keep the protocol inside each concrete driver crate, and share only the commands, the events, the handle and the actor.
