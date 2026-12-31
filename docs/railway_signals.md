# Railway Signalling – Domain Model and Terminology

## 1. Introduction

Railway signalling is the system used to regulate the movement of trains and communicate operational instructions to train drivers.

In a model railway, signals can range from simple red/green lights to sophisticated implementations reproducing the signalling rules of a particular railway administration.

The application should support both approaches.

The signalling domain should not be tied to a particular signalling system, railway administration, country, signal manufacturer or DCC command station.

The purpose of this document is to establish:

- The terminology used throughout the application.
- The conceptual model of railway signals.
- How signals and their components should be represented.
- How signalling systems define valid signal aspects.
- How logical signals are translated into physical DCC outputs.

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

In the application, a Signal represents the logical railway signalling entity.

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

### 2.3 Light

A **Light** is an individual light source within a Signal Head.

A signal head can contain one or more lights.

For example:

- A conventional colour light signal may have three separate lights: red, yellow and green.
- A searchlight signal may have one light source capable of displaying different colours.
- A position light signal may use multiple white lights to communicate an indication.

It is important not to confuse a Light with a Signal Head.

A signal head can contain multiple lights, and the same light source may display different colours.

For the initial implementation, modelling individual lights may not be necessary. They can be considered part of the physical representation of a Signal Head.

### 2.4 Appearance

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
               +-- Current Aspect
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

### 10.1 Identifiers

Use dedicated identifier types rather than passing strings throughout the application.

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignalId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignalHeadId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignalTypeId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AspectId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IndicationId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignallingSystemId(pub String);
```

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
    pub id: String,
    pub name: String,
    pub description: Option<String>,
}
```

The application can maintain predefined appearance definitions while allowing signalling systems to introduce additional ones.

### 10.3 Signal Head

A Signal Head represents an individual signalling unit.

```rust
pub struct SignalHead {
    pub id: SignalHeadId,
    pub name: String,
    pub appearance: Option<Appearance>,
}
```

The current appearance is optional because the signal head may not have been initialized or its physical state may be unknown.

In a production implementation, the appearance should probably reference an AppearanceDefinition rather than being limited to a Rust enum.

### 10.4 Aspect

An Aspect represents a complete visual configuration of a signal.

```rust
pub struct AspectDefinition {
    pub id: AspectId,
    pub name: String,
    pub description: Option<String>,

    pub appearances: Vec<HeadAppearance>,

    pub indication_id: IndicationId,
}

pub struct HeadAppearance {
    pub head: SignalHeadId,
    pub appearance: Appearance,
}
```

This allows an aspect to describe the appearance of multiple signal heads.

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
    pub name: String,
    pub description: String,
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
    pub name: String,
    pub head_definitions: Vec<SignalHeadDefinition>,
    pub aspects: Vec<AspectDefinition>,
}

pub struct SignalHeadDefinition {
    pub position: HeadPosition,
    pub supported_appearances: Vec<Appearance>,
}

pub enum HeadPosition {
    Upper,
    Middle,
    Lower,
    Left,
    Right,
    Other(String),
}
```

The supported appearances describe what each signal head can physically display.

### 10.7 Signal

A Signal represents an individual logical signal installed on the layout.

```rust
pub struct Signal {
    pub id: SignalId,
    pub name: String,

    pub signal_type_id: SignalTypeId,

    pub role: Option<SignalRole>,

    pub head_ids: Vec<SignalHeadId>,

