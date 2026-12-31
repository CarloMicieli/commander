# Technical Architecture and Design

## 1. Project Overview

**Commander** is a native desktop application written in Rust for managing, visualizing and controlling a DCC model railway layout.

The application provides facilities for:

- Designing and editing railway layouts.
- Managing rolling stock and locomotive decoder configurations.
- Managing DCC command stations and railway accessories.
- Controlling locomotives, turnouts, signals and other accessories.
- Monitoring command station connectivity and railway state.
- Simulating railway operations without physical hardware.

The application uses a modular architecture based on a Cargo workspace. Its components are separated according to their responsibilities: graphical interface, application logic, railway domain models, data persistence and hardware communication.

A fundamental architectural objective is to keep the application independent of the underlying command station hardware.

Different command station implementations must expose a common interface, allowing the application to work with physical devices or a simulator without changing its application logic or graphical interface.

## 2. Technology Stack

| Concern | Technology |
|---|---|
| Programming language | Rust |
| Workspace management | Cargo workspace |
| GUI framework | egui / eframe |
| Asynchronous runtime | Tokio |
| Database | SQLite |
| Database access | SQLx |
| Serialization | Serde |
| Layout document format | JSON |
| Compression | Zstandard (optional) |
| Logging | tracing |
| Log output | tracing-subscriber / tracing-appender |
| UI testing | egui_kittest |
| Error handling | anyhow / thiserror |
| Localization | Fluent |
| Driver interfaces | Rust traits and asynchronous communication |

The table is the target design. `Cargo.toml` is the authority on the dependencies that are approved and in use today.

The application should remain compatible with the selected versions of the egui ecosystem, particularly egui, eframe and egui_kittest.

## 3. Workspace Organization

The project is organized as a Cargo workspace containing independent crates.

Proposed structure:

```text
commander/
│
├── Cargo.toml
├── Cargo.lock
│
├── assets/
│   ├── fonts/
│   ├── i18n/
│   ├── icons/
│   ├── rolling-stock/
│   ├── track/
│   ├── signals/
│   └── accessories/
│
└── crates/
    │
    ├── bin/app/
    │
    ├── libs/common/
    │
    ├── libs/layout/
    │
    ├── libs/layout-editor/
    │
    ├── libs/data/
    │
    ├── libs/driver/
    │   ├── Cargo.toml
    │   ├── simulator/
    │   └── z21/
    │
    └── architecture-tests/
```

### 3.1 App

The application entry point and composition root.

Responsibilities:

- Initialize the application.
- Configure logging.
- Initialize the database.
- Instantiate the application services.
- Instantiate the selected command station driver.
- Configure and launch the egui interface.
- Manage application lifecycle and shutdown.

The application crate is responsible for dependency injection and assembling the concrete implementations required by the other components.

### 3.2 Common

Contains the railway domain model, including the model of the layout, and the application-level business logic.

Responsibilities:

- Rolling stock management.
- Locomotive control.
- Accessory control.
- Layout model: metadata, track elements, geometry and connections, turnouts and crossings, signals and sensors.
- Layout validation.
- Command station management.
- Railway runtime state.
- Railway commands, driver events and application events.
- Value types shared by the other crates, such as addresses, speeds and element identifiers.
- Repository interfaces.

Common defines abstractions for persistence and hardware communication without depending on their concrete implementations.

It depends on no other crate of the workspace, and must not depend on egui or SQLx. When a service has to send commands, Common defines the interface that it needs and App connects it to the driver.

### 3.3 Layout

Provides the egui views that display the railway layout.

Responsibilities:

- Layout canvas rendering.
- Zooming and panning.
- Asset and symbol rendering.
- Presentation of the runtime state, such as track occupancy and turnout positions.

The views read the layout model and the runtime state defined in Common, and change neither of them.

The crate depends only on Common and egui. It must not depend on SQLite or command station drivers.

### 3.4 Layout Editor

Provides the graphical layout editing functionality using egui.

Responsibilities:

- Grid and snapping.
- Selection and multi-selection.
- Track placement and editing.
- Turnout and signal placement.
- Connection editing.
- Undo and redo.
- Keyboard shortcuts.

The editor builds on the views of the Layout crate. It operates on the layout model of Common through explicit editing commands.

It must not contain hardware communication or database implementation details.

