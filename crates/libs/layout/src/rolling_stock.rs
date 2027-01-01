//! The drawings of locomotives, coaches and wagons.
//!
//! The files are in `assets/rolling-stock`, and have their own licence. egui only fills convex
//! shapes, so each drawing becomes an image at the size in use.

use crate::texts::Texts;
use common::locomotive::SymbolId;
use egui::{Color32, ColorImage, Context, Painter, Pos2, Rect, TextureHandle, TextureOptions, Vec2, pos2, vec2};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, Options, Resolvers, Tree};
use std::collections::HashMap;
use thiserror::Error;

/// The size of every drawing, in its own units. The vehicle is in the middle.
const DRAWING_HEIGHT: f32 = 60.0;
const DRAWING_WIDTH: f32 = 280.0;
/// Free space at each end of a vehicle, for the lines on its border.
const MARGIN: f32 = 1.0;
/// The images made in one frame. The others follow in the next ones, so a long list never stops
/// the window.
const MAX_NEW_IMAGES: u8 = 4;
/// The images to keep. A list of all the symbols fits twice.
const MAX_IMAGES: usize = 512;
/// Drawn instead of a symbol that this version does not have.
const UNKNOWN: &str = "generic/generic-vehicle";

static CATALOGUE: &[Symbol] = &include!(concat!(env!("OUT_DIR"), "/rolling_stock.rs"));

/// The prototypes that do not run alone have names like the ones of locomotives and railcars.
const TRACTION_PROTOTYPES: [&str; 9] = ["214", "ale", "aln", "az", "d1", "d3", "d4", "etr", "gr"];
const TRACTION_KINDS: [&str; 9] = [
    "diesel-locomotive",
    "electric-locomotive",
    "electric-multiple-unit",
    "high-speed-train",
    "locomotive",
    "power-car",
    "railcar",
    "steam-locomotive",
    "train-set",
];

/// Why a drawing cannot become an image.
#[derive(Debug, Error)]
enum DrawingError {
    #[error("the file has no `{0}`")]
    MissingAttribute(&'static str),
    #[error("the image would be empty or too large")]
    Size,
    #[error("the file is not valid")]
    Svg(#[from] usvg::Error),
}

/// What a drawing shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymbolKind {
    /// A coach or a wagon.
    Car,
    /// A locomotive or a railcar, which has a decoder.
    Traction,
}

/// A drawing of the catalogue.
#[derive(Debug, PartialEq, Eq)]
pub struct Symbol {
    id: &'static str,
    svg: &'static str,
}

impl Symbol {
    /// Returns every drawing, in the order of the folders and of the names.
    pub fn all() -> &'static [Self] {
        CATALOGUE
    }

