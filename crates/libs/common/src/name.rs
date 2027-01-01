//! The names that the user gives to things.

use std::fmt;
use thiserror::Error;

/// The longest name, in characters.
pub const MAX_NAME_LENGTH: usize = 64;

/// Why a text is not a name.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum NameError {
    /// The text has no visible characters.
    #[error("the name is blank")]
    Blank,
    /// The text is longer than [`MAX_NAME_LENGTH`].
    #[error("the name has {0} characters, more than {MAX_NAME_LENGTH}")]
    TooLong(usize),
}

fn checked(value: &str) -> Result<String, NameError> {
    let name = value.trim();
    match name.chars().count() {
        0 => Err(NameError::Blank),
        length if length > MAX_NAME_LENGTH => Err(NameError::TooLong(length)),
        _ => Ok(name.to_owned()),
    }
}

macro_rules! name {
    ($(#[$documentation:meta])* $name:ident) => {
        $(#[$documentation])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Creates a name, without the spaces around it.
            ///
            /// # Errors
            /// Returns an error when `value` is blank or longer than [`MAX_NAME_LENGTH`].
            pub fn new(value: &str) -> Result<Self, NameError> {
                checked(value).map(Self)
            }

            /// Returns the text of the name.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }
    };
}

name! {
    /// The name of a block, such as `Binario 1`.
    BlockName
}
name! {
    /// The text of a label on the diagram.
    LabelText
}
name! {
    /// The name of a layout.
    LayoutName
}
name! {
    /// The name of a locomotive, such as `E464 231`.
    LocomotiveName
}
name! {
    /// The name of a platform.
    PlatformName
}
name! {
    /// The name of a signal.
    SignalName
}
name! {
    /// The name of a turnout.
    TurnoutName
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[test]
    fn it_should_remove_the_spaces_around_a_name() {
        assert_eq!("T 1", assert_ok!(TurnoutName::new("  T 1 ")).as_str());
    }

    #[rstest]
    #[case("")]
    #[case(" \t\n")]
    fn it_should_reject_a_blank_name(#[case] value: &str) {
        assert_eq!(Err(NameError::Blank), TurnoutName::new(value));
    }

    #[test]
    fn it_should_limit_the_length_in_characters() {
        assert_ok!(TurnoutName::new(&"è".repeat(MAX_NAME_LENGTH)));
        assert_eq!(
            Err(NameError::TooLong(MAX_NAME_LENGTH + 1)),
            TurnoutName::new(&"è".repeat(MAX_NAME_LENGTH + 1))
        );
    }
}
