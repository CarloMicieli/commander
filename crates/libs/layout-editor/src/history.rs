//! Runs the commands of the editor, and remembers how to undo them.

use crate::command::{EditCommand, EditError, Outcome};
use crate::placement::{self, Placement};
use common::equipment::Equipment;
use common::id::{SignalId, TurnoutId};
use common::layout::{Cell, Element, ElementId, Layout, LayoutError, Piece};
use common::name::{LayoutName, NameError, SignalName, TurnoutName};
use common::signal::Signal;
use common::turnout::{Polarity, Turnout};
use std::collections::{HashSet, VecDeque};

/// How many changes can be undone.
const MAX_CHANGES: usize = 200;

/// The state that a change replaces, and the one that it creates.
#[derive(Debug, Clone)]
struct Swap<T> {
    after: T,
    before: T,
}

impl<T> Swap<T> {
    fn reversed(self) -> Self {
        Self {
            after: self.before,
            before: self.after,
        }
    }
}

/// One step of the history.
#[derive(Debug, Clone)]
enum Change {
    Elements(Swap<Vec<Element>>),
    /// The whole diagram, because every piece can get another place.
    Grid(Swap<Box<Layout>>),
    Name(Swap<LayoutName>),
    Signal(Swap<Signal>),
    Turnout(Swap<Turnout>),
}

impl Change {
    fn reversed(self) -> Self {
        match self {
            Self::Elements(swap) => Self::Elements(swap.reversed()),
            Self::Grid(swap) => Self::Grid(swap.reversed()),
            Self::Name(swap) => Self::Name(swap.reversed()),
            Self::Signal(swap) => Self::Signal(swap.reversed()),
            Self::Turnout(swap) => Self::Turnout(swap.reversed()),
        }
    }
}

/// The changes to a layout.
///
/// Turnouts and signals stay in the equipment after their piece is deleted. So undoing the
/// deletion finds their name and their address again.
#[derive(Debug, Default)]
pub struct History {
    done: VecDeque<Change>,
    undone: Vec<Change>,
}

impl History {
    /// Whether there is something to undo.
    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    /// Whether there is something to do again.
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    /// Runs a command.
    ///
    /// # Errors
    /// Returns an error when the command is not possible. Nothing changes then.
    pub fn run(
        &mut self,
        command: EditCommand,
        layout: &mut Layout,
        equipment: &mut Equipment,
    ) -> Result<Outcome, EditError> {
        // Saving the settings of a piece must not take the selection back from the next one.
        let selects = matches!(command, EditCommand::Copy(_) | EditCommand::Place { .. });
        let change = match command {
            EditCommand::Redo => {
                let change = self.undone.pop().ok_or(EditError::NothingToDo)?;
                let outcome = apply(&change, layout, equipment)?;
                self.done.push_back(change);
                return Ok(outcome);
            }
            EditCommand::Undo => {
                let change = self.done.pop_back().ok_or(EditError::NothingToDo)?;
                let outcome = apply(&change.clone().reversed(), layout, equipment)?;
                self.undone.push(change);
                return Ok(outcome);
            }
            EditCommand::Change(id, piece) => {
                let before = known(layout, id)?.clone();
                let after = Element {
                    piece,
                    ..before.clone()
                };
                replaced(before, after)
            }
            EditCommand::Copy(id) => {
                let original = known(layout, id)?;
                let mut copy = closest_free_place(layout, original).ok_or(EditError::NoRoom)?;
                copy.id = layout.next_id();
                added(copy, None)
            }
            EditCommand::Delete(id) => Change::Elements(Swap {
                after: Vec::new(),
                before: vec![known(layout, id)?.clone()],
            }),
            EditCommand::Mirror(id) => {
                let before = known(layout, id)?.clone();
                let after = Element {
                    piece: before.piece.mirrored().ok_or(EditError::NothingToDo)?,
                    ..before.clone()
                };
                replaced(before, after)
            }
            EditCommand::Move(id, cell) => {
                let before = known(layout, id)?.clone();
                let after = accepted(placement::relocate(layout, &before, cell))?.element;
                replaced(before, after)
            }
            EditCommand::Place {
                cell,
                preferred,
                template,
                text,
            } => {
                let placement = accepted(placement::place(layout, template, cell, preferred, &text))?;
                let under = placement.replaces.and_then(|id| layout.element(id)).cloned();
                added(placement.element, under)
            }
            EditCommand::Rename(name) => Change::Name(Swap {
                after: name,
                before: layout.name().clone(),
            }),
            EditCommand::Resize(change) => {
                let mut after = layout.clone();
                after.resize(&change)?;
                Change::Grid(Swap {
                    after: Box::new(after),
                    before: Box::new(layout.clone()),
                })
            }
            EditCommand::SetSignal(signal) => Change::Signal(Swap {
                before: equipment.signal(signal.id).unwrap_or(&signal).clone(),
                after: signal,
            }),
            EditCommand::SetTurnout(turnout) => Change::Turnout(Swap {
                before: equipment.turnout(turnout.id).unwrap_or(&turnout).clone(),
                after: turnout,
            }),
            EditCommand::Turn(id, by) => {
                let before = known(layout, id)?.clone();
                let after = Element {
                    piece: placement::turn(layout, &before, by),
                    ..before.clone()
                };
                replaced(before, after)
            }
        };
        let mut outcome = apply(&change, layout, equipment)?;
        let created = complete_equipment(layout, equipment);
        outcome.selected = outcome.selected.filter(|_| selects);
        outcome.signals.extend(created.signals);
        outcome.turnouts.extend(created.turnouts);

        self.undone.clear();
        self.done.push_back(change);
        if self.done.len() > MAX_CHANGES {
            self.done.pop_front();
        }
        Ok(outcome)
    }
}

