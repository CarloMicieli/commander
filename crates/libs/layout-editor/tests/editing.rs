//! The commands of the editor, without a window.

use claims::{assert_err, assert_matches, assert_ok, assert_some};
use common::address::AccessoryAddress;
use common::equipment::Equipment;
use common::id::TurnoutId;
use common::layout::{
    Cell, ColumnSide, Element, ElementId, GridChange, GridSize, Heading, IssueKind, LabelStyle, Layer, Layout,
    LayoutError, Orientation, Piece, Rotation, RowSide, TrackKind, TurnoutKind,
};
use common::name::{LabelText, LayoutName, TurnoutName};
use common::signal::{SignalKind, SignalLights};
use common::turnout::{Polarity, Turnout};
use layout_editor::command::{EditCommand, EditError, Outcome};
use layout_editor::history::{History, complete_equipment};
use layout_editor::placement::{self, Refusal};
use layout_editor::template::Template;
use pretty_assertions::assert_eq;
use rstest::{fixture, rstest};

const CURVE: Template = Template::Track(TrackKind::Curve);
const STRAIGHT: Template = Template::Track(TrackKind::Straight);

struct Editor {
    equipment: Equipment,
    history: History,
    layout: Layout,
}

impl Editor {
    fn run(&mut self, command: EditCommand) -> Result<Outcome, EditError> {
        self.history.run(command, &mut self.layout, &mut self.equipment)
    }

    fn place(&mut self, template: Template, column: u16, row: u16) -> Result<ElementId, EditError> {
        let command = EditCommand::Place {
            cell: Cell::new(column, row),
            preferred: Rotation::NONE,
            template,
            text: text(),
        };
        self.run(command).map(|outcome| assert_some!(outcome.selected))
    }

    /// Places straight tracks on the row 2, from the column 1 to the column 4.
    fn with_track(mut self) -> Self {
        for column in 1..=4 {
            assert_ok!(self.place(STRAIGHT, column, 2));
        }
        self
    }

    fn piece(&self, id: ElementId) -> &Piece {
        &assert_some!(self.layout.element(id)).piece
    }
}

#[fixture]
fn editor() -> Editor {
    Editor {
        equipment: Equipment::default(),
        history: History::default(),
        layout: Layout::new(assert_ok!(LayoutName::new("Test")), assert_ok!(GridSize::new(8, 5))),
    }
}

fn text() -> LabelText {
    assert_ok!(LabelText::new("Forlì"))
}

fn rotation(piece: &Piece) -> u16 {
    match piece {
        Piece::Signal { rotation, .. }
        | Piece::ThreeWay { rotation, .. }
        | Piece::Track { rotation, .. }
        | Piece::Turnout { rotation, .. } => rotation.degrees(),
        Piece::Block { .. } | Piece::Label { .. } | Piece::Platform { .. } => panic!("{piece:?} has no rotation"),
    }
}

#[rstest]
fn it_should_turn_a_track_to_meet_the_one_beside(mut editor: Editor) {
    assert_ok!(editor.place(CURVE, 2, 2));

    // The curve leaves its tile through the top right corner.
    let next = assert_ok!(editor.place(STRAIGHT, 3, 1));
    let end = assert_ok!(editor.place(Template::Track(TrackKind::BufferStop), 1, 2));

    assert!(editor.piece(next).ends().contains(&Heading::SouthWest));
    assert_eq!(vec![Heading::East], editor.piece(end).ends());
}

#[rstest]
fn it_should_close_a_gap_between_two_tracks(mut editor: Editor) {
    assert_ok!(editor.place(STRAIGHT, 1, 2));
    let corner = Template::Track(TrackKind::TightCurve);
    let above = assert_ok!(editor.place(STRAIGHT, 2, 1));
    for _ in 0..2 {
        assert_ok!(editor.run(EditCommand::Turn(above, Rotation::STEP_RIGHT)));
    }

    let id = assert_ok!(editor.place(corner, 2, 2));

    assert_eq!(vec![Heading::West, Heading::North], editor.piece(id).ends());
}

#[rstest]
fn it_should_use_the_preferred_rotation_without_tracks_around(editor: Editor) {
    let preferred = assert_ok!(Rotation::from_degrees(90));

    let placement = placement::place(&editor.layout, STRAIGHT, Cell::new(3, 3), preferred, &text());

    assert_eq!(90, rotation(&placement.element.piece));
}

