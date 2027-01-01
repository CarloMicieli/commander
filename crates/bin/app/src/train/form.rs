//! The form to add or to change a train.

use crate::localization::Localization;
use crate::theme::{self, Palette};
use common::address::LocomotiveAddress;
use common::equipment::Equipment;
use common::id::LocomotiveId;
use common::locomotive::{Locomotive, SymbolId};
use common::name::LocomotiveName;
use common::speed::SpeedLimit;
use eframe::egui::{
    Align2, Button, Context, FontId, Frame, Id, Margin, Modal, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind,
    TextEdit, Ui, WidgetInfo, vec2,
};
use layout::rolling_stock::{Symbol, SymbolImages, SymbolKind};

const DEFAULT_TOP_SPEED: &str = "120";
const FIELD_MARGIN: Margin = Margin::symmetric(12, 11);
const FIELDS_WIDTH: f32 = 250.0;
const LIST_HEIGHT: f32 = 300.0;
const PREVIEW_HEIGHT: f32 = 44.0;
const ROW_HEIGHT: f32 = 56.0;
const WIDTH: f32 = 760.0;

/// What the user decided in the form.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum FormAction {
    Close,
    Remove(LocomotiveId),
    Save(Locomotive),
}

/// What the user is writing.
#[derive(Debug)]
pub(super) struct LocomotiveForm {
    address: String,
    cars: Vec<SymbolId>,
    id: LocomotiveId,
    /// Asks again before it removes the train.
    is_removing: bool,
    /// A new train has nothing to remove.
    is_new: bool,
    /// Whether the list has locomotives or cars.
    list: SymbolKind,
    name: String,
    search: String,
    /// The user tried to save: from now on the form shows what is wrong.
    shows_errors: bool,
    symbol: SymbolId,
    top_speed: String,
}

impl LocomotiveForm {
    /// Starts with the first locomotive of the catalogue, which a test checks that there is.
    pub(super) fn new_train() -> Option<Self> {
        let symbol = Symbol::all()
            .iter()
            .find(|symbol| symbol.kind() == SymbolKind::Traction)?
            .id()?;
        Some(Self {
            address: String::new(),
            cars: Vec::new(),
            id: LocomotiveId::random(),
            is_new: true,
            is_removing: false,
            list: SymbolKind::Traction,
            name: String::new(),
            search: String::new(),
            shows_errors: false,
            symbol,
            top_speed: DEFAULT_TOP_SPEED.to_owned(),
        })
    }

    pub(super) fn edit(locomotive: &Locomotive) -> Self {
        Self {
            address: locomotive.address.value().to_string(),
            cars: locomotive.cars.clone(),
            id: locomotive.id,
            is_new: false,
            is_removing: false,
            list: SymbolKind::Traction,
            name: locomotive.name.to_string(),
            search: String::new(),
            shows_errors: false,
            symbol: locomotive.symbol.clone(),
            top_speed: locomotive.top_speed.km_per_hour().to_string(),
        }
    }

