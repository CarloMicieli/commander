//! The rules of a layout, and what it reports as left to finish.

use claims::{assert_ok, assert_some};
use common::address::AccessoryAddress;
use common::equipment::Equipment;
use common::id::{SignalId, TurnoutId};
use common::layout::{
    Cell, ColumnSide, Element, ElementId, GridChange, GridSize, Heading, IssueKind, Layer, Layout, LayoutError,
    Orientation, Piece, Rotation, RowSide, Span, TrackKind, TurnoutKind,
};
use common::name::{LayoutName, SignalName, TurnoutName};
use common::signal::{Signal, SignalKind, SignalLights};
use common::turnout::{Polarity, Turnout};
use pretty_assertions::assert_eq;
use rstest::rstest;
use std::collections::BTreeMap;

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
        lights: SignalLights::Two,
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

#[test]
fn it_should_refuse_a_motor_that_another_turnout_uses() {
    let shared = TurnoutId::random();
    let mut layout = layout([(Cell::new(0, 0), turnout(shared))]);
    let element = Element {
        cell: Cell::new(3, 3),
        id: layout.next_id(),
        piece: Piece::ThreeWay {
            left: TurnoutId::random(),
            right: shared,
            rotation: Rotation::NONE,
        },
    };

    assert_eq!(
        Err(LayoutError::RepeatedReference(ElementId::new(1))),
        layout.insert(element)
    );
}

#[test]
fn it_should_refuse_a_three_way_turnout_with_one_motor() {
    let (left, right) = (TurnoutId::random(), TurnoutId::random());
    let rotation = Rotation::NONE;
    let insert = |piece| {
        let id = ElementId::new(1);
        empty().insert(Element {
            cell: Cell::new(0, 0),
            id,
            piece,
        })
    };

    assert_ok!(insert(Piece::ThreeWay { left, right, rotation }));
    let right = left;
    assert_eq!(
        Err(LayoutError::RepeatedReference(ElementId::new(1))),
        insert(Piece::ThreeWay { left, right, rotation })
    );
}

#[test]
fn it_should_report_the_addresses_of_both_motors() {
    let (left, right) = (TurnoutId::random(), TurnoutId::random());
    let rotation = Rotation::NONE;
    let layout = layout([(Cell::new(2, 1), Piece::ThreeWay { left, right, rotation })]);
    let kinds = |addresses: [Option<u16>; 2]| {
        let known = [left, right].into_iter().zip(addresses).map(|(id, address)| Turnout {
            address: address.map(|address| assert_ok!(AccessoryAddress::new(address))),
            id,
            name: assert_ok!(TurnoutName::new("T")),
            polarity: Polarity::Normal,
        });
        let equipment = Equipment::new([], [], known);
        issues(&layout, &equipment)
            .into_iter()
            .map(|(_, kind)| kind)
            .filter(|kind| *kind != IssueKind::OpenTrack)
            .collect::<Vec<_>>()
    };

    assert_eq!(vec![IssueKind::MissingAddress], kinds([None, None]));
    assert_eq!(vec![IssueKind::MissingAddress], kinds([Some(1), None]));
    let shared = assert_ok!(AccessoryAddress::new(1));
    assert_eq!(vec![IssueKind::DuplicateAddress(shared)], kinds([Some(1), Some(1)]));
    assert_eq!(Vec::<IssueKind>::new(), kinds([Some(1), Some(2)]));
}

#[rstest]
// The siding is on the columns from 0 to 3 of the row 1, in a grid of 6 by 4 tiles.
#[case::smallest_on_the_right(4, ColumnSide::Right, 2, RowSide::Bottom, Ok(Cell::new(0, 1)))]
#[case::too_small_on_the_right(3, ColumnSide::Right, 2, RowSide::Bottom, Err(1))]
#[case::on_the_left(5, ColumnSide::Left, 4, RowSide::Bottom, Err(1))]
#[case::without_the_first_row(6, ColumnSide::Right, 3, RowSide::Top, Ok(Cell::new(0, 0)))]
#[case::without_the_row_of_the_track(6, ColumnSide::Right, 2, RowSide::Top, Err(4))]
#[case::larger_before_the_track(10, ColumnSide::Left, 9, RowSide::Top, Ok(Cell::new(4, 6)))]
fn it_should_resize_only_around_the_pieces(
    #[case] columns: u16,
    #[case] columns_at: ColumnSide,
    #[case] rows: u16,
    #[case] rows_at: RowSide,
    #[case] expected: Result<Cell, usize>,
) {
    let mut layout = layout(siding());
    let before = layout.clone();
    let change = GridChange {
        columns_at,
        rows_at,
        size: assert_ok!(GridSize::new(columns, rows)),
    };
    let outside = layout.outside(&change).count();

    let resized = layout.resize(&change);

    match expected {
        Ok(first) => {
            assert_ok!(resized);
            assert_eq!(0, outside);
            assert_eq!(change.size, layout.grid());
            assert_eq!(first, assert_some!(layout.element(ElementId::new(1))).cell);
        }
        Err(count) => {
            assert_eq!(Err(LayoutError::OutsideGrid), resized);
            assert_eq!(count, outside);
            assert_eq!(before, layout);
        }
    }
}

