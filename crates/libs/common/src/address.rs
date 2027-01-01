//! The DCC addresses of locomotives and accessories.
//!
//! The two address spaces are separate: locomotive 3 and accessory 3 are different devices.

use std::fmt;
use thiserror::Error;

/// Why a number is not an address.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AddressError {
    /// The number is outside the range of the address space.
    #[error("address {0} is out of range")]
    OutOfRange(u16),
}

/// The DCC address of a locomotive decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocomotiveAddress(u16);

impl LocomotiveAddress {
    /// The highest address.
    pub const MAX: u16 = 10_239;

    /// Creates an address.
    ///
    /// # Errors
    /// Returns an error when `value` is outside `1..=10_239`.
    pub fn new(value: u16) -> Result<Self, AddressError> {
        match value {
            1..=Self::MAX => Ok(Self(value)),
            _ => Err(AddressError::OutOfRange(value)),
        }
    }

    /// Returns the number of the address.
    pub fn value(self) -> u16 {
        self.0
    }
}

impl fmt::Display for LocomotiveAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The DCC address of an accessory, such as a turnout or a signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccessoryAddress(u16);

impl AccessoryAddress {
    /// The highest address.
    pub const MAX: u16 = 2_044;

    /// Creates an address.
    ///
    /// # Errors
    /// Returns an error when `value` is outside `1..=2_044`.
    pub fn new(value: u16) -> Result<Self, AddressError> {
        match value {
            1..=Self::MAX => Ok(Self(value)),
            _ => Err(AddressError::OutOfRange(value)),
        }
    }

    /// Returns the number of the address.
    pub fn value(self) -> u16 {
        self.0
    }
}

impl fmt::Display for AccessoryAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case(1)]
    #[case(LocomotiveAddress::MAX)]
    fn it_should_accept_the_limits_of_locomotive_addresses(#[case] value: u16) {
        assert_eq!(value, assert_ok!(LocomotiveAddress::new(value)).value());
    }

    #[rstest]
    #[case(0)]
    #[case(LocomotiveAddress::MAX + 1)]
    fn it_should_reject_locomotive_addresses_out_of_range(#[case] value: u16) {
        assert_eq!(Err(AddressError::OutOfRange(value)), LocomotiveAddress::new(value));
    }

    #[rstest]
    #[case(1)]
    #[case(AccessoryAddress::MAX)]
    fn it_should_accept_the_limits_of_accessory_addresses(#[case] value: u16) {
        assert_eq!(value, assert_ok!(AccessoryAddress::new(value)).value());
    }

    #[rstest]
    #[case(0)]
    #[case(AccessoryAddress::MAX + 1)]
    fn it_should_reject_accessory_addresses_out_of_range(#[case] value: u16) {
        assert_eq!(Err(AddressError::OutOfRange(value)), AccessoryAddress::new(value));
    }
}
