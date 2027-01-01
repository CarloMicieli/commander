use crate::localization::Locale;
use crate::shell::CommanderApp;
use crate::shell::tests::{click, wait_until, window, window_with_theme};
use claims::{assert_ok, assert_some};
use common::address::LocomotiveAddress;
use common::command::{DecoderFunction, FunctionState};
use common::id::LocomotiveId;
use common::locomotive::{Locomotive, SymbolId};
use common::name::LocomotiveName;
use common::speed::{Direction, Speed, SpeedLimit};
use common::state::LocomotiveState;
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, Modifiers, Theme, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use pretty_assertions::assert_eq;
use rstest::rstest;

type Window = Harness<'static, CommanderApp>;

fn train(name: &str, address: u16) -> Locomotive {
    Locomotive {
        address: assert_ok!(LocomotiveAddress::new(address)),
        cars: vec![assert_ok!(SymbolId::new("families/fs-uic-x.compartment-coach"))],
        id: LocomotiveId::random(),
        name: assert_ok!(LocomotiveName::new(name)),
        symbol: assert_ok!(SymbolId::new("families/fs-e-656.electric-locomotive")),
        top_speed: assert_ok!(SpeedLimit::from_km_per_hour(150)),
    }
}

/// Opens the window with two trains. The first one is selected.
fn with_trains(locale: Locale, theme: Theme) -> (Window, [LocomotiveId; 2]) {
    let trains = [train("E656 294", 656), train("E464 231", 464)];
    let mut harness = window_with_theme(locale, theme);
    for train in &trains {
        harness.state().control().put_locomotive(train.clone());
    }
    harness.run();
    (harness, trains.map(|train| train.id))
}

fn state(harness: &Harness<'_, CommanderApp>, id: LocomotiveId) -> LocomotiveState {
    harness.state().control().snapshot().state.locomotive(id)
}

fn press(harness: &mut Window, key: Key) {
    harness.key_press(key);
    harness.run();
}

fn write(harness: &mut Window, field: &str, text: &str) {
    harness.get_by_role_and_label(Role::TextInput, field).focus();
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    harness.get_by_role_and_label(Role::TextInput, field).type_text(text);
    harness.run();
}

#[test]
fn it_should_drive_with_the_slider_and_stop_with_the_button() {
    let (mut harness, [first, _]) = with_trains(Locale::EnUs, Theme::Light);
    let slider = harness.get_by_role(Role::Slider).rect();

    harness.drag_at(slider.left_center() + vec2(slider.height() / 2.0, 0.0));
    harness.run();
    harness.hover_at(slider.center());
    harness.run();
    harness.drop_at(slider.center());
    harness.run();

    let requested = state(&harness, first).requested_speed().value();
    assert!((0.45..0.55).contains(&requested), "{requested}");
    wait_until(&mut harness, |harness| state(harness, first).is_moving());

    click(&mut harness, "Stop");
    wait_until(&mut harness, |harness| !state(harness, first).is_moving());
}

#[test]
fn it_should_drive_with_the_keyboard() {
    let (mut harness, [first, second]) = with_trains(Locale::EnUs, Theme::Light);

    press(&mut harness, Key::Num2);
    press(&mut harness, Key::ArrowUp);
    press(&mut harness, Key::ArrowUp);
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::L);
    press(&mut harness, Key::F2);

    let driven = state(&harness, second);
    assert!(driven.requested_speed() > Speed::STOPPED);
    assert_eq!(FunctionState::On, driven.function(DecoderFunction::ALL[0]));
    assert_eq!(FunctionState::On, driven.function(DecoderFunction::ALL[2]));
    assert_eq!(FunctionState::Off, driven.function(DecoderFunction::ALL[1]));
    assert_eq!(Speed::STOPPED, state(&harness, first).requested_speed());

    // The same direction changes nothing, and the other one stops the train.
    press(&mut harness, Key::ArrowRight);
    assert!(state(&harness, second).requested_speed() > Speed::STOPPED);
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(Direction::Reverse, state(&harness, second).direction());
    assert_eq!(Speed::STOPPED, state(&harness, second).requested_speed());
}

#[test]
fn it_should_not_go_beyond_the_limits_of_the_speed() {
    let (mut harness, [first, _]) = with_trains(Locale::EnUs, Theme::Light);

    press(&mut harness, Key::ArrowDown);
    assert_eq!(Speed::STOPPED, state(&harness, first).requested_speed());
    for _ in 0..25 {
        press(&mut harness, Key::ArrowUp);
    }

    assert_eq!(Speed::FULL, state(&harness, first).requested_speed());
    wait_until(&mut harness, |harness| {
        harness.query_all_by_label("150 km/h").next().is_some()
    });
}

#[test]
fn it_should_not_drive_while_the_trains_are_stopped() {
    let (mut harness, [first, _]) = with_trains(Locale::EnUs, Theme::Light);
    press(&mut harness, Key::ArrowUp);

    press(&mut harness, Key::Space);
    press(&mut harness, Key::ArrowUp);
    assert_eq!(Speed::STOPPED, state(&harness, first).requested_speed());

    click(&mut harness, "Release");
    assert_eq!(Speed::STOPPED, state(&harness, first).requested_speed());
    press(&mut harness, Key::ArrowUp);
    assert!(state(&harness, first).requested_speed() > Speed::STOPPED);
}