/// Returns the piece of track between two ends.
fn track_between(first: Heading, second: Heading) -> Piece {
    let mut ends = [first, second];
    ends.sort_unstable();
    let found = [TrackKind::Straight, TrackKind::Curve, TrackKind::TightCurve]
        .into_iter()
        .flat_map(|kind| Rotation::all().map(move |rotation| Piece::Track { kind, rotation }))
        .find(|piece| piece.ends() == ends);
    assert_some!(found)
}

/// Returns a closed ring, `inset` tiles from the sides of a square of `side` tiles. With a `corner`
/// of 0 it turns with tight curves, and otherwise with two curves and a diagonal of that length.
fn ring(side: u16, inset: u16, corner: u16) -> BTreeMap<Cell, Piece> {
    let straight = side - 1 - 2 * inset - 2 * corner;
    let mut headings = Vec::new();
    for (along, across) in [
        (Heading::East, Heading::SouthEast),
        (Heading::South, Heading::SouthWest),
        (Heading::West, Heading::NorthWest),
        (Heading::North, Heading::NorthEast),
    ] {
        headings.extend((0..straight).map(|_| along));
        headings.extend((0..corner).map(|_| across));
    }

    let first = Cell::new(inset + corner, inset);
    let mut cell = first;
    let mut from = *assert_some!(headings.last());
    let mut pieces = BTreeMap::new();
    for heading in headings {
        pieces.insert(cell, track_between(from.opposite(), heading));
        cell = assert_some!(cell.neighbour(heading));
        from = heading;
    }
    assert_eq!(first, cell, "the ring is not closed");
    pieces
}

/// Builds a square diagram, and checks that no two rings want the same tile.
fn rings(side: u16, rings: impl IntoIterator<Item = BTreeMap<Cell, Piece>>) -> Layout {
    let grid = assert_ok!(GridSize::new(side, side));
    let mut layout = Layout::new(assert_ok!(LayoutName::new("Rings")), grid);
    for (cell, piece) in rings.into_iter().flatten() {
        let id = layout.next_id();
        assert_ok!(layout.insert(Element { cell, id, piece }));
    }
    layout
}

fn open_tracks(layout: &Layout) -> usize {
    issues(layout, &Equipment::default())
        .into_iter()
        .filter(|(_, kind)| *kind == IssueKind::OpenTrack)
        .count()
}

#[rstest]
#[case::tight_curves([0, 0, 0])]
#[case::same_curves([4, 4, 4])]
#[case::closer_curves([5, 4, 3])]
fn it_should_close_parallel_circles_on_adjacent_tiles(#[case] corners: [u16; 3]) {
    let circles = (0..).zip(corners).map(|(inset, corner)| ring(16, inset, corner));

    assert_eq!(0, open_tracks(&rings(16, circles)));
}

fn turnout_of(kind: TurnoutKind, rotation: Rotation) -> Piece {
    Piece::Turnout {
        kind,
        rotation,
        turnout: TurnoutId::random(),
    }
}

#[test]
fn it_should_connect_parallel_circles_with_two_turnouts() {
    let (mut outer, mut inner) = (ring(16, 0, 4), ring(16, 1, 4));
    let right = |rotation| turnout_of(TurnoutKind::Right, rotation);

    assert_some!(outer.insert(Cell::new(7, 0), right(Rotation::NONE)));
    assert_some!(inner.insert(Cell::new(8, 1), right(Rotation::HALF)));

    assert_eq!(0, open_tracks(&rings(16, [outer, inner])));
}

#[test]
fn it_should_connect_parallel_circles_with_a_curved_turnout() {
    let (mut outer, mut inner) = (ring(16, 0, 4), ring(16, 1, 4));
    // It takes the place of the first curve of the corner. Its tighter route goes down.
    let curve = Cell::new(11, 0);
    let curved = turnout_of(TurnoutKind::CurvedRight, Rotation::NONE);
    let before = assert_some!(outer.insert(curve, curved.clone()));
    assert!(before.ends().iter().all(|end| curved.ends().contains(end)));

    outer.insert(Cell::new(11, 1), track_between(Heading::North, Heading::South));
    let joining = Rotation::all()
        .map(|rotation| turnout_of(TurnoutKind::Right, rotation))
        .find(|piece| piece.ends() == [Heading::SouthEast, Heading::NorthWest, Heading::North]);
    assert_some!(inner.insert(Cell::new(11, 2), assert_some!(joining)));

    assert_eq!(0, open_tracks(&rings(16, [outer, inner])));
}
