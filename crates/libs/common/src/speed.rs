//! The speed of a locomotive, as the decoder and as the user see it.

use std::fmt;
use thiserror::Error;

/// Why a number is not a speed.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum SpeedError {
    /// The normalized speed is outside `0.0..=1.0`, or is not a number.
    #[error("speed {0} is out of range")]
    OutOfRange(f32),
    /// The speed limit is zero.
    #[error("the speed limit is zero")]
    ZeroLimit,
}

/// A normalized speed, from `0.0` (stopped) to `1.0` (full speed).
#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct Speed(f32);

impl Speed {
    /// The highest speed.
    pub const FULL: Self = Self(1.0);
    /// The speed of a locomotive that does not move.
    pub const STOPPED: Self = Self(0.0);

    /// Creates a speed.
    ///
    /// # Errors
    /// Returns an error when `value` is outside `0.0..=1.0` or is not a number.
    pub fn new(value: f32) -> Result<Self, SpeedError> {
        if (0.0..=1.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(SpeedError::OutOfRange(value))
        }
    }

    /// Returns the closest speed to `value`. Something that is not a number is a stop.
    pub fn saturating(value: f32) -> Self {
        if value.is_nan() {
            Self::STOPPED
        } else {
            Self(value.clamp(0.0, 1.0))
        }
    }

    /// Returns the fraction of the full speed.
    pub fn value(self) -> f32 {
        self.0
    }

    /// Returns the speed as the user reads it.
    pub fn percentage(self) -> SpeedPercentage {
        // The value is at most 1, so the number always fits.
        SpeedPercentage((self.0 * 100.0).round() as u8)
    }
}

/// The direction of travel, seen from the locomotive.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// The front of the locomotive leads.
    #[default]
    Forward,
    /// The back of the locomotive leads.
    Reverse,
}

/// A speed of the prototype, in km/h.
///
/// Not to be confused with [`Speed`], the normalized speed of a locomotive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SpeedLimit(u16);

impl SpeedLimit {
    /// Creates a limit.
    ///
    /// # Errors
    /// Returns an error when `value` is zero.
    pub fn from_km_per_hour(value: u16) -> Result<Self, SpeedError> {
        match value {
            0 => Err(SpeedError::ZeroLimit),
            _ => Ok(Self(value)),
        }
    }

    /// Returns the limit in km/h.
    pub fn km_per_hour(self) -> u16 {
        self.0
    }
}

/// A speed from 0 to 100 percent of the one that the decoder reaches at its highest step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SpeedPercentage(u8);

impl fmt::Display for SpeedPercentage {
    /// Writes the number, without the sign.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case(0.0)]
    #[case(0.5)]
    #[case(1.0)]
    fn it_should_accept_speeds_in_range(#[case] value: f32) {
        assert_eq!(value, assert_ok!(Speed::new(value)).value());
    }

    #[rstest]
    #[case(-0.001)]
    #[case(1.001)]
    #[case(f32::INFINITY)]
    #[case(f32::NAN)]
    fn it_should_reject_speeds_out_of_range(#[case] value: f32) {
        assert_err!(Speed::new(value));
    }

    #[rstest]
    #[case(-1.0, Speed::STOPPED)]
    #[case(2.0, Speed::FULL)]
    #[case(f32::NAN, Speed::STOPPED)]
    fn it_should_choose_the_closest_speed(#[case] value: f32, #[case] expected: Speed) {
        assert_eq!(expected, Speed::saturating(value));
    }

    #[test]
    fn it_should_reject_a_speed_limit_of_zero() {
        assert_eq!(Err(SpeedError::ZeroLimit), SpeedLimit::from_km_per_hour(0));
        assert_eq!(1, assert_ok!(SpeedLimit::from_km_per_hour(1)).km_per_hour());
    }

    #[rstest]
    #[case(0.0, "0")]
    // The lowest of the 126 steps of a decoder is not shown as a stop.
    #[case(1.0 / 126.0, "1")]
    #[case(0.5, "50")]
    #[case(1.0, "100")]
    fn it_should_show_the_speed_as_a_percentage(#[case] speed: f32, #[case] expected: &str) {
        assert_eq!(expected, Speed::saturating(speed).percentage().to_string());
    }
}
