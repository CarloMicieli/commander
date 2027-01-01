# Command Channel

The application sends normalized commands to a command station driver through a Tokio `mpsc` channel. The driver runs independently: it executes the commands, listens to the command station, and publishes what it observes through a second channel.

```mermaid
flowchart TD
    UI["UI (egui)"] -->|submit| COMMON["common"]
    COMMON -->|commands| COMMANDS["Tokio mpsc, bounded"]
    COMMON -->|emergency stop| EMERGENCY["Tokio mpsc, emergency stops only"]
    COMMON -->|stop of a locomotive| STOPS["Tokio mpsc, stops only"]
    COMMANDS --> DRIVER["DCC driver<br/>simulator or z21"]
    EMERGENCY -->|always first| DRIVER
    STOPS -->|before the commands| DRIVER
    DRIVER -->|events| EVENTS["Tokio mpsc"]
    EVENTS --> RECEIVER["common"]
    RECEIVER -->|latest state| STATE["Tokio watch"]
    STATE --> VIEW["UI (egui)"]
```

The design is an actor: **one task owns each command station connection**. It guarantees that:

1. An emergency stop goes ahead of everything queued. It waits at most for the message being sent, which is capped at 100 ms.
2. The stop of a single locomotive goes ahead of every queued command. It waits only for the message being sent and for other stops.
3. A command submitted before an emergency stop never runs after it. A speed submitted before the stop of its locomotive never runs after that stop.
4. Submitting a command never blocks an `egui` frame.
5. Only the latest pending speed of each locomotive is sent.
6. A busy command queue does not delay the events of the command station.
7. When the driver ends, for any reason, the application finds out.

