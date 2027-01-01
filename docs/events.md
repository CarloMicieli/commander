# Events 

We should separate **driver events**, **railway state updates**, and **layout presentation updates**. The key is that the driver should report what happened in railway terms; it should not know how the layout diagram is drawn.

For example, when a train passes a sensor, the Z21 driver reports a sensor event. The application core updates its railway state, and the layout view receives a notification to redraw the affected element.

The flow would be:

```text
Z21 / Simulator
      |
      | DriverEvent
      v
Application Core
      |
      | Update railway state
      v
Railway State Store
      |
      | StateChanged
      v
Layout Presentation
      |
      | Update affected visual elements
      v
egui redraw
```

This also allows the simulator and physical command station to update the same diagram using exactly the same application-level events.

## 1. Define two levels of events

We should avoid sending raw driver events directly to the layout view. Instead, use two event types.

**Driver events** describe what the command station or simulator observed:

```rust
pub enum DriverEvent {
    SensorActivated {
        address: SensorAddress,
    },
    SensorCleared {
        address: SensorAddress,
    },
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

/// The number of a sensor input, as the command station counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SensorAddress(u16);
```

`Speed`, `Direction` and the addresses of locomotives and accessories are defined in [Command Channel](command_channel.md#1-commands-and-events). There is no event for a lost connection: the driver ends, its event channel closes, and `common` reports the connection as lost.

**Application events** describe the resulting change in the railway domain:

```rust
pub enum RailwayEvent {
    TrackSectionOccupancyChanged {
        section_id: TrackSectionId,
        occupancy: Occupancy,
    },
    TurnoutStateChanged {
        turnout_id: TurnoutId,
        state: TurnoutState,
    },
    SignalStateChanged {
        signal_id: SignalId,
        state: SignalState,
    },
    LocomotiveStateChanged {
        locomotive_id: LocomotiveId,
        state: LocomotiveState,
    },
    EmergencyStopChanged {
        emergency_stop: EmergencyStop,
    },
    CommandStationConnectionChanged {
        connection: ConnectionState,
    },
}
```

The application core translates driver-specific observations into application-level events. For example, a sensor activation can cause a track section to become occupied. A driver knows only addresses, so the core also finds the `LocomotiveId`, `TurnoutId` or `SensorId` that uses the reported address.

## 2. Keep dynamic state separate from the layout model

The layout model in `common` should describe the physical and logical layout: track sections, sensors, turnouts, signals, and their positions.

It should not contain constantly changing runtime information such as whether a section is occupied.

We should keep that in a separate runtime state model:

```rust
use std::collections::HashMap;

#[derive(Default, Clone)]
pub struct LayoutRuntimeState {
    pub connection: ConnectionState,
    pub emergency_stop: EmergencyStop,
    pub locomotives: HashMap<LocomotiveId, LocomotiveState>,
    pub sections: HashMap<TrackSectionId, Occupancy>,
    pub signals: HashMap<SignalId, SignalState>,
    pub turnouts: HashMap<TurnoutId, TurnoutState>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    #[default]
    Disconnected,
    Connected,
}

/// While it is active, no command is sent until the user resumes operation.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum EmergencyStop {
    Active,
    #[default]
    Inactive,
}

/// The last speed and direction reported for a locomotive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocomotiveState {
    pub direction: Direction,
    pub speed: Speed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occupancy {
    Unknown,
    Clear,
    Occupied,
}
```

`TurnoutState` is defined in [Turnouts](turnouts.md#121-suggested-rust-data-model), and `SignalState` in [Railway Signalling](railway_signals.md#107-signal).

This distinction is important:

- `Layout`: where the track and equipment are.
- `LayoutRuntimeState`: what is happening on the railway right now.
- `LayoutView`: how both are presented visually.

Saving the layout does not require saving transient occupancy information.

## 3. Publish state changes to the UI

For the UI, we should initially use a Tokio `watch` channel containing the latest runtime state.

```rust
use std::sync::Arc;
use tokio::sync::watch;

pub type RuntimeState = Arc<LayoutRuntimeState>;

let (state_tx, state_rx) =
    watch::channel(RuntimeState::default());
```

Whenever the application core processes an event, it updates its state and publishes a new snapshot:

```rust
fn publish_state(
    state: &LayoutRuntimeState,
    sender: &watch::Sender<RuntimeState>,
) {
    sender.send_replace(Arc::new(state.clone()));
}
```

The UI receives the latest state:

```rust
pub struct LayoutView {
    runtime_state: watch::Receiver<RuntimeState>,
}

impl LayoutView {
    pub fn draw(&self, ui: &mut egui::Ui) {
        // Clones the `Arc`, so that drawing does not block the publisher.
        let state = Arc::clone(&self.runtime_state.borrow());

        // Draw the layout using the latest runtime state.
        // For example, change track-section colours based on occupancy.
    }
}
```

An idle `egui` application draws no frames, so the view cannot notice a new state by itself. A background task started by `app` asks for a new frame whenever the state changes:

```rust
pub async fn repaint_on_change(
    mut state: watch::Receiver<RuntimeState>,
    ctx: egui::Context,
) {
    // Ends when the publisher is dropped.
    while state.changed().await.is_ok() {
        ctx.request_repaint();
    }
}
```

The `watch` channel is particularly useful here because the UI generally needs the **latest state**, not every intermediate update. If several updates happen before a frame is rendered, it can simply display the newest snapshot.

## 4. How the updates travel

This is the separation we should implement between the driver, core, runtime state, and view:

```mermaid
sequenceDiagram
    participant Driver as Simulator / Z21
    participant Common as common
    participant State as watch channel
    participant Task as Repaint task (app)
    participant View as layout

    Driver->>Common: DriverEvent (mpsc)
    Common->>Common: Translate into a RailwayEvent
    Common->>Common: Update LayoutRuntimeState
    Common->>State: Publish a new snapshot
    State-->>Task: changed()
    Task->>View: request_repaint()
    View->>State: Read the latest snapshot
    View->>View: Draw the layout
```

The important point is that **both drivers produce the same application-level result**. The view doesn't need to know whether a sensor event came from real hardware or the simulator.

## 5. What about events that should not be lost?

There are two different communication needs:

| Requirement | Recommended mechanism |
|---|---|
| Latest occupancy and turnout state | `watch` |
| Notifications to multiple consumers | `broadcast` |
| Commands sent to a driver, and events received from it | `mpsc` |
| Request/response for a command | `oneshot` |

For example, if the UI misses an intermediate occupancy update, the latest snapshot still tells it the correct current state.

However, don't rely on `watch` for things that must be processed individually, such as:
- Recording operational history.
- Triggering automation rules.
- Detecting a sequence of sensor activations.
- Raising alarms.
- Recording command failures.

Those should be processed by the application core before publishing the latest state.

## 6. One important design decision: sensor-to-track mapping

The layout model should contain relationships such as:

```text
Sensor sensor-12
    |
    +---- belongs to ----> TrackSection section-4
```

When `SensorActivated` arrives, the core finds `sensor-12` from the address, resolves that relationship and updates `section-4`.

Eventually, you might have more sophisticated occupancy detection, where a section is considered occupied based on multiple sensors, block detectors, or locomotive tracking. That logic belongs in the core, not the view.

### Crate ownership

| Component | Responsibility |
|---|---|
| `common` | Static layout model, identifiers and event types, translate events and maintain runtime state |
| `driver` | Shared driver contract and channels |
| `simulator` / `z21` | Generate driver events |
| `layout` | Render static layout plus runtime state |
| `layout-editor` | Edit the static layout |
| `app` | Wire channels together and manage application lifecycle |

**One final recommendation:** keep the layout view and the layout editor as read-only consumers of runtime state. The editor should issue editing commands to modify the layout, but neither should independently decide whether a track section is occupied. This avoids mixing layout editing, railway control, and presentation logic.
