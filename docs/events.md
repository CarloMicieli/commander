# Events 

I would separate **driver events**, **railway state updates**, and **layout presentation updates**. The key is that the driver should report what happened in railway terms; it should not know how the layout diagram is drawn.

For example, when a train passes a sensor, the Z21 driver reports a sensor event. The application core updates its railway state, and the layout editor receives a notification to redraw the affected element.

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

I would not send raw driver events directly to the layout editor. Instead, use two event types.

**Driver events** describe what the command station or simulator observed:

```rust
pub enum DriverEvent {
    SensorActivated {
        sensor_id: SensorId,
    },
    SensorCleared {
        sensor_id: SensorId,
    },
    TurnoutPositionReported {
        turnout_id: TurnoutId,
        position: TurnoutPosition,
    },
    LocomotiveSpeedReported {
        locomotive_id: LocomotiveId,
        speed: f32,
    },
    ConnectionLost,
}
```

**Application events** describe the resulting change in the railway domain:

```rust
pub enum RailwayEvent {
    TrackSectionOccupancyChanged {
        section_id: TrackSectionId,
        occupancy: Occupancy,
    },
    TurnoutStateChanged {
        turnout_id: TurnoutId,
        position: TurnoutPosition,
    },
    LocomotiveStateChanged {
        locomotive_id: LocomotiveId,
        speed: f32,
    },
    CommandStationConnectionChanged {
        connected: bool,
    },
}
```

The application core translates driver-specific observations into application-level events. For example, a sensor activation can cause a track section to become occupied.

## 2. Keep dynamic state separate from the layout model

Your `layout` crate should describe the physical and logical layout: track sections, sensors, turnouts, signals, and their positions.

It should not contain constantly changing runtime information such as whether a section is occupied.

I would keep that in a separate runtime state model:

```rust
use std::collections::HashMap;

#[derive(Default, Clone)]
pub struct LayoutRuntimeState {
    pub sections: HashMap<TrackSectionId, Occupancy>,
    pub turnouts: HashMap<TurnoutId, TurnoutPosition>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occupancy {
    Unknown,
    Clear,
    Occupied,
}
```

This distinction is important:

- `Layout`: where the track and equipment are.
- `LayoutRuntimeState`: what is happening on the railway right now.
- `Layout editor`: how both are presented visually.

You can save the layout without saving transient occupancy information.

## 3. Publish state changes to the UI

For the UI, I would initially use a Tokio `watch` channel containing the latest runtime state.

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
pub struct LayoutEditor {
    runtime_state: watch::Receiver<RuntimeState>,
}

impl LayoutEditor {
    pub fn update(&mut self, ctx: &egui::Context) {
        if self.runtime_state.has_changed().unwrap_or(false) {
            let _ = self.runtime_state.borrow_and_update();

            // Request a redraw because the runtime state changed.
            ctx.request_repaint();
        }
    }

    pub fn draw(&self, ui: &mut egui::Ui) {
        let state = self.runtime_state.borrow();

        // Draw the layout using the latest runtime state.
        // For example, change track-section colours based on occupancy.
    }
}
```

The `watch` channel is particularly useful here because the UI generally needs the **latest state**, not every intermediate update. If several updates happen before a frame is rendered, it can simply display the newest snapshot.

## 4. How the updates travel

This is the separation I would implement between the driver, core, runtime state, and editor:







The important point is that **both drivers produce the same application-level result**. The editor doesn't need to know whether a sensor event came from real hardware or the simulator.

## 5. What about events that should not be lost?

There are two different communication needs:

| Requirement | Recommended mechanism |
|---|---|
| Latest occupancy and turnout state | `watch` |
| Notifications to multiple consumers | `broadcast` |
| Commands sent to a driver | `mpsc` |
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

When `SensorActivated(sensor-12)` arrives, the core resolves that relationship and updates `section-4`.

Eventually, you might have more sophisticated occupancy detection, where a section is considered occupied based on multiple sensors, block detectors, or locomotive tracking. That logic belongs in the core, not the editor.

### My recommended crate ownership

| Component | Responsibility |
|---|---|
| `driver` | Shared driver event types |
| `simulator` / `z21` | Generate driver events |
| `core` | Translate events and maintain runtime state |
| `layout` | Static layout model and IDs |
| `layout-editor` | Render static layout plus runtime state |
| `app` | Wire channels together and manage application lifecycle |

**One final recommendation:** keep the layout editor as a read-only consumer of runtime state. It should issue editing commands to modify the layout, but it should not independently decide whether a track section is occupied. This avoids mixing layout editing, railway control, and presentation logic.
