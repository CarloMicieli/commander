# Railway Signalling – Domain Model and Terminology

## 1. Introduction

Railway signalling is the system used to regulate the movement of trains and communicate operational instructions to train drivers.

In a model railway, signals can range from simple red/green lights to sophisticated implementations reproducing the signalling rules of a particular railway administration.

The application should support both approaches.

The signalling domain should not be tied to a particular signalling system, railway administration, country, signal manufacturer or DCC command station.

The terminology should follow established railway signalling conventions wherever possible.

## 2. Signalling terminology

Understanding the distinction between several fundamental terms is essential.

### 2.1 Signal

A **Signal** is a device or indication used to communicate instructions to a train driver.

A signal can be implemented using different technologies:

- Colour light signals.
- Semaphore signals.
- Position light signals.
- Colour-position light signals.
- Mechanical indicators.
- Signs and boards.

In the application, a `Signal` represents the logical railway signalling entity.

It is responsible for communicating a railway signalling instruction, independently of the physical technology used to display it.

A signal may consist of one or more Signal Heads.

### 2.2 Signal Head

A **Signal Head** is an individual signalling unit that displays a visual indication.

Depending on the signalling technology, a signal head may contain:

- One or more lamps.
- Coloured lenses.
- A mechanical semaphore arm.
- Position lights.
- Other visual indicators.

A signal can have multiple signal heads mounted vertically or horizontally.

For example, a conventional three-head colour light signal has three signal heads:

- Upper head.
- Middle head.
- Lower head.

Each head can display an individual Appearance.

A signal head is a physical or logical component of a Signal.

### 2.3 Appearance

An **Appearance** describes the visual state of an individual Signal Head.

Examples include:

- Red.
- Yellow.
- Green.
- Lunar.
- White.
- Flashing Red.
- Flashing Yellow.
- Semaphore Horizontal.
- Semaphore Diagonal.
- Semaphore Vertical.
- Dark.

An Appearance describes what the signal head physically displays.

It does not describe what the train driver is instructed to do.

The available appearances depend on the signalling technology and the particular signal head.

### 2.4 Light

A **Light** is an individual light source within a Signal Head.

A signal head can contain one or more lights.

For example:

- A conventional colour light signal may have three separate lights: red, yellow and green.
- A searchlight signal may have one light source capable of displaying different colours.
- A position light signal may use multiple white lights to communicate an indication.

It is important not to confuse a Light with a Signal Head.

A signal head can contain multiple lights, and the same light source may display different colours.

### 2.5 Aspect

An **Aspect** describes the complete visual configuration displayed by a Signal.

An aspect is formed by combining the appearances of one or more signal heads.

For example:

| Signal Head | Appearance |
|---|---|
| Upper | Red |
| Lower | Red |

Together, these appearances form a particular Aspect.

Other examples include:

- Green.
- Yellow.
- Red.
- Red over Green.
- Yellow over Green.
- Flashing Yellow over Red.

The aspects available to a signal depend on its Signal Type and Signalling System.

An important distinction is that different physical signals can display different aspects while communicating exactly the same instruction.

For example, a Stop indication could be represented by:

- A single red light.
- Two red lights.
- A horizontal semaphore arm.
- A particular position light configuration.

These are different visual representations of the same railway instruction.

### 2.6 Indication

An **Indication** describes the operational meaning of a signal aspect.

It is the instruction communicated to the train driver.

Examples include:

- Stop.
- Proceed.
- Approach.
- Approach Medium.
- Restricting.
- Stop and Proceed.

An indication describes what the driver must do, rather than what the signal looks like.

Depending on the signalling system, an indication can communicate:

- Whether the train may proceed.
- The permitted speed.
- The speed required at the next signal.
- Whether the train must be prepared to stop.
- Whether a particular route is available.
- Whether additional operational restrictions apply.

An indication may be associated with a formal railway rule.

**Important distinction:**

