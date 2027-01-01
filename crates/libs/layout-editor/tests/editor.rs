//! The editor in a window without a screen, used with the mouse and the keyboard.

use claims::{assert_matches, assert_ok, assert_some};
use common::address::AccessoryAddress;
use common::equipment::Equipment;
use common::layout::{Cell, Element, ElementId, GridSize, LabelStyle, Layer, Layout, Piece, TrackKind, TurnoutKind};
use common::name::LayoutName;
use common::signal::{SignalKind, SignalLights};
use common::turnout::{ThreeWayPosition, TurnoutPosition};
use egui::accesskit::Role;
use egui::{FontDefinitions, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use layout::panel::{PanelAction, PanelView, Scene};
use layout::texts::Texts;
use layout::viewport::Viewport;
use layout_editor::editor::{Editor, EditorAction};
use layout_editor::history::History;
use pretty_assertions::assert_eq;

/// The panel is between the toolbox and the settings, below the toolbar, and has a margin around the grid.
const PANEL: Rect = Rect {
    min: pos2(240.0, 68.0),
    max: pos2(980.0, 720.0),
};

/// Returns the keys instead of translations.
struct Keys;

impl Texts for Keys {
    fn text(&self, key: &str) -> String {
        key.to_owned()
    }

    fn text_with(&self, key: &str, values: &[(&str, String)]) -> String {
        let values: Vec<_> = values.iter().map(|(_, value)| value.as_str()).collect();
        format!("{key} {}", values.join(" "))
    }
}

struct Window {
    editor: Editor,
    equipment: Equipment,
    history: History,
    layout: Layout,
    panel: PanelView,
    tests: Vec<PanelAction>,
}

/// Opens the editor after the choice of the grid.
fn open() -> Harness<'static, Window> {
    let mut harness = open_new();
    click_button(&mut harness, "editor-start");
    harness
}

/// Opens the editor with an empty layout. Runs the actions as the application does.
fn open_new() -> Harness<'static, Window> {
    let window = Window {
        editor: Editor::default(),
        equipment: Equipment::default(),
        history: History::default(),
        layout: Layout::new(assert_ok!(LayoutName::new("Test")), grid()),
        panel: PanelView::default(),
        tests: Vec::new(),
    };
    let mut harness = Harness::builder()
        .with_size([1280.0, 720.0])
        .with_context_setup(|ctx| {
            let mut fonts = FontDefinitions::default();
            layout::fonts::add_to(&mut fonts);
            ctx.set_fonts(fonts);
        })
        .build_ui_state(
            |ui, window: &mut Window| {
                let scene = Scene {
                    equipment: &window.equipment,
                    layout: &window.layout,
                    state: None,
                };
                let actions = window
                    .editor
                    .show(ui, &scene, &mut window.panel, &window.history, &Keys);
                for action in actions {
                    match action {
                        EditorAction::Edit(command) => {
                            let outcome = window.history.run(command, &mut window.layout, &mut window.equipment);
                            if let Ok(outcome) = outcome
                                && outcome.selected.is_some()
                            {
                                window.editor.select(outcome.selected);
                            }
                        }
                        EditorAction::Test(action) => window.tests.push(action),
                    }
                }
            },
            window,
        );
    harness.run();
    harness
}

fn grid() -> GridSize {
    assert_ok!(GridSize::new(12, 8))
}

/// Returns the middle of a tile on the screen.
fn at(column: u16, row: u16) -> Pos2 {
    let view = PANEL;
    Viewport::fit(grid(), view.shrink(16.0))
        .transform(view)
        .rect(Cell::new(column, row))
        .center()
}

fn click(harness: &mut Harness<'_, Window>, point: Pos2) {
    harness.hover_at(point);
    harness.run();
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
            pos: point,
            pressed,
        });
        harness.run();
    }
}

