//! The panel in a window without a screen.

use claims::{assert_ok, assert_some};
use common::address::AccessoryAddress;
use common::command::RailwayCommand;
use common::equipment::Equipment;
use common::event::DriverEvent;
use common::id::{SignalId, TurnoutId};
use common::layout::{
    Cell, Element, GridSize, LabelStyle, Layout, Orientation, Piece, Rotation, Span, TrackKind, TurnoutKind,
};
use common::name::{BlockName, LabelText, LayoutName, PlatformName, SignalName, TurnoutName};
use common::railway::Railway;
use common::signal::{Signal, SignalAspect, SignalKind, SignalLights};
use common::turnout::{Polarity, ThreeWayPosition, Turnout, TurnoutPosition};
use egui::{FontDefinitions, Theme, Vec2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use layout::panel::{Dragging, PanelAction, PanelView, Scene, element_at, operate};
use layout::texts::Texts;
use layout::viewport::Transform;
use pretty_assertions::assert_eq;
use rstest::{fixture, rstest};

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
    actions: Vec<PanelAction>,
    layout: Layout,
    railway: Railway,
    signal: SignalId,
    transform: Option<Transform>,
    turnout: TurnoutId,
    view: PanelView,
}

/// A diagram with one piece of every type.
#[fixture]
fn window() -> Window {
    let signal = SignalId::random();
    let turnout = TurnoutId::random();
    let span = |length| assert_ok!(Span::new(length, Orientation::Horizontal));
    let rotation = Rotation::NONE;
    let label = |style, text| Piece::Label {
        span: span(4),
        style,
        text: assert_ok!(LabelText::new(text)),
    };
    let mut pieces = vec![
        (
            Cell::new(0, 2),
            Piece::Turnout {
                kind: TurnoutKind::Left,
                rotation,
                turnout,
            },
        ),
        (
            Cell::new(3, 2),
            Piece::Signal {
                kind: SignalKind::Main,
                lights: SignalLights::Two,
                rotation,
                signal,
            },
        ),
        (
            Cell::new(4, 2),
            Piece::Block {
                name: Some(assert_ok!(BlockName::new("Binario 1"))),
                span: span(3),
            },
        ),
        (
            Cell::new(4, 3),
            Piece::Platform {
                name: Some(assert_ok!(PlatformName::new("Marciapiede"))),
                span: span(3),
            },
        ),
        (Cell::new(0, 5), label(LabelStyle::Plain, "Deposito")),
        (Cell::new(0, 6), label(LabelStyle::StationBlack, "Cittaducale")),
        (
            Cell::new(0, 7),
            label(LabelStyle::StationBlue, "San Benedetto del Tronto"),
        ),
    ];
    for column in 1..8 {
        let kind = TrackKind::Straight;
        pieces.push((Cell::new(column, 2), Piece::Track { kind, rotation }));
    }
    let mut layout = Layout::new(assert_ok!(LayoutName::new("Test")), assert_ok!(GridSize::new(10, 8)));
    for (cell, piece) in pieces {
        let id = layout.next_id();
        assert_ok!(layout.insert(Element { cell, id, piece }));
    }
    let mut railway = Railway::new(Equipment::new(
        [],
        [Signal {
            address: Some(assert_ok!(AccessoryAddress::new(2))),
            id: signal,
            name: assert_ok!(SignalName::new("S1")),
            polarity: Polarity::Normal,
        }],
        [Turnout {
            address: Some(assert_ok!(AccessoryAddress::new(1))),
            id: turnout,
            name: assert_ok!(TurnoutName::new("T1")),
            polarity: Polarity::Normal,
        }],
    ));
    railway.connected();
    Window {
        actions: Vec::new(),
        layout,
        railway,
        signal,
        transform: None,
        turnout,
        view: PanelView::default(),
    }
}

fn open(window: Window, theme: Theme) -> Harness<'static, Window> {
    let mut harness = Harness::builder()
        .with_size([800.0, 600.0])
        .with_theme(theme)
        .with_context_setup(|ctx| {
            let mut fonts = FontDefinitions::default();
            layout::fonts::add_to(&mut fonts);
            ctx.set_fonts(fonts);
        })
        .build_ui_state(
            |ui, window: &mut Window| {
                let scene = Scene {
                    equipment: window.railway.equipment(),
                    layout: &window.layout,
                    state: Some(window.railway.state()),
                };
                let canvas = window.view.show(ui, &scene, Dragging::Pans);
                window.actions.extend(operate(ui, &canvas, &scene, &Keys));
                window.transform = Some(canvas.transform);
                window.view.controls(ui, canvas.response.rect, &Keys);
            },
            window,
        );
    harness.run();
    harness
}

fn transform(harness: &Harness<'_, Window>) -> Transform {
    assert_some!(harness.state().transform)
}

/// Lets the command station confirm a command.
fn confirm(railway: &mut Railway, command: &RailwayCommand) {
    let RailwayCommand::SetAccessory { address, output } = command else {
        panic!("{command:?} does not move an accessory");
    };
    railway.apply(&DriverEvent::AccessoryReported {
        address: *address,
        output: *output,
    });
}

#[rstest]
fn it_should_draw_every_piece(window: Window, #[values(Theme::Dark, Theme::Light)] theme: Theme) {
    let harness = open(window, theme);

    assert!(harness.output().shapes.len() > 50);
}

#[rstest]
fn it_should_ask_to_move_the_turnout_that_was_clicked(window: Window) {
    let turnout = window.turnout;
    let mut harness = open(window, Theme::Light);

    harness.get_by_label("panel-turnout T1 panel-state-unknown").click();
    harness.run();

    assert_eq!(
        vec![PanelAction::MoveTurnout(turnout, TurnoutPosition::Closed)],
        harness.state().actions
    );
}

