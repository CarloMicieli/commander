//! The typeface of the station name signs.

use egui::{FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;

const SIGN: &str = "Jost-Medium";

/// Adds the typeface of the signs to `fonts`. The application calls it once, at startup.
///
/// The characters that it does not have come from the proportional family.
pub fn add_to(fonts: &mut FontDefinitions) {
    fonts.font_data.insert(
        SIGN.to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../../../assets/fonts/jost/Jost-500-Medium.ttf"
        ))),
    );
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned();
    let family = std::iter::once(SIGN.to_owned())
        .chain(fallback.unwrap_or_default())
        .collect();
    fonts.families.insert(FontFamily::Name(SIGN.into()), family);
}

/// Returns the typeface of the signs: Jost, which is open and has the shapes of Futura.
///
/// [`add_to`] must have been called for the context that draws the text.
pub fn sign(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SIGN.into()))
}
