---
name: rust
description: Rust conventions for Commander - naming, typed errors, value objects, ownership, documentation and tests. Use when writing, refactoring or reviewing any *.rs file in this repository.
---

# Rust conventions

## Types

- Give every domain concept its own type, including identifiers, names and quantities with a unit. Never use a bare `String`, `bool` or number for one in a field or signature.
- Make invalid values impossible to build. Keep the field of a newtype private, and validate in the constructor when the value has rules:

  ```rust
  /// The DCC address of a locomotive decoder.
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
  pub struct LocomotiveAddress(u16);

  impl LocomotiveAddress {
      pub const MAX: u16 = 10_239;

      /// # Errors
      /// Returns an error when `value` is outside `1..=10_239`.
      pub fn new(value: u16) -> Result<Self, AddressError> {
          match value {
              1..=Self::MAX => Ok(Self(value)),
              _ => Err(AddressError::OutOfRange(value)),
          }
      }
  }
  ```

- Use different types for quantities that can be confused: `Speed` is normalized, `SpeedLimit` is in km/h.
- Use primitives only inside a newtype and at the edges, where data enters or leaves the domain: UI drafts, database rows, JSON and protocol encoding. Convert there, with the constructor. A predicate such as `is_locked` can return `bool`.

- Put behaviour on the entity that owns the data, instead of public fields changed from outside.
- Prefer an enum to a `bool` field or parameter, or to a set of related `Option` fields.
- Match domain enums exhaustively. A `_` arm hides the cases added later.

## Naming

- Traits are named after a capability, without a `Trait` suffix: `LocomotiveRepository`, `CommandStation`.
- Use the railway and DCC terms that users know: `throttle`, `turnout`, `consist`.
- One use case per type, with an `execute` method: `RegisterLocomotive`.

## Errors

- Use `thiserror` for the typed errors of the library crates.
- Use `anyhow` only in `crates/bin/app`, to add context to errors that end the program. It never appears in the API of a library crate.
- Define one error enum per concern, with a variant for each case that a caller can handle differently.
- Convert errors where they cross a crate boundary. `sqlx` and transport errors never appear in the signature of a repository or driver trait.
- Keep the original error as the `source`, so that logs show the cause.
- Errors carry data, not translated text. The UI chooses the message for the user.

## Ownership

- Borrow or move before cloning. Take `&str` and `&[T]` when the function does not keep the value.
- Never hold a lock guard across an `.await`.
- Start with private items, then `pub(crate)`. Use `pub` only for the API of the crate.
- Avoid `unsafe`. If it is unavoidable, explain why it is sound in a `// SAFETY:` comment.

## Lints

Fix a warning instead of silencing it. When an exception is justified, use `#[expect(lint, reason = "...")]` on the smallest item possible.

## Documentation

- Document all public APIs using `///` and crates/modules using `//!`.
- Clearly describe purpose, behavior, constraints, and relevant API contracts.
- Document errors (`# Errors`), panics (`# Panics`), and safety requirements (`# Safety`) where applicable.
- Keep documentation accurate and synchronized with implementation changes.
- Avoid redundant comments and implementation details that are not part of the public API.
- Ensure documentation builds without warnings or broken links.

## Tests

- Name every test `it_should_<behaviour>`: `it_should_reject_an_address_above_the_maximum`.
- Use these crates to reduce boilerplate, as `[dev-dependencies]`:
  - [`rstest`](https://crates.io/crates/rstest) for fixtures and for parametrized cases, instead of repeated tests.
  - [`fake`](https://crates.io/crates/fake) to create test data. Set by hand the values that the test is about.
  - [`pretty_assertions`](https://crates.io/crates/pretty_assertions) for `assert_eq!` and `assert_ne!`.
  - [`claims`](https://crates.io/crates/claims) for `Result`, `Option` and ordering, such as `assert_ok!`, `assert_err!` and `assert_some_eq!`.
- Unit tests go in a `#[cfg(test)] mod tests` at the end of the file. Tests of the public API go in `tests/`.
- Test the domain directly, use cases with fake repositories and drivers, and the real implementations against the real format or database.
- Cover the limits of a value object: the smallest, the largest, and the first invalid value on each side.
- Do not use `sleep` to wait for something. Use a channel or a controlled clock.
