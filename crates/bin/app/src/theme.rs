//! The look of the application: the day palette, the Barlow typeface and the size of the controls.

use eframe::egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, Style, TextStyle, Theme,
    Visuals, style::WidgetVisuals, vec2,
};
use std::sync::Arc;

/// Background of the track panel.
pub const DESK: Color32 = Color32::from_rgb(0xCB, 0xD5, 0xC6);
/// Background of the bars, the menus and the dialogs.
pub const SURFACE: Color32 = Color32::from_rgb(0xF5, 0xF7, 0xF2);
/// Background of the buttons.
pub const CONTROL: Color32 = Color32::from_rgb(0xE4, 0xE9, 0xDF);
/// Lines between areas and around controls.
pub const BORDER: Color32 = Color32::from_rgb(0xC5, 0xCE, 0xBF);
/// Main text.
pub const TEXT: Color32 = Color32::from_rgb(0x1C, 0x28, 0x24);
/// Secondary text.
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x53, 0x62, 0x5B);
/// Selected items, links and visible focus.
pub const ACCENT: Color32 = Color32::from_rgb(0x1C, 0x5A, 0x94);

/// Height of the top bar, in points.
pub const TOP_BAR_HEIGHT: f32 = 64.0;
/// Smallest height of a main control, in points. It suits touch screens.
pub const CONTROL_HEIGHT: f32 = 44.0;
/// Space between the edge of an area and its content, in points.
pub const PADDING: i8 = 16;

const CORNER_RADIUS: CornerRadius = CornerRadius::same(8);
const REGULAR: &str = "Barlow-Regular";
const SEMI_BOLD: &str = "Barlow-SemiBold";

/// Applies the fonts and the style to `ctx`.
pub fn install(ctx: &Context) {
    ctx.set_fonts(fonts());
    // The night palette does not exist yet.
    ctx.set_theme(Theme::Light);
    ctx.all_styles_mut(apply_style);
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
    fonts.families.insert(FontFamily::Proportional, regular);
    fonts.families.insert(FontFamily::Name(SEMI_BOLD.into()), semi_bold);
    fonts
}

fn apply_style(style: &mut Style) {
    style.text_styles.extend([
        (TextStyle::Small, FontId::proportional(14.0)),
        (TextStyle::Body, FontId::proportional(16.0)),
        (TextStyle::Button, FontId::proportional(16.0)),
        (TextStyle::Heading, semi_bold(20.0)),
    ]);
    style.spacing.interact_size.y = CONTROL_HEIGHT;
    style.spacing.button_padding = vec2(14.0, 4.0);
    style.spacing.item_spacing = vec2(8.0, 8.0);
    style.visuals = visuals();
}

fn visuals() -> Visuals {
    let mut visuals = Visuals::light();
    visuals.panel_fill = DESK;
    visuals.window_fill = SURFACE;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = CORNER_RADIUS;
    visuals.menu_corner_radius = CORNER_RADIUS;
    visuals.hyperlink_color = ACCENT;
    visuals.weak_text_color = Some(TEXT_MUTED);
    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);

    let widgets = &mut visuals.widgets;
    set_widget(&mut widgets.noninteractive, SURFACE, BORDER);
    set_widget(&mut widgets.inactive, CONTROL, BORDER);
    set_widget(&mut widgets.hovered, CONTROL, TEXT_MUTED);
    // Also the look of the widget with the keyboard focus.
    set_widget(&mut widgets.active, CONTROL, ACCENT);
    widgets.active.bg_stroke.width = 2.0;
    set_widget(&mut widgets.open, CONTROL, BORDER);
    visuals
}

fn set_widget(widget: &mut WidgetVisuals, fill: Color32, border: Color32) {
    widget.bg_fill = fill;
    widget.weak_bg_fill = fill;
    widget.bg_stroke = Stroke::new(1.0, border);
    widget.fg_stroke = Stroke::new(1.0, TEXT);
    widget.corner_radius = CORNER_RADIUS;
    widget.expansion = 0.0;
}
