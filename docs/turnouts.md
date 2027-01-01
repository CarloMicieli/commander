# Turnouts

## 1. Introduction

A turnout (also commonly called a points switch or switch) is a track mechanism that allows a train to move from one track to another.

In a DCC-controlled model railway, turnouts are typically operated by accessory decoders connected to the DCC system. Depending on the hardware, a turnout may be operated using:

- A solenoid motor.
- A twin-coil actuator.
- A slow-motion motor.
- A servo motor.
- An integrated turnout decoder.
- An external relay or other switching device.

The application provides a common interface for controlling these different types of devices.

A turnout has two possible physical positions:

- **Closed:** The turnout is aligned for the normal or straight route.
- **Thrown:** The turnout is aligned for the diverging route.

The terminology is conventional in model railway control systems. The actual physical direction of movement depends on how the turnout is installed.

### 1.1 Turnouts as software objects

In the application, a turnout is represented by a software object.

This object provides an abstraction between the railway layout and the underlying hardware.

For example, a turnout might be controlled through:

- A DCC accessory decoder.
- A digital input/output module.
- A feedback module.
- A software simulation.

The application should not need to know the implementation details of the hardware to operate a turnout.

Instead, it communicates with the turnout through a common interface.

This also makes it possible to support different hardware manufacturers and communication protocols without changing the higher-level railway control logic.

---

## 2. Turnout Properties

Each turnout has a number of properties that define its identity, hardware configuration and behaviour.

The following properties are recommended.

| Property | Description |
|---|---|
| ID | Unique internal identifier of the turnout. |
| Name | Human-readable name. |
| Description | Optional description of the turnout. |
| System | Hardware connection associated with the turnout. |
| Address | DCC accessory address. |
| Feedback Mode | Method used to determine the physical state. |
| Inverted | Whether commands and feedback are inverted. |
| Automation | Automatic command retry configuration. |
| Closed Speed | Permitted speed through the turnout when closed. |
| Thrown Speed | Permitted speed through the turnout when thrown. |

Some properties are optional and depend on the capabilities of the hardware.

