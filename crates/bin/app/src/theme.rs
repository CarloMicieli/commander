//! The look of the application: the day and night palettes, the Barlow typeface and the size of the controls.

use eframe::egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, Style, TextStyle, Theme,
    ThemePreference, Visuals, style::WidgetVisuals, vec2,
};
use std::sync::Arc;

/// The colours of one theme, named after their role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Selected items, links and visible focus.
    pub accent: Color32,
    /// Lines between areas and around controls.
    pub border: Color32,
    /// The sign of a working connection.
    pub connected: Color32,
    /// Background of the buttons.
    pub control: Color32,
    /// Background of the track panel.
    pub desk: Color32,
    /// Text on the accent colour.
    pub on_accent: Color32,
    /// Background of the bars, the menus and the dialogs.
    pub surface: Color32,
    /// Main text.
    pub text: Color32,
    /// Secondary text.
    pub text_muted: Color32,
}

impl Palette {
    /// Returns the colours of `theme`.
    pub fn of(theme: Theme) -> &'static Self {
        match theme {
            Theme::Dark => &NIGHT,
            Theme::Light => &DAY,
        }
    }
}

/// The palette of the light theme.
pub const DAY: Palette = Palette {
    accent: Color32::from_rgb(0x1C, 0x5A, 0x94),
    border: Color32::from_rgb(0xC5, 0xCE, 0xBF),
    connected: Color32::from_rgb(0x1F, 0x7A, 0x48),
    control: Color32::from_rgb(0xE4, 0xE9, 0xDF),
    desk: Color32::from_rgb(0xCB, 0xD5, 0xC6),
    on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    surface: Color32::from_rgb(0xF5, 0xF7, 0xF2),
    text: Color32::from_rgb(0x1C, 0x28, 0x24),
    text_muted: Color32::from_rgb(0x53, 0x62, 0x5B),
};
/// The palette of the dark theme, for dark layout rooms.
pub const NIGHT: Palette = Palette {
    accent: Color32::from_rgb(0x74, 0xB4, 0xEC),
    border: Color32::from_rgb(0x43, 0x52, 0x4B),
    connected: Color32::from_rgb(0x3C, 0xC4, 0x7A),
    control: Color32::from_rgb(0x30, 0x3C, 0x37),
    desk: Color32::from_rgb(0x1A, 0x23, 0x20),
    on_accent: Color32::from_rgb(0x10, 0x20, 0x2E),
    surface: Color32::from_rgb(0x23, 0x2D, 0x29),
    text: Color32::from_rgb(0xE8, 0xEE, 0xE9),
    text_muted: Color32::from_rgb(0xA6, 0xB5, 0xAC),
};

/// Background of the button that stops all trains, and of the most serious messages. It is the same
/// in both themes, to be found without looking for it.
pub const STOP: Color32 = Color32::from_rgb(0xB9, 0x2A, 0x24);
/// Background of the other messages.
pub const WARNING: Color32 = Color32::from_rgb(0x8F, 0x52, 0x00);
/// Text on [`STOP`] and on [`WARNING`].
pub const ON_ALERT: Color32 = Color32::WHITE;

/// Height of the top bar, in points.
pub const TOP_BAR_HEIGHT: f32 = 64.0;
/// Smallest height of a main control, in points. It suits touch screens.
pub const CONTROL_HEIGHT: f32 = 44.0;
/// Space between the edge of an area and its content, in points.
pub const PADDING: i8 = 16;

const CORNER_RADIUS: CornerRadius = CornerRadius::same(8);
const REGULAR: &str = "Barlow-Regular";
const SEMI_BOLD: &str = "Barlow-SemiBold";

/// Applies the fonts and the styles of both themes to `ctx`.
///
/// The theme follows the operating system, and is the light one when the system does not report any.
pub fn install(ctx: &Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(ThemePreference::System);
    ctx.options_mut(|options| options.fallback_theme = Theme::Light);
    for theme in [Theme::Dark, Theme::Light] {
        ctx.style_mut_of(theme, |style| apply_style(style, theme));
    }
}

/// Returns the semi-bold typeface at `size` points, for titles.
///
/// [`install`] must have been called on the context that draws the text.
pub fn semi_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMI_BOLD.into()))
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        REGULAR.to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../../../assets/fonts/barlow/Barlow-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        SEMI_BOLD.to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../../../assets/fonts/barlow/Barlow-SemiBold.ttf"
        ))),
    );

    // The fonts of egui stay behind Barlow, for the symbols that it does not have.
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let with_fallback = |name: &str| -> Vec<String> {
        std::iter::once(name.to_owned())
            .chain(fallback.iter().cloned())
            .collect()
    };
    let regular = with_fallback(REGULAR);
    let semi_bold = with_fallback(SEMI_BOLD);
    layout::fonts::add_to(&mut fonts);
    fonts.families.insert(FontFamily::Proportional, regular);
    fonts.families.insert(FontFamily::Name(SEMI_BOLD.into()), semi_bold);
    fonts
}

