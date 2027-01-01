//! The translations that the views need.

/// Finds the text of the user interface in the current language.
///
/// The application implements it: the views only know the keys.
pub trait Texts {
    /// Returns the text for `key`.
    fn text(&self, key: &str) -> String;

    /// Returns the text for `key`, with the values of its variables.
    fn text_with(&self, key: &str, values: &[(&str, String)]) -> String;
}