[Section 7](#7-invariants) explains why each guarantee holds and what enforces it. [Section 8](#8-test-requirements) lists the tests that the implementation must have.

The types are divided between two crates, so that `common` depends on no other crate of the workspace:

| Crate | Contents |
|---|---|
| `common` | Addresses, speeds, commands, events, `AddressError` and `SpeedError` |
| `driver` | `DriverError`, the handle, the `CommandStation` trait and the actor |
| `simulator`, `z21` | One implementation of `CommandStation` each |
| `app` | Creation of the driver, supervision and shutdown |

When a service of `common` has to submit commands, `common` defines the trait that it needs and `app` connects it to the handle, as it does for the repositories.

## 1. Commands and events

`Speed`, `LocomotiveAddress` and `AccessoryAddress` cannot hold an invalid value. See [Addresses](addresses.md) for the address ranges.

```rust
/// The DCC address of a locomotive decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocomotiveAddress(u16);

impl LocomotiveAddress {
    pub const MAX: u16 = 10_239;

    /// # Errors
    /// Returns an error when `value` is outside `1..=10_239`.
    pub fn new(value: u16) -> Result<Self, AddressError> {
        match value {
            1..=Self::MAX => Ok(Self(value)),
            _ => Err(AddressError::OutOfRange(value)),
        }
    }
}

/// The DCC address of an accessory, such as a turnout or a signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AccessoryAddress(u16);

impl AccessoryAddress {
    pub const MAX: u16 = 2_044;

    /// # Errors
    /// Returns an error when `value` is outside `1..=2_044`.
    pub fn new(value: u16) -> Result<Self, AddressError> {
        match value {
            1..=Self::MAX => Ok(Self(value)),
            _ => Err(AddressError::OutOfRange(value)),
        }
    }
}

/// One of the two outputs that an accessory address controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccessoryOutput {
    First,
    Second,
}

/// A normalized speed, from `0.0` (stopped) to `1.0` (full speed).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Speed(f32);

impl Speed {
    pub const STOPPED: Self = Self(0.0);

    /// # Errors
    /// Returns an error when `value` is outside `0.0..=1.0` or is not a number.
    pub fn new(value: f32) -> Result<Self, SpeedError> {
        if (0.0..=1.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(SpeedError::OutOfRange(value))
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
    SetAccessory {
        address: AccessoryAddress,
        output: AccessoryOutput,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum DriverEvent {
    // The events of sensors are described in the Events document.
    AccessoryReported {
        address: AccessoryAddress,
        output: AccessoryOutput,
    },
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
- A `Drive` with `Speed::STOPPED` is the stop of a locomotive. `submit` recognizes it and gives it priority, so a caller cannot queue it by mistake either.
- `SetAccessory` and `AccessoryReported` name an address and an output, because a driver knows neither turnouts nor signals. `common` translates them, as described in [Turnouts](turnouts.md#6-turnout-inversion).
- `DecoderFunction` lists the functions that every supported command station can control. An invalid function number cannot be expressed.
- See [Events](events.md) for how `common` turns driver events into application events.

### How a speed reaches the motor

1. The throttle has 126 steps, and the application shows them as a percentage. `Speed` is the step divided by 126.
2. The driver of a real command station converts `Speed` to a DCC speed step: 126 of them in the 128-step mode. No driver does it yet, because only the simulator works.
3. The decoder converts the step to a voltage for the motor, with CV 2, 5 and 6 (start, maximum and middle voltage) or with the speed table of CV 67 to 94.

The application therefore does not know the speed in km/h: it depends on the decoder, the motor and the load. It would have to measure each locomotive first.

## 2. Errors

Each variant is a case that a caller handles differently. The errors carry data, and the UI chooses the localized message.

```rust
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AddressError {
    #[error("address {0} is out of range")]
    OutOfRange(u16),
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum SpeedError {
    #[error("speed {0} is out of range")]
    OutOfRange(f32),
}

#[derive(Debug, thiserror::Error)]
pub enum DriverError {
    /// The queue is full. The command was not accepted.
    #[error("the command queue is full")]
    Busy,
    /// A newer speed or a stop replaced the command.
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

/// The position of a request in the order of submission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Sequence(u64);

/// Numbers the requests of every handle.
#[derive(Debug, Default)]
struct SequenceCounter(AtomicU64);

impl SequenceCounter {
    fn next(&self) -> Sequence {
        Sequence(self.0.fetch_add(1, Ordering::SeqCst))
    }
}

struct CommandRequest {
    command: RailwayCommand,
    reply: Reply,
    sequence: Sequence,
}

struct EmergencyStopRequest {
    reply: Reply,
    sequence: Sequence,
}

struct StopRequest {
    address: LocomotiveAddress,
    /// Sent with the speed, so that the lights do not change ends.
    direction: Direction,
    reply: Reply,
    sequence: Sequence,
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
    emergency_stops: mpsc::UnboundedSender<EmergencyStopRequest>,
    sequences: Arc<SequenceCounter>,
    stops: mpsc::UnboundedSender<StopRequest>,
}

impl CommandStationHandle {
    /// Submits a command without waiting.
    ///
    /// A `Drive` with `Speed::STOPPED` does not enter the queue: see [`Self::stop`].
    ///
    /// # Errors
    /// Returns an error when the queue is full or the driver is not running.
    pub fn submit(&self, command: RailwayCommand) -> Result<Ticket, DriverError> {
        if let RailwayCommand::Drive { address, speed, direction } = &command
            && *speed == Speed::STOPPED
        {
            return self.stop(*address, *direction);
        }

        let (reply, outcome) = oneshot::channel();
        let sequence = self.sequences.next();

        self.commands
            .try_send(CommandRequest { command, reply, sequence })
            .map_err(|error| match error {
                mpsc::error::TrySendError::Full(_) => DriverError::Busy,
                mpsc::error::TrySendError::Closed(_) => DriverError::Unavailable,
            })?;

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
            .send(StopRequest { address, direction, reply, sequence })
            .map_err(|_| DriverError::Unavailable)?;

        Ok(Ticket(outcome))
    }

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

- `submit`, `stop` and `emergency_stop` are not `async`, so the UI can call them directly. Do not spawn a task for each command instead: tasks can run in any order, and "stop" could arrive before "half speed".
- Handle `Busy`. A control that ignores it shows a speed that the train does not have.
- To replace a command that is still waiting, submit a newer one. Giving up on a `Ticket` does not cancel anything.
- The channels of the stops are unbounded, so a stop is never refused because a queue is full.
- The emergency stops have a channel of their own, so they do not wait behind the stops of single locomotives.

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
use std::collections::{HashMap, VecDeque};
use std::time::Duration;

use tokio::time::{MissedTickBehavior, interval, timeout};

const KEEP_ALIVE_INTERVAL: Duration = Duration::from_secs(20);
const MAX_PENDING: usize = 100;
const SEND_TIMEOUT: Duration = Duration::from_millis(100);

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
            RailwayCommand::SetFunction { .. } | RailwayCommand::SetAccessory { .. } => None,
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
            speed: Speed::STOPPED,
            direction: request.direction,
        };
        let result = in_time(self.station.send(&command)).await;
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

1. **Emergency stops** come first. The same branch notices that every handle was dropped, so closing does not wait for the queue either.
2. **Stops of single locomotives** come next, before any queued command.
3. **Keep-alive** messages are rare, and skipping them would lose the connection.
4. **New commands** move to `pending`, where a newer speed can replace an older one.
5. **Events** come before sending, so a long queue does not hide a sensor.
6. **Sending** handles one command, then the loop starts again from the emergency stops.

## 6. Creating and starting the driver

The channels are created together, so they cannot be wired incorrectly.

```rust
pub type EventReceiver = mpsc::UnboundedReceiver<DriverEvent>;

const COMMAND_CAPACITY: usize = 100;

pub fn command_station<S: CommandStation>(
    station: S,
) -> (CommandStationHandle, DriverActor<S>, EventReceiver) {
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
| An emergency stop is never queued with the commands. | It is not a `RailwayCommand`, and has its own channel. | Types |
| The stop of a locomotive is never queued with the commands. | `submit` sends a `Drive` with `Speed::STOPPED` to the channel of the stops. | Tests |
| A stop is never refused because a queue is full. | The channels of the stops are unbounded. | Types |
| An emergency stop waits at most for one transmission. | The `biased` `select!` checks the emergency stops first, the actor sends one message at a time, and `SEND_TIMEOUT` limits each one. | Tests |
| The stop of a locomotive never waits for a queued command. | The `biased` `select!` checks the stops before the commands. | Tests |
| A command submitted before a stop that applies to it never runs after it. | Commands and stops take a number from the same counter. The actor records the number of each stop, and rejects a command with a lower one just before sending it. | Tests |
| Submitting never blocks. | `submit`, `stop` and `emergency_stop` are not `async`, and none waits for space in a queue. | Types; test with a full queue |
| Only the latest pending speed of a locomotive is sent. | `enqueue` keeps only the newest `Drive` for each address. | Tests |
| Only one task uses the connection. | The actor owns the `CommandStation`, and its operations take `&mut self`. | Types |
| Events arrive while commands are pending. | The actor checks for events before it sends each command. | Tests |
| Every `Ticket` gets an outcome. | The actor replies to each request. If it ends first, the reply is dropped and the outcome is `Unavailable`. | Tests |
| The end of the driver is visible. | The actor owns the only sender of the events, so the channel closes when it ends or panics. | Types; test with a panic |
| Closing leaves no train running. | When every handle is dropped, the actor discards the pending commands and sends an emergency stop. | Tests |

Some limits are deliberate:

- **Order.** Commands are sent in the order in which they were submitted, with one exception: a newer `Drive` takes the place in the queue of the one it replaces, so it can overtake a function submitted between the two. Stops overtake every command.
- **A stop can fail.** If the connection is lost or the transmission times out, no software can stop the trains. The `Ticket` of the stop returns the error, and the UI must show it. The commands that the stop replaces are discarded anyway.
- **Lost connections and panics.** The final stop is sent only when the application closes, because after a failure there may be no connection to send it on.

## 8. Test requirements

The tests use a fake `CommandStation` that records what it receives, and the paused clock of Tokio (`start_paused = true`). They never use real hardware and never wait for real time.

| Test | Expected result |
|---|---|
| `it_should_send_an_emergency_stop_before_everything_queued` | With a full queue, waiting stops and a transmission in progress, the emergency stop is the next message sent, within 100 ms. |
| `it_should_send_the_stop_of_a_locomotive_before_the_queued_commands` | With a full queue, submitting a `Drive` with `Speed::STOPPED` is accepted, and it is the next message sent. |
| `it_should_reject_the_older_speeds_of_a_stopped_locomotive` | They end with `Superseded` and are never sent. Its functions, its newer speeds and the other locomotives are not affected. |
| `it_should_reject_the_commands_submitted_before_an_emergency_stop` | They end with `Superseded` and are never sent. A command submitted after the emergency stop is sent. |
| `it_should_time_out_a_transmission_that_hangs` | The command ends with `Timeout`, and the driver continues with the next one. |
| `it_should_refuse_a_command_when_the_queue_is_full` | `submit` returns `Busy` at once, and `stop` and `emergency_stop` still work. |
| `it_should_send_only_the_latest_speed_of_a_locomotive` | The older speeds end with `Superseded`. Other locomotives and functions are not affected. |
| `it_should_deliver_events_while_commands_are_pending` | An event waits at most for the transmission in progress. |
| `it_should_report_that_the_driver_panicked` | The event channel closes, and pending and new commands end with `Unavailable`. |
| `it_should_report_that_the_connection_is_lost` | `run` returns the error and the event channel closes. |
| `it_should_send_only_a_stop_when_closing` | With a full queue, dropping the handles discards every pending command and sends one emergency stop. |
| `it_should_reject_values_out_of_range` | The smallest and largest addresses and speeds are accepted. The first invalid values on each side, and a speed that is not a number, are rejected. |

Each concrete driver must also have tests for the contract of [section 4](#4-the-driver-contract), against a fake transport: `next_event` is cancel safe, a silent connection is detected, and a stop is understood after an interrupted transmission.

## 9. Design considerations

1. **Sent is not confirmed.** A successful outcome means that the driver transmitted the command. The state of the locomotive is known only when the command station reports it with an event.
2. **After an emergency stop**, new commands are accepted again. The application must wait for an explicit action of the user before it sends any.
3. **Events are not limited.** The actor must never wait for `common`, because a stop would wait too, and a lost sensor event would leave the wrong state. `common` must therefore only update its state when it receives an event, and do slow work elsewhere.
4. **The UI reads the latest state**, including the state of the connection, from a `watch` channel, as described in [Events](events.md). A view that opens late still sees the current state.

Use `mpsc` for commands, stops and driver events, `oneshot` for the outcome of a command, and `watch` for the state shown by the UI. Keep the protocol inside each concrete driver crate, and share only the commands, the events, the handle and the actor.
