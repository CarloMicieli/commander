//! The colours of the diagram, named after their role.

use egui::{Color32, Theme};

/// The colours of the diagram in one theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiagramColors {
    /// Background of a block.
    pub block: Color32,
    /// Background of the panel.
    pub desk: Color32,
    /// A place where a piece cannot go.
    pub forbidden: Color32,
    /// Lines between the tiles.
    pub grid: Color32,
    /// Mast and foot of a signal.
    pub mast: Color32,
    /// Background of a platform.
    pub platform: Color32,
    /// Border of a platform.
    pub platform_border: Color32,
    /// Selected pieces, and a place where a piece can go.
    pub selection: Color32,
    /// Main text.
    pub text: Color32,
    /// Secondary text.
    pub text_muted: Color32,
    /// Tracks.
    pub track: Color32,
    /// The route of a turnout that a train cannot follow now.
    pub track_inactive: Color32,
    /// Something that the command station did not confirm yet.
    pub waiting: Color32,
}

impl DiagramColors {
    /// Returns the colours of `theme`.
    pub fn of(theme: Theme) -> &'static Self {
        match theme {
            Theme::Dark => &NIGHT,
            Theme::Light => &DAY,
        }
    }
}

const DAY: DiagramColors = DiagramColors {
    block: Color32::from_rgb(0xF5, 0xF7, 0xF2),
    desk: Color32::from_rgb(0xCB, 0xD5, 0xC6),
    forbidden: Color32::from_rgb(0xC2, 0x30, 0x2A),
    grid: Color32::from_rgb(0xBE, 0xCA, 0xB9),
    mast: Color32::from_rgb(0x1C, 0x28, 0x24),
    platform: Color32::from_rgb(0xE4, 0xE9, 0xDF),
    platform_border: Color32::from_rgb(0xC5, 0xCE, 0xBF),
    selection: Color32::from_rgb(0x1C, 0x5A, 0x94),
    text: Color32::from_rgb(0x1C, 0x28, 0x24),
    text_muted: Color32::from_rgb(0x53, 0x62, 0x5B),
    track: Color32::from_rgb(0x36, 0x45, 0x3F),
    track_inactive: Color32::from_rgb(0x9D, 0xAA, 0x9D),
    waiting: Color32::from_rgb(0x8F, 0x52, 0x00),
};
const NIGHT: DiagramColors = DiagramColors {
    block: Color32::from_rgb(0x23, 0x2D, 0x29),
    desk: Color32::from_rgb(0x1A, 0x23, 0x20),
    forbidden: Color32::from_rgb(0xEC, 0x6A, 0x5F),
    grid: Color32::from_rgb(0x24, 0x2F, 0x2B),
    mast: Color32::from_rgb(0xE8, 0xEE, 0xE9),
    platform: Color32::from_rgb(0x30, 0x3C, 0x37),
    platform_border: Color32::from_rgb(0x43, 0x52, 0x4B),
    selection: Color32::from_rgb(0x74, 0xB4, 0xEC),
    text: Color32::from_rgb(0xE8, 0xEE, 0xE9),
    text_muted: Color32::from_rgb(0xA6, 0xB5, 0xAC),
    track: Color32::from_rgb(0xA3, 0xB3, 0xAA),
    track_inactive: Color32::from_rgb(0x43, 0x52, 0x4B),
    waiting: Color32::from_rgb(0xF0, 0xAE, 0x3C),
};

/// The colours of the real objects, which are the same by day and by night.
pub mod fixed {
    use egui::Color32;

    /// A green light.
    pub const LIGHT_GREEN: Color32 = Color32::from_rgb(0x3C, 0xC4, 0x7A);
    /// A light that is off.
    pub const LIGHT_OFF: Color32 = Color32::from_rgb(0x3A, 0x45, 0x41);
    /// A red light.
    pub const LIGHT_RED: Color32 = Color32::from_rgb(0xEF, 0x52, 0x47);
    /// A white light.
    pub const LIGHT_WHITE: Color32 = Color32::WHITE;
    /// A yellow light.
    pub const LIGHT_YELLOW: Color32 = Color32::from_rgb(0xF9, 0xBC, 0x3A);
    /// The plate behind the lights.
    pub const PLATE: Color32 = Color32::from_rgb(0x0F, 0x15, 0x13);
    /// The border of the plate.
    pub const PLATE_BORDER: Color32 = Color32::from_rgb(0xF5, 0xF7, 0xF2);
    /// The older station name sign.
    pub const SIGN_BLACK: Color32 = Color32::from_rgb(0x12, 0x12, 0x12);
    /// The current station name sign.
    pub const SIGN_BLUE: Color32 = Color32::from_rgb(0x0B, 0x3F, 0x8C);
    /// The text and the border of both signs.
    pub const SIGN_TEXT: Color32 = Color32::WHITE;
}