#[rstest]
fn it_should_replace_a_track_with_a_turnout(editor: Editor) {
    let mut editor = editor.with_track();
    let before = editor.layout.clone();

    let id = assert_ok!(editor.place(Template::Turnout(TurnoutKind::Left), 2, 2));

    assert_matches!(editor.piece(id), Piece::Turnout { .. });
    assert_eq!(4, editor.layout.elements().count());
    let turnout = assert_some!(editor.equipment.turnouts().next());
    assert_eq!(("T1", None), (turnout.name.as_str(), turnout.address));

    assert_ok!(editor.run(EditCommand::Undo));
    assert_eq!(before, editor.layout);
}

#[rstest]
fn it_should_not_replace_a_turnout_or_the_same_track(editor: Editor) {
    let mut editor = editor.with_track();
    let turnout = assert_ok!(editor.place(Template::Turnout(TurnoutKind::Left), 2, 2));

    assert_eq!(
        Err(EditError::Refused(Refusal::Layout(LayoutError::Occupied(turnout)))),
        editor.place(CURVE, 2, 2)
    );
    assert_eq!(
        Err(EditError::Refused(Refusal::AlreadyThere)),
        editor.place(STRAIGHT, 3, 2)
    );
}

#[rstest]
fn it_should_put_signals_and_blocks_only_on_a_track(editor: Editor) {
    let mut editor = editor.with_track();
    let signal = Template::Signal(SignalKind::Main, SignalLights::Two);

    for template in [signal, Template::Block] {
        assert_eq!(Err(EditError::Refused(Refusal::NoTrack)), editor.place(template, 1, 0));
        assert_ok!(editor.place(template, 1, 2));
    }

    let names: Vec<_> = editor.equipment.signals().map(|known| known.name.as_str()).collect();
    assert_eq!(vec!["S1"], names);
}

#[rstest]
#[case(1, 3)]
#[case(3, 2)]
fn it_should_make_a_block_as_long_as_the_track(editor: Editor, #[case] column: u16, #[case] expected: u16) {
    let mut editor = editor.with_track();

    let id = assert_ok!(editor.place(Template::Block, column, 2));

    assert_eq!(expected, editor.piece(id).span().length());
}

#[rstest]
fn it_should_shorten_a_label_at_the_edge(mut editor: Editor) {
    let id = assert_ok!(editor.place(Template::Label(LabelStyle::StationBlue), 6, 0));

    assert_eq!(2, editor.piece(id).span().length());
    assert_matches!(editor.piece(id), Piece::Label { text, .. } if text.as_str() == "Forlì");
}

#[rstest]
fn it_should_keep_a_signal_along_its_track(editor: Editor) {
    let mut editor = editor.with_track();
    let id = assert_ok!(editor.place(Template::Signal(SignalKind::Main, SignalLights::Two), 1, 2));

    assert_ok!(editor.run(EditCommand::Turn(id, Rotation::STEP_RIGHT)));
    assert_eq!(180, rotation(editor.piece(id)));
    assert_ok!(editor.run(EditCommand::Turn(id, Rotation::STEP_RIGHT)));
    assert_eq!(0, rotation(editor.piece(id)));

    assert_ok!(editor.run(EditCommand::Move(id, Cell::new(4, 2))));
    assert_eq!(
        Err(EditError::Refused(Refusal::NoTrack)),
        editor.run(EditCommand::Move(id, Cell::new(4, 3)))
    );
}

