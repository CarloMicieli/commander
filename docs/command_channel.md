# Command Channel

A command channel is a good fit for this architecture. The application core sends normalized commands to a driver through a Tokio `mpsc` channel. The driver runs independently, receives commands, executes them, and publishes resulting events through a second channel.

I would start with an actor-style design: **one task owns each command station connection**.

## 1. Shared command and event types

These belong in the `driver` crate.

```rust
use tokio::sync::oneshot;

#[derive(Debug, Clone)]
pub enum RailwayCommand {
    SetSpeed {
        locomotive_id: LocomotiveId,
        speed: f32, // Normalized: 0.0..=1.0
    },
    SetDirection {
        locomotive_id: LocomotiveId,
        direction: Direction,
    },
    SetFunction {
        locomotive_id: LocomotiveId,
        function: u8,
        enabled: bool,
    },
    EmergencyStop,
}

#[derive(Debug)]
pub enum DriverEvent {
    Connected,
    Disconnected,
    LocomotiveSpeedChanged {
        locomotive_id: LocomotiveId,
        speed: f32,
    },
    Error(String),
}

#[derive(Debug, Clone, Copy)]
pub enum Direction {
    Forward,
    Reverse,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LocomotiveId(pub String);
```

## 2. Command envelope and channel

The envelope carries the command and a response channel. This lets the caller know whether the driver accepted or failed to execute the command.

```rust
use tokio::sync::{mpsc, oneshot};

pub struct CommandRequest {
    pub command: RailwayCommand,
    pub response: oneshot::Sender<Result<(), DriverError>>,
}

pub type CommandSender = mpsc::Sender<CommandRequest>;
pub type CommandReceiver = mpsc::Receiver<CommandRequest>;

pub fn command_channel(
    capacity: usize,
) -> (CommandSender, CommandReceiver) {
    mpsc::channel(capacity)
}
```

The `oneshot` response is optional, but useful for commands where the application needs confirmation.

## 3. Sending a command from the application core

The core doesn't need to know whether the command station is a simulator or a Z21.

```rust
pub struct CommandStationHandle {
    sender: CommandSender,
}

impl CommandStationHandle {
    pub fn new(sender: CommandSender) -> Self {
        Self { sender }
    }

    pub async fn execute(
        &self,
        command: RailwayCommand,
    ) -> Result<(), DriverError> {
        let (response_tx, response_rx) = oneshot::channel();

        self.sender
            .send(CommandRequest {
                command,
                response: response_tx,
            })
            .await
            .map_err(|_| DriverError::Unavailable)?;

        response_rx
            .await
            .map_err(|_| DriverError::ResponseDropped)?
    }
}
```

For example:

```rust
command_station
    .execute(RailwayCommand::SetSpeed {
        locomotive_id: LocomotiveId("loco-001".into()),
        speed: 0.5,
    })
    .await?;
```

## 4. Driver actor

The driver owns the actual connection and processes commands.

```rust
pub async fn run_driver(
    mut receiver: CommandReceiver,
    event_sender: tokio::sync::broadcast::Sender<DriverEvent>,
) {
    while let Some(request) = receiver.recv().await {
        let result = match request.command {
            RailwayCommand::SetSpeed {
                locomotive_id,
                speed,
            } => {
                set_speed(locomotive_id, speed).await
            }

            RailwayCommand::SetDirection {
                locomotive_id,
                direction,
            } => {
                set_direction(locomotive_id, direction).await
            }

            RailwayCommand::SetFunction {
                locomotive_id,
                function,
                enabled,
            } => {
                set_function(locomotive_id, function, enabled).await
            }

            RailwayCommand::EmergencyStop => {
                emergency_stop().await
            }
        };

        let _ = request.response.send(result);
    }
}
```

The functions shown here represent driver-specific operations. For the simulator, they update simulated state; for the Z21 driver, they encode and transmit the appropriate protocol messages.

## 5. Creating and starting the driver

The application acts as the composition root. It creates the channels and starts the driver task.

```rust
let (command_tx, command_rx) = command_channel(100);

let (event_tx, _) =
    tokio::sync::broadcast::channel(100);

let command_station =
    CommandStationHandle::new(command_tx);

tokio::spawn(run_driver(command_rx, event_tx.clone()));
```

The application retains `command_station` and passes it to the core. The driver task retains ownership of the receiver and connection.

## 6. Suggested architecture

```text
                 Application Core
                        |
                        | RailwayCommand
                        v
                CommandStationHandle
                        |
                        | mpsc channel
                        v
                 +-------------+
                 | Driver Actor|
                 +-------------+
                        |
              +---------+---------+
              |                   |
              v                   v
          Simulator              Z21
              |                   |
              +---------+---------+
                        |
                        | DriverEvent
                        v
                 Event Channel
                        |
                        v
                 Application Core
                        |
                        v
                    UI (egui)
```

### A few design considerations

1. **Use bounded channels.** A capacity such as 100 prevents unlimited command accumulation if a driver becomes slow or disconnected.
2. **Don't block the UI.** The UI should submit commands through application services without waiting synchronously for network operations. The core can manage asynchronous execution and report results later.
3. **Treat emergency stop specially.** It should not get stuck behind a large backlog of ordinary commands. Consider a separate high-priority channel or a priority-aware command queue.
4. **Separate command acceptance from physical confirmation.** A successful response may only mean the driver transmitted the command. A later event or feedback message may be needed to confirm the locomotive's actual state.
5. **Use `broadcast` carefully.** Tokio broadcast is suitable when multiple consumers need the same events, but slow consumers can lag and miss messages. For critical state updates, consider a state snapshot or a dedicated channel.

**My recommendation:** use `mpsc` for commands and `broadcast` for driver events initially. Keep the actor implementation inside each concrete driver crate, while exposing only the shared command/event types and handle interfaces through your application architecture.