The editor should be structured around independent editing tools, such as selection, track placement, turnout placement and connection editing.

### 3.5 Data

Responsible for local data persistence.

Responsibilities:

- SQLite database initialization.
- Database migrations.
- Repository implementations.
- Rolling stock persistence.
- Decoder configuration persistence.
- Command station configuration persistence.
- Layout document loading and saving.
- JSON serialization, deserialization and versioning of layout documents.

The data crate implements repository interfaces defined by common.

It must not contain application business logic or depend on the graphical interface.

### 3.6 Driver

Defines the shared interfaces used by command station implementations. The commands and events that they exchange are defined in Common.

Responsibilities:

- Command station traits.
- Command channel: the handle that sends commands and the actor that owns the connection. See [Command Channel](command_channel.md).
- Driver error types.

Concrete drivers implement these interfaces.

### 3.7 Simulator

Provides a software implementation of the command station interface.

Responsibilities:

- Simulate locomotive state.
- Process speed and direction commands.
- Simulate decoder functions.
- Manage accessory states.
- Generate driver events.
- Simulate connection and communication failures.

The simulator is intended for development, demonstration and automated testing.

### 3.8 Z21

Provides communication with Roco Z21 command stations.

Responsibilities:

- UDP communication.
- Z21 protocol packet encoding and decoding.
- Command translation.
- Incoming event processing.
- Connection management.
- Communication error handling.

The Z21 implementation must remain isolated from the application and UI.

## 4. Dependency Architecture

The architecture follows a layered dependency model.

The application crate acts as the composition root, assembling the different implementations.

Conceptual dependency diagram:

```mermaid
flowchart TD
    APP["app<br/>egui / eframe"]

    COMMON["common<br/>Domain model and application logic"]
    EDITOR["layout-editor<br/>Layout editing UI"]
    LAYOUT["layout<br/>Layout views"]

    DATA["data<br/>SQLite / JSON"]
    DRIVER["driver<br/>Shared interfaces"]

    SIM["simulator<br/>Simulator driver"]
    Z21["z21<br/>ROCO Z21 driver"]

    APP --> COMMON
    APP --> LAYOUT
    APP --> EDITOR
    APP --> DATA
    APP --> DRIVER
    APP --> SIM
    APP --> Z21

    LAYOUT --> COMMON
    DRIVER --> COMMON

    EDITOR --> LAYOUT
    EDITOR --> COMMON

    DATA --> COMMON

    SIM --> DRIVER
    SIM --> COMMON
    Z21 --> DRIVER
    Z21 --> COMMON
```

Arrows indicate dependencies.

Important dependency rules:

1. Common depends on no other crate of the workspace.
2. Layout contains only views. It depends on Common, not on infrastructure.
3. Layout Editor depends on Layout and Common, not on concrete drivers.
4. Common defines the domain model, application services and repository interfaces.
5. Data implements the repository interfaces defined by Common.
6. Driver contains shared interfaces and depends only on Common, not on concrete implementations.
7. Simulator and Z21 implement the same driver interfaces. They depend only on Driver and Common.
8. App is the only crate responsible for assembling concrete infrastructure implementations.

This dependency structure follows dependency inversion: application logic depends on abstractions, while infrastructure provides their implementations.

## 5. Command Station Architecture

The application must support different command stations through a common driver interface.

The application should communicate using normalized railway commands rather than protocol-specific messages.

Examples:

- Set locomotive speed.
- Change locomotive direction.
- Activate decoder function.
- Control an accessory, such as a turnout or a signal.

The driver translates these commands into the appropriate command station protocol.

The emergency stop and the stop of a single locomotive do not wait behind these commands. [Command Channel](command_channel.md) describes how they get priority.

### 5.1 Asynchronous communication

Communication must not block the graphical interface.

The recommended architecture uses asynchronous communication and command/event channels.

Conceptually:

```text
               egui UI
                  |
                  v
          Application Common
                  |
                  v
            Command Channel
                  |
                  v
            Driver Manager
                  |
           +------+------+
           |             |
       Simulator        Z21
           |             |
           v             v
         Events        Events
           |             |
           +------+------+
                  |
                  v
          Application Common
                  |
                  v
                 UI
```

The driver processes outgoing commands and incoming events independently.