    /// Returns the train, or the key of the text that explains what is wrong.
    fn locomotive(&self, equipment: &Equipment) -> Result<Locomotive, &'static str> {
        let name = LocomotiveName::new(self.name.trim()).map_err(|_| "form-error-name")?;
        let address = self
            .address
            .trim()
            .parse()
            .ok()
            .and_then(|address| LocomotiveAddress::new(address).ok())
            .ok_or("form-error-address")?;
        let others = equipment.locomotives().iter().filter(|other| other.id != self.id);
        if others.into_iter().any(|other| other.address == address) {
            return Err("form-error-address-in-use");
        }
        let top_speed = self
            .top_speed
            .trim()
            .parse()
            .ok()
            .and_then(|speed| SpeedLimit::from_km_per_hour(speed).ok())
            .ok_or("form-error-top-speed")?;
        Ok(Locomotive {
            address,
            cars: self.cars.clone(),
            id: self.id,
            name,
            symbol: self.symbol.clone(),
            top_speed,
        })
    }

    pub(super) fn show(
        &mut self,
        ctx: &Context,
        images: &mut SymbolImages,
        equipment: &Equipment,
        texts: &Localization,
    ) -> Option<FormAction> {
        let frame = Frame::popup(&ctx.global_style()).inner_margin(f32::from(theme::PADDING));
        let modal = Modal::new(Id::unique("train-form")).frame(frame).show(ctx, |ui| {
            ui.set_width(WIDTH);
            let (place, _) = ui.allocate_exact_size(vec2(WIDTH, PREVIEW_HEIGHT), Sense::hover());
            images.paint_train(ui.painter(), std::iter::once(&self.symbol).chain(&self.cars), place);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(FIELDS_WIDTH);
                    self.fields(ui, texts);
                });
                ui.vertical(|ui| self.catalogue(ui, images, texts));
            });
            ui.separator();
            self.decide(ui, equipment, texts)
        });
        let should_close = modal.should_close();
        modal.inner.or(should_close.then_some(FormAction::Close))
    }

    fn fields(&mut self, ui: &mut Ui, texts: &Localization) {
        let title = if self.is_new {
            "form-title-new"
        } else {
            "form-title-edit"
        };
        ui.heading(texts.text(title));
        for (key, text) in [
            ("form-name", &mut self.name),
            ("form-address", &mut self.address),
            ("form-top-speed", &mut self.top_speed),
        ] {
            let label = ui.label(texts.text(key));
            ui.add(
                TextEdit::singleline(text)
                    .desired_width(f32::INFINITY)
                    .margin(FIELD_MARGIN),
            )
            .labelled_by(label.id);
        }
    }

    /// Shows the drawings. A locomotive replaces the one of the train, and a car goes behind it.
    fn catalogue(&mut self, ui: &mut Ui, images: &mut SymbolImages, texts: &Localization) {
        ui.horizontal(|ui| {
            for (kind, key) in [
                (SymbolKind::Traction, "form-locomotives"),
                (SymbolKind::Car, "form-cars"),
            ] {
                let button = Button::new(texts.text(key)).selected(self.list == kind);
                if ui.add(button).clicked() {
                    self.list = kind;
                }
            }
            let remove = Button::new(texts.text("form-remove-car"));
            if ui.add_enabled(!self.cars.is_empty(), remove).clicked() {
                self.cars.pop();
            }
        });
        let hint = texts.text("form-search");
        let search = ui.add(
            TextEdit::singleline(&mut self.search)
                .desired_width(f32::INFINITY)
                .hint_text(&hint)
                .margin(FIELD_MARGIN),
        );
        search.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, &hint));

        let words: Vec<_> = self.search.split_whitespace().map(normalized).collect();
        let found: Vec<_> = Symbol::all()
            .iter()
            .filter(|symbol| symbol.kind() == self.list)
            .filter_map(|symbol| Some((symbol.id()?, symbol.label(texts))))
            .filter(|(_, label)| {
                let label = normalized(label);
                words.iter().all(|word| label.contains(word.as_str()))
            })
            .collect();
        if found.is_empty() {
            ui.weak(texts.text("form-nothing-found"));
        }
        let mut chosen = None;
        ScrollArea::vertical()
            // The list starts from the top when its content changes.
            .id_salt((self.list, &self.search))
            .auto_shrink(false)
            .max_height(LIST_HEIGHT)
            .show_rows(ui, ROW_HEIGHT, found.len(), |ui, rows| {
                for (id, label) in found.into_iter().take(rows.end).skip(rows.start) {
                    if row(
                        ui,
                        images,
                        &id,
                        &label,
                        self.list == SymbolKind::Traction && id == self.symbol,
                    ) {
                        chosen = Some((id, label));
                    }
                }
            });
        if let Some((id, label)) = chosen {
            match self.list {
                SymbolKind::Car => self.cars.push(id),
                SymbolKind::Traction => {
                    self.symbol = id;
                    if self.name.trim().is_empty() {
                        self.name = label;
                    }
                }
            }
        }
    }

    fn decide(&mut self, ui: &mut Ui, equipment: &Equipment, texts: &Localization) -> Option<FormAction> {
        let result = self.locomotive(equipment);
        let mut action = None;
        ui.horizontal(|ui| {
            if self.is_removing {
                ui.label(texts.text("form-remove-question"));
                if ui.button(texts.text("form-remove-confirm")).clicked() {
                    action = Some(FormAction::Remove(self.id));
                }
                if ui.button(texts.text("form-remove-cancel")).clicked() {
                    self.is_removing = false;
                }
                return;
            }
            if ui.button(texts.text("form-save")).clicked() {
                self.shows_errors = true;
                action = result.clone().ok().map(FormAction::Save);
            }
            if ui.button(texts.text("form-cancel")).clicked() {
                action = Some(FormAction::Close);
            }
            if !self.is_new && ui.button(texts.text("form-remove")).clicked() {
                self.is_removing = true;
            }
            if let Err(key) = result
                && self.shows_errors
            {
                ui.label(RichText::new(texts.text(key)).color(ui.visuals().error_fg_color));
            }
        });
        action
    }
}

/// Shows one drawing of the list. Returns whether the user chose it.
fn row(ui: &mut Ui, images: &mut SymbolImages, id: &SymbolId, label: &str, is_selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_selected, label));
    let palette = Palette::of(ui.ctx().theme());
    let visuals = ui.style().interact(&response);
    let stroke = if is_selected {
        Stroke::new(2.5, palette.accent)
    } else {
        visuals.bg_stroke
    };
    let painter = ui.painter_at(rect);
    painter.rect(rect, visuals.corner_radius, palette.control, stroke, StrokeKind::Inside);
    painter.text(
        rect.left_top() + vec2(10.0, 4.0),
        Align2::LEFT_TOP,
        label,
        FontId::proportional(14.0),
        palette.text,
    );
    images.paint(&painter, id, rect.left_bottom() + vec2(10.0, -4.0), 28.0);
    response.clicked()
}

/// Ignores spaces and capitals, so that `e 656` finds `E656` and the other way round.
fn normalized(text: &str) -> String {
    text.chars()
        .filter(|letter| letter.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
