//! The rules of a layout, and what it reports as left to finish.

use claims::{assert_ok, assert_some};
use common::address::AccessoryAddress;
use common::equipment::Equipment;
use common::id::{SignalId, TurnoutId};
use common::layout::{
    Cell, Element, ElementId, GridSize, IssueKind, Layer, Layout, LayoutError, Orientation, Piece, Rotation, Span,
    TrackKind, TurnoutKind,
};
use common::name::{LayoutName, SignalName, TurnoutName};
use common::signal::{Signal, SignalKind};
use common::turnout::{Polarity, Turnout};
use pretty_assertions::assert_eq;
use rstest::rstest;

fn empty() -> Layout {
    Layout::new(assert_ok!(LayoutName::new("Test")), assert_ok!(GridSize::new(6, 4)))
}

/// Adds the pieces in order, with the identifiers 1, 2, 3...
fn layout(pieces: impl IntoIterator<Item = (Cell, Piece)>) -> Layout {
    let mut layout = empty();
    for (cell, piece) in pieces {
        let id = layout.next_id();
        assert_ok!(layout.insert(Element { cell, id, piece }));
    }
    layout
}

fn track(kind: TrackKind, degrees: u16) -> Piece {
    Piece::Track {
        kind,
        rotation: assert_ok!(Rotation::from_degrees(degrees)),
    }
}

fn turnout(turnout: TurnoutId) -> Piece {
    Piece::Turnout {
        kind: TurnoutKind::Left,
        rotation: Rotation::NONE,
        turnout,
    }
}

fn signal(signal: SignalId, degrees: u16) -> Piece {
    Piece::Signal {
        kind: SignalKind::Main,
        rotation: assert_ok!(Rotation::from_degrees(degrees)),
        signal,
    }
}

fn block(length: u16) -> Piece {
    Piece::Block {
        name: None,
        span: assert_ok!(Span::new(length, Orientation::Horizontal)),
    }
}

/// A track from column 0 to column 3 with a buffer stop at each end.
fn siding() -> Vec<(Cell, Piece)> {
    vec![
        (Cell::new(0, 1), track(TrackKind::BufferStop, 180)),
        (Cell::new(1, 1), track(TrackKind::Straight, 0)),
        (Cell::new(2, 1), track(TrackKind::Straight, 0)),
        (Cell::new(3, 1), track(TrackKind::BufferStop, 0)),
    ]
}

fn issues(layout: &Layout, equipment: &Equipment) -> Vec<(u32, IssueKind)> {
    layout
        .issues(equipment)
        .into_iter()
        .map(|issue| (issue.element.value(), issue.kind))
        .collect()
}

#[test]
fn it_should_refuse_two_pieces_of_a_layer_on_one_tile() {
    let mut layout = layout(siding());
    let element = Element {
        cell: Cell::new(1, 1),
        id: layout.next_id(),
        piece: track(TrackKind::Curve, 0),
    };

    assert_eq!(Err(LayoutError::Occupied(ElementId::new(2))), layout.insert(element));
    assert_eq!(4, layout.elements().count());
}

#[test]
fn it_should_accept_pieces_of_different_layers_on_one_tile() {
    let mut pieces = siding();
    pieces.push((Cell::new(1, 1), block(2)));
    pieces.push((Cell::new(2, 1), signal(SignalId::random(), 0)));

    let layout = layout(pieces);

    let at = |layer| assert_some!(layout.element_at(layer, Cell::new(2, 1))).id.value();
    assert_eq!([3, 5, 6], [Layer::Track, Layer::Block, Layer::Signal].map(at));
}

#[rstest]
#[case(Cell::new(6, 0), 1)]
#[case(Cell::new(0, 4), 1)]
#[case(Cell::new(4, 0), 3)]
fn it_should_refuse_a_piece_outside_the_grid(#[case] cell: Cell, #[case] length: u16) {
    let element = Element {
        cell,
        id: ElementId::new(1),
        piece: block(length),
    };

    assert_eq!(Err(LayoutError::OutsideGrid), empty().insert(element));
}

#[test]
fn it_should_refuse_the_same_turnout_twice() {
    let id = TurnoutId::random();
    let mut layout = layout([(Cell::new(0, 0), turnout(id))]);
    let element = Element {
        cell: Cell::new(3, 3),
        id: layout.next_id(),
        piece: turnout(id),
    };

    assert_eq!(
        Err(LayoutError::RepeatedReference(ElementId::new(1))),
        layout.insert(element)
    );
}

