# 0002. Layered crates

- **Status**: Accepted
- **Date**: 2026-12-31

## Context

The workspace has a single stub crate, `crates/bin/app`. The rules of the railway should not depend on the interface, the database or a specific command station, and it should be possible to test them without hardware.

## Decision drivers

- Domain rules that are testable without a window, a database or a train
- Command stations that can be replaced or simulated
- Boundaries that are checked, not only agreed

## Considered options

### Option 1: one crate per layer

- Good, because Cargo refuses a dependency that is not declared, and always refuses a cycle.
- Good, because changing a view does not recompile the domain.
- Bad, because there are more manifests, and a feature touches several crates.

### Option 2: one crate per bounded context

- Good, because the code of a feature stays together.
- Bad, because the layers inside each crate rely on discipline, and the contexts are not known yet.

### Option 3: a single crate with modules

- Good, because it is the simplest to start with.
- Bad, because nothing stops the domain from importing `egui` or `sqlx`.

## Decision

One crate per layer. Dependencies point towards the domain:

```text
bin/app ──> ui, storage, dcc ──> application ──> domain
```

- `domain`: entities, value objects and rules, with no I/O.
- `application`: use cases, and the ports that the adapters implement.
- `storage`, `dcc`: adapters for SQLite and for command stations.
- `ui`: `egui` views, which call the use cases.
- `bin/app`: the only crate that knows all the others. It creates the adapters and starts the application.

`ui`, `storage` and `dcc` may also use `domain` directly, but never each other. A crate is created when the first feature needs it, not in advance.

## Consequences

- **Positive**: use cases can be tested with a fake command station and a fake repository.
- **Negative**: moving data between layers needs some mapping code.
- **Neutral**: inside a crate, group modules by railway concept (`locomotive`, `turnout`), not by technical kind.