/// Creates the turnouts and the signals that the layout shows and the equipment does not have, for
/// example after an import. They have a name and no address. Returns them, to save them.
pub fn complete_equipment(layout: &Layout, equipment: &mut Equipment) -> Outcome {
    let mut created = Outcome::default();
    for element in layout.elements() {
        if let Piece::Signal { signal: id, .. } = element.piece
            && equipment.signal(id).is_none()
        {
            let used = equipment.signals().map(|known| known.name.as_str()).collect();
            let Ok(name) = free_name("S", &used, SignalName::new) else {
                continue;
            };
            let signal = Signal {
                address: None,
                id,
                name,
                polarity: Polarity::Normal,
            };
            equipment.put_signal(signal.clone());
            created.signals.push(signal);
        }
        for id in element.piece.turnouts() {
            if equipment.turnout(id).is_some() {
                continue;
            }
            let used = equipment.turnouts().map(|known| known.name.as_str()).collect();
            let Ok(name) = free_name("T", &used, TurnoutName::new) else {
                continue;
            };
            let turnout = Turnout {
                address: None,
                id,
                name,
                polarity: Polarity::Normal,
            };
            equipment.put_turnout(turnout.clone());
            created.turnouts.push(turnout);
        }
    }
    created
}

/// Returns the prefix with the first number that is free.
fn free_name<T>(
    prefix: &str,
    used: &HashSet<&str>,
    name: impl Fn(&str) -> Result<T, NameError>,
) -> Result<T, NameError> {
    let mut number = 1;
    loop {
        let candidate = format!("{prefix}{number}");
        if !used.contains(candidate.as_str()) {
            return name(&candidate);
        }
        number += 1;
    }
}

fn known(layout: &Layout, id: ElementId) -> Result<&Element, LayoutError> {
    layout.element(id).ok_or(LayoutError::UnknownElement(id))
}

fn accepted(placement: Placement) -> Result<Placement, EditError> {
    match placement.refusal {
        Some(refusal) => Err(refusal.into()),
        None => Ok(placement),
    }
}

fn added(element: Element, replaces: Option<Element>) -> Change {
    Change::Elements(Swap {
        after: vec![element],
        before: replaces.into_iter().collect(),
    })
}

fn replaced(before: Element, after: Element) -> Change {
    Change::Elements(Swap {
        after: vec![after],
        before: vec![before],
    })
}

fn apply(change: &Change, layout: &mut Layout, equipment: &mut Equipment) -> Result<Outcome, LayoutError> {
    let mut outcome = Outcome::default();
    match change {
        Change::Elements(Swap { after, before }) => {
            // A copy, so that an error in the middle changes nothing.
            let mut changed = layout.clone();
            for element in before {
                changed.remove(element.id)?;
            }
            for element in after {
                changed.insert(element.clone())?;
            }
            *layout = changed;
            outcome.selected = after.first().map(|element| element.id);
        }
        Change::Grid(Swap { after, .. }) => layout.clone_from(after),
        Change::Name(Swap { after, .. }) => layout.rename(after.clone()),
        Change::Signal(Swap { after, .. }) => {
            equipment.put_signal(after.clone());
            outcome.signals.push(after.clone());
        }
        Change::Turnout(Swap { after, .. }) => {
            equipment.put_turnout(after.clone());
            outcome.turnouts.push(after.clone());
        }
    }
    Ok(outcome)
}

/// Returns a copy of `original` on the closest place where it can go, with its own equipment.
fn closest_free_place(layout: &Layout, original: &Element) -> Option<Element> {
    let mut copy = Element {
        id: layout.next_id(),
        ..original.clone()
    };
    match &mut copy.piece {
        Piece::Signal { signal, .. } => *signal = SignalId::random(),
        Piece::ThreeWay { left, right, .. } => (*left, *right) = (TurnoutId::random(), TurnoutId::random()),
        Piece::Turnout { turnout, .. } => *turnout = TurnoutId::random(),
        Piece::Block { .. } | Piece::Label { .. } | Piece::Platform { .. } | Piece::Track { .. } => {}
    }
    let grid = layout.grid();
    let mut cells: Vec<_> = (0..grid.rows())
        .flat_map(|row| (0..grid.columns()).map(move |column| Cell::new(column, row)))
        .collect();
    let from = original.cell;
    cells.sort_by_key(|cell| {
        let (columns, rows) = (cell.column.abs_diff(from.column), cell.row.abs_diff(from.row));
        // At the same distance, the right and the bottom come first.
        (
            u32::from(columns) + u32::from(rows),
            cell.column < from.column,
            cell.row < from.row,
        )
    });
    cells.into_iter().find_map(|cell| {
        let placement = placement::relocate(layout, &copy, cell);
        placement.refusal.is_none().then_some(placement.element)
    })
}