fn apply_style(style: &mut Style, theme: Theme) {
    style.text_styles.extend([
        (TextStyle::Small, FontId::proportional(14.0)),
        (TextStyle::Body, FontId::proportional(16.0)),
        (TextStyle::Button, FontId::proportional(16.0)),
        (TextStyle::Heading, semi_bold(20.0)),
    ]);
    style.spacing.interact_size.y = CONTROL_HEIGHT;
    style.spacing.button_padding = vec2(14.0, 4.0);
    style.spacing.item_spacing = vec2(8.0, 8.0);
    style.visuals = visuals(theme);
}

fn visuals(theme: Theme) -> Visuals {
    let palette = Palette::of(theme);
    let mut visuals = match theme {
        Theme::Dark => Visuals::dark(),
        Theme::Light => Visuals::light(),
    };
    visuals.panel_fill = palette.desk;
    visuals.window_fill = palette.surface;
    visuals.window_stroke = Stroke::new(1.0, palette.border);
    visuals.window_corner_radius = CORNER_RADIUS;
    visuals.menu_corner_radius = CORNER_RADIUS;
    visuals.hyperlink_color = palette.accent;
    visuals.weak_text_color = Some(palette.text_muted);
    visuals.selection.bg_fill = palette.accent;
    visuals.selection.stroke = Stroke::new(1.0, palette.on_accent);

    let widgets = &mut visuals.widgets;
    set_widget(
        &mut widgets.noninteractive,
        palette.surface,
        palette.border,
        palette.text,
    );
    set_widget(&mut widgets.inactive, palette.control, palette.border, palette.text);
    set_widget(&mut widgets.hovered, palette.control, palette.text_muted, palette.text);
    // Also the look of the widget with the keyboard focus.
    set_widget(&mut widgets.active, palette.control, palette.accent, palette.text);
    widgets.active.bg_stroke.width = 2.0;
    set_widget(&mut widgets.open, palette.control, palette.border, palette.text);
    visuals
}

fn set_widget(widget: &mut WidgetVisuals, fill: Color32, border: Color32, text: Color32) {
    widget.bg_fill = fill;
    widget.weak_bg_fill = fill;
    widget.bg_stroke = Stroke::new(1.0, border);
    widget.fg_stroke = Stroke::new(1.0, text);
    widget.corner_radius = CORNER_RADIUS;
    widget.expansion = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_some;
    use eframe::egui::RawInput;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    /// Runs one pass in which the platform reports `system_theme`, and returns the visuals it used.
    fn visuals_with(ctx: &Context, system_theme: Option<Theme>) -> Visuals {
        let input = RawInput {
            system_theme,
            ..Default::default()
        };
        let mut used = None;
        let mut output = ctx.run_ui(input, |ui| used = Some(ui.visuals().clone()));
        // Nothing draws the textures, and egui panics when they are dropped without being handled.
        output.textures_delta.clear();
        assert_some!(used)
    }

    #[rstest]
    #[case(None, DAY)]
    #[case(Some(Theme::Light), DAY)]
    #[case(Some(Theme::Dark), NIGHT)]
    fn it_should_use_the_palette_of_the_system_theme(#[case] system_theme: Option<Theme>, #[case] palette: Palette) {
        let ctx = Context::default();
        install(&ctx);

        let visuals = visuals_with(&ctx, system_theme);

        assert_eq!(palette.desk, visuals.panel_fill);
        assert_eq!(palette.surface, visuals.window_fill);
        assert_eq!(palette.text, visuals.text_color());
        assert_eq!(palette.on_accent, visuals.selection.stroke.color);
    }

    #[test]
    fn it_should_swap_the_palette_when_the_system_theme_changes() {
        let ctx = Context::default();
        install(&ctx);

        assert_eq!(DAY.desk, visuals_with(&ctx, Some(Theme::Light)).panel_fill);
        assert_eq!(NIGHT.desk, visuals_with(&ctx, Some(Theme::Dark)).panel_fill);
        assert_eq!(DAY.desk, visuals_with(&ctx, Some(Theme::Light)).panel_fill);
    }
}