    pub current_aspect: Option<AspectId>,
}
```

The signal references its Signal Type and its physical signal heads.

Its current aspect represents the aspect the application intends the signal to display.

A separate runtime state should track what is actually displayed by the hardware.

### 10.8 Signalling System

A Signalling System groups the definitions required to interpret signals.

```rust
pub struct SignallingSystem {
    pub id: SignallingSystemId,
    pub name: String,
    pub description: Option<String>,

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

The application should eventually distinguish between:

- Desired Aspect.
- Commanded hardware state.
- Confirmed displayed state.

This is particularly important when a decoder supports feedback or when a signal hardware failure needs to be detected.

---

## 14. Conclusion

The proposed domain model is based on a fundamental distinction:

**A Signal communicates an Indication through an Aspect, which is physically represented by the Appearances of its Signal Heads.**

The Signalling System defines the relationship between these concepts.

The signalling logic determines which Aspect should be displayed.

The hardware abstraction layer translates that Aspect into physical outputs.

The DCC layer communicates with the hardware.

Keeping these concepts separate provides a flexible foundation for supporting different railway signalling systems, physical signal technologies and DCC hardware without coupling the railway domain to the implementation.



The key is to introduce an explicit distinction between **the railway signalling standard, the railway company's rules, and the meaning of an aspect**.

You should not assume that an aspect has a universal meaning just because it has a familiar name.

For example, `Approach Medium` in one railway company's rulebook might have a different operational meaning from `Approach Medium` in another company's rulebook. Even when the names and visual appearances are identical, the instructions to the driver may differ.

I would model this using three separate concepts:

1. **Signalling System** – defines the general signalling conventions and vocabulary.
2. **Operating Rules** – defines the rules adopted by a particular railway company.
3. **Aspect Definition** – defines the visual configuration and operational meaning of an aspect within those rules.

This also gives you a way to support historical signalling systems, where a railway company may have changed its rules over time.

## 1. Introduce a `SignallingProfile`

I would introduce a concept called `SignallingProfile`.

A profile represents a particular implementation of railway signalling rules, adopted by a railway company for a particular network, division or territory.

For example:

```text
SignallingProfile
│
├── Union Pacific
│   ├── Operating Rules 2024
│   └── Operating Rules 2025
│
├── BNSF
│   ├── Northern Region
│   └── Southern Region
│
├── British Railways
│   └── BR Standard Multiple Aspect Signalling
│
└── Deutsche Bahn
    └── Ks Signalling
```

There is an important nuance here: a railway company doesn't necessarily own or define an entire signalling system. It may adopt an industry standard and supplement it with its own operating rules.

For this reason, I would distinguish:

| Concept | Responsibility |
|---|---|
| Signalling System | Defines the technical signalling conventions |
| Rulebook | Defines operational rules |
| Railway Company | Identifies the railway undertaking or infrastructure operator |
| Signalling Profile | Combines the relevant conventions and rules for a particular implementation |

A profile could therefore reference a particular edition of a rulebook, together with company-specific amendments.

This is important because railway signalling is not always consistent even within the same company. Different divisions, territories and historical periods can have different rules. [paperzz.com](https://paperzz.com/doc/9103616/rail-signal-aspects?utm_source=chatgpt.com)

## 2. Separate Aspect Name from Aspect Definition

I would make another distinction in your domain model.

Consider the following:

**Aspect name:** Approach Medium

**Visual representation:**
- Upper head: Flashing Yellow
- Middle head: Red
- Lower head: Red

**Indication:**

Proceed, prepared to pass the next signal at Medium Speed.

The aspect name is essentially the railway's conventional name for that particular aspect.

It is not a globally unique identifier.

You could have:

| Railway | Aspect name | Visual representation | Indication |
|---|---|---|---|
| Railway A | Approach Medium | Flashing Yellow | Prepare for Medium Speed at next signal |
| Railway B | Approach Medium | Yellow over Red | Prepare for Medium Speed at next signal |
| Railway C | Approach Medium | Yellow over Green | Different operational instruction |

These should be three separate Aspect Definitions, even though their names are identical.

I would therefore give every aspect a unique identity within its Signalling Profile.

Do not use the aspect name as its identifier.

## 3. Model the indication as an operational instruction

This is where I would go a little further than your original model.

Instead of representing an indication as just a name and description, consider that it contains structured operational information.

For example:

```rust
pub struct Indication {
    pub id: IndicationId,
    pub name: String,
    pub description: String,

    pub instruction: OperationalInstruction,
}
```

An operational instruction could be:

```rust
pub struct OperationalInstruction {
    pub movement_authority: MovementAuthority,
    pub speed_instruction: Option<SpeedInstruction>,
    pub route_instruction: Option<RouteInstruction>,
}
```

With:

```rust
pub enum MovementAuthority {
    Stop,
    Proceed,
    ProceedRestricted,
}

pub struct SpeedInstruction {
    pub maximum_speed: Option<Speed>,
    pub required_speed_at_next_signal: Option<Speed>,
}

pub struct Speed {
    pub value: f64,
    pub unit: SpeedUnit,
}

pub enum SpeedUnit {
    KilometresPerHour,
    MilesPerHour,
}
```

This gives you a way to represent some of the operational meaning without relying entirely on free-form text.

For example:

```text
Approach Medium

Movement authority: Proceed
Current speed: No additional restriction
Next signal speed: Medium
```

However, there is an important caveat: this is a simplified representation.

Real railway instructions can include conditions that cannot be reduced to a simple speed value.

You may eventually need to represent:

- Prepare to stop at the next signal.
- Proceed on a diverging route.
- Proceed at restricted speed.
- Stop and proceed under specified conditions.
- Proceed subject to route-specific restrictions.

I would keep the structured instruction extensible and always preserve the original rulebook wording.

## 4. Proposed Rust domain model

Putting these concepts together, I would structure the domain approximately as follows.

### Railway company

```rust
pub struct RailwayCompany {
    pub id: RailwayCompanyId,
    pub name: String,
    pub country: String,
}
```

### Signalling profile

```rust
pub struct SignallingProfile {
    pub id: SignallingProfileId,
    pub name: String,

    pub railway_company: Option<RailwayCompanyId>,

    pub signalling_system: SignallingSystemId,
    pub rulebook: Option<RulebookReference>,

    pub aspects: Vec<AspectDefinition>,
    pub indications: Vec<Indication>,
}
```

### Rulebook reference

```rust
pub struct RulebookReference {
    pub title: String,
    pub edition: Option<String>,
    pub effective_from: Option<String>,
    pub effective_until: Option<String>,
}
```

In a more complete implementation, I'd also include territory, division and amendments.

### Aspect definition

```rust
pub struct AspectDefinition {
    pub id: AspectId,

    // Conventional name used by the railway.
    pub name: String,

    // Physical representation.
    pub appearances: Vec<HeadAppearance>,

    // Operational meaning.
    pub indication_id: IndicationId,

    // Reference to the applicable operating rule.
    pub rule_reference: Option<String>,

    pub description: Option<String>,
}
```

Notice that `indication_id` references an indication belonging to the profile.

This allows two profiles to define completely different meanings for aspects with identical names.

### Important: Don't over-normalise indications

There is one refinement I'd make to the model above.

You should not necessarily expect two railways to share an `Indication` just because their instructions sound similar.

For example, two railways might both have an indication called `Stop and Proceed`, but their rules regarding whether a train must actually stop could differ.

Keep the indications scoped to their respective profiles.

You can optionally introduce a separate concept for grouping semantically similar indications, but it should never replace the actual railway-specific definition.

---

## 5. Consider rule references as first-class domain concepts

Railway signalling is fundamentally rule-driven.

In North American practice, signal aspects and indications are often associated with numbered operating rules. These references can be essential when identifying precisely which interpretation applies. [paperzz.com](https://paperzz.com/doc/9103616/rail-signal-aspects?utm_source=chatgpt.com)

I'd eventually introduce:

```rust
pub struct OperatingRule {
    pub id: OperatingRuleId,
    pub number: String,
    pub title: String,
    pub text: String,
}
```

An aspect definition could then reference an `OperatingRuleId`.

This gives you traceability:

```text
Signalling Profile
    |
    +-- Aspect: Approach Medium
            |
            +-- Aspect Appearance
            |       Flashing Yellow over Red
            |
            +-- Indication
            |       Proceed prepared to reduce speed
            |
            +-- Operating Rule
                    Rule 9.1.x
```

You can also preserve the original rulebook wording rather than relying on your own interpretation.

---

## 6. One additional distinction: Aspect versus Signal Display

I'd consider introducing a `SignalDisplay` concept in the future.

Why?

Because the visual display isn't always determined by the main signal heads alone.

Consider a signal with:

- Two main signal heads.
- A route indicator.
- A number plate.
- A speed indicator.

The complete information presented to the driver might involve all these components.

A possible model:

```rust
pub struct SignalDisplay {
    pub aspect_id: AspectId,
    pub indicators: Vec<IndicatorDisplay>,
}
```

This is particularly useful when supporting British and European signalling, where supplementary indicators can play an important role.

For example, RSSB documentation distinguishes the technical display generated by signalling equipment from the aspect or indication conveyed in its operational context. [consultations.rssb.co.uk](https://consultations.rssb.co.uk/_entity/sharepointdocumentlocation/b2230406-7c9a-ee11-be37-000d3aba3d81/2ab10dab-d681-4911-b881-cc99413f07b6?file=04.+Draft+document+-+GKRT0057.pdf\&utm_source=chatgpt.com#page=12)

I wouldn't implement this complexity immediately, but I'd avoid designing the model in a way that prevents it.

---

## 7. My recommended final domain vocabulary

Here is the terminology I'd establish for your application.

| Term | Meaning |
|---|---|
| Railway Company | The railway undertaking or infrastructure operator |
| Signalling System | The technical signalling conventions |
| Rulebook | The operating rules governing train movements |
| Signalling Profile | A particular combination of signalling conventions and operating rules |
| Signal | A logical railway signalling entity |
| Signal Type | A physical configuration of a signal |
| Signal Head | An individual signalling unit |
| Appearance | The visual state of a signal head |
| Aspect | The complete visual configuration of a signal |
| Aspect Name | The conventional name assigned to an aspect |
| Aspect Definition | The definition of an aspect within a signalling profile |
| Indication | The operational instruction communicated to the driver |
| Operating Rule | The formal rule defining an operational requirement |
| Signal Role | The operational purpose of a signal |
| Signal Display | The complete visual information presented by a signal |

## 8. My overall architectural recommendation

I'd organise your Rust modules approximately like this:

```text
signalling/
│
├── domain/
│   ├── railway_company.rs
│   ├── signalling_system.rs
│   ├── signalling_profile.rs
│   ├── rulebook.rs
│   ├── operating_rule.rs
│   │
│   ├── signal.rs
│   ├── signal_type.rs
│   ├── signal_head.rs
│   ├── appearance.rs
│   │
│   ├── aspect.rs
│   ├── indication.rs
│   └── signal_role.rs
│
├── logic/
│   ├── signal_controller.rs
│   ├── aspect_calculator.rs
│   └── signal_dependencies.rs
│
└── infrastructure/
    ├── signal_decoder.rs
    └── dcc_signal_driver.rs
```

The most important relationship is:

```text
Railway Company
      |
      v
Signalling Profile
      |
      +---- Signalling System
      |
      +---- Rulebook / Operating Rules
      |
      +---- Aspect Definitions
                 |
                 +---- Aspect Name
                 |
                 +---- Appearances
                 |
                 +---- Indication
                           |
                           +---- Operational Instruction
                           |
                           +---- Operating Rule
```

**One final recommendation:** Make the `SignallingProfile` your configuration boundary.

When a user configures their layout, they select a signalling profile. All signals using that profile interpret their aspects according to its definitions.

This gives you a clean way to support multiple railway companies, historical rulebooks and regional variations without introducing railway-specific conditionals throughout your Rust code.

It also means that adding a new railway signalling system can largely be a matter of supplying new definitions rather than changing your application code.