#[rstest]
fn it_should_show_a_turnout_as_waiting_until_it_is_confirmed(window: Window) {
    let turnout = window.turnout;
    let mut harness = open(window, Theme::Light);

    let railway = &mut harness.state_mut().railway;
    let command = assert_ok!(railway.move_turnout(turnout, TurnoutPosition::Thrown));
    harness.run();
    harness.get_by_label("panel-turnout T1 panel-state-waiting");

    confirm(&mut harness.state_mut().railway, &command);
    harness.run();
    harness.get_by_label("panel-turnout T1 panel-state-thrown");
}

#[rstest]
fn it_should_switch_a_signal_between_stop_and_clear(window: Window) {
    let signal = window.signal;
    let mut harness = open(window, Theme::Light);
    let railway = &mut harness.state_mut().railway;
    let command = assert_ok!(railway.set_signal(signal, SignalAspect::Stop));
    confirm(railway, &command);
    harness.run();

    harness.get_by_label("panel-signal S1 panel-state-stop").click();
    harness.run();

    assert_eq!(
        vec![PanelAction::SetSignal(signal, SignalAspect::Clear)],
        harness.state().actions
    );
}

#[rstest]
fn it_should_operate_a_turnout_with_the_keyboard(window: Window) {
    let mut harness = open(window, Theme::Light);

    harness.get_by_label_contains("panel-turnout T1").focus();
    harness.run();
    harness.key_press(egui::Key::Enter);
    harness.run();

    assert_eq!(1, harness.state().actions.len());
}

#[rstest]
fn it_should_zoom_with_the_buttons_and_fit_again(window: Window) {
    let mut harness = open(window, Theme::Light);
    let fitted = transform(&harness);

    harness.get_by_label("panel-zoom-in").click();
    harness.run();
    assert!(transform(&harness).tile() > fitted.tile());

    harness.get_by_label("panel-fit").click();
    harness.run();
    assert_eq!(fitted, transform(&harness));
}

#[rstest]
fn it_should_fit_the_diagram_until_the_user_moves_it(window: Window) {
    let mut harness = open(window, Theme::Light);
    let before = transform(&harness).tile();

    harness.set_size(vec2(400.0, 300.0));
    harness.run();
    let smaller = transform(&harness).tile();
    assert!(smaller < before);

    harness.get_by_label("panel-zoom-in").click();
    harness.run();
    let zoomed = transform(&harness).tile();
    harness.set_size(vec2(800.0, 600.0));
    harness.run();
    assert_eq!(zoomed, transform(&harness).tile());
}

#[rstest]
fn it_should_move_the_diagram_with_a_drag(window: Window) {
    let mut harness = open(window, Theme::Light);
    let cell = Cell::new(8, 6);
    let before = transform(&harness).rect(cell).center();

    harness.drag_at(before);
    harness.run();
    harness.hover_at(before + vec2(-60.0, -30.0));
    harness.run();
    harness.drop_at(before + vec2(-60.0, -30.0));
    harness.run();

    let moved: Vec2 = transform(&harness).rect(cell).center() - before;
    assert!((moved - vec2(-60.0, -30.0)).length() < 1.0, "{moved:?}");
    assert!(harness.state().actions.is_empty());
}

#[rstest]
fn it_should_find_the_topmost_piece(window: Window) {
    let harness = open(window, Theme::Light);
    let transform = transform(&harness);
    let layout = &harness.state().layout;
    let piece_at = |point| element_at(layout, &transform, point).map(|element| &element.piece);

    let track = transform.rect(Cell::new(3, 2));
    assert!(matches!(piece_at(track.center()), Some(Piece::Track { .. })));
    // The signal stands between its tile and the next one above.
    assert!(matches!(piece_at(track.center_top()), Some(Piece::Signal { .. })));
    let block = transform.rect(Cell::new(5, 2));
    assert!(matches!(piece_at(block.center()), Some(Piece::Block { .. })));
    assert_eq!(None, piece_at(transform.rect(Cell::new(9, 0)).center()));
}

#[rstest]
fn it_should_open_the_routes_of_a_three_way_turnout_in_turn(mut window: Window) {
    let [left, right] = [1, 2].map(|address| {
        let id = TurnoutId::random();
        window.railway.equipment_mut().put_turnout(Turnout {
            address: Some(assert_ok!(AccessoryAddress::new(address + 100))),
            id,
            name: assert_ok!(TurnoutName::new(&format!("W{address}"))),
            polarity: Polarity::Normal,
        });
        id
    });
    let element = Element {
        cell: Cell::new(1, 5),
        id: window.layout.next_id(),
        piece: Piece::ThreeWay {
            left,
            right,
            rotation: Rotation::NONE,
        },
    };
    assert_ok!(window.layout.insert(element));
    let mut harness = open(window, Theme::Light);

    for (shown, next) in [
        ("panel-state-unknown", ThreeWayPosition::Straight),
        ("panel-state-closed", ThreeWayPosition::Left),
        ("panel-state-left", ThreeWayPosition::Right),
        ("panel-state-right", ThreeWayPosition::Straight),
    ] {
        harness
            .get_by_label(format!("panel-turnout W1, W2 {shown}").as_str())
            .click();
        harness.run();
        let expected = PanelAction::MoveThreeWay {
            left,
            position: next,
            right,
        };
        assert_eq!(Some(&expected), harness.state().actions.last());

        let railway = &mut harness.state_mut().railway;
        for command in assert_ok!(railway.move_three_way(left, right, next)) {
            confirm(railway, &command);
        }
        harness.run();
    }
}