fn drag(harness: &mut Harness<'_, Window>, from: Pos2, to: Pos2) {
    harness.hover_at(from);
    harness.run();
    harness.drag_at(from);
    harness.run();
    harness.hover_at(from.lerp(to, 0.5));
    harness.run();
    harness.hover_at(to);
    harness.run();
    harness.drop_at(to);
    harness.run();
}

/// Drags a piece of the toolbox to a tile.
fn add(harness: &mut Harness<'_, Window>, key: &str, column: u16, row: u16) {
    let item = harness.get_by_role_and_label(Role::Button, key);
    let from = item.rect().center();
    drag(harness, from, at(column, row));
}

fn click_button(harness: &mut Harness<'_, Window>, key: &str) {
    harness.get_by_role_and_label(Role::Button, key).click();
    harness.run();
}

fn type_in(harness: &mut Harness<'_, Window>, field: &str, text: &str) {
    let input = harness.get_by_role_and_label(Role::TextInput, field);
    input.focus();
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    harness.get_by_role_and_label(Role::TextInput, field).type_text(text);
    harness.run();
}

fn elements<'a>(harness: &'a Harness<'_, Window>) -> Vec<&'a Element> {
    harness.state().layout.elements().collect()
}

fn selected<'a>(harness: &'a Harness<'_, Window>) -> &'a Element {
    let id: ElementId = assert_some!(harness.state().editor.selected());
    assert_some!(harness.state().layout.element(id))
}

#[test]
fn it_should_add_a_piece_with_drag_and_drop() {
    let mut harness = open();
    harness.get_by_label("editor-issues-none");

    add(&mut harness, "piece-straight", 3, 2);

    assert_eq!(Cell::new(3, 2), selected(&harness).cell);
    assert_matches!(
        &selected(&harness).piece,
        Piece::Track {
            kind: TrackKind::Straight,
            ..
        }
    );
    harness.get_by_label("piece-straight: issue-open-track");
}

#[test]
fn it_should_not_add_a_piece_dropped_outside_the_panel() {
    let mut harness = open();
    let from = harness
        .get_by_role_and_label(Role::Button, "piece-straight")
        .rect()
        .center();

    drag(&mut harness, from, pos2(1200.0, 600.0));
    drag(&mut harness, from, from + vec2(20.0, 40.0));

    assert!(elements(&harness).is_empty());
}

#[test]
fn it_should_not_add_a_signal_without_a_track() {
    let mut harness = open();
    add(&mut harness, "piece-straight", 3, 2);
    harness
        .get_by_role_and_label(Role::Button, "piece-signal-main-2")
        .scroll_to_me();
    harness.run();

    add(&mut harness, "piece-signal-main-2", 6, 5);
    assert_eq!(1, elements(&harness).len());

    add(&mut harness, "piece-signal-main-2", 3, 2);
    assert_matches!(&selected(&harness).piece, Piece::Signal { .. });
}

#[test]
fn it_should_add_several_pieces_with_clicks() {
    let mut harness = open();

    click_button(&mut harness, "piece-straight");
    for column in 2..5 {
        click(&mut harness, at(column, 4));
    }
    assert_eq!(3, elements(&harness).len());

    // The same button puts the piece back.
    click_button(&mut harness, "piece-straight");
    click(&mut harness, at(7, 4));
    assert_eq!(3, elements(&harness).len());
    assert_eq!(None, harness.state().editor.selected());
}

#[test]
fn it_should_turn_a_piece_before_placing_it() {
    let mut harness = open();
    click_button(&mut harness, "piece-curve");
    harness.hover_at(at(5, 5));
    harness.run();

    harness.key_press(Key::R);
    harness.run();
    click(&mut harness, at(5, 5));

    assert_matches!(&selected(&harness).piece, Piece::Track { rotation, .. } if rotation.degrees() == 45);
}