#[test]
fn it_should_switch_functions_with_their_buttons() {
    let (mut harness, [first, _]) = with_trains(Locale::EnUs, Theme::Light);

    click(&mut harness, "F1");
    assert_eq!(
        FunctionState::On,
        state(&harness, first).function(DecoderFunction::ALL[1])
    );
    click(&mut harness, "F1");
    assert_eq!(
        FunctionState::Off,
        state(&harness, first).function(DecoderFunction::ALL[1])
    );
}

#[test]
fn it_should_add_a_train_from_the_catalogue() {
    let mut harness = window(Locale::EnUs);
    click(&mut harness, "Add the first train");

    write(&mut harness, "Search", "e 464");
    click(&mut harness, "FS E464");
    write(&mut harness, "Address", "464");
    click(&mut harness, "Cars");
    write(&mut harness, "Search", "mdvc open");
    click(&mut harness, "FS MDVC – Open coach");
    click(&mut harness, "FS MDVC – Open coach");
    click(&mut harness, "Remove the last car");
    click(&mut harness, "Save");

    let equipment = harness.state().control().snapshot().equipment;
    let [added] = equipment.locomotives() else {
        panic!("{equipment:?}");
    };
    assert_eq!("FS E464", added.name.as_str());
    assert_eq!("prototypes/fs-e464", added.symbol.as_str());
    assert_eq!(464, added.address.value());
    let cars: Vec<_> = added.cars.iter().map(SymbolId::as_str).collect();
    assert_eq!(vec!["families/fs-mdvc.open-coach"], cars);
}

#[rstest]
#[case("Name", " ", "Write a name of 1 to 64 characters")]
#[case("Address", "0", "The address is a number from 1 to 10239")]
#[case("Address", "464", "Another train has this address")]
#[case("Top speed (km/h)", "fast", "The top speed is a number above 0")]
fn it_should_explain_what_is_wrong_in_the_form(#[case] field: &str, #[case] text: &str, #[case] expected: &str) {
    let (mut harness, _) = with_trains(Locale::EnUs, Theme::Light);
    let before = harness.state().control().snapshot().equipment;
    click(&mut harness, "Change");

    write(&mut harness, field, text);
    assert!(harness.query_by_label(expected).is_none());
    click(&mut harness, "Save");

    harness.get_by_label(expected);
    assert_eq!(before, harness.state().control().snapshot().equipment);
}

#[test]
fn it_should_stop_a_train_before_its_address_changes() {
    let (mut harness, [first, _]) = with_trains(Locale::EnUs, Theme::Light);
    press(&mut harness, Key::ArrowUp);
    wait_until(&mut harness, |harness| state(harness, first).is_moving());

    click(&mut harness, "Change");
    write(&mut harness, "Address", "7");
    click(&mut harness, "Save");

    let old = assert_ok!(LocomotiveAddress::new(656));
    wait_until(&mut harness, |harness| {
        let simulator = assert_some!(harness.state().control().simulator()).railway();
        simulator.locomotives[&old].speed == Speed::STOPPED
    });
}

#[test]
fn it_should_ask_before_it_removes_a_train() {
    let (mut harness, [first, _]) = with_trains(Locale::EnUs, Theme::Light);
    let is_known = |harness: &Harness<'_, CommanderApp>| {
        harness
            .state()
            .control()
            .snapshot()
            .equipment
            .locomotive(first)
            .is_some()
    };
    click(&mut harness, "Change");

    click(&mut harness, "Remove the train");
    click(&mut harness, "Keep it");
    assert!(is_known(&harness));
    click(&mut harness, "Remove the train");
    click(&mut harness, "Yes, remove it");

    assert!(!is_known(&harness));
    // The other train takes its place in the throttle.
    press(&mut harness, Key::L);
}

#[rstest]
fn it_should_not_use_the_keys_of_the_trains_while_typing() {
    let (mut harness, [first, _]) = with_trains(Locale::EnUs, Theme::Light);
    click(&mut harness, "Change");
    write(&mut harness, "Name", "l");

    press(&mut harness, Key::L);
    press(&mut harness, Key::ArrowUp);

    let untouched = state(&harness, first);
    assert_eq!(FunctionState::Off, untouched.function(DecoderFunction::ALL[0]));
    assert_eq!(Speed::STOPPED, untouched.requested_speed());
}

#[rstest]
#[case(Locale::EnUs, "Change", "Save")]
#[case(Locale::ItIt, "Modifica", "Salva")]
fn it_should_fit_the_form_in_the_smallest_window(
    #[case] locale: Locale,
    #[case] edit: &str,
    #[case] save: &str,
    #[values(Theme::Dark, Theme::Light)] theme: Theme,
) {
    let (mut harness, _) = with_trains(locale, theme);

    click(&mut harness, edit);

    let button = harness.get_by_label(save).rect();
    assert!(button.bottom() < 600.0 && button.top() > 0.0, "{button:?}");
}