The commanded state, the feedback state and the locks change while the railway runs. They are not properties of the turnout, but part of the [runtime state](events.md#2-keep-dynamic-state-separate-from-the-layout-model).

### 2.1 System and Address

The System identifies the hardware connection responsible for controlling the turnout.

The Address identifies the turnout within that hardware system.

For example:

| Property | Example |
|---|---|
| System | DCC |
| Address | 12 |
| Name | Main Line - Platform 1 |

The combination of system and address identifies the physical hardware endpoint.

An internal database identifier should be used separately from the hardware address. This avoids coupling application-level references to a particular DCC implementation.

### 2.2 User Name

Every turnout should have a human-readable name.

Names should describe the location or purpose of the turnout rather than its hardware address.

Examples:

- Main Line - Platform 1
- Yard Entrance
- Station North Crossover
- Main Line - Loop Entrance

Names should be unique.

---

## 3. Turnout States

A turnout has two operational positions:

| State | Description |
|---|---|
| Closed | Normal route selected. |
| Thrown | Diverging route selected. |

However, a software-controlled turnout needs to distinguish between the state requested by the application and the state actually known to exist on the layout.

For this reason, two separate state properties should be maintained.

### 3.1 Commanded State

The Commanded State represents the last state requested by the application.

Possible values:

- Unknown
- Closed
- Thrown

For example, when the application sends a command to throw a turnout, its commanded state becomes Thrown.

This does not necessarily mean that the physical turnout has moved successfully.

### 3.2 Feedback State

The Feedback State represents the physical state of the turnout as understood by the application.

Possible values:

- Unknown
- Closed
- Thrown
- Inconsistent

The Inconsistent state indicates that the feedback information does not represent a valid, stable turnout position.

For example, a turnout with two position sensors might report both sensors as active. This indicates an invalid or unexpected condition.

### 3.3 Why two states are necessary

Consider the following situation:

1. The application commands a turnout to move to Thrown.
2. The DCC command is successfully transmitted.
3. The turnout motor fails to operate.
4. The physical turnout remains Closed.

The resulting states are:

| Property | State |
|---|---|
| Commanded State | Thrown |
| Feedback State | Closed |

Keeping these states separate allows the application to detect failed operations and report discrepancies.

**Important:** A successful DCC transmission does not guarantee successful physical operation.

---

## 4. Turnout Control

A turnout can be operated through the application or through external control devices.

Typical control sources include:

- Application user interface.
- Trackside pushbuttons.
- DCC throttles.
- Routes.
- Automation rules.
- Scripts.
- External control systems.

All commands should pass through a common turnout-control interface.

### 4.1 Throw

The Throw operation requests that the turnout move to its diverging position.

The application should:

1. Check whether the turnout is locked.
2. Update the commanded state.
3. Send the appropriate command to the hardware.
4. Wait for feedback if feedback is configured.
5. Update the known state when appropriate.

### 4.2 Close

The Close operation requests that the turnout move to its normal position.

The same processing rules apply as for Throw.

### 4.3 Toggle

A Toggle operation requests the opposite of the current commanded state.

For example:

- Closed becomes Thrown.
- Thrown becomes Closed.

A toggle operation should be treated carefully when the current state is Unknown or Inconsistent. In these situations, the application should not assume the physical position.

An explicit Throw or Close command is preferable.

---

## 5. Turnout Feedback

Feedback allows the application to determine whether a turnout has actually reached its requested position.

Without feedback, the application generally assumes that a turnout has moved successfully after sending the command.

With feedback, the application can monitor the physical device.

There are several possible feedback methods.

### 5.1 Direct

Direct is the simplest feedback method.

When the application sends a command, it immediately assumes that the turnout has reached the requested position.

For example:

1. Command Thrown.
2. Commanded State becomes Thrown.
3. Feedback State becomes Thrown.

No physical confirmation is received.

This is suitable for layouts where physical turnout feedback is not available.

### 5.2 One Sensor

One Sensor uses a single digital input to determine the turnout position.

The sensor might be connected to:

- A microswitch.
- A position detector.
- An accessory decoder feedback output.

The sensor states are interpreted as follows:

| Sensor State | Turnout Feedback |
|---|---|
| Active | Thrown |
| Inactive | Closed |
| Unknown | Unknown |
| Inconsistent | Inconsistent |

The sensor must be configured so that its active state corresponds to the Thrown position.

### 5.3 Two Sensors

Two Sensors use independent inputs to detect the two possible turnout positions.

Typically, one sensor detects the Closed position and the other detects the Thrown position.

| Sensor 1 | Sensor 2 | Feedback |
|---|---|---|
| Active | Inactive | Thrown |
| Inactive | Active | Closed |
| Inactive | Inactive | Inconsistent |
| Active | Active | Inconsistent |
| Unknown | Unknown | Unknown |
| Any other combination | | Inconsistent |

This method provides better information about the physical position of the turnout.

For example, when both sensors are inactive, the turnout may be moving between positions.

### 5.4 Delayed

Delayed feedback is a software-based approximation of physical feedback.

When a command is issued:

1. The commanded state is updated.
2. The feedback state becomes Inconsistent.
3. A configurable timer starts.
4. When the timer expires, the feedback state becomes the requested state.

For example, if the configured delay is four seconds:

| Time | Commanded | Feedback |
|---|---|---|
| Before command | Closed | Closed |
| Command issued | Thrown | Inconsistent |
| 4 seconds later | Thrown | Thrown |

This method is useful when the application needs to represent the time taken by a turnout motor to operate but no actual position feedback is available.

It is important to understand that Delayed feedback does not confirm successful physical operation.

### 5.5 Monitoring

Some DCC systems provide information about turnout operations performed outside the application.

For example, a turnout might be operated using a DCC throttle.

When monitoring is supported, the application can receive these messages and update the turnout state accordingly.

Monitoring capabilities depend on the DCC command station and communication protocol.

---

## 6. Turnout Inversion

Different turnout motors and accessory decoders may interpret commands differently.

For example, a DCC command intended to close a turnout might physically throw it instead.

The Inverted property allows the application to compensate for this behaviour.

When inversion is enabled:

| Application Command | Hardware Command |
|---|---|
| Closed | Thrown |
| Thrown | Closed |

Feedback interpretation must also be considered so that the application consistently represents the logical turnout position rather than the electrical state of the hardware.

Inversion should be implemented in one place, not scattered throughout the application.

That place is `common`. Drivers know only accessory addresses and outputs, so `common` applies the polarity of the turnout when it builds a `SetAccessory` command and when it receives an `AccessoryReported` event:

| Polarity | Closed | Thrown |
|---|---|---|
| Normal | Second output | First output |
| Inverted | First output | Second output |

---

## 7. Turnout Locking

A locked turnout cannot be moved by normal control operations.

Locking is particularly important for railway signalling and route management.

For example, when a train is travelling through a route, the turnouts associated with that route should not be changed until the train has safely passed.

### 7.1 Lock State

A turnout can be:

- Unlocked.
- Locked.

When locked, the application should reject commands that would change its position.

A command requesting the position in which the turnout is already locked may be accepted.

### 7.2 Lock Ownership

A turnout can be locked by different parts of the application.

For example:

- A route.
- A signalling system.
- An automation rule.
- An operator.
- A dispatcher function.

It is important to track lock ownership rather than maintaining only a single Boolean property.

Consider this situation:

1. Route A locks a turnout.
2. Route B also locks the same turnout.
3. Route A releases its lock.

The turnout must remain locked because Route B still holds a lock.

A suitable implementation would maintain a collection of lock owners.

The turnout is considered locked whenever at least one lock owner exists.

### 7.3 Hardware Locking

Some accessory decoders support hardware-level locking.

This can prevent local pushbuttons or external controllers from changing a turnout.

Hardware locking is manufacturer-specific and should be treated as an optional capability.

Software locking and hardware locking are separate concepts.

---

## 8. Turnout Automation and Retry

Sometimes a turnout does not move successfully when it receives its first command.

Possible causes include:

- Mechanical resistance.
- Poor electrical contact.
- Insufficient power.
- Decoder communication problems.
- Intermittent hardware failures.

The application can provide an automatic retry mechanism.

### 8.1 No Feedback Retry

The application repeats the turnout command a configured number of times.

For example:

- Initial command.
- Wait 500 milliseconds.
- Retry.
- Wait 500 milliseconds.
- Retry.

The application does not verify whether the turnout moved.

### 8.2 Sensor-Based Retry

When physical feedback is available, the application can repeat the command until the desired state is detected.

For example:

1. Send Throw command.
2. Wait for feedback.
3. If feedback is Thrown, stop.
4. If feedback is not Thrown, retry.
5. Stop when the maximum number of attempts is reached.

### 8.3 Retry Configuration

Recommended configuration parameters:

| Parameter | Description |
|---|---|
| Enabled | Enables or disables automatic retries. |
| Retry Mode | No Feedback or Sensor. |
| Maximum Attempts | Maximum number of commands. |
| Retry Interval | Time between attempts. |
| Feedback Timeout | Maximum time to wait for feedback. |

A retry limit is important to prevent endless command transmission.

---

## 9. Turnout Speeds

Turnouts can impose speed restrictions on trains travelling through them.

For example, a turnout may permit a higher speed when Closed and a lower speed when Thrown.

Two speed properties can be configured:

- Closed Speed.
- Thrown Speed.

These values can be used by route management, train control and signalling systems.

For example:

| Position | Permitted Speed |
|---|---:|
| Closed | 80 km/h |
| Thrown | 30 km/h |

The speed values should be interpreted consistently throughout the application.

A turnout should not directly control train speed. Instead, it should provide speed information to the train-control or route-management subsystem.

---

## 10. Turnout Management

The application should provide a dedicated interface for managing all configured turnouts.

A Turnout Table is a suitable approach.

The table should allow users to:

- View all configured turnouts.
- Add new turnouts.
- Edit turnout properties.
- Delete turnouts.
- View commanded and feedback states.
- Operate turnouts.
- Configure feedback.
- Configure automatic retries.
- Lock and unlock turnouts.

### 10.1 Suggested Turnout Table

| Name | Address | Commanded | Feedback | Locked |
|---|---:|---|---|---|
| Main Line 1 | 1 | Closed | Closed | No |
| Platform Entry | 2 | Thrown | Thrown | No |
| Yard Entrance | 3 | Thrown | Closed | No |
| Crossover | 4 | Closed | Unknown | Yes |

Different visual indicators should be used for the various states.

For example:

- Green: Closed.
- Yellow: Thrown.
- Grey: Unknown.
- Red: Inconsistent.

The table should make it easy to identify discrepancies between commanded and feedback states.

---

## 11. Persistence

Turnout configuration is stored in the SQLite database, with the other accessories. A layout document contains only the placement of the turnout on the diagram and its `TurnoutId`, as described in [Technical Architecture and Design](technical_design.md#63-layout-and-roster-separation).

The database stores:

- Internal identifier.
- Name and description.
- Hardware system.
- DCC address.
- Feedback configuration.
- Sensor assignments.
- Inversion.
- Retry configuration.
- Speed settings.

The commanded state, the feedback state and the locks are runtime state, and are not stored.

In particular, the application should not assume that a turnout remains in the same physical position after restarting.

Unless actual feedback is available, its physical state should initially be considered Unknown.

---

## 12. Recommended Software Architecture

The turnout domain model should be separate from the DCC communication layer.

A useful architecture has four components:

| Component | Responsibility |
|---|---|
| Turnout Model | Defines the turnout configuration and the runtime state. |
| Turnout Controller | Implements turnout operations and business rules. |
| DCC Interface | Sends and receives hardware commands. |
| Feedback Manager | Processes sensor and network feedback. |

This separation will make it considerably easier to add new DCC systems and accessory decoders in the future.

### 12.1 Suggested Rust Data Model

Here is a starting point for the domain model:

```rust
use std::collections::HashSet;

/// The internal identifier of a turnout, independent of its hardware address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TurnoutId(u64);

/// The hardware connection that controls a turnout.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SystemId(String);

/// The name that the user gives to a turnout. It is never blank.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TurnoutName(String);

impl TurnoutName {
    /// # Errors
    /// Returns an error when `value` is blank.
    pub fn new(value: &str) -> Result<Self, TurnoutError> {
        match value.trim() {
            "" => Err(TurnoutError::BlankName),
            name => Ok(Self(name.to_owned())),
        }
    }
}

/// A free text written by the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description(String);

/// The highest speed allowed on the prototype, in km/h.
///
/// Not to be confused with `Speed`, the normalized speed of a locomotive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SpeedLimit(u16);

impl SpeedLimit {
    /// # Errors
    /// Returns an error when `value` is zero.
    pub fn from_km_per_hour(value: u16) -> Result<Self, TurnoutError> {
        match value {
            0 => Err(TurnoutError::ZeroSpeedLimit),
            _ => Ok(Self(value)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TurnoutError {
    #[error("the name of a turnout is blank")]
    BlankName,
    #[error("the speed limit of a turnout is zero")]
    ZeroSpeedLimit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnoutPosition {
    Closed,
    Thrown,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TurnoutFeedback {
    #[default]
    Unknown,
    Closed,
    Thrown,
    Inconsistent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackMode {
    Direct,
    OneSensor,
    TwoSensors,
    Delayed,
    Monitoring,
}

/// How the positions of a turnout correspond to the outputs of its address.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Polarity {
    #[default]
    Normal,
    Inverted,
}

impl Polarity {
    /// The output that moves the turnout to `position`.
    pub fn output_for(self, position: TurnoutPosition) -> AccessoryOutput {
        match (self, position) {
            (Self::Normal, TurnoutPosition::Closed) | (Self::Inverted, TurnoutPosition::Thrown) => {
                AccessoryOutput::Second
            }
            (Self::Normal, TurnoutPosition::Thrown) | (Self::Inverted, TurnoutPosition::Closed) => {
                AccessoryOutput::First
            }
        }
    }
}

/// The configuration of a turnout.
#[derive(Debug, Clone)]
pub struct Turnout {
    address: AccessoryAddress,
    closed_speed: Option<SpeedLimit>,
    description: Option<Description>,
    feedback_mode: FeedbackMode,
    id: TurnoutId,
    name: TurnoutName,
    polarity: Polarity,
    system_id: SystemId,
    thrown_speed: Option<SpeedLimit>,
}

/// The part of the application that holds a lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LockOwner {
    Automation(AutomationRuleId),
    Dispatcher,
    Operator,
    Route(RouteId),
    Signalling,
}

/// The runtime state of a turnout.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TurnoutState {
    /// The last position requested, or `None` when it is unknown.
    commanded: Option<TurnoutPosition>,
    feedback: TurnoutFeedback,
    locks: HashSet<LockOwner>,
}

impl TurnoutState {
    pub fn is_locked(&self) -> bool {
        !self.locks.is_empty()
    }
}
```

`AccessoryAddress` and `AccessoryOutput` are defined in [Command Channel](command_channel.md#1-commands-and-events). Turnouts and signals use the same type, because they share one range of [addresses](addresses.md). `RouteId` and `AutomationRuleId` are identifiers like `TurnoutId`.

This is deliberately a starting point rather than a complete implementation.

For example, retry settings and sensor assignments would be better represented by dedicated configuration structures.

---

## 13. Important Design Considerations

There are several aspects worth considering before implementing the turnout subsystem.

### 13.1 Logical versus physical position

The application should always work with logical positions: Closed and Thrown.

`common` translates them to accessory outputs, as described in [section 6](#6-turnout-inversion). The driver translates the outputs to the protocol of the command station.

This prevents individual decoder implementations from leaking into the rest of the application.

### 13.2 Asynchronous operation

DCC commands are not necessarily executed immediately.

A turnout operation should therefore be asynchronous.

The application should distinguish between:

- Command accepted.
- Command transmitted.
- Movement detected.
- Movement completed.
- Movement failed or timed out.

This distinction is particularly important when implementing feedback and retry automation.

### 13.3 Command source

Every turnout command should ideally record its origin.

For example:

```rust
pub enum CommandSource {
    User,
    Route,
    Signal,
    Automation,
    External,
}
```

This will be useful when debugging automation and implementing turnout locking.

### 13.4 Startup behaviour

At application startup, the physical position of a turnout may not be known.

The application should therefore initialise its feedback state to Unknown unless it can obtain actual feedback.

An optional startup procedure could request that all turnouts be moved to a predefined position, but this should be an explicit configuration because moving turnouts during startup can be dangerous if trains are present.
