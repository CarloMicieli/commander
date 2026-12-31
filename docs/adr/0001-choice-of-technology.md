# 0001. Choice of technology

- **Status**: Accepted
- **Date**: 2026-12-31

> The decision comes from the project owner. The drivers and reasons were inferred when this record was drafted, and should be corrected where they are wrong.

## Context

Commander controls a model railway from a desktop computer. It shows and changes the state of locomotives and accessories in real time, talks to a DCC command station, and keeps its data on the user's computer.

## Decision drivers

- Immediate response when controlling moving trains
- Direct access to serial and network devices
- Data that is available offline, with no server to install
- One language for the whole application

## Decision

- **Rust** for the whole application.
- **egui** for the interface. It is written in Rust, and its immediate mode suits controls that follow live state. There is no web frontend to keep in sync with the backend.
- **SQLite through sqlx** for persistence. The database is a single local file, and queries are checked at compile time.

## Consequences

- **Positive**: one toolchain, one language and one binary. Domain types are used by the interface without generated bindings.
- **Negative**: `egui` has breaking changes between releases, and does not look native on each platform.
- **Neutral**: `sqlx` is asynchronous and `egui` is not, so work must be passed between the interface and background tasks. The `.sqlx/` folder must be committed for CI to compile the checked queries.

## More information

- [egui](https://docs.rs/egui)
- [sqlx](https://docs.rs/sqlx)
