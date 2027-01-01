//! The choice of the size of the grid, before drawing and later.

use crate::command::EditCommand;
use common::layout::{ColumnSide, GridChange, GridSize, Layout, RowSide};
use egui::{Align2, Area, Button, CollapsingHeader, DragValue, Frame, Id, Margin, Pos2, RichText, Ui, vec2};
use layout::texts::Texts;

const START_WIDTH: f32 = 380.0;
/// The sizes that are ready to use. All of them have the proportions of a wide screen.
const SIZES: [(&str, u16, u16); 3] = [
    ("editor-grid-small", 32, 18),
    ("editor-grid-medium", 48, 27),
    ("editor-grid-large", 80, 45),
];
const VALUE_WIDTH: f32 = 80.0;

/// The size that the user is choosing.
#[derive(Debug, Clone)]
pub(crate) struct GridDraft {
    columns: u16,
    columns_at: ColumnSide,
    /// The size of the grid when the draft started.
    from: GridSize,
    rows: u16,
    rows_at: RowSide,
}

impl GridDraft {
    fn new(from: GridSize) -> Self {
        Self {
            columns: from.columns(),
            columns_at: ColumnSide::default(),
            from,
            rows: from.rows(),
            rows_at: RowSide::default(),
        }
    }

    /// Returns the draft, or a new one when a command changed the grid.
    fn current(draft: &mut Option<Self>, grid: GridSize) -> &mut Self {
        if draft.as_ref().is_some_and(|draft| draft.from != grid) {
            *draft = None;
        }
        draft.get_or_insert_with(|| Self::new(grid))
    }

    /// Returns `None` when the size is the current one.
    fn change(&self) -> Option<GridChange> {
        let size = GridSize::new(self.columns, self.rows).ok()?;
        (size != self.from).then_some(GridChange {
            columns_at: self.columns_at,
            rows_at: self.rows_at,
            size,
        })
    }
}

/// What the user chose before drawing.
pub(crate) enum Start {
    /// Keep the current size.
    Keep,
    /// Change the size.
    Resize(EditCommand),
}

/// Asks for the size of a new diagram, above the empty panel.
pub(crate) fn show_start(
    ui: &Ui,
    center: Pos2,
    draft: &mut Option<GridDraft>,
    grid: GridSize,
    texts: &dyn Texts,
) -> Option<Start> {
    let draft = GridDraft::current(draft, grid);
    Area::new(Id::unique("editor-start"))
        .fixed_pos(center)
        .pivot(Align2::CENTER_CENTER)
        .show(ui.ctx(), |ui| {
            Frame::popup(ui.style())
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width(START_WIDTH);
                    ui.heading(texts.text("editor-grid-choose"));
                    ui.horizontal_wrapped(|ui| {
                        for (key, columns, rows) in SIZES {
                            let size = [("columns", columns.to_string()), ("rows", rows.to_string())];
                            let is_current = (draft.columns, draft.rows) == (columns, rows);
                            let button = Button::new(texts.text_with(key, &size)).selected(is_current);
                            if ui.add(button).clicked() {
                                (draft.columns, draft.rows) = (columns, rows);
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        value(ui, "editor-grid-columns", &mut draft.columns, texts);
                        value(ui, "editor-grid-rows", &mut draft.rows, texts);
                    });
                    ui.weak(texts.text("editor-grid-later"));
                    ui.button(RichText::new(texts.text("editor-start")).strong())
                        .clicked()
                        .then(|| match draft.change() {
                            Some(change) => Start::Resize(EditCommand::Resize(change)),
                            None => Start::Keep,
                        })
                })
                .inner
        })
        .inner
}

/// Shows the size of the grid, which opens the form to change it. Returns the command when the user applies
/// it, which is possible only when every piece stays on the grid.
pub(crate) fn show_resize(
    ui: &mut Ui,
    draft: &mut Option<GridDraft>,
    layout: &Layout,
    texts: &dyn Texts,
) -> Option<EditCommand> {
    let grid = layout.grid();
    let draft = GridDraft::current(draft, grid);
    let size = [
        ("columns", grid.columns().to_string()),
        ("rows", grid.rows().to_string()),
    ];
    CollapsingHeader::new(texts.text_with("editor-grid", &size))
        .id_salt("editor-grid")
        .show(ui, |ui| show_form(ui, draft, layout, texts))
        .body_returned
        .flatten()
}

/// Shows the new size, and the sides to change.
fn show_form(ui: &mut Ui, draft: &mut GridDraft, layout: &Layout, texts: &dyn Texts) -> Option<EditCommand> {
    value(ui, "editor-grid-columns", &mut draft.columns, texts);
    ui.horizontal_wrapped(|ui| {
        ui.weak(texts.text("editor-grid-change-at"));
        for (key, side) in [
            ("editor-grid-left", ColumnSide::Left),
            ("editor-grid-right", ColumnSide::Right),
        ] {
            ui.selectable_value(&mut draft.columns_at, side, texts.text(key));
        }
    });
    value(ui, "editor-grid-rows", &mut draft.rows, texts);
    ui.horizontal_wrapped(|ui| {
        ui.weak(texts.text("editor-grid-change-at"));
        for (key, side) in [
            ("editor-grid-top", RowSide::Top),
            ("editor-grid-bottom", RowSide::Bottom),
        ] {
            ui.selectable_value(&mut draft.rows_at, side, texts.text(key));
        }
    });

    let change = draft.change();
    let outside = change.map_or(0, |change| layout.outside(&change).count());
    if outside > 0 {
        let text = texts.text_with("editor-grid-outside", &[("count", outside.to_string())]);
        ui.label(RichText::new(text).color(ui.visuals().error_fg_color));
    }
    let button = Button::new(texts.text("editor-grid-apply"));
    let is_possible = change.is_some() && outside == 0;
    let is_clicked = ui.add_enabled(is_possible, button).clicked();
    change.filter(|_| is_clicked).map(EditCommand::Resize)
}

fn value(ui: &mut Ui, key: &str, value: &mut u16, texts: &dyn Texts) {
    ui.horizontal(|ui| {
        let label = ui.label(texts.text(key));
        let height = ui.spacing().interact_size.y;
        ui.add_sized(
            vec2(VALUE_WIDTH, height),
            DragValue::new(value).range(1..=GridSize::MAX).speed(0.2),
        )
        .labelled_by(label.id);
    });
}
