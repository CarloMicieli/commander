---
name: rust
description: Rust conventions for Commander - naming, typed errors, value objects, ownership and tests. Use when writing, refactoring or reviewing any *.rs file in this repository.
---

# Rust conventions

## Types

- Make invalid values impossible to build. Wrap primitives that have rules in a newtype with a private field and a validating constructor:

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

- Put behaviour on the entity that owns the data, instead of public fields changed from outside.
- Prefer an enum to a `bool` parameter or a set of related `Option` fields.
- Match domain enums exhaustively. A `_` arm hides the cases added later.

## Naming

- Traits are named after a capability, without a `Trait` suffix: `LocomotiveRepository`, `CommandStation`.
- Use the railway and DCC terms that users know: `throttle`, `turnout`, `consist`.
- One use case per type, with an `execute` method: `RegisterLocomotive`.

## Errors

- Define one error enum per concern, with a variant for each case that a caller can handle differently.
- Convert errors where they cross a crate boundary. `sqlx` and transport errors never appear in the signature of a port.
- Keep the original error as the `source`, so that logs show the cause.
- Errors carry data, not translated text. The UI chooses the message for the user.

## Ownership

- Borrow or move before cloning. Take `&str` and `&[T]` when the function does not keep the value.
- Never hold a lock guard across an `.await`.
- Start with private items, then `pub(crate)`. Use `pub` only for the API of the crate.
- Avoid `unsafe`. If it is unavoidable, explain why it is sound in a `// SAFETY:` comment.

## Lints

Fix a warning instead of silencing it. When an exception is justified, use `#[expect(lint, reason = "...")]` on the smallest item possible.

## Tests

- Unit tests go in a `#[cfg(test)] mod tests` at the end of the file. Tests of the public API go in `tests/`.
- Test the domain directly, use cases with fakes behind the ports, and adapters against the real format or database.
- Cover the limits of a value object: the smallest, the largest, and the first invalid value on each side.
- Do not use `sleep` to wait for something. Use a channel or a controlled clock.