| Concept | Meaning | Example |
|---|---|---|
| Appearance | What an individual signal head displays | Yellow |
| Aspect | What the complete signal displays | Yellow over Green |
| Indication | What the driver must do | Proceed prepared to reduce to medium speed |
| Aspect name | The conventional name of the aspect | Approach Medium |

The name of an aspect is not necessarily the same as its indication.

This distinction should be maintained throughout the application.

### 2.7 Signal Mast

A **Signal Mast** is the physical structure supporting one or more Signal Heads.

It is commonly used in North American signalling terminology.

In some contexts, the term Signal Mast is also used to refer to the complete signal assembly.

For the application, Signal and Signal Mast should not necessarily be treated as interchangeable concepts.

A useful distinction is:

- Signal: the logical signalling entity.
- Signal Mast: the physical structure supporting signal heads.

A dwarf signal is also a signal, even though it may not have a conventional mast.

The application should not require every signal to have a mast.

### 2.8 Marker

A **Marker** is a fixed visual component associated with a signal.

Examples include:

- Number plates.
- Junction indicators.
- Directional indicators.
- Route indicators.
- Speed indicators.

A marker can influence the interpretation of a signal or provide additional information.

For example, a number plate can distinguish between different types of Stop indications in certain North American signalling systems.

Markers should be considered separately from signal head appearances.

### 2.9 Signalling System

A **Signalling System** defines the signalling rules and conventions used by a particular railway administration or prototype.

It specifies:

- Available aspects.
- Aspect names.
- Aspect appearances.
- Indications.
- Operational rules.
- Signal types.
- Relationships between aspects and indications.

Examples include signalling systems based on:

- North American railroad rules.
- British signalling practice.
- German H/V signalling.
- French signalling.
- Other national or regional railway signalling conventions.

Different signalling systems may communicate the same indication using different aspects.

They may also use the same visual aspect to communicate different indications.

Consequently, an aspect must always be interpreted within the context of its Signalling System.

## 3. Signal architecture

The application should distinguish between the logical signalling model and the physical implementation.

A suggested conceptual hierarchy is:

    Signalling System
        |
        +-- Signal Type
        |      |
        |      +-- Aspect Definitions
        |      |      |
        |      |      +-- Aspect
        |      |             |
        |      |             +-- Signal Head Appearances
        |      |             +-- Indication
        |      |
        |      +-- Signal Head Definitions
        |
        +-- Signal
               |
               +-- Signal Heads
               |
               +-- Current Aspect (runtime state)
               |
               +-- Physical Output Mapping
                      |
                      +-- DCC Decoder Outputs

This separation is important.

The signalling system defines what a signal means and how it should look.

The physical output mapping defines how the application makes the actual model railway signal display that appearance.

The signalling logic determines which aspect should currently be displayed.

These responsibilities should remain independent.

## 4. Signal Types

A **Signal Type** defines the physical configuration and capabilities of a signal.

Examples include:

- Single-head colour light.
- Double-head colour light.
- Triple-head colour light.
- Single-head dwarf signal.
- Searchlight signal.
- Semaphore signal.
- Position light signal.

A Signal Type determines:

- The number of signal heads.
- The arrangement of signal heads.
- The capabilities of each signal head.
- Which aspects can be displayed.

A Signal Type belongs to a Signalling System or a signalling hardware definition.

It should not be confused with the operational role of a signal.

For example, Home Signal, Distant Signal and Block Signal describe signalling roles or functions, not necessarily physical signal types.

## 5. Signal aspects and indications

An aspect definition should contain at least:

- A unique identifier.
- A human-readable name.
- A description.
- The appearances of its signal heads.
- The indication it communicates.

For example:

**Aspect: Approach Medium**

| Property | Value |
|---|---|
| Name | Approach Medium |
| Upper head | Flashing Yellow |
| Middle head | Red |
| Lower head | Red |
| Indication | Proceed prepared to pass the next signal at Medium Speed |

The actual configuration and operational meaning must come from the selected signalling system.

The example above is illustrative; specific signal systems may use different configurations and rules.

### 5.1 Speed signalling

