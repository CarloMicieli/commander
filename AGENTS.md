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
cargo test -p app it_should_quit_from_the_menu                  # one test
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps      # documentation
cargo deny check                                                # licenses, advisories, bans and sources (deny.toml)
```

CI (`.github/workflows/ci.yml`) runs the format (`cargo fmt --all --check`), lint, test and `cargo deny` checks, but not the documentation build.

# Architecture

```text
commander/
├── Cargo.toml
├── Cargo.lock
├── assets/
│   ├── fonts/                 # typefaces, each with its licence
│   ├── i18n/                  # Fluent translations, one folder per locale
│   ├── icons/
│   ├── rolling-stock/
│   ├── track/
│   ├── signals/
│   └── accessories/
├── packaging/linux/           # desktop entry of the Linux packages
├── scripts/                   # release notes, AppImage, icons and window check
└── crates/
    ├── bin/app/               # startup and wiring; binary: commander
    ├── libs/common/           # domain types and rules; no I/O, egui or sqlx
    ├── libs/layout/           # egui views of the layout
    ├── libs/layout-editor/    # egui views for editing the layout
    ├── libs/data/             # SQLite persistence and migrations
    ├── libs/driver/           # command station drivers
    │   ├── Cargo.toml
    │   ├── simulator/
    │   └── z21/
    └── architecture-tests/    # checks the dependency rules between crates
```

Directories that do not exist yet are created when the first feature needs them. Add each new crate to `members` in the root `Cargo.toml`.

`libs/common` depends on no other crate of the workspace. Only `bin/app` knows all the others. `docs/README.md` lists the design documents: read the relevant one before working on its subject. Read `docs/adr/` before an architectural change; if the change contradicts a record, raise it with the user first.

# Hard Constraints

- **Errors**: no `unwrap()` or `expect()` outside tests. Each crate returns its own typed errors.
- **Domain types**: never expose a bare primitive (`String`, `bool`, numbers) for a domain concept in a field or signature. Use a newtype or an enum. Primitives are fine inside the newtype and at the edges: UI drafts, database rows, JSON and protocol encoding.
- **Responsive UI**: never block an `egui` frame. Database, network and serial work runs in the background.
- **Real hardware**: commands move physical trains.
  - Tests never talk to a real command station. Use the simulator driver or a fake.
  - Stop and emergency stop never wait behind other queued commands.
- **Localization**: never hardcode user-facing text in `egui` widgets. Every key exists in both English (`en-US`) and Italian (`it-IT`). See [Localization](#localization).
- **Dependencies**: never add or update one without the user's confirmation. Declare versions in `[workspace.dependencies]` and inherit them with `{ workspace = true }`. The crates that this file and the skills tell you to use are already approved: add them when first needed.
- **Tests**: never skip, disable or delete a failing test to make a check pass. Fix the cause.

# Localization

- Use Fluent (`fluent-rs`).
- Store translations in separate `.ftl` files, organized by locale: `assets/i18n/en-US/` and `assets/i18n/it-IT/`.
- Load and look up translations only through a dedicated `Localization` module.
- Keep translated strings out of UI code, and use translation keys consistently across the application.
- Switch language at runtime through an application-level locale selector.
- Fall back to `en-US` when a translation is missing.

# Conventions

- Name every test `it_should_<behaviour>`.
- Put `///` directly above the item it documents, never above a `use`. Document modules with `//!`.
- The Rust version is repeated in `rust-toolchain.toml`, `Cargo.toml`, `.github/workflows/ci.yml`, `.github/workflows/release.yml` and `.github/workflows/updater.yml`. Change all of them together.

# Definition of Done

1. New behaviour has tests, and new UI text has both translations.
2. Format, Clippy, all tests and the documentation build pass with no warnings, and `cargo deny check` passes.

# Commits

- Follow the Conventional Commits types and format in `.cz.toml`.
- Enable the message check once per clone: `git config core.hooksPath .githooks`.
- The hook accepts only lowercase letters, spaces and hyphens in a scope: `feat(command-station): ...`.
- Work on a topic branch from `main`, as described in `CONTRIBUTING.md`.
- Never bump the version or push a tag outside a release: pushing a `vX.Y.Z` tag publishes one. See `docs/releasing.md`.
