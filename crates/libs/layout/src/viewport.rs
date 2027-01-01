//! The part of the diagram that is visible.

use common::layout::{Cell, GridSize};
use egui::{Pos2, Rect, Vec2, pos2, vec2};

/// The side of a tile without zoom, in points.
pub const TILE_SIZE: f32 = 30.0;

const MAX_ZOOM: f32 = 6.0;
const MIN_ZOOM: f32 = 0.2;

/// How much the diagram is enlarged, and which part of it is in the middle of the view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    /// The point in the middle of the view, in tiles from the top left of the grid.
    center: Vec2,
    zoom: f32,
}

impl Viewport {
    /// Shows the whole grid in `view`.
    pub fn fit(grid: GridSize, view: Rect) -> Self {
        let tiles = vec2(grid.columns().into(), grid.rows().into());
        let zoom = (view.width() / tiles.x).min(view.height() / tiles.y) / TILE_SIZE;
        Self {
            center: tiles / 2.0,
            zoom: zoom.clamp(MIN_ZOOM, MAX_ZOOM),
        }
    }

    /// Moves the diagram by `delta` points.
    pub fn pan(&mut self, delta: Vec2, grid: GridSize) {
        let center = self.center - delta / self.tile();
        // At least a corner of the grid stays in the middle of the view.
        self.center = vec2(
            center.x.clamp(0.0, grid.columns().into()),
            center.y.clamp(0.0, grid.rows().into()),
        );
    }

    /// Enlarges the diagram by `factor`. The point below `anchor` stays where it is.
    pub fn zoom(&mut self, factor: f32, anchor: Pos2, view: Rect) {
        let before = (anchor - view.center()) / self.tile();
        self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let after = (anchor - view.center()) / self.tile();
        self.center += before - after;
    }

    /// Puts a tile in the middle of the view.
    pub fn center_on(&mut self, cell: Cell) {
        self.center = vec2(cell.column.into(), cell.row.into()) + Vec2::splat(0.5);
    }

    /// Returns the conversion between tiles and points for `view`.
    pub fn transform(&self, view: Rect) -> Transform {
        Transform {
            origin: view.center() - self.center * self.tile(),
            tile: self.tile(),
        }
    }

    fn tile(&self) -> f32 {
        TILE_SIZE * self.zoom
    }
}

/// Converts between the tiles of the grid and the points of the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    origin: Pos2,
    tile: f32,
}

impl Transform {
    /// Returns a conversion that draws the tile of the first column and row in `rect`.
    pub fn single_tile(rect: Rect) -> Self {
        Self {
            origin: rect.min,
            tile: rect.width().min(rect.height()),
        }
    }

    /// Returns the side of a tile on the screen.
    pub fn tile(&self) -> f32 {
        self.tile
    }

    /// Returns the place of a tile on the screen. The tile can be outside the grid.
    pub fn rect(&self, cell: Cell) -> Rect {
        let min = self.origin + vec2(cell.column.into(), cell.row.into()) * self.tile;
        Rect::from_min_size(min, Vec2::splat(self.tile))
    }

    /// Returns the place of several tiles on the screen, or nothing without tiles.
    pub fn bounds(&self, cells: impl IntoIterator<Item = Cell>) -> Rect {
        cells
            .into_iter()
            .fold(Rect::NOTHING, |bounds, cell| bounds.union(self.rect(cell)))
    }

    /// Returns the tile below a point, when it is on the grid.
    pub fn cell(&self, point: Pos2, grid: GridSize) -> Option<Cell> {
        let tiles = (point - self.origin) / self.tile;
        if tiles.x < 0.0 || tiles.y < 0.0 {
            return None;
        }
        // Converting to an integer removes the decimals, and never overflows.
        let cell = Cell::new(tiles.x as u16, tiles.y as u16);
        grid.contains(cell).then_some(cell)
    }

    /// Returns the place of the whole grid on the screen.
    pub fn grid(&self, grid: GridSize) -> Rect {
        let size = vec2(grid.columns().into(), grid.rows().into()) * self.tile;
        Rect::from_min_size(pos2(self.origin.x, self.origin.y), size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_le, assert_ok};
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn view() -> Rect {
        Rect::from_min_size(pos2(100.0, 50.0), vec2(600.0, 300.0))
    }

    fn grid() -> GridSize {
        assert_ok!(GridSize::new(20, 20))
    }

    #[test]
    fn it_should_show_the_whole_grid() {
        let transform = Viewport::fit(grid(), view()).transform(view());

        let shown = transform.grid(grid());

        assert!(view().expand(0.1).contains_rect(shown), "{shown:?}");
        assert_eq!(view().center(), shown.center());
    }

    #[test]
    fn it_should_find_the_tile_that_it_draws() {
        let mut viewport = Viewport::fit(grid(), view());
        viewport.pan(vec2(17.0, -9.0), grid());
        viewport.zoom(1.7, pos2(200.0, 100.0), view());
        let transform = viewport.transform(view());

        for cell in [Cell::new(0, 0), Cell::new(7, 3), Cell::new(19, 19)] {
            assert_eq!(Some(cell), transform.cell(transform.rect(cell).center(), grid()));
        }
    }

    #[rstest]
    #[case(-0.01, 0.5)]
    #[case(0.5, -0.01)]
    #[case(20.01, 0.5)]
    #[case(0.5, 20.01)]
    fn it_should_find_no_tile_outside_the_grid(#[case] column: f32, #[case] row: f32) {
        let transform = Viewport::fit(grid(), view()).transform(view());
        let point = transform.grid(grid()).min + vec2(column, row) * transform.tile();

        assert_eq!(None, transform.cell(point, grid()));
    }

    #[test]
    fn it_should_keep_the_point_below_the_pointer_while_zooming() {
        let mut viewport = Viewport::fit(grid(), view());
        let cell = Cell::new(12, 4);
        let anchor = viewport.transform(view()).rect(cell).center();

        viewport.zoom(2.0, anchor, view());

        let moved = viewport.transform(view()).rect(cell).center();
        assert_le!(moved.distance(anchor), 0.01);
    }

    #[test]
    fn it_should_put_a_tile_in_the_middle() {
        let mut viewport = Viewport::fit(grid(), view());
        let cell = Cell::new(15, 2);

        viewport.center_on(cell);

        let center = viewport.transform(view()).rect(cell).center();
        assert_le!(center.distance(view().center()), 0.01);
    }

    #[test]
    fn it_should_not_lose_the_diagram() {
        let mut viewport = Viewport::fit(grid(), view());

        viewport.pan(vec2(1e6, 1e6), grid());
        viewport.zoom(1e6, view().center(), view());
        viewport.zoom(1e-9, view().center(), view());

        assert!(viewport.transform(view()).grid(grid()).intersects(view()));
    }
}
