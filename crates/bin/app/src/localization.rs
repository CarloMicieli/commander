//! Translations of the user interface.
//!
//! This is the only module that loads and looks up Fluent messages.

use fluent::{FluentArgs, FluentBundle, FluentResource};
use layout::texts::Texts;
use thiserror::Error;
use unic_langid::{LanguageIdentifier, langid};

/// A language of the user interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    /// English, also used when a translation is missing.
    EnUs,
    /// Italian.
    ItIt,
}

impl Locale {
    /// Returns the closest supported locale for a language tag, such as `it-IT` or `it_CH.UTF-8`.
    ///
    /// Every variety of Italian is [`Locale::ItIt`]. Any other language is [`Locale::EnUs`].
    pub fn from_tag(tag: &str) -> Self {
        let language = tag.split(['-', '_', '.', '@']).next().unwrap_or_default();
        if language.eq_ignore_ascii_case("it") {
            Self::ItIt
        } else {
            Self::EnUs
        }
    }

    /// Returns the closest supported locale for the language of the system.
    pub fn from_system() -> Self {
        sys_locale::get_locale().map_or(Self::EnUs, |tag| Self::from_tag(&tag))
    }

    fn identifier(self) -> LanguageIdentifier {
        match self {
            Self::EnUs => langid!("en-US"),
            Self::ItIt => langid!("it-IT"),
        }
    }

    fn source(self) -> &'static str {
        match self {
            Self::EnUs => include_str!("../../../../assets/i18n/en-US/app.ftl"),
            Self::ItIt => include_str!("../../../../assets/i18n/it-IT/app.ftl"),
        }
    }
}

/// The reason why the translations of a locale cannot be loaded.
#[derive(Debug, Error)]
pub enum LocalizationError {
    /// The translation file is not valid Fluent syntax.
    #[error("the translations for {locale:?} are not valid: {details}")]
    Syntax {
        /// The problems reported by the parser.
        details: String,
        /// The locale of the file.
        locale: Locale,
    },
    /// The same key appears more than once in a translation file.
    #[error("the translations for {locale:?} have repeated keys: {details}")]
    RepeatedKey {
        /// The problems reported while the messages were added.
        details: String,
        /// The locale of the file.
        locale: Locale,
    },
}

/// Looks up the translated text in the current locale, which can change at run time.
pub struct Localization {
    english: FluentBundle<FluentResource>,
    italian: FluentBundle<FluentResource>,
    locale: Locale,
}

impl Localization {
    /// Loads the translations of every locale, and starts with `locale`.
    ///
    /// # Errors
    /// Returns an error when a translation file is not valid.
    pub fn new(locale: Locale) -> Result<Self, LocalizationError> {
        Ok(Self {
            english: bundle(Locale::EnUs, Locale::EnUs.source())?,
            italian: bundle(Locale::ItIt, Locale::ItIt.source())?,
            locale,
        })
    }

    /// Returns the current locale.
    pub fn locale(&self) -> Locale {
        self.locale
    }

    /// Changes the current locale. The next lookups use it.
    pub fn set_locale(&mut self, locale: Locale) {
        self.locale = locale;
    }

    /// Returns the text for `key` in the current locale.
    ///
    /// Falls back to `en-US`, and then to the key itself, when the translation is missing.
    pub fn text(&self, key: &str) -> String {
        self.find(key, None)
    }

    /// Returns the text for `key` in the current locale, with the values of its variables.
    ///
    /// Falls back as [`Self::text`] does.
    pub fn text_with(&self, key: &str, values: &[(&str, String)]) -> String {
        let values = values
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect::<FluentArgs<'_>>();
        self.find(key, Some(&values))
    }

    fn find(&self, key: &str, values: Option<&FluentArgs<'_>>) -> String {
        let current = match self.locale {
            Locale::EnUs => &self.english,
            Locale::ItIt => &self.italian,
        };
        lookup(current, key, values)
            .or_else(|| lookup(&self.english, key, values))
            .unwrap_or_else(|| key.to_owned())
    }
}

impl Texts for Localization {
    fn text(&self, key: &str) -> String {
        self.text(key)
    }

    fn text_with(&self, key: &str, values: &[(&str, String)]) -> String {
        self.text_with(key, values)
    }
}