#[test]
fn it_should_move_a_piece_with_a_drag() {
    let mut harness = open();
    add(&mut harness, "piece-straight", 3, 2);
    add(&mut harness, "piece-curve", 8, 6);

    drag(&mut harness, at(3, 2), at(5, 4));
    assert_eq!(Cell::new(5, 4), elements(&harness)[0].cell);

    // Another piece is there.
    drag(&mut harness, at(5, 4), at(8, 6));
    assert_eq!(Cell::new(5, 4), elements(&harness)[0].cell);
}

#[test]
fn it_should_move_a_long_piece_from_the_tile_that_was_grabbed() {
    let mut harness = open();
    harness
        .get_by_role_and_label(Role::Button, "piece-platform")
        .scroll_to_me();
    harness.run();
    add(&mut harness, "piece-platform", 2, 2);

    drag(&mut harness, at(4, 2), at(6, 5));

    assert_eq!(Cell::new(4, 5), selected(&harness).cell);
}

#[test]
fn it_should_use_the_keyboard_on_the_selected_piece() {
    let mut harness = open();
    add(&mut harness, "piece-straight", 3, 2);

    harness.key_press_modifiers(Modifiers::COMMAND, Key::D);
    harness.run();
    assert_eq!(2, elements(&harness).len());
    harness.key_press(Key::Delete);
    harness.run();
    assert_eq!(1, elements(&harness).len());
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    harness.run();
    assert_eq!(2, elements(&harness).len());
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    harness.run();
    assert_eq!(1, elements(&harness).len());
}

#[test]
fn it_should_erase_with_a_click() {
    let mut harness = open();
    add(&mut harness, "piece-straight", 3, 2);

    click_button(&mut harness, "editor-erase");
    click(&mut harness, at(3, 2));

    assert!(elements(&harness).is_empty());
    click_button(&mut harness, "editor-undo");
    assert_eq!(1, elements(&harness).len());
}

#[test]
fn it_should_save_the_settings_of_a_turnout_and_test_it() {
    let mut harness = open();
    add(&mut harness, "piece-turnout-left", 3, 2);
    harness.get_by_label("T1: issue-missing-address");

    type_in(&mut harness, "editor-address", "12");
    harness.key_press(Key::Enter);
    harness.run();

    let turnout = assert_some!(harness.state().equipment.turnouts().next()).clone();
    assert_eq!(Some(assert_ok!(AccessoryAddress::new(12))), turnout.address);
    assert!(harness.query_by_label("T1: issue-missing-address").is_none());
    click_button(&mut harness, "editor-test-thrown");
    assert_eq!(
        vec![PanelAction::MoveTurnout(turnout.id, TurnoutPosition::Thrown)],
        harness.state().tests
    );
}

#[test]
fn it_should_explain_a_wrong_address_and_not_save_it() {
    let mut harness = open();
    add(&mut harness, "piece-turnout-left", 3, 2);

    type_in(&mut harness, "editor-address", "2045");
    harness.get_by_label_contains("editor-error-address");
    harness.key_press(Key::Enter);
    harness.run();

    assert_eq!(None, assert_some!(harness.state().equipment.turnouts().next()).address);
}

#[test]
fn it_should_save_the_text_when_another_piece_is_selected() {
    let mut harness = open();
    add(&mut harness, "piece-straight", 9, 6);
    harness
        .get_by_role_and_label(Role::Button, "piece-station-blue")
        .scroll_to_me();
    harness.run();
    add(&mut harness, "piece-station-blue", 1, 1);

    type_in(&mut harness, "editor-text", "Bologna C.le");
    click(&mut harness, at(9, 6));

    assert_matches!(&selected(&harness).piece, Piece::Track { .. });
    let label = assert_some!(harness.state().layout.element_at(Layer::Label, Cell::new(1, 1)));
    assert_matches!(
        &label.piece,
        Piece::Label { style: LabelStyle::StationBlue, text, .. } if text.as_str() == "Bologna C.le"
    );
}

