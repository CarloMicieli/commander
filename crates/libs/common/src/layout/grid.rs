use thiserror::Error;

/// A direction from the centre of a tile to one of its sides or corners.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[expect(missing_docs, reason = "the names are the points of the compass")]
pub enum Heading {
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
    North,
    NorthEast,
}

impl Heading {
    /// Every heading, clockwise from the east.
    pub const ALL: [Self; 8] = [
        Self::East,
        Self::SouthEast,
        Self::South,
        Self::SouthWest,
        Self::West,
        Self::NorthWest,
        Self::North,
        Self::NorthEast,
    ];

    /// Returns the heading that points the other way.
    pub fn opposite(self) -> Self {
        self.turned(Rotation::HALF)
    }

    /// Returns the heading after a clockwise rotation.
    pub fn turned(self, rotation: Rotation) -> Self {
        Self::ALL[(self as usize + usize::from(rotation.0)) % Self::ALL.len()]
    }

    /// Returns the columns and the rows to the next tile. The rows grow towards the south.
    pub fn step(self) -> (i8, i8) {
        match self {
            Self::East => (1, 0),
            Self::SouthEast => (1, 1),
            Self::South => (0, 1),
            Self::SouthWest => (-1, 1),
            Self::West => (-1, 0),
            Self::NorthWest => (-1, -1),
            Self::North => (0, -1),
            Self::NorthEast => (1, -1),
        }
    }
}

/// The angle is not a multiple of 45 degrees below 360.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("a piece cannot be turned by {0} degrees")]
pub struct RotationError(pub u16);

/// A clockwise rotation in steps of 45 degrees.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rotation(u8);

impl Rotation {
    /// Half a turn.
    pub const HALF: Self = Self(4);
    /// No rotation.
    pub const NONE: Self = Self(0);

    const STEP: u16 = 45;
    const STEPS: u8 = 8;

    /// Creates a rotation.
    ///
    /// # Errors
    /// Returns an error when `degrees` is not a multiple of 45 below 360.
    pub fn from_degrees(degrees: u16) -> Result<Self, RotationError> {
        u8::try_from(degrees / Self::STEP)
            .ok()
            .filter(|steps| *steps < Self::STEPS && degrees.is_multiple_of(Self::STEP))
            .map(Self)
            .ok_or(RotationError(degrees))
    }

    /// Returns every rotation, from none.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..Self::STEPS).map(Self)
    }

    /// Returns the angle in degrees.
    pub fn degrees(self) -> u16 {
        u16::from(self.0) * Self::STEP
    }

    /// Returns the rotation after one more step.
    pub fn next(self) -> Self {
        Self((self.0 + 1) % Self::STEPS)
    }
}

/// The size is zero, or above [`GridSize::MAX`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("a grid cannot have {columns} columns and {rows} rows")]
pub struct GridError {
    /// The columns asked for.
    pub columns: u16,
    /// The rows asked for.
    pub rows: u16,
}

/// The number of tiles of a diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridSize {
    columns: u16,
    rows: u16,
}

impl GridSize {
    /// The most columns, and the most rows.
    pub const MAX: u16 = 200;

    /// Creates a size.
    ///
    /// # Errors
    /// Returns an error when a side is zero or above [`Self::MAX`].
    pub fn new(columns: u16, rows: u16) -> Result<Self, GridError> {
        let valid = 1..=Self::MAX;
        if valid.contains(&columns) && valid.contains(&rows) {
            Ok(Self { columns, rows })
        } else {
            Err(GridError { columns, rows })
        }
    }

    /// Returns the number of columns.
    pub fn columns(self) -> u16 {
        self.columns
    }

    /// Returns the number of rows.
    pub fn rows(self) -> u16 {
        self.rows
    }

    /// Whether the tile is on the grid.
    pub fn contains(self, cell: Cell) -> bool {
        cell.column < self.columns && cell.row < self.rows
    }
}

impl Default for GridSize {
    /// The size of a new diagram. It has the proportions of a wide screen.
    fn default() -> Self {
        Self { columns: 48, rows: 27 }
    }
}

/// The position of a tile, from zero at the top left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    /// The distance from the left side.
    pub column: u16,
    /// The distance from the top side.
    pub row: u16,
}

impl Cell {
    /// Creates a position.
    pub fn new(column: u16, row: u16) -> Self {
        Self { column, row }
    }

    /// Returns the next tile, or `None` when it would be left of or above the first one.
    pub fn neighbour(self, heading: Heading) -> Option<Self> {
        let (columns, rows) = heading.step();
        Some(Self {
            column: self.column.checked_add_signed(columns.into())?,
            row: self.row.checked_add_signed(rows.into())?,
        })
    }
}

/// The direction in which a long piece extends.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// From its first tile to the right.
    #[default]
    Horizontal,
    /// From its first tile down.
    Vertical,
}

