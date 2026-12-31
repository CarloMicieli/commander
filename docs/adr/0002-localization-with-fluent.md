# 0002. Localization with Fluent

- **Status**: Accepted
- **Date**: 2026-12-31

## Context

Commander speaks English and Italian from its first window. Every text of the interface needs a translation, and the language must be able to change while the application runs.

## Decision drivers

- Translations in files that can be edited without knowing Rust
- Plurals and word order that differ between languages
- Change of language without a restart
- Packages with no extra files to install

## Decision

- **Fluent** (`fluent-rs`), with one folder per locale in `assets/i18n/`.
- The `.ftl` files are **embedded in the binary**.
- One `Localization` module loads and looks up the texts. A missing text falls back to `en-US`, then to its key.
- The application starts in the **language of the system**: Italian for any variety of Italian, English for everything else.

## Consequences

- **Positive**: a missing translation never stops the application, and the packages need no data files.
- **Negative**: keys are plain strings, so the compiler does not find a wrong one. A test checks that both locales have the same keys.
- **Neutral**: `Localization` is a module of `bin/app`. It has to move to a crate of its own when a library crate, such as `libs/layout`, needs translated text. There is no language selector yet, and the choice of the user will need a place to be saved.

## More information

- [Project Fluent](https://projectfluent.org)
- [fluent-rs](https://docs.rs/fluent)