In a speed signalling system, signals communicate speed restrictions.

An indication can communicate:

- The permitted speed at the current signal.
- The permitted speed at the next signal.
- Whether the train must prepare to stop.

For example:

- Clear.
- Limited Clear.
- Medium Clear.
- Slow Clear.
- Approach Medium.
- Approach Slow.

The exact speed associated with Limited, Medium and Slow is defined by the relevant railway rules.

The application must not assume universal speed values.

### 5.2 Route signalling

In a route signalling system, signals primarily communicate which route is available.

For example:

- Main route.
- Diverging route.
- Particular junction route.

The permitted speed may be defined elsewhere, such as in the railway's operating rules or timetable.

The application should support both speed signalling and route signalling.

It should not assume that every aspect communicates a specific speed.

## 6. Signal roles

A signal can have a particular operational role based on its location and purpose.

Examples include:

| Role | Description |
|---|---|
| Home Signal | Controls entry into an area or interlocking |
| Distant Signal | Provides advance information about a subsequent signal |
| Block Signal | Controls entry into a block |
| Intermediate Signal | Controls movement between other signalling locations |
| Exit Signal | Controls departure from a station or area |
| Starting Signal | Controls departure from a section of track |
| Shunting Signal | Governs shunting movements |
| Calling-on Signal | Permits a restricted movement under specific conditions |

These roles should be modelled independently of Signal Type.

A single-head colour light signal could be a Block Signal or a Distant Signal, depending on its location and function.

The exact terminology varies between railway administrations.

## 7. Physical signal representation

A signal's logical state must be independent of its physical implementation.

For example, the application may determine that a signal must display Approach.

The actual physical representation could be:

- A single flashing yellow light.
- Yellow over red.
- A particular semaphore position.

The application should not need to understand the electrical details of these implementations when calculating signalling logic.

Instead, the signalling system resolves the logical aspect into the required signal head appearances.

The hardware layer then translates those appearances into DCC commands.

## 8. Signal logic

Signal logic determines which aspect a signal should display.

It may consider:

- Track occupancy.
- Block occupancy.
- Turnout positions.
- Route settings.
- Interlocking state.
- The aspects displayed by subsequent signals.
- Operational restrictions.
- Manual overrides.

For example, in a simplified Automatic Block Signalling implementation:

- A signal may display Clear when sufficient track ahead is available.
- It may display Approach when the next signal requires the train to stop.
- It may display Stop when the protected block cannot safely be entered.

This is only a simplified example.

Actual signalling rules depend on the selected Signalling System.

The signal logic should produce an Aspect. It should not directly control individual DCC outputs.

## 9. DCC integration

DCC is the communication mechanism used to control physical devices on the model railway.

The signalling domain should not depend directly on DCC.

A signal should be able to exist without any physical decoder attached.

For example, a signal might be:

- Used only for simulation.
- Displayed on a control panel.
- Used as an input to other signal logic.
- Connected to a physical DCC accessory decoder.

The DCC integration layer is responsible for translating physical signal appearances into decoder commands.

A decoder may support:

- Individual accessory outputs.
- Multiple signal aspects.
- Configurable lighting effects.
- Flashing outputs.

The application should support both individual output control and decoders that understand complete signal aspects.

## 10. Rust domain representation

The following is a suggested starting point for the Rust domain model.

The emphasis is on separating domain concepts and avoiding hardcoded assumptions about a particular signalling system.

### 10.1 Identifiers and names

