//! The locomotives of the roster.

use crate::address::LocomotiveAddress;
use crate::id::LocomotiveId;
use crate::name::LocomotiveName;
use crate::speed::SpeedLimit;
use std::fmt;
use thiserror::Error;

/// The text is not the identifier of a symbol.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("`{0}` is not the identifier of a symbol")]
pub struct SymbolIdError(pub String);

/// The drawing of a locomotive, a coach or a wagon, such as `prototypes/fs-e464`.
///
/// It is not a path: the views look it up in their catalogue, which may not have it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SymbolId(String);

impl SymbolId {
    /// Creates an identifier.
    ///
    /// # Errors
    /// Returns an error when `value` is not two parts of lowercase letters, digits, hyphens and
    /// dots, separated by a slash.
    pub fn new(value: &str) -> Result<Self, SymbolIdError> {
        let is_valid = |part: &str| {
            part.starts_with(|first: char| first.is_ascii_lowercase() || first.is_ascii_digit())
                && part
                    .chars()
                    .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || "-.".contains(letter))
        };
        match value.split_once('/') {
            Some((folder, name)) if is_valid(folder) && is_valid(name) => Ok(Self(value.to_owned())),
            _ => Err(SymbolIdError(value.to_owned())),
        }
    }

    /// Returns the text of the identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SymbolId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// A locomotive, with the coaches or the wagons that it pulls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locomotive {
    /// The address of its decoder.
    pub address: LocomotiveAddress,
    /// The vehicles behind it, in order. They are only drawn: no decoder controls them.
    pub cars: Vec<SymbolId>,
    /// Its identifier.
    pub id: LocomotiveId,
    /// Its name.
    pub name: LocomotiveName,
    /// Its drawing.
    pub symbol: SymbolId,
    /// The speed of the prototype when the decoder runs at full speed.
    pub top_speed: SpeedLimit,
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use rstest::rstest;

    #[rstest]
    #[case("prototypes/fs-e464")]
    #[case("families/fs-uic-x.compartment-coach--xmpr")]
    fn it_should_accept_the_identifier_of_a_symbol(#[case] value: &str) {
        assert_ok!(SymbolId::new(value));
    }

    #[rstest]
    #[case("")]
    #[case("fs-e464")]
    #[case("prototypes/")]
    #[case("../secret")]
    #[case("prototypes/../../secret")]
    #[case("prototypes/FS")]
    fn it_should_reject_what_is_not_a_symbol(#[case] value: &str) {
        assert_err!(SymbolId::new(value));
    }
}