impl Orientation {
    /// Returns the heading from the first tile to the next one.
    pub fn heading(self) -> Heading {
        match self {
            Self::Horizontal => Heading::East,
            Self::Vertical => Heading::South,
        }
    }

    /// Returns the other orientation.
    pub fn turned(self) -> Self {
        match self {
            Self::Horizontal => Self::Vertical,
            Self::Vertical => Self::Horizontal,
        }
    }
}

/// The length is zero, or above [`Span::MAX_LENGTH`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("a piece cannot be {0} tiles long")]
pub struct SpanError(pub u16);

/// The tiles that a long piece covers, from its first one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    length: u16,
    orientation: Orientation,
}

impl Span {
    /// The longest piece, in tiles.
    pub const MAX_LENGTH: u16 = 50;

    /// Creates a span.
    ///
    /// # Errors
    /// Returns an error when `length` is zero or above [`Self::MAX_LENGTH`].
    pub fn new(length: u16, orientation: Orientation) -> Result<Self, SpanError> {
        match length {
            1..=Self::MAX_LENGTH => Ok(Self { length, orientation }),
            _ => Err(SpanError(length)),
        }
    }

    /// Returns the span of a single tile.
    pub fn single(orientation: Orientation) -> Self {
        Self { length: 1, orientation }
    }

    /// Returns the number of tiles.
    pub fn length(self) -> u16 {
        self.length
    }

    /// Returns the direction in which the piece extends.
    pub fn orientation(self) -> Orientation {
        self.orientation
    }

    /// Returns the same length in the other orientation.
    pub fn turned(self) -> Self {
        Self {
            orientation: self.orientation.turned(),
            ..self
        }
    }

    /// Returns the tiles covered from `first`. Some can be outside the grid.
    pub fn cells(self, first: Cell) -> impl Iterator<Item = Cell> {
        (0..self.length).map(move |offset| match self.orientation {
            Orientation::Horizontal => Cell::new(first.column.saturating_add(offset), first.row),
            Orientation::Vertical => Cell::new(first.column, first.row.saturating_add(offset)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[test]
    fn it_should_step_back_to_the_same_tile_with_the_opposite_heading() {
        let cell = Cell::new(5, 5);
        for heading in Heading::ALL {
            let back = cell
                .neighbour(heading)
                .and_then(|next| next.neighbour(heading.opposite()));
            assert_eq!(Some(cell), back, "{heading:?}");
        }
    }

    #[rstest]
    #[case(Heading::West)]
    #[case(Heading::North)]
    #[case(Heading::NorthEast)]
    fn it_should_have_no_neighbour_before_the_first_tile(#[case] heading: Heading) {
        assert_eq!(None, Cell::new(0, 0).neighbour(heading));
    }

    #[test]
    fn it_should_return_to_the_start_after_a_whole_turn() {
        let mut rotation = Rotation::NONE;
        for _ in 0..8 {
            rotation = rotation.next();
        }
        assert_eq!(Rotation::NONE, rotation);
        assert_eq!(315, Rotation::all().last().map_or(0, Rotation::degrees));
    }

    #[rstest]
    #[case(1)]
    #[case(44)]
    #[case(360)]
    #[case(u16::MAX)]
    fn it_should_reject_other_angles(#[case] degrees: u16) {
        assert_eq!(Err(RotationError(degrees)), Rotation::from_degrees(degrees));
    }

    #[test]
    fn it_should_read_back_every_angle() {
        for rotation in Rotation::all() {
            assert_eq!(Ok(rotation), Rotation::from_degrees(rotation.degrees()));
        }
    }

    #[rstest]
    #[case(0, 1)]
    #[case(1, 0)]
    #[case(GridSize::MAX + 1, 1)]
    #[case(1, GridSize::MAX + 1)]
    fn it_should_reject_a_grid_out_of_range(#[case] columns: u16, #[case] rows: u16) {
        assert_err!(GridSize::new(columns, rows));
    }

    #[test]
    fn it_should_contain_only_its_tiles() {
        let grid = assert_ok!(GridSize::new(2, 1));

        assert!(grid.contains(Cell::new(1, 0)));
        assert!(!grid.contains(Cell::new(2, 0)));
        assert!(!grid.contains(Cell::new(0, 1)));
    }

    #[rstest]
    #[case(0)]
    #[case(Span::MAX_LENGTH + 1)]
    fn it_should_reject_a_length_out_of_range(#[case] length: u16) {
        assert_eq!(Err(SpanError(length)), Span::new(length, Orientation::Horizontal));
    }

    #[test]
    fn it_should_cover_the_tiles_in_its_orientation() {
        let span = assert_ok!(Span::new(2, Orientation::Vertical));

        let cells: Vec<_> = span.cells(Cell::new(3, 4)).collect();

        assert_eq!(vec![Cell::new(3, 4), Cell::new(3, 5)], cells);
    }
}