#[test]
fn it_should_keep_the_text_when_a_button_changes_the_same_piece() {
    let mut harness = open();
    harness
        .get_by_role_and_label(Role::Button, "piece-station-black")
        .scroll_to_me();
    harness.run();
    add(&mut harness, "piece-station-black", 3, 2);

    type_in(&mut harness, "editor-text", "Pistoia");
    click_button(&mut harness, "editor-shorter");

    let piece = &selected(&harness).piece;
    assert_matches!(piece, Piece::Label { text, .. } if text.as_str() == "Pistoia");
    assert_eq!(4, piece.span().length());
}

#[test]
fn it_should_keep_the_text_when_the_piece_turns() {
    let mut harness = open();
    harness
        .get_by_role_and_label(Role::Button, "piece-station-black")
        .scroll_to_me();
    harness.run();
    add(&mut harness, "piece-station-black", 3, 2);
    let before = selected(&harness).piece.span();

    type_in(&mut harness, "editor-text", "Pistoia");
    let turn = harness
        .get_by_role_and_label(Role::Button, "editor-turn-right")
        .rect()
        .center();
    click(&mut harness, turn);

    let piece = &selected(&harness).piece;
    assert_matches!(piece, Piece::Label { text, .. } if text.as_str() == "Pistoia");
    assert_eq!(before.turned(), piece.span());
}

#[test]
fn it_should_not_delete_the_piece_while_typing() {
    let mut harness = open();
    add(&mut harness, "piece-turnout-left", 3, 2);

    type_in(&mut harness, "editor-name", "r");
    harness.key_press(Key::Backspace);
    harness.run();

    assert_eq!(1, elements(&harness).len());
}

#[test]
fn it_should_rename_the_layout() {
    let mut harness = open();

    type_in(&mut harness, "editor-name", "Porrettana");
    harness.key_press(Key::Enter);
    harness.run();

    assert_eq!("Porrettana", harness.state().layout.name().as_str());
}

#[test]
fn it_should_select_the_piece_of_an_issue() {
    let mut harness = open();
    add(&mut harness, "piece-straight", 3, 2);
    click(&mut harness, at(9, 6));
    assert_eq!(None, harness.state().editor.selected());

    click_button(&mut harness, "piece-straight: issue-open-track");

    assert_eq!(Cell::new(3, 2), selected(&harness).cell);
}

fn is_enabled(harness: &Harness<'_, Window>, key: &str) -> bool {
    !harness
        .get_by_role_and_label(Role::Button, key)
        .accesskit_node()
        .is_disabled()
}

#[test]
fn it_should_ask_for_the_grid_before_drawing() {
    let mut harness = open_new();
    assert!(harness.query_by_label("editor-empty").is_none());

    click_button(&mut harness, "editor-grid-medium 48 27");
    click_button(&mut harness, "editor-start");

    assert_eq!(assert_ok!(GridSize::new(48, 27)), harness.state().layout.grid());
    assert!(harness.query_by_label("editor-start").is_none());
}

#[test]
fn it_should_change_the_grid_only_when_every_piece_fits() {
    let mut harness = open();
    add(&mut harness, "piece-straight", 10, 2);
    click(&mut harness, at(2, 6));
    harness.get_by_label("editor-grid 12 8").click();
    harness.run();
    assert!(!is_enabled(&harness, "editor-grid-apply"));

    let columns = |harness: &mut Harness<'_, Window>, value: &str| {
        harness
            .get_by_role_and_label(Role::SpinButton, "editor-grid-columns")
            .click();
        harness.run();
        harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
        harness.event(egui::Event::Text(value.to_owned()));
        harness.key_press(Key::Enter);
        harness.run();
    };
    columns(&mut harness, "9");
    harness.get_by_label("editor-grid-outside 1");
    assert!(!is_enabled(&harness, "editor-grid-apply"));

    click_button(&mut harness, "editor-grid-left");
    click_button(&mut harness, "editor-grid-apply");

    assert_eq!(assert_ok!(GridSize::new(9, 8)), harness.state().layout.grid());
    assert_eq!(Cell::new(7, 2), elements(&harness)[0].cell);
}

