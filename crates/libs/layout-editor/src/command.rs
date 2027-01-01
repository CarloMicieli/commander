//! What the user can do in the editor.

use crate::placement::Refusal;
use crate::template::Template;
use common::layout::{Cell, ElementId, GridChange, LayoutError, Piece, Rotation};
use common::name::{LabelText, LayoutName};
use common::signal::Signal;
use common::turnout::Turnout;
use thiserror::Error;

/// A request to change the layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditCommand {
    /// Change the settings of a piece: its name, its text, its style or its length.
    Change(ElementId, Piece),
    /// Put a copy of a piece on the closest free place.
    Copy(ElementId),
    /// Remove a piece.
    Delete(ElementId),
    /// Swap the left and the right of a piece.
    Mirror(ElementId),
    /// Move a piece to another tile.
    Move(ElementId, Cell),
    /// Add a piece from the toolbox.
    Place {
        /// Its first tile.
        cell: Cell,
        /// The rotation to use when the tracks around do not decide it.
        preferred: Rotation,
        /// What to add.
        template: Template,
        /// The text of a new label.
        text: LabelText,
    },
    /// Do again what was undone.
    Redo,
    /// Change the name of the layout.
    Rename(LayoutName),
    /// Add or remove columns and rows of the grid.
    Resize(GridChange),
    /// Change the settings of a signal.
    SetSignal(Signal),
    /// Change the settings of a turnout.
    SetTurnout(Turnout),
    /// Turn a piece. One on a track turns until it is along the track again.
    Turn(ElementId, Rotation),
    /// Undo the last change.
    Undo,
}

/// What the application has to do after a command.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The piece to select: a new one, or the one that an undo changed.
    pub selected: Option<ElementId>,
    /// The signals to save.
    pub signals: Vec<Signal>,
    /// The turnouts to save.
    pub turnouts: Vec<Turnout>,
}

/// Why a command did nothing.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EditError {
    /// There is no free place for a copy.
    #[error("there is no free place for the copy")]
    NoRoom,
    /// There is nothing to undo or to redo, or the mirror image of the piece is the piece itself.
    #[error("there is nothing to do")]
    NothingToDo,
    /// The piece cannot go there.
    #[error(transparent)]
    Refused(#[from] Refusal),
}

impl From<LayoutError> for EditError {
    fn from(error: LayoutError) -> Self {
        Self::Refused(Refusal::Layout(error))
    }
}