    /// Returns a drawing, or `None` when this version does not have it.
    pub fn find(id: &SymbolId) -> Option<&'static Self> {
        Self::named(id.as_str())
    }

    fn named(id: &str) -> Option<&'static Self> {
        CATALOGUE.iter().find(|symbol| symbol.id == id)
    }

    /// Returns the identifier to store.
    pub fn id(&self) -> Option<SymbolId> {
        // A test checks that the name of every file is valid.
        SymbolId::new(self.id).ok()
    }

    /// Returns what the drawing shows.
    pub fn kind(&self) -> SymbolKind {
        let parts = Name::of(self.id);
        let is_traction = match parts.kind {
            Some(kind) => TRACTION_KINDS.contains(&kind),
            None => {
                let series = parts.series.split_once('-').map_or("", |(_, series)| series);
                let electric = series
                    .strip_prefix('e')
                    .is_some_and(|number| number.starts_with(|first: char| first.is_ascii_digit()));
                electric || TRACTION_PROTOTYPES.iter().any(|prefix| series.starts_with(prefix))
            }
        };
        if is_traction {
            SymbolKind::Traction
        } else {
            SymbolKind::Car
        }
    }

    /// Returns the name to show, such as `FS E464` or `FS UIC X – Compartment coach`.
    pub fn label(&self, texts: &dyn Texts) -> String {
        let parts = Name::of(self.id);
        let kind = parts.kind.map(|kind| texts.text(&format!("vehicle-{kind}")));
        let series = (!parts.series.is_empty()).then(|| readable(parts.series));
        let name = series.into_iter().chain(kind).collect::<Vec<_>>().join(" – ");
        match parts.livery {
            Some(livery) => format!("{name} ({})", readable(livery)),
            None => name,
        }
    }

    /// Returns the size of the vehicle when it is `height` points high.
    pub fn size(&self, height: f32) -> Vec2 {
        let length = self.length().unwrap_or(DRAWING_WIDTH);
        vec2((length + MARGIN * 2.0) / DRAWING_HEIGHT, 1.0) * height
    }

    fn length(&self) -> Result<f32, DrawingError> {
        let attribute = "data-length";
        let missing = DrawingError::MissingAttribute(attribute);
        let (_, rest) = self.svg.split_once(attribute).ok_or(missing)?;
        rest.split('"')
            .nth(1)
            .and_then(|length| length.parse().ok())
            .ok_or(DrawingError::MissingAttribute(attribute))
    }

    /// Draws the vehicle, `height` pixels high, without the free space around it.
    fn image(&self, height: u32) -> Result<ColorImage, DrawingError> {
        let tree = Tree::from_str(&with_own_colors(self.svg), &Options::default(), &Resolvers::default())?;
        let size = self.size(height as f32);
        let scale = height as f32 / DRAWING_HEIGHT;
        let mut pixels = Pixmap::new(size.x.ceil() as u32, height).ok_or(DrawingError::Size)?;
        let left = (DRAWING_WIDTH - self.length()?) / 2.0 - MARGIN;
        let transform = Transform::from_translate(-left, 0.0).post_scale(scale, scale);
        resvg::render(&tree, transform, &mut pixels.as_mut());
        let size = [pixels.width() as usize, pixels.height() as usize];
        Ok(ColorImage::from_rgba_premultiplied(size, pixels.data()))
    }
}

/// The parts of an identifier: `families/series.kind--livery`, `generic/kind` or
/// `prototypes/series--livery`.
struct Name {
    kind: Option<&'static str>,
    livery: Option<&'static str>,
    series: &'static str,
}

impl Name {
    fn of(id: &'static str) -> Self {
        let (folder, name) = id.split_once('/').unwrap_or(("", id));
        let (name, livery) = match name.split_once("--") {
            Some((name, livery)) => (name, Some(livery)),
            None => (name, None),
        };
        let (series, kind) = match (folder, name.split_once('.')) {
            // `railcar.power-car` is a more precise kind.
            ("generic", Some((_, kind))) => ("", Some(kind)),
            ("generic", None) => ("", Some(name)),
            (_, Some((series, kind))) => (series, Some(kind)),
            (_, None) => (name, None),
        };
        Self { kind, livery, series }
    }
}

/// Returns a part of an identifier as it is painted on the vehicles, such as `FS ALn 668`.
fn readable(text: &str) -> String {
    /// The classes that are not written in capitals: railcars, their trailers and steam groups.
    const CLASSES: [(&str, &str); 5] = [("ale", "ALe"), ("aln", "ALn"), ("gr", "Gr"), ("le", "Le"), ("ln", "Ln")];
    let word = |word: &str| {
        CLASSES
            .iter()
            .find_map(|(class, written)| {
                let number = word.strip_prefix(class)?;
                let is_number = number.chars().all(|digit| digit.is_ascii_digit());
                is_number.then(|| format!("{written}{number}"))
            })
            .unwrap_or_else(|| word.to_uppercase())
    };
    text.split('-').map(word).collect::<Vec<_>>().join(" ")
}

/// Replaces every `var(--name, color)` with its color, because the files are made for the web.
fn with_own_colors(svg: &str) -> String {
    let mut result = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some((before, after)) = rest.split_once("var(") {
        result.push_str(before);
        let (variable, after) = after.split_once(')').unwrap_or((after, ""));
        result.push_str(variable.split_once(',').map_or("none", |(_, color)| color.trim()));
        rest = after;
    }
    result.push_str(rest);
    result
}