Use dedicated types rather than passing strings throughout the application. Their fields are private, so that a value is created only through a constructor.

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignalId(String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignalHeadId(String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignalTypeId(String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AspectId(String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IndicationId(String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignallingSystemId(String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AppearanceId(String);
```

Names follow the same pattern, with one type for each concept: `SignalName`, `SignalHeadName`, `SignalTypeName`, `AspectName`, `AppearanceName`, `IndicationName` and `SignallingSystemName`. Their constructors reject a blank name. `Description` is shared with the [turnouts](turnouts.md#121-suggested-rust-data-model).

### 10.2 Appearance

An Appearance represents the visual state of an individual signal head.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Appearance {
    Red,
    Yellow,
    Green,
    Lunar,
    White,

    FlashingRed,
    FlashingYellow,
    FlashingGreen,

    SemaphoreHorizontal,
    SemaphoreDiagonal,
    SemaphoreVertical,

    Dark,
}
```

This enum provides a useful starting point.

However, appearances should ultimately be extensible because different signalling systems and hardware technologies may introduce additional appearances.

For example, a position light signal may require individual lamp positions rather than simple colour values.

A more flexible representation could therefore use:

```rust
pub struct AppearanceDefinition {
    pub id: AppearanceId,
    pub name: AppearanceName,
    pub description: Option<Description>,
}
```

The application can maintain predefined appearance definitions while allowing signalling systems to introduce additional ones.

### 10.3 Signal Head

A Signal Head represents an individual signalling unit.

```rust
pub struct SignalHead {
    pub id: SignalHeadId,
    pub name: SignalHeadName,
    pub position: HeadPosition,
}
```

The position connects the head to its definition in the [Signal Type](#106-signal-type), and must be unique within the signal.

The current appearance is not stored here, because it is runtime state. It follows from the aspect in `SignalState`: see [section 10.7](#107-signal).

In a production implementation, an appearance should probably reference an AppearanceDefinition rather than being limited to a Rust enum.

### 10.4 Aspect

An Aspect represents a complete visual configuration of a signal.

```rust
pub struct AspectDefinition {
    pub id: AspectId,
    pub name: AspectName,
    pub description: Option<Description>,

    pub appearances: Vec<HeadAppearance>,

    pub indication_id: IndicationId,
}

pub struct HeadAppearance {
    pub head: HeadPosition,
    pub appearance: Appearance,
}
```

This allows an aspect to describe the appearance of multiple signal heads. It names the heads by position, because the same aspect applies to every signal of the type.

For example:

```text
Aspect: Approach Medium

    Upper Head: Flashing Yellow
    Middle Head: Red
    Lower Head: Red

    Indication: Approach Medium
```

An important consideration is that the aspect definition belongs to a Signal Type or Signalling System, rather than to an individual physical signal.

### 10.5 Indication

An Indication represents the operational instruction communicated to the train driver.

```rust
pub struct Indication {
    pub id: IndicationId,
    pub name: IndicationName,
    pub description: Description,
}
```

The description should contain the actual operational meaning according to the selected signalling system.

Avoid implementing a universal enum such as:

```rust
enum Indication {
    Stop,
    Clear,
    Approach,
}
```

Although convenient initially, this approach assumes that all signalling systems share the same vocabulary and semantics.

A data-driven representation is more appropriate.

### 10.6 Signal Type

A Signal Type defines the physical configuration of a signal.

```rust
pub struct SignalType {
    pub id: SignalTypeId,
    pub name: SignalTypeName,
    pub head_definitions: Vec<SignalHeadDefinition>,
    pub aspects: Vec<AspectDefinition>,
}

pub struct SignalHeadDefinition {
    pub position: HeadPosition,
    pub supported_appearances: Vec<Appearance>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HeadPosition {
    Upper,
    Middle,
    Lower,
    Left,
    Right,
    Other(SignalHeadName),
}
```

The supported appearances describe what each signal head can physically display.

### 10.7 Signal

A Signal represents an individual logical signal installed on the layout.

```rust
pub struct Signal {
    pub id: SignalId,
    pub name: SignalName,

    pub signal_type_id: SignalTypeId,

    pub role: Option<SignalRole>,

    pub heads: Vec<SignalHead>,
}

/// The runtime state of a signal. An aspect is `None` when it is unknown.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SignalState {
    /// The aspect that the hardware reports, when it supports feedback.
    pub confirmed: Option<AspectId>,
    /// The aspect last sent to the hardware.
    pub commanded: Option<AspectId>,
    /// The aspect that the signalling logic asks for.
    pub desired: Option<AspectId>,
}
```

The signal references its Signal Type and contains its physical signal heads.

`SignalState` is separate from `Signal`, because it changes while the railway runs. It belongs to the [runtime state](events.md#2-keep-dynamic-state-separate-from-the-layout-model), and is not saved with the layout.

### 10.8 Signalling System

A Signalling System groups the definitions required to interpret signals.

```rust
pub struct SignallingSystem {
    pub id: SignallingSystemId,
    pub name: SignallingSystemName,
    pub description: Option<Description>,

    pub signal_types: Vec<SignalType>,
    pub indications: Vec<Indication>,
}
```

In a real implementation, these definitions would probably be stored independently and referenced by identifiers.

The important point is that the signalling system owns the definitions of valid aspects and their meanings.

### 10.9 Signal Role

```rust
pub enum SignalRole {
    Home,
    Distant,
    Block,
    Intermediate,
    Exit,
    Starting,
    Shunting,
    CallingOn,
}
```

This enum can be extended as additional operational roles are required.

It is independent of the physical Signal Type.

## 11. Recommended separation of responsibilities

The application should have four distinct layers.

### Domain layer

Contains:

- Signal.
- Signal Head.
- Signal Type.
- Aspect.
- Indication.
- Appearance.
- Signalling System.
- Signal Role.

This layer describes railway signalling concepts.

It should not contain DCC-specific implementation details.

### Signalling logic layer

Determines the appropriate aspect for each signal.

It evaluates:

- Block occupancy.
- Turnout positions.
- Routes.
- Interlocking conditions.
- Other signal aspects.
- Operational rules.

Its output is a desired Aspect.

### Hardware abstraction layer

Translates signal head appearances into hardware-specific commands.

It understands:

- Signal decoder capabilities.
- Output assignments.
- Lighting effects.
- Flashing behaviour.
- Hardware state.

### DCC layer

Communicates with the actual DCC command station and accessory decoders.

It is responsible for sending commands and receiving hardware feedback where supported.

## 12. Important design principles

The following principles should guide the implementation.

**1. An Aspect is not an Indication.**

An aspect describes what a signal displays. An indication describes what that display means operationally.

**2. An Appearance is not an Aspect.**

An appearance belongs to an individual signal head. An aspect describes the complete signal.

**3. A Signal is not a Signal Head.**

A signal can consist of multiple signal heads.

**4. A Signal Type is not a Signal Role.**

Signal Type describes physical configuration. Signal Role describes operational purpose.

**5. Signalling rules are system-specific.**

Never assume that an aspect has the same meaning across all railway administrations.

**6. Signalling logic must be independent of DCC.**

The logic determines the desired aspect. Hardware drivers implement it.

**7. Not every signal needs physical hardware.**

Virtual signals can be useful for simulation, control logic and advance signalling calculations.

**8. The absence of a signal indication must not be confused with Stop.**

An uninitialized, unknown, failed or dark signal is not necessarily equivalent to a valid Stop aspect. These conditions should be represented explicitly.

## 13. Future considerations

The initial domain model should leave room for several additional capabilities.

### Interlocking

An interlocking prevents conflicting train movements by ensuring that routes, turnouts and signals are configured safely.

### Routes

A Route represents a permitted path through the track network.

Signal aspects may depend on the availability and locking of a route.

### Blocks

A Block represents a section of track used for train detection and movement protection.

Signals frequently control access to blocks.

### Signal dependencies

A signal may depend on the aspect of one or more subsequent signals.

For example, a distant signal may communicate a restriction imposed by the next main signal.

### Signal indicators

Some signals have additional indicators for:

- Route selection.
- Junction direction.
- Speed restrictions.
- Train classification.
- Other operational information.

These should be modelled as additional signalling components rather than forcing everything into the concept of a Signal Head.

### Hardware feedback

`SignalState` distinguishes between:

- Desired Aspect.
- Commanded aspect.
- Confirmed aspect.

This is particularly important when a decoder supports feedback or when a signal hardware failure needs to be detected.
