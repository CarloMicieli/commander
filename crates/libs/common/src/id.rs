//! Identifiers of the equipment, independent of the DCC addresses.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher as _, Hasher as _};
use thiserror::Error;

/// The highest identifier: the largest integer that every JSON reader keeps exactly.
pub const MAX_ID: u64 = (1 << 53) - 1;

/// The number is zero, or above [`MAX_ID`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0} is not an identifier")]
pub struct IdError(pub u64);

fn random() -> u64 {
    // The keys of each `RandomState` are random, and that is all that an identifier needs.
    let bits = RandomState::new().build_hasher().finish();
    (bits & MAX_ID).max(1)
}

fn checked(value: u64) -> Result<u64, IdError> {
    match value {
        1..=MAX_ID => Ok(value),
        _ => Err(IdError(value)),
    }
}

macro_rules! id {
    ($(#[$documentation:meta])* $name:ident) => {
        $(#[$documentation])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(u64);

        impl $name {
            /// Restores an identifier that was stored.
            ///
            /// # Errors
            /// Returns an error when `value` is zero or above [`MAX_ID`].
            pub fn new(value: u64) -> Result<Self, IdError> {
                checked(value).map(Self)
            }

            /// Creates an identifier that is different from the ones of any other computer.
            pub fn random() -> Self {
                Self(random())
            }

            /// Returns the number to store.
            pub fn value(self) -> u64 {
                self.0
            }
        }
    };
}

id! {
    /// Identifies a locomotive of the roster.
    LocomotiveId
}
id! {
    /// Identifies a signal. A layout refers to its signals with it.
    SignalId
}
id! {
    /// Identifies a turnout. A layout refers to its turnouts with it.
    TurnoutId
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use std::collections::HashSet;

    #[rstest]
    #[case(1)]
    #[case(MAX_ID)]
    fn it_should_accept_the_limits_of_an_identifier(#[case] value: u64) {
        assert_eq!(value, assert_ok!(TurnoutId::new(value)).value());
    }

    #[rstest]
    #[case(0)]
    #[case(MAX_ID + 1)]
    fn it_should_reject_identifiers_out_of_range(#[case] value: u64) {
        assert_eq!(Err(IdError(value)), TurnoutId::new(value));
    }

    #[test]
    fn it_should_create_different_valid_identifiers() {
        let ids: HashSet<_> = (0..1_000).map(|_| TurnoutId::random()).collect();

        assert_eq!(1_000, ids.len());
        assert!(ids.iter().all(|id| TurnoutId::new(id.value()).is_ok()));
    }
}