#[rstest]
fn it_should_copy_a_turnout_with_its_own_equipment(mut editor: Editor) {
    let id = assert_ok!(editor.place(Template::Turnout(TurnoutKind::Right), 3, 2));

    let outcome = assert_ok!(editor.run(EditCommand::Copy(id)));

    let copy = assert_some!(editor.layout.element(assert_some!(outcome.selected)));
    assert_eq!(Cell::new(4, 2), copy.cell);
    assert_eq!(
        vec!["T2"],
        outcome
            .turnouts
            .iter()
            .map(|known| known.name.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(2, editor.equipment.turnouts().count());
}

#[rstest]
fn it_should_report_when_there_is_no_room_for_a_copy(editor: Editor) {
    let mut editor = Editor {
        layout: Layout::new(assert_ok!(LayoutName::new("Test")), assert_ok!(GridSize::new(1, 1))),
        ..editor
    };
    let id = assert_ok!(editor.place(STRAIGHT, 0, 0));

    assert_eq!(Err(EditError::NoRoom), editor.run(EditCommand::Copy(id)));
}

#[rstest]
fn it_should_undo_and_redo_every_command(editor: Editor) {
    let mut editor = editor.with_track();
    let turnout = assert_ok!(editor.place(Template::Turnout(TurnoutKind::Left), 2, 2));
    let label = assert_ok!(editor.place(Template::Label(LabelStyle::Plain), 0, 0));
    let mut settings = assert_some!(editor.equipment.turnouts().next()).clone();
    settings.address = Some(assert_ok!(AccessoryAddress::new(5)));
    settings.name = assert_ok!(TurnoutName::new("Scambio nord"));
    let changed = Piece::Label {
        span: editor.piece(label).span().turned(),
        style: LabelStyle::StationBlack,
        text: assert_ok!(LabelText::new("Faenza")),
    };

    let mut states = vec![(editor.layout.clone(), editor.equipment.clone())];
    let commands = [
        EditCommand::SetTurnout(settings),
        EditCommand::Turn(turnout, Rotation::STEP_RIGHT),
        EditCommand::Mirror(turnout),
        EditCommand::Resize(GridChange {
            columns_at: ColumnSide::Left,
            rows_at: RowSide::Top,
            size: assert_ok!(GridSize::new(10, 9)),
        }),
        EditCommand::Move(turnout, Cell::new(5, 8)),
        EditCommand::Change(label, changed),
        EditCommand::Rename(assert_ok!(LayoutName::new("Linea Faentina"))),
        EditCommand::Delete(turnout),
    ];
    for command in commands {
        assert_ok!(editor.run(command));
        states.push((editor.layout.clone(), editor.equipment.clone()));
    }

    for state in states.iter().rev().skip(1) {
        assert_ok!(editor.run(EditCommand::Undo));
        assert_eq!(state, &(editor.layout.clone(), editor.equipment.clone()));
    }
    for state in states.iter().skip(1) {
        assert_ok!(editor.run(EditCommand::Redo));
        assert_eq!(state, &(editor.layout.clone(), editor.equipment.clone()));
    }
    assert_eq!(Err(EditError::NothingToDo), editor.run(EditCommand::Redo));
}

#[rstest]
fn it_should_forget_what_was_undone_after_a_new_change(mut editor: Editor) {
    assert_ok!(editor.place(STRAIGHT, 1, 1));
    assert_ok!(editor.run(EditCommand::Undo));
    assert!(editor.history.can_redo());

    assert_ok!(editor.place(STRAIGHT, 2, 2));

    assert!(!editor.history.can_redo());
    assert!(editor.history.can_undo());
}

#[rstest]
fn it_should_change_nothing_when_a_command_is_refused(editor: Editor) {
    let mut editor = editor.with_track();
    let before = editor.layout.clone();
    let id = assert_some!(editor.layout.element_at(Layer::Track, Cell::new(1, 2))).id;

    assert_err!(editor.run(EditCommand::Move(id, Cell::new(2, 2))));
    assert_err!(editor.run(EditCommand::Move(id, Cell::new(8, 2))));
    assert_err!(editor.run(EditCommand::Delete(ElementId::new(99))));

    assert_eq!(before, editor.layout);
    // The last change is still the last track.
    assert_ok!(editor.run(EditCommand::Undo));
    assert_eq!(3, editor.layout.elements().count());
}

#[rstest]
fn it_should_create_the_equipment_of_an_imported_layout(mut editor: Editor) {
    let missing = TurnoutId::random();
    let known = Turnout {
        address: None,
        id: TurnoutId::random(),
        name: assert_ok!(TurnoutName::new("T1")),
        polarity: Polarity::Normal,
    };
    editor.equipment.put_turnout(known.clone());
    for (column, turnout) in [(0, missing), (1, known.id)] {
        let piece = Piece::Turnout {
            kind: TurnoutKind::Wye,
            rotation: Rotation::NONE,
            turnout,
        };
        let id = editor.layout.next_id();
        assert_ok!(editor.layout.insert(Element {
            cell: Cell::new(column, 0),
            id,
            piece
        }));
    }

    let created = complete_equipment(&editor.layout, &mut editor.equipment);

    assert_eq!(
        vec![missing],
        created.turnouts.iter().map(|known| known.id).collect::<Vec<_>>()
    );
    assert_eq!("T2", created.turnouts[0].name.as_str());
    assert_eq!(
        Outcome::default(),
        complete_equipment(&editor.layout, &mut editor.equipment)
    );
}

#[rstest]
fn it_should_choose_the_direction_of_a_block_from_the_track(mut editor: Editor) {
    for row in 0..3 {
        let placed = assert_ok!(editor.place(STRAIGHT, 4, row));
        while rotation(editor.piece(placed)) != 90 {
            assert_ok!(editor.run(EditCommand::Turn(placed, Rotation::STEP_RIGHT)));
        }
    }

    let id = assert_ok!(editor.place(Template::Block, 4, 0));

    assert_eq!(Orientation::Vertical, editor.piece(id).span().orientation());
    assert_eq!(3, editor.piece(id).span().length());
}

#[rstest]
fn it_should_turn_a_signal_to_the_left_along_its_track(editor: Editor) {
    let mut editor = editor.with_track();
    let id = assert_ok!(editor.place(Template::Signal(SignalKind::Main, SignalLights::Three), 1, 2));

    for by in [Rotation::QUARTER_LEFT, Rotation::QUARTER_RIGHT] {
        let before = rotation(editor.piece(id));
        assert_ok!(editor.run(EditCommand::Turn(id, by)));
        assert_eq!((before + 180) % 360, rotation(editor.piece(id)));
    }
}

#[rstest]
fn it_should_mirror_only_pieces_with_two_sides(mut editor: Editor) {
    let turnout = assert_ok!(editor.place(Template::Turnout(TurnoutKind::Left), 2, 2));
    let label = assert_ok!(editor.place(Template::Label(LabelStyle::Plain), 0, 0));

    assert_ok!(editor.run(EditCommand::Mirror(turnout)));

    assert_matches!(
        editor.piece(turnout),
        Piece::Turnout {
            kind: TurnoutKind::Right,
            ..
        }
    );
    assert_eq!(Err(EditError::NothingToDo), editor.run(EditCommand::Mirror(label)));
}

#[rstest]
fn it_should_refuse_to_trim_the_tiles_of_a_piece(editor: Editor) {
    let mut editor = editor.with_track();
    let trimmed = |columns_at, columns| {
        EditCommand::Resize(GridChange {
            columns_at,
            rows_at: RowSide::Bottom,
            size: assert_ok!(GridSize::new(columns, 5)),
        })
    };

    assert_eq!(
        Err(EditError::Refused(Refusal::Layout(LayoutError::OutsideGrid))),
        editor.run(trimmed(ColumnSide::Right, 4))
    );
    assert_ok!(editor.run(trimmed(ColumnSide::Right, 5)));
    assert_ok!(editor.run(trimmed(ColumnSide::Left, 4)));

    assert!(editor.layout.element_at(Layer::Track, Cell::new(0, 2)).is_some());
}

#[rstest]
fn it_should_give_two_motors_to_a_three_way_turnout_and_to_its_copy(mut editor: Editor) {
    let id = assert_ok!(editor.place(Template::ThreeWay, 2, 2));
    assert_eq!(2, editor.equipment.turnouts().count());

    assert_ok!(editor.run(EditCommand::Copy(id)));

    let mut names: Vec<_> = editor.equipment.turnouts().map(|known| known.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(vec!["T1", "T2", "T3", "T4"], names);
}

/// Returns the tiles of a ring with tight corners, and the headings where its track leaves them.
fn ring(inset: u16, side: u16) -> Vec<(Cell, [Heading; 2])> {
    let (low, high) = (inset, side - 1 - inset);
    let mut tiles = vec![
        (Cell::new(low, low), [Heading::East, Heading::South]),
        (Cell::new(high, low), [Heading::South, Heading::West]),
        (Cell::new(high, high), [Heading::West, Heading::North]),
        (Cell::new(low, high), [Heading::North, Heading::East]),
    ];
    for along in low + 1..high {
        tiles.extend([low, high].map(|row| (Cell::new(along, row), [Heading::East, Heading::West])));
        tiles.extend([low, high].map(|column| (Cell::new(column, along), [Heading::North, Heading::South])));
    }
    tiles
}

#[rstest]
fn it_should_draw_parallel_circles(editor: Editor) {
    let size = assert_ok!(GridSize::new(10, 10));
    let mut editor = Editor {
        layout: Layout::new(assert_ok!(LayoutName::new("Test")), size),
        ..editor
    };

    for (cell, wanted) in [0, 1, 2].into_iter().flat_map(|inset| ring(inset, 10)) {
        let is_straight = wanted[0].opposite() == wanted[1];
        let template = if is_straight {
            STRAIGHT
        } else {
            Template::Track(TrackKind::TightCurve)
        };
        let id = assert_ok!(editor.place(template, cell.column, cell.row));
        let mut turns = 0;
        while !wanted.iter().all(|end| editor.piece(id).ends().contains(end)) {
            assert_ok!(editor.run(EditCommand::Turn(id, Rotation::QUARTER_RIGHT)));
            turns += 1;
            assert!(turns < 4, "{cell:?} cannot have a track between {wanted:?}");
        }
    }

    let open = editor
        .layout
        .issues(&editor.equipment)
        .iter()
        .filter(|issue| issue.kind == IssueKind::OpenTrack)
        .count();
    assert_eq!(0, open);
}