/// The images of the drawings in use.
#[derive(Default)]
pub struct SymbolImages {
    images: HashMap<(&'static str, u32), Option<TextureHandle>>,
    new_images: u8,
    pass: u64,
}

impl SymbolImages {
    /// Draws a vehicle with its lower left corner at `corner`, and returns the place that it takes.
    ///
    /// The image of a new drawing can appear a few frames later.
    pub fn paint(&mut self, painter: &Painter, id: &SymbolId, corner: Pos2, height: f32) -> Rect {
        let Some(symbol) = Symbol::find(id).or_else(|| Symbol::named(UNKNOWN)) else {
            return Rect::from_min_size(corner, Vec2::ZERO);
        };
        let size = symbol.size(height);
        let rect = Rect::from_min_size(corner - vec2(0.0, size.y), size);
        if painter.clip_rect().intersects(rect)
            && let Some(image) = self.image(painter.ctx(), symbol, height)
        {
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(image.id(), rect, whole, Color32::WHITE);
        }
        rect
    }

    /// Draws a locomotive with the vehicles behind it, in `rect`. They become smaller when they do
    /// not fit. The locomotive is on the left, because the drawings face that way.
    pub fn paint_train<'a>(
        &mut self,
        painter: &Painter,
        vehicles: impl Iterator<Item = &'a SymbolId> + Clone,
        rect: Rect,
    ) {
        let width: f32 = vehicles.clone().map(|id| vehicle_size(id, rect.height()).x).sum();
        let height = rect.height() * (rect.width() / width.max(1.0)).min(1.0);
        let mut corner = pos2(
            rect.center().x - width.min(rect.width()) / 2.0,
            rect.center().y + height / 2.0,
        );
        for id in vehicles {
            corner.x = self.paint(painter, id, corner, height).right();
        }
    }

    fn image(&mut self, ctx: &Context, symbol: &'static Symbol, height: f32) -> Option<&TextureHandle> {
        let pass = ctx.cumulative_pass_nr();
        if pass != self.pass {
            (self.pass, self.new_images) = (pass, 0);
            if self.images.len() > MAX_IMAGES {
                self.images.clear();
            }
        }
        let key = (symbol.id, (height * ctx.pixels_per_point()).round().max(1.0) as u32);
        if !self.images.contains_key(&key) {
            if self.new_images == MAX_NEW_IMAGES {
                ctx.request_repaint();
                return None;
            }
            self.new_images += 1;
            // A test checks that every drawing is valid.
            let image = symbol.image(key.1).ok();
            let texture = image.map(|image| ctx.load_texture(symbol.id, image, TextureOptions::LINEAR));
            self.images.insert(key, texture);
        }
        self.images.get(&key)?.as_ref()
    }
}

