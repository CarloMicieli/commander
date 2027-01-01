use super::document::{Element, ElementId, Layout};
use super::grid::{Cell, Heading};
use super::piece::{Layer, Piece};
use crate::address::AccessoryAddress;
use crate::equipment::Equipment;
use std::collections::HashMap;

/// What is left to finish on a piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IssueKind {
    /// A tile of the block has no straight track below it.
    BlockOffTrack,
    /// Another turnout or signal of the layout has the same address.
    DuplicateAddress(AccessoryAddress),
    /// The turnout or the signal has no address yet.
    MissingAddress,
    /// A track ends without a buffer stop.
    OpenTrack,
    /// The signal is not beside a track that goes in its direction.
    SignalOffTrack,
    /// This computer does not know the turnout or the signal, for example after an import.
    UnknownReference,
}

/// Something that is left to finish. It never prevents the use of the layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Issue {
    /// The piece to look at.
    pub element: ElementId,
    /// What is missing.
    pub kind: IssueKind,
}

impl Layout {
    /// Returns what is left to finish, in the order of the pieces.
    pub fn issues(&self, equipment: &Equipment) -> Vec<Issue> {
        let tracks: HashMap<Cell, Vec<Heading>> = self
            .elements()
            .filter(|element| element.piece.layer() == Layer::Track)
            .map(|element| (element.cell, element.piece.ends()))
            .collect();
        let has_end = |cell: Option<Cell>, end| {
            cell.and_then(|cell| tracks.get(&cell))
                .is_some_and(|ends| ends.contains(&end))
        };

        let mut uses: HashMap<AccessoryAddress, usize> = HashMap::new();
        for address in self
            .elements()
            .flat_map(|element| references(element, equipment))
            .filter_map(|reference| reference.address())
        {
            *uses.entry(address).or_default() += 1;
        }

        let mut issues = Vec::new();
        for element in self.elements() {
            let mut add = |kind| {
                let issue = Issue {
                    element: element.id,
                    kind,
                };
                // The two motors of a three-way turnout can miss the same thing.
                if !issues.contains(&issue) {
                    issues.push(issue);
                }
            };
            for reference in references(element, equipment) {
                match reference {
                    Reference::Unknown => add(IssueKind::UnknownReference),
                    Reference::WithoutAddress => add(IssueKind::MissingAddress),
                    Reference::WithAddress(address) if uses.get(&address).is_some_and(|count| *count > 1) => {
                        add(IssueKind::DuplicateAddress(address));
                    }
                    Reference::WithAddress(_) => {}
                }
            }
            match &element.piece {
                Piece::Block { span, .. } => {
                    let heading = span.orientation().heading();
                    let is_on_track = |cell| has_end(Some(cell), heading) && has_end(Some(cell), heading.opposite());
                    if !element.cells().all(is_on_track) {
                        add(IssueKind::BlockOffTrack);
                    }
                }
                Piece::Signal { rotation, .. } => {
                    let heading = Heading::East.turned(*rotation);
                    if ![heading, heading.opposite()]
                        .into_iter()
                        .any(|end| has_end(Some(element.cell), end))
                    {
                        add(IssueKind::SignalOffTrack);
                    }
                }
                Piece::ThreeWay { .. } | Piece::Track { .. } | Piece::Turnout { .. } => {
                    let is_open = |end: &Heading| !has_end(element.cell.neighbour(*end), end.opposite());
                    if element.piece.ends().iter().any(is_open) {
                        add(IssueKind::OpenTrack);
                    }
                }
                Piece::Label { .. } | Piece::Platform { .. } => {}
            }
        }
        issues
    }
}

/// What this computer knows about the turnout or the signal of a piece.
enum Reference {
    Unknown,
    WithAddress(AccessoryAddress),
    WithoutAddress,
}

impl Reference {
    fn address(&self) -> Option<AccessoryAddress> {
        match self {
            Self::WithAddress(address) => Some(*address),
            Self::Unknown | Self::WithoutAddress => None,
        }
    }
}

/// Returns one reference for each turnout and signal that the piece shows.
fn references(element: &Element, equipment: &Equipment) -> Vec<Reference> {
    let of = |address: Option<Option<AccessoryAddress>>| match address {
        Some(Some(address)) => Reference::WithAddress(address),
        Some(None) => Reference::WithoutAddress,
        None => Reference::Unknown,
    };
    if let Piece::Signal { signal, .. } = &element.piece {
        return vec![of(equipment.signal(*signal).map(|known| known.address))];
    }
    element
        .piece
        .turnouts()
        .map(|turnout| of(equipment.turnout(turnout).map(|known| known.address)))
        .collect()
}