This is particularly important for the Z21 because unsolicited UDP broadcasts can arrive independently of application commands.

### 5.2 Initial implementations

The first driver will be a simulator.

It should implement the same interface as a physical command station and maintain realistic runtime state.

The second driver will support the Roco Z21 using its LAN protocol.

Protocol-specific encoding and decoding must remain inside the Z21 crate.

## 6. Data Persistence

The application uses two complementary persistence mechanisms: SQLite and JSON.

They serve different purposes and should remain independent.

### 6.1 SQLite

SQLite stores application-managed operational data.

The database contains:

- Rolling stock roster.
- Locomotive configurations.
- Decoder configurations.
- Decoder function mappings.
- Accessories, including turnouts and their hardware configuration.
- Command station configurations.
- Application preferences.

SQLx provides database access and migration support.

Important locomotive properties, such as DCC addresses and manufacturer information, should be represented as relational columns.

Manufacturer-specific decoder settings can additionally be stored as structured JSON where appropriate.

### 6.2 JSON layout documents

Railway layouts are stored as independent, versioned JSON documents.

A layout document contains:

- Layout metadata.
- Track elements.
- Track connections.
- Turnouts.
- Signals.
- Sensors.
- Element positions and orientations.
- Graphical properties.
- References to locally managed equipment.

Each layout has a format version to support future schema evolution and migration.

### 6.3 Layout and roster separation

Layout documents must not duplicate the complete configuration of locomotives and accessories.

Instead, they reference locally managed equipment through stable identifiers.

For example, a layout can reference a locomotive stored in the SQLite roster. For a turnout, the layout contains its position on the diagram, its connections and its identifier, while its name, address and feedback configuration are in SQLite.

When importing a layout, unresolved references must be detected and reported.

Importing a layout must not silently overwrite existing roster or decoder configurations.

### 6.4 Layout sharing

The initial layout format will use plain JSON.

Base64 encoding will not be used as a compression mechanism because it increases the document size.

If additional compression or packaging becomes necessary, a dedicated `.railway` archive format can be introduced.

Such an archive could contain:

```text
main-layout.railway
│
├── manifest.json
├── layout.json
└── assets/
    ├── background.png
    └── custom-symbols/
```

This allows layouts to be shared together with their custom graphical assets.

## 7. Layout Editor and Asset Management

The layout editor is an independent crate built on top of the layout model of Common and the views of the Layout crate.

The editor should use a command-based editing architecture.

Examples of editing commands:

- Add element.
- Remove element.
- Move element.
- Rotate element.
- Connect elements.
- Disconnect elements.

This provides a foundation for undo/redo, validation and automated testing.

### 7.1 Editing tools

The editor should support independent tools:

- Selection.
- Track placement.
- Turnout placement.
- Connection editing.
- Signal placement.
- Measurement.
- Text and annotation.

Editing behaviour should be kept separate from rendering code.

### 7.2 SVG assets

SVG assets are used for visual representations of railway components.

Default assets are stored in the workspace-level assets directory.

Categories include:

- Application icons.
- Track symbols.
- Turnouts and crossings.
- Signals.
- Accessories.
- Rolling stock illustrations.

Generic application icons can use an established icon library.

Railway-specific symbols should use a consistent coordinate system and support rotation, scaling and grid alignment.

SVG rendering is handled by the Layout crate or a future dedicated asset catalogue crate.

The layout domain model must not depend on SVG files or rendering implementations.

### 7.3 User-defined assets

Users should eventually be able to add custom illustrations and symbols.

These assets are stored in the application data directory rather than embedded in the executable.

Layouts reference assets through stable identifiers instead of absolute filesystem paths.

Custom assets can be packaged with layouts when exporting them.

## 8. Logging and Diagnostics

The application uses the Rust tracing ecosystem.

Logging is directed to both the terminal and rotating log files.

The logging infrastructure uses:

- tracing.
- tracing-subscriber.
- tracing-appender.

Log levels:

| Level | Purpose |
|---|---|
| ERROR | Critical errors and failed operations |
| WARN | Communication problems and unexpected conditions |
| INFO | Application lifecycle and important operations |
| DEBUG | Railway commands and state transitions |
| TRACE | Raw protocol packets and detailed communication |

### 8.1 Command station diagnostics