#[test]
fn it_should_move_a_piece_over_its_old_tiles() {
    let mut layout = layout([(Cell::new(0, 0), block(3))]);
    let old = assert_some!(layout.element(ElementId::new(1))).clone();
    let moved = Element {
        cell: Cell::new(1, 0),
        ..old.clone()
    };

    assert_eq!(old, assert_ok!(layout.replace(moved.clone())));
    assert_eq!(Some(&moved), layout.element(old.id));
}

#[test]
fn it_should_not_change_when_a_piece_is_refused() {
    let mut layout = layout(siding());
    let before = layout.clone();
    let element = assert_some!(layout.element(ElementId::new(1))).clone();

    let taken = Cell::new(1, 1);
    assert_eq!(
        Err(LayoutError::Occupied(ElementId::new(2))),
        layout.replace(Element {
            cell: taken,
            ..element.clone()
        })
    );
    assert_eq!(Err(LayoutError::RepeatedId(element.id)), layout.insert(element));
    let unknown = ElementId::new(99);
    assert_eq!(Err(LayoutError::UnknownElement(unknown)), layout.remove(unknown));

    assert_eq!(before, layout);
}

#[test]
fn it_should_find_a_free_identifier_after_the_last_number() {
    let mut layout = empty();
    assert_ok!(layout.insert(Element {
        cell: Cell::new(0, 0),
        id: ElementId::new(u32::MAX),
        piece: track(TrackKind::Straight, 0),
    }));

    assert_eq!(ElementId::new(0), layout.next_id());
}

#[test]
fn it_should_have_nothing_left_on_a_complete_track() {
    assert_eq!(
        Vec::<(u32, IssueKind)>::new(),
        issues(&layout(siding()), &Equipment::default())
    );
}

#[test]
fn it_should_report_the_tracks_that_end_in_the_open() {
    let mut pieces = siding();
    pieces.remove(3);

    assert_eq!(
        vec![(3, IssueKind::OpenTrack)],
        issues(&layout(pieces), &Equipment::default())
    );
}

#[test]
fn it_should_connect_tracks_through_the_corner_of_a_tile() {
    // A curve from the west to the north east, and a buffer stop on the next tile of the diagonal.
    let pieces = [
        (Cell::new(0, 1), track(TrackKind::BufferStop, 180)),
        (Cell::new(1, 1), track(TrackKind::Curve, 0)),
        (Cell::new(2, 0), track(TrackKind::BufferStop, 315)),
    ];

    assert_eq!(
        Vec::<(u32, IssueKind)>::new(),
        issues(&layout(pieces), &Equipment::default())
    );
}

#[test]
fn it_should_report_blocks_and_signals_without_track() {
    let signal_id = SignalId::random();
    let known = Signal {
        address: Some(assert_ok!(AccessoryAddress::new(1))),
        id: signal_id,
        name: assert_ok!(SignalName::new("S1")),
        polarity: Polarity::Normal,
    };
    let mut pieces = siding();
    // Over a buffer stop, and across the track.
    pieces.push((Cell::new(2, 1), block(2)));
    pieces.push((Cell::new(1, 1), signal(signal_id, 90)));

    assert_eq!(
        vec![(5, IssueKind::BlockOffTrack), (6, IssueKind::SignalOffTrack)],
        issues(&layout(pieces), &Equipment::new([], [known], []))
    );
}

#[test]
fn it_should_report_the_addresses_to_complete() {
    let ids = [(); 4].map(|()| TurnoutId::random());
    let shared = assert_ok!(AccessoryAddress::new(7));
    let known = |id, address| Turnout {
        address,
        id,
        name: assert_ok!(TurnoutName::new("T")),
        polarity: Polarity::Normal,
    };
    let equipment = Equipment::new(
        [],
        [],
        [
            known(ids[0], Some(shared)),
            known(ids[1], Some(shared)),
            known(ids[2], None),
        ],
    );
    let pieces = [0, 2, 4, 5]
        .map(|column| Cell::new(column, 0))
        .into_iter()
        .zip(ids.map(turnout));

    let found: Vec<_> = issues(&layout(pieces), &equipment)
        .into_iter()
        .filter(|(_, kind)| *kind != IssueKind::OpenTrack)
        .collect();

    assert_eq!(
        vec![
            (1, IssueKind::DuplicateAddress(shared)),
            (2, IssueKind::DuplicateAddress(shared)),
            (3, IssueKind::MissingAddress),
            (4, IssueKind::UnknownReference),
        ],
        found
    );
}
