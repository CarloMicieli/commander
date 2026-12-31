# Project

Commander is a desktop application for controlling model railways through Digital Command Control (DCC): locomotives, accessories and layouts.

- **Stack**: Rust (edition 2024), `egui` for the interface, `sqlx` with SQLite for persistence.
- **Status**: the stack is decided, but the workspace is still a stub. `Cargo.toml` is the authority on which dependencies and crates exist today.

# Commands

```bash
cargo run -p app                                                # run the application (binary: commander)
cargo fmt --all                                                 # format
cargo clippy --all-targets --all-features -- -D warnings        # lint; warnings are errors
cargo test --workspace                                          # all tests
cargo test -p app it_should_sum_two_numbers                     # one test
```

CI (`.github/workflows/ci.yml`) runs the same checks, with `cargo fmt --all --check`.

# Architecture

This is the **target** layout. Only `crates/bin/app` exists now: create another crate when the first feature needs it, and add it to `members` in the root `Cargo.toml`.

| Crate                | Role                                                                | May depend on       |
| -------------------- | ------------------------------------------------------------------- | ------------------- |
| `crates/domain`      | Entities, value objects and rules. No I/O, `egui` or `sqlx`         | nothing internal    |
| `crates/application` | Use cases, and ports (traits) for repositories and command stations | domain              |
| `crates/storage`     | SQLite adapters and migrations                                      | application, domain |
| `crates/dcc`         | Command station protocols and transports                            | application, domain |
| `crates/ui`          | `egui` views and view state                                         | application, domain |
| `crates/bin/app`     | Startup and wiring only                                             | all                 |

`storage`, `dcc` and `ui` never depend on each other. Read `docs/adr/` before an architectural change; if the change contradicts a record, raise it with the user first.

# Hard Constraints

- **Errors**: no `unwrap()` or `expect()` outside tests. Each crate returns its own typed errors.
- **Responsive UI**: never block an `egui` frame. Database, network and serial work runs in the background.
- **Real hardware**: commands move physical trains.
  - Tests never talk to a real command station. Use a fake behind the port.
  - Stop and emergency stop never wait behind other queued commands.
- **Localization**: no hardcoded user-facing text. Every key exists in both English (`en`) and Italian (`it`). The i18n library is not chosen yet: ask before the first UI text is added.
- **Dependencies**: never add or update one without the user's confirmation. Declare versions in `[workspace.dependencies]` and inherit them with `{ workspace = true }`.
- **Tests**: never skip, disable or delete a failing test to make a check pass. Fix the cause.

# Conventions

- Name every test `it_should_<behaviour>`.
- Put `///` directly above the item it documents, never above a `use`. Document modules with `//!`.
- The Rust version is repeated in `rust-toolchain.toml`, `Cargo.toml`, `.github/workflows/ci.yml` and `.github/workflows/updater.yml`. Change all of them together.

# Definition of Done

1. Rules are in `domain` or `application`, not in an adapter or a view.
2. New behaviour has tests, and new UI text has both translations.
3. Format, Clippy and all tests pass with no warnings.

# Commits

- Follow the Conventional Commits types and format in `.cz.toml`.
- Enable the message check once per clone: `git config core.hooksPath .githooks`.
- The hook accepts only lowercase letters, spaces and hyphens in a scope: `feat(command-station): ...`.
- Work on a topic branch from `main`, as described in `CONTRIBUTING.md`.