fn bundle(locale: Locale, source: &str) -> Result<FluentBundle<FluentResource>, LocalizationError> {
    let resource = FluentResource::try_new(source.to_owned()).map_err(|(_, errors)| LocalizationError::Syntax {
        details: format!("{errors:?}"),
        locale,
    })?;

    let mut bundle = FluentBundle::new(vec![locale.identifier()]);
    // egui would draw the invisible direction marks as boxes.
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .map_err(|errors| LocalizationError::RepeatedKey {
            details: format!("{errors:?}"),
            locale,
        })?;
    Ok(bundle)
}

fn lookup(bundle: &FluentBundle<FluentResource>, key: &str, values: Option<&FluentArgs<'_>>) -> Option<String> {
    let pattern = bundle.get_message(key)?.value()?;
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, values, &mut errors).into_owned();
    errors.is_empty().then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use std::collections::BTreeSet;

    fn keys(locale: Locale) -> BTreeSet<&'static str> {
        locale
            .source()
            .lines()
            .filter(|line| !line.starts_with(['#', ' ']))
            .filter_map(|line| line.split_once(" = "))
            .map(|(key, _)| key)
            .collect()
    }

    #[rstest]
    #[case("it", Locale::ItIt)]
    #[case("it-IT", Locale::ItIt)]
    #[case("IT-it", Locale::ItIt)]
    #[case("it_CH.UTF-8", Locale::ItIt)]
    #[case("en-GB", Locale::EnUs)]
    #[case("de-DE", Locale::EnUs)]
    #[case("ita-lian", Locale::EnUs)]
    #[case("", Locale::EnUs)]
    fn it_should_choose_the_closest_locale(#[case] tag: &str, #[case] expected: Locale) {
        assert_eq!(expected, Locale::from_tag(tag));
    }

    #[test]
    fn it_should_have_the_same_keys_in_every_locale() {
        assert!(!keys(Locale::EnUs).is_empty());
        assert_eq!(keys(Locale::EnUs), keys(Locale::ItIt));
    }

    #[test]
    fn it_should_change_the_locale_at_run_time() {
        let mut localization = assert_ok!(Localization::new(Locale::EnUs));
        assert_eq!("Quit", localization.text("menu-quit"));

        localization.set_locale(Locale::ItIt);

        assert_eq!(Locale::ItIt, localization.locale());
        assert_eq!("Esci", localization.text("menu-quit"));
    }

    #[test]
    fn it_should_fall_back_to_english_when_a_translation_is_missing() {
        let localization = Localization {
            english: assert_ok!(bundle(Locale::EnUs, "only-english = Hello")),
            italian: assert_ok!(bundle(Locale::ItIt, "other = Altro")),
            locale: Locale::ItIt,
        };

        assert_eq!("Hello", localization.text("only-english"));
    }

    #[test]
    fn it_should_return_the_key_when_no_locale_has_it() {
        let localization = assert_ok!(Localization::new(Locale::ItIt));

        assert_eq!("not-a-key", localization.text("not-a-key"));
    }

    #[rstest]
    #[case(Locale::EnUs, "Turnout T1: diverging")]
    #[case(Locale::ItIt, "Scambio T1: deviato")]
    fn it_should_put_the_values_in_the_text(#[case] locale: Locale, #[case] expected: &str) {
        let localization = assert_ok!(Localization::new(locale));
        let state = localization.text("panel-state-thrown");

        let text = localization.text_with("panel-turnout", &[("name", "T1".to_owned()), ("state", state)]);

        assert_eq!(expected, text);
    }

    #[test]
    fn it_should_use_the_same_variables_in_every_locale() {
        let variables = |locale: Locale| -> Vec<(&str, BTreeSet<&str>)> {
            let mut variables: Vec<_> = locale
                .source()
                .lines()
                .filter_map(|line| line.split_once(" = "))
                .map(|(key, text)| {
                    let names = text.split("{ $").skip(1).filter_map(|rest| rest.split(' ').next());
                    (key, names.collect())
                })
                .collect();
            variables.sort();
            variables
        };

        assert_eq!(variables(Locale::EnUs), variables(Locale::ItIt));
    }

    #[test]
    fn it_should_reject_invalid_translations() {
        let error = assert_err!(bundle(Locale::EnUs, "= no key").map(|_| ()));
        assert!(matches!(error, LocalizationError::Syntax { .. }));

        let error = assert_err!(bundle(Locale::EnUs, "same = A\nsame = B").map(|_| ()));
        assert!(matches!(error, LocalizationError::RepeatedKey { .. }));
    }
}
