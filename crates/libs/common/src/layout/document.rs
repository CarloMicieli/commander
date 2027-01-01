use super::grid::{Cell, GridChange, GridSize};
use super::piece::{Layer, Piece};
use crate::name::LayoutName;
use std::collections::BTreeMap;
use thiserror::Error;

/// Identifies a piece inside its layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ElementId(u32);

impl ElementId {
    /// Restores an identifier that was stored.
    pub fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the number to store.
    pub fn value(self) -> u32 {
        self.0
    }
}

/// A piece with its place on the diagram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// Its first tile: the only one, the leftmost or the highest.
    pub cell: Cell,
    /// Its identifier.
    pub id: ElementId,
    /// What it is.
    pub piece: Piece,
}

impl Element {
    /// Returns the tiles that it covers.
    pub fn cells(&self) -> impl Iterator<Item = Cell> {
        self.piece.cells(self.cell)
    }
}

/// Why a layout refuses a piece.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LayoutError {
    /// The place is taken by a piece of the same layer.
    #[error("the piece {0:?} already covers the tile")]
    Occupied(ElementId),
    /// A tile of the piece is not on the grid.
    #[error("the piece is outside the grid")]
    OutsideGrid,
    /// The layout already has a piece with this identifier.
    #[error("there are two pieces with the identifier {0:?}")]
    RepeatedId(ElementId),
    /// Another piece already shows the same turnout or signal, or a piece shows it twice.
    #[error("the piece {0:?} already shows the same equipment")]
    RepeatedReference(ElementId),
    /// The layout has no piece with this identifier.
    #[error("there is no piece with the identifier {0:?}")]
    UnknownElement(ElementId),
}

/// The diagram of a railway.
///
/// Every piece is on the grid, and no two pieces of a [`Layer`] share a tile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    elements: BTreeMap<ElementId, Element>,
    grid: GridSize,
    name: LayoutName,
}

impl Layout {
    /// Creates an empty diagram.
    pub fn new(name: LayoutName, grid: GridSize) -> Self {
        Self {
            elements: BTreeMap::new(),
            grid,
            name,
        }
    }

    /// Returns the size of the grid.
    pub fn grid(&self) -> GridSize {
        self.grid
    }

    /// Returns the pieces that would not be entirely on the grid after `change`.
    pub fn outside(&self, change: &GridChange) -> impl Iterator<Item = ElementId> {
        self.elements().filter_map(|element| {
            let is_inside = element.cells().all(|cell| change.moved(self.grid, cell).is_some());
            (!is_inside).then_some(element.id)
        })
    }

    /// Adds or removes columns and rows.
    ///
    /// # Errors
    /// Returns an error when a piece would be outside the grid. The layout does not change then.
    pub fn resize(&mut self, change: &GridChange) -> Result<(), LayoutError> {
        if self.outside(change).next().is_some() {
            return Err(LayoutError::OutsideGrid);
        }
        for element in self.elements.values_mut() {
            element.cell = change.moved(self.grid, element.cell).ok_or(LayoutError::OutsideGrid)?;
        }
        self.grid = change.size;
        Ok(())
    }

    /// Returns the name.
    pub fn name(&self) -> &LayoutName {
        &self.name
    }

    /// Changes the name.
    pub fn rename(&mut self, name: LayoutName) {
        self.name = name;
    }

    /// Returns the pieces, in the order of their identifiers.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.elements.values()
    }

    /// Returns one piece.
    pub fn element(&self, id: ElementId) -> Option<&Element> {
        self.elements.get(&id)
    }

    /// Returns the piece of `layer` that covers `cell`.
    pub fn element_at(&self, layer: Layer, cell: Cell) -> Option<&Element> {
        self.elements()
            .find(|element| element.piece.layer() == layer && element.cells().any(|covered| covered == cell))
    }

    /// Returns an identifier that no piece has.
    pub fn next_id(&self) -> ElementId {
        let next = self.elements.last_key_value().map_or(1, |(id, _)| id.0.wrapping_add(1));
        // Only an imported file can use the last number: then any free one is good.
        let free = |id: &ElementId| !self.elements.contains_key(id);
        Some(ElementId(next))
            .filter(free)
            .or_else(|| (0..=u32::MAX).map(ElementId).find(free))
            .unwrap_or(ElementId(next))
    }

    /// Checks whether `element` can be added, or can replace the piece with the same identifier.
    ///
    /// # Errors
    /// Returns an error when the place is outside the grid or taken, or when another piece already
    /// shows the same turnout or signal.
    pub fn check(&self, element: &Element) -> Result<(), LayoutError> {
        if !element.cells().all(|cell| self.grid.contains(cell)) {
            return Err(LayoutError::OutsideGrid);
        }
        if let Piece::ThreeWay { left, right, .. } = &element.piece
            && left == right
        {
            return Err(LayoutError::RepeatedReference(element.id));
        }
        let layer = element.piece.layer();
        for other in self.elements().filter(|other| other.id != element.id) {
            if shows_same_equipment(&element.piece, &other.piece) {
                return Err(LayoutError::RepeatedReference(other.id));
            }
            let overlaps = || element.cells().any(|cell| other.cells().any(|covered| covered == cell));
            if other.piece.layer() == layer && overlaps() {
                return Err(LayoutError::Occupied(other.id));
            }
        }
        Ok(())
    }

    /// Adds a piece.
    ///
    /// # Errors
    /// Returns an error when the identifier is in use, or [`Self::check`] refuses the piece. The
    /// layout does not change then.
    pub fn insert(&mut self, element: Element) -> Result<(), LayoutError> {
        if self.elements.contains_key(&element.id) {
            return Err(LayoutError::RepeatedId(element.id));
        }
        self.check(&element)?;
        self.elements.insert(element.id, element);
        Ok(())
    }

    /// Replaces the piece with the same identifier, and returns the old one.
    ///
    /// # Errors
    /// Returns an error when there is no such piece, or [`Self::check`] refuses the new one. The
    /// layout does not change then.
    pub fn replace(&mut self, element: Element) -> Result<Element, LayoutError> {
        self.check(&element)?;
        match self.elements.get_mut(&element.id) {
            Some(known) => Ok(std::mem::replace(known, element)),
            None => Err(LayoutError::UnknownElement(element.id)),
        }
    }

    /// Removes a piece, and returns it.
    ///
    /// # Errors
    /// Returns an error when there is no such piece.
    pub fn remove(&mut self, id: ElementId) -> Result<Element, LayoutError> {
        self.elements.remove(&id).ok_or(LayoutError::UnknownElement(id))
    }
}

fn shows_same_equipment(first: &Piece, second: &Piece) -> bool {
    match (first, second) {
        (Piece::Signal { signal: first, .. }, Piece::Signal { signal: second, .. }) => first == second,
        _ => first
            .turnouts()
            .any(|turnout| second.turnouts().any(|other| turnout == other)),
    }
}