Both logical railway commands and protocol-level messages should be logged.

For example:

```text
INFO  Locomotive command:
      address=3 speed=50 direction=reverse

TRACE Z21 UDP TX:
      packet=...

TRACE Z21 UDP RX:
      packet=...

DEBUG Z21 event:
      locomotive=3 speed=50 direction=reverse
```

This makes it possible to distinguish application errors from protocol translation or communication problems.

An optional in-application diagnostics panel can be added later.

It can display recent log events through a bounded in-memory buffer.

## 9. Testing Strategy

Testing is organized into several levels.

### 9.1 Unit tests

Test individual domain components, serialization functions, command translation and application services.

### 9.2 Persistence tests

Use temporary or in-memory SQLite databases to test repository implementations and database migrations.

Test JSON layout serialization independently of SQLite.

### 9.3 Driver tests

Test command station implementations independently.

For the simulator, test command processing and state transitions.

For the Z21, test packet encoding, decoding and command translation using known protocol examples.

### 9.4 UI tests

Use egui_kittest to execute UI interactions without creating a native window.

Test:

- Locomotive selection.
- Speed and direction controls.
- Decoder function controls.
- Turnout controls.
- Layout editing.
- Connection status presentation.

### 9.5 Integration tests

Instantiate the actual application logic with:

- An in-memory SQLite database.
- The simulator driver.
- An egui context.

Exercise complete user workflows and verify both runtime state and UI behaviour.

### 9.6 Architecture tests

A dedicated architecture-tests crate enforces architectural boundaries.

Important rules include:

- Layout and Layout Editor cannot depend on infrastructure or concrete drivers.
- Common cannot depend on egui, SQLx or on any other crate of the workspace.
- Driver can depend only on Common, and never on the UI.
- Simulator and Z21 must implement the shared driver contract.
- Data must implement the repository interfaces defined by Common.
- The workspace dependency graph must remain acyclic.

Cargo metadata and source-level checks can be used to implement these tests.

Architecture tests are mandatory in CI.

## 10. Development Roadmap

The implementation should proceed incrementally.

### Phase 1 – Foundation

- Create the Cargo workspace.
- Implement the core domain models.
- Define driver interfaces.
- Establish logging infrastructure.
- Create architecture tests.

### Phase 2 – Simulator

- Implement the simulator driver.
- Implement locomotive state management.
- Implement decoder function handling.
- Implement accessory handling.
- Add simulator tests.

### Phase 3 – Persistence

- Implement SQLite database initialization.
- Add database migrations.
- Implement repositories.
- Implement JSON layout serialization.
- Add persistence tests.

### Phase 4 – Layout

- Implement the layout model in Common.
- Define track geometry and connections.
- Implement layout validation.
- Implement JSON versioning.
- Establish the default SVG symbol catalogue.

### Phase 5 – User Interface

- Implement the main egui application.
- Implement rolling stock management.
- Implement the layout editor.
- Implement locomotive and accessory controls.
- Integrate the simulator.

### Phase 6 – Automated Testing

- Add egui_kittest tests.
- Add application integration tests.
- Add layout editing and undo/redo tests.
- Add driver contract tests.
- Integrate all tests into CI.

### Phase 7 – Z21 Integration

- Implement UDP communication.
- Implement protocol encoding and decoding.
- Implement command translation.
- Process incoming broadcasts.
- Implement connection management.
- Test against a physical Z21.

### Phase 8 – Refinement

- Improve diagnostics.
- Add an in-application log viewer.
- Implement layout import/export.
- Support custom SVG assets.
- Improve error handling and recovery.

## 11. Architectural Principles

The project follows these fundamental principles:

1. Separation of concerns: each crate has a clearly defined responsibility.
2. Dependency inversion: application logic depends on abstractions, not infrastructure implementations.
3. Hardware independence: the application must not depend on a specific command station.
4. Testability: the simulator provides a hardware-independent environment for development and integration testing.
5. Data separation: operational data and portable layout documents have independent persistence mechanisms.
6. UI independence: railway domain models must not depend on egui.
7. Extensibility: new drivers, layout components and editing tools should be addable without restructuring the application.
8. Architectural enforcement: automated tests protect crate boundaries and dependency rules.

The resulting architecture provides a foundation for a maintainable and extensible DCC model railway management application.