fn vehicle_size(id: &SymbolId, height: f32) -> Vec2 {
    Symbol::find(id)
        .or_else(|| Symbol::named(UNKNOWN))
        .map_or(Vec2::ZERO, |symbol| symbol.size(height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_ge, assert_ok, assert_some};
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use std::collections::BTreeSet;

    /// Returns the keys instead of translations.
    struct Keys;

    impl Texts for Keys {
        fn text(&self, key: &str) -> String {
            key.to_owned()
        }

        fn text_with(&self, key: &str, _values: &[(&str, String)]) -> String {
            key.to_owned()
        }
    }

    fn symbol(id: &str) -> &'static Symbol {
        assert_some!(Symbol::named(id))
    }

    #[test]
    fn it_should_draw_every_symbol() {
        assert_eq!(212, Symbol::all().len());
        for symbol in Symbol::all() {
            assert_some!(symbol.id(), "{}", symbol.id);
            let image = assert_ok!(symbol.image(30), "{}", symbol.id);

            let painted = image.pixels().iter().filter(|pixel| pixel.a() > 0).count();
            // A flat wagon is the one with the most free space.
            assert_ge!(painted * 20, image.pixels().len(), "{} is almost empty", symbol.id);
        }
    }

    #[test]
    fn it_should_find_every_symbol_by_its_identifier() {
        for symbol in Symbol::all() {
            assert_eq!(Some(symbol), Symbol::find(&assert_some!(symbol.id())));
        }
        assert_eq!(None, Symbol::find(&assert_ok!(SymbolId::new("prototypes/fs-e999"))));
    }

    #[rstest]
    #[case("prototypes/fs-e464", "FS E464")]
    #[case("prototypes/fs-e444r--xmpr", "FS E444R (XMPR)")]
    #[case("prototypes/fs-aln663", "FS ALn663")]
    #[case("families/fs-aln-668.power-car", "FS ALn 668 – vehicle-power-car")]
    #[case("prototypes/fs-gr740", "FS Gr740")]
    #[case("families/fs-uic-x.compartment-coach", "FS UIC X – vehicle-compartment-coach")]
    #[case("generic/gondola", "vehicle-gondola")]
    #[case("generic/railcar.power-car", "vehicle-power-car")]
    fn it_should_name_a_symbol(#[case] id: &str, #[case] expected: &str) {
        assert_eq!(expected, symbol(id).label(&Keys));
    }

    #[rstest]
    #[case("prototypes/fs-214", SymbolKind::Traction)]
    #[case("prototypes/fs-aln668-3100-3300", SymbolKind::Traction)]
    #[case("prototypes/fs-d143", SymbolKind::Traction)]
    #[case("prototypes/fs-e655", SymbolKind::Traction)]
    #[case("prototypes/fs-etr401", SymbolKind::Traction)]
    #[case("prototypes/trenord-e464", SymbolKind::Traction)]
    #[case("families/fs-e-656.electric-locomotive", SymbolKind::Traction)]
    #[case("prototypes/fs-di90000", SymbolKind::Car)]
    #[case("prototypes/fs-dm", SymbolKind::Car)]
    #[case("prototypes/fs-le803", SymbolKind::Car)]
    #[case("prototypes/fs-gabs", SymbolKind::Car)]
    #[case("prototypes/obb-eurofima", SymbolKind::Car)]
    #[case("families/fs-e.gondola", SymbolKind::Car)]
    fn it_should_tell_locomotives_from_cars(#[case] id: &str, #[case] expected: SymbolKind) {
        assert_eq!(expected, symbol(id).kind());
    }

    #[test]
    fn it_should_translate_every_kind_of_vehicle() {
        let kinds: BTreeSet<_> = Symbol::all()
            .iter()
            .filter_map(|symbol| Name::of(symbol.id).kind)
            .collect();
        for translations in [
            include_str!("../../../../assets/i18n/en-US/app.ftl"),
            include_str!("../../../../assets/i18n/it-IT/app.ftl"),
        ] {
            for kind in &kinds {
                let key = format!("\nvehicle-{kind} = ");
                assert!(translations.contains(&key), "`vehicle-{kind}` has no translation");
            }
        }
    }

    #[rstest]
    #[case(r#"fill="var(--symbol-body, #cdd0d2)" d="M0 0""#, r##"fill="#cdd0d2" d="M0 0""##)]
    #[case(r#"fill="var(--symbol-body)""#, r#"fill="none""#)]
    #[case("fill=\"#123\"", "fill=\"#123\"")]
    fn it_should_use_the_colors_of_the_file(#[case] svg: &str, #[case] expected: &str) {
        assert_eq!(expected, with_own_colors(svg));
    }

    #[test]
    fn it_should_keep_the_proportions_of_the_vehicles() {
        let size = symbol("families/fs-e-656.electric-locomotive").size(60.0);

        assert_eq!(vec2(185.0, 60.0), size);
    }

    #[test]
    fn it_should_make_only_a_few_images_in_a_frame() {
        let ctx = Context::default();
        let mut images = SymbolImages::default();
        let mut frame = || {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                for symbol in &Symbol::all()[..10] {
                    images.image(ui.ctx(), symbol, 20.0);
                }
            });
            output.textures_delta.clear();
            images.images.len()
        };

        assert_eq!([4, 8, 10, 10], [frame(), frame(), frame(), frame()]);
    }
}
