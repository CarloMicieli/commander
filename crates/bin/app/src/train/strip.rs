//! The trains at the bottom of the window.

use super::{TRAIN_KEYS, TrainAction, direction_key};
use crate::control::Snapshot;
use crate::localization::Localization;
use crate::theme::{self, Palette};
use common::id::LocomotiveId;
use common::locomotive::Locomotive;
use eframe::egui::{
    Align2, Button, FontId, Frame, Margin, Panel, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
    vec2,
};
use layout::rolling_stock::SymbolImages;

const CARD_WIDTH: f32 = 230.0;
const DRAWING_HEIGHT: f32 = 30.0;
const HEIGHT: f32 = 100.0;
const PADDING: f32 = 10.0;

pub(super) fn show(
    ui: &mut Ui,
    images: &mut SymbolImages,
    snapshot: &Snapshot,
    selected: Option<LocomotiveId>,
    texts: &Localization,
    actions: &mut Vec<TrainAction>,
) {
    let frame = Frame::new()
        .fill(Palette::of(ui.ctx().theme()).surface)
        .inner_margin(Margin::symmetric(theme::PADDING, 8));
    Panel::bottom("train-strip")
        .exact_size(HEIGHT)
        .frame(frame)
        .resizable(false)
        .show(ui, |ui| {
            ScrollArea::horizontal().auto_shrink(false).show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (index, train) in snapshot.equipment.locomotives().iter().enumerate() {
                        if card(ui, images, snapshot, train, index, selected == Some(train.id), texts) {
                            actions.push(TrainAction::Select(train.id));
                        }
                    }
                    let add = Button::new(texts.text("train-add")).min_size(vec2(0.0, HEIGHT - 24.0));
                    if ui.add(add).clicked() {
                        actions.push(TrainAction::Add);
                    }
                });
            });
        });
}

/// Shows one train. Returns whether the user chose it.
fn card(
    ui: &mut Ui,
    images: &mut SymbolImages,
    snapshot: &Snapshot,
    train: &Locomotive,
    index: usize,
    is_selected: bool,
    texts: &Localization,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(CARD_WIDTH, HEIGHT - 24.0), Sense::click());
    let state = snapshot.state.locomotive(train.id);
    let speed = texts.text_with(
        "train-speed",
        &[("speed", train.top_speed.at(state.reported_speed()).to_string())],
    );
    let direction = texts.text(direction_key(state.direction()));
    let name = train.name.to_string();
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_selected, &name));
    if !ui.is_rect_visible(rect) {
        return response.clicked();
    }

    let palette = Palette::of(ui.ctx().theme());
    let visuals = ui.style().interact(&response);
    let stroke = if is_selected {
        Stroke::new(2.5, palette.accent)
    } else {
        visuals.bg_stroke
    };
    let painter = ui.painter_at(rect);
    painter.rect(rect, visuals.corner_radius, palette.control, stroke, StrokeKind::Inside);
    let inner = rect.shrink(PADDING);
    let drawing = Rect::from_min_size(inner.min, vec2(inner.width(), DRAWING_HEIGHT));
    images.paint_train(&painter, std::iter::once(&train.symbol).chain(&train.cars), drawing);

    let small = FontId::proportional(14.0);
    let status = if state.is_moving() {
        format!("{speed} · {direction}")
    } else {
        speed
    };
    let status = painter.text(
        inner.right_bottom(),
        Align2::RIGHT_BOTTOM,
        status,
        small.clone(),
        palette.text_muted,
    );
    // The number is the key that chooses the train.
    let label = if index < TRAIN_KEYS.len() {
        format!("{}  {name}", index + 1)
    } else {
        name.clone()
    };
    let space = Rect::from_min_max(inner.min, inner.max - vec2(status.width() + PADDING, 0.0));
    painter.with_clip_rect(space.intersect(painter.clip_rect())).text(
        inner.left_bottom(),
        Align2::LEFT_BOTTOM,
        label,
        small,
        palette.text,
    );
    response.on_hover_text(name).clicked()
}