#[test]
fn it_should_enable_only_the_buttons_that_do_something() {
    let mut harness = open();
    let keys = ["editor-turn-left", "editor-turn-right", "editor-copy", "editor-delete"];
    for key in keys.into_iter().chain(["editor-mirror", "editor-undo", "editor-redo"]) {
        assert!(!is_enabled(&harness, key), "{key}");
    }

    add(&mut harness, "piece-straight", 3, 2);

    for key in keys.into_iter().chain(["editor-undo"]) {
        assert!(is_enabled(&harness, key), "{key}");
    }
    // The mirror image of a straight track is the same track.
    for key in ["editor-mirror", "editor-redo"] {
        assert!(!is_enabled(&harness, key), "{key}");
    }
}

#[test]
fn it_should_turn_mirror_copy_and_delete_from_the_toolbar() {
    let mut harness = open();
    add(&mut harness, "piece-turnout-left", 3, 2);
    let rotation = |harness: &Harness<'_, Window>| match &selected(harness).piece {
        Piece::Turnout { rotation, .. } => rotation.degrees(),
        piece => panic!("{piece:?} is not a turnout"),
    };

    click_button(&mut harness, "editor-turn-left");
    assert_eq!(270, rotation(&harness));
    click_button(&mut harness, "editor-turn-right");
    assert_eq!(0, rotation(&harness));
    click_button(&mut harness, "editor-mirror");
    assert_matches!(
        &selected(&harness).piece,
        Piece::Turnout {
            kind: TurnoutKind::Right,
            ..
        }
    );
    click_button(&mut harness, "editor-copy");
    assert_eq!(2, elements(&harness).len());
    click_button(&mut harness, "editor-delete");
    assert_eq!(1, elements(&harness).len());
}

#[test]
fn it_should_change_the_lights_of_a_signal() {
    let mut harness = open();
    add(&mut harness, "piece-straight", 3, 2);
    harness
        .get_by_role_and_label(Role::Button, "piece-signal-main-2")
        .scroll_to_me();
    harness.run();
    add(&mut harness, "piece-signal-main-2", 3, 2);

    harness
        .get_by_role_and_label(Role::ComboBox, "editor-signal-type")
        .click();
    harness.run();
    let choices: Vec<_> = harness
        .get_all_by_role_and_label(Role::Button, "piece-signal-main-3")
        .collect();
    // The last one is in the open list, above the toolbox.
    assert_some!(choices.last()).click();
    drop(choices);
    harness.run();

    assert_matches!(
        &selected(&harness).piece,
        Piece::Signal {
            kind: SignalKind::Main,
            lights: SignalLights::Three,
            ..
        }
    );
}

#[test]
fn it_should_save_both_addresses_of_a_three_way_turnout() {
    let mut harness = open();
    add(&mut harness, "piece-turnout-three-way", 3, 2);

    for (route, address) in [("editor-route-left", "7"), ("editor-route-right", "8")] {
        let field = format!("editor-field-of-route editor-address {route}");
        type_in(&mut harness, &field, address);
        harness.key_press(Key::Enter);
        harness.run();
    }
    click_button(&mut harness, "editor-test-right");

    let Piece::ThreeWay { left, right, .. } = selected(&harness).piece else {
        panic!("the three-way turnout is not selected");
    };
    let address = |id| assert_some!(harness.state().equipment.turnout(id)).address;
    assert_eq!(Some(assert_ok!(AccessoryAddress::new(7))), address(left));
    assert_eq!(Some(assert_ok!(AccessoryAddress::new(8))), address(right));
    let position = ThreeWayPosition::Right;
    assert_eq!(
        vec![PanelAction::MoveThreeWay { left, position, right }],
        harness.state().tests
    );
}
