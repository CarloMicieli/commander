//! The application without its window, with the simulator and real files.

use app::control::{Control, Operation};
use app::message::{ImportFailure, Message, Notifier, Problem};
use claims::{assert_matches, assert_ok, assert_some};
use common::address::{AccessoryAddress, LocomotiveAddress};
use common::command::{DecoderFunction, FunctionState, RailwayCommand};
use common::id::{LocomotiveId, TurnoutId};
use common::layout::{Cell, Element, GridSize, Layout, Piece, Rotation, TrackKind};
use common::locomotive::{Locomotive, SymbolId};
use common::name::{LayoutName, LocomotiveName, TurnoutName};
use common::speed::{Direction, Speed, SpeedLimit};
use common::state::{ConnectionState, EmergencyStop};
use common::turnout::{Polarity, ThreeWayPosition, Turnout, TurnoutPosition};
use pretty_assertions::assert_eq;
use std::future::ready;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use std::{env, fs, process, thread};

/// Much longer than anything takes, also on a busy computer.
const PATIENCE: Duration = Duration::from_secs(20);

/// A folder that is removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!("commander-control-{}-{number}", process::id()));
        assert_ok!(fs::create_dir_all(&path));
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn start(folder: Option<&Folder>) -> (Control, Receiver<Message>) {
    let (sender, messages) = channel();
    let folder = folder.map(|folder| folder.0.clone());
    let control = assert_ok!(Control::start(folder, Notifier::new(sender, || {})));
    (control, messages)
}

fn connected() -> (Control, Receiver<Message>) {
    let (mut control, messages) = start(None);
    assert_eq!(Message::Loaded(None), next(&messages));
    control.connect();
    (control, messages)
}

fn next(messages: &Receiver<Message>) -> Message {
    assert_ok!(messages.recv_timeout(PATIENCE))
}

fn wait_until(what: &str, condition: impl Fn() -> bool) {
    let start = Instant::now();
    while !condition() {
        assert!(start.elapsed() < PATIENCE, "{what} did not happen");
        thread::sleep(Duration::from_millis(5));
    }
}

fn locomotive(address: u16) -> Locomotive {
    Locomotive {
        address: assert_ok!(LocomotiveAddress::new(address)),
        cars: Vec::new(),
        id: LocomotiveId::random(),
        name: assert_ok!(LocomotiveName::new("E464 231")),
        symbol: assert_ok!(SymbolId::new("prototypes/fs-e464")),
        top_speed: assert_ok!(SpeedLimit::from_km_per_hour(160)),
    }
}

fn turnout(address: Option<u16>) -> Turnout {
    Turnout {
        address: address.map(|address| assert_ok!(AccessoryAddress::new(address))),
        id: TurnoutId::random(),
        name: assert_ok!(TurnoutName::new("T1")),
        polarity: Polarity::Normal,
    }
}

fn layout() -> Layout {
    let mut layout = Layout::new(assert_ok!(LayoutName::new("Porrettana")), GridSize::default());
    let element = Element {
        cell: Cell::new(3, 3),
        id: layout.next_id(),
        piece: Piece::Track {
            kind: TrackKind::Straight,
            rotation: Rotation::NONE,
        },
    };
    assert_ok!(layout.insert(element));
    layout
}

fn half() -> Speed {
    assert_ok!(Speed::new(0.5))
}

#[test]
fn it_should_drive_a_simulated_locomotive() {
    let (control, _messages) = connected();
    let known = locomotive(464);
    control.put_locomotive(known.clone());

    control.perform(Operation::ChangeDirection(known.id, Direction::Reverse));
    control.perform(Operation::Drive(known.id, half()));
    control.perform(Operation::SetFunction(
        known.id,
        DecoderFunction::ALL[0],
        FunctionState::On,
    ));

    wait_until("the report of the speed", || {
        control.snapshot().state.locomotive(known.id).reported_speed() == half()
    });
    let simulator = assert_some!(control.simulator());
    wait_until("the function", || {
        simulator
            .railway()
            .locomotives
            .get(&known.address)
            .is_some_and(|decoder| decoder.functions.contains(&DecoderFunction::ALL[0]))
    });
    assert_eq!(
        Direction::Reverse,
        simulator.railway().locomotives[&known.address].direction
    );
}

#[test]
fn it_should_stop_every_train_and_wait_for_the_release() {
    let (control, _messages) = connected();
    let known = locomotive(3);
    control.put_locomotive(known.clone());
    control.perform(Operation::Drive(known.id, half()));
    let speed = || {
        let railway = assert_some!(control.simulator()).railway();
        railway.locomotives.get(&known.address).map(|decoder| decoder.speed)
    };
    wait_until("the start", || speed() == Some(half()));

    control.perform(Operation::StopAll);
    assert_eq!(EmergencyStop::Active, control.snapshot().state.emergency_stop());
    control.perform(Operation::Drive(known.id, half()));
    wait_until("the stop", || speed() == Some(Speed::STOPPED));

    control.perform(Operation::Release);
    assert_eq!(
        Speed::STOPPED,
        control.snapshot().state.locomotive(known.id).requested_speed()
    );
    control.perform(Operation::Drive(known.id, half()));
    wait_until("the second start", || speed() == Some(half()));
}

#[test]
fn it_should_wait_for_a_turnout_and_then_show_it() {
    let (control, _messages) = connected();
    let known = turnout(Some(5));
    control.edit_equipment(|equipment| equipment.put_turnout(known.clone()));

    control.perform(Operation::MoveTurnout(known.id, TurnoutPosition::Thrown));

    assert!(control.snapshot().state.turnout(known.id).is_waiting());
    wait_until("the confirmation", || {
        control.snapshot().state.turnout(known.id).reported() == Some(TurnoutPosition::Thrown)
    });
}

#[test]
fn it_should_report_a_turnout_that_does_not_move() {
    let (control, messages) = connected();
    let known = turnout(Some(5));
    control.edit_equipment(|equipment| equipment.put_turnout(known.clone()));
    assert_some!(control.simulator()).break_accessory(assert_some!(known.address));

    control.perform(Operation::MoveTurnout(known.id, TurnoutPosition::Thrown));

    let expected = Problem::TurnoutNotConfirmed(known.id, TurnoutPosition::Thrown);
    assert_eq!(Message::Problem(expected), next(&messages));
}

#[test]
fn it_should_explain_why_a_turnout_cannot_move() {
    let (mut control, messages) = connected();
    let known = turnout(None);
    let other = turnout(Some(1));
    control.edit_equipment(|equipment| {
        equipment.put_turnout(known.clone());
        equipment.put_turnout(other.clone());
    });

    control.perform(Operation::MoveTurnout(known.id, TurnoutPosition::Thrown));
    assert_eq!(Message::Problem(Problem::NoAddress), next(&messages));

    control.disconnect();
    control.perform(Operation::MoveTurnout(other.id, TurnoutPosition::Thrown));
    assert_eq!(Message::Problem(Problem::NotConnected), next(&messages));
}

#[test]
fn it_should_report_a_lost_connection_and_connect_again() {
    let (mut control, messages) = connected();

    assert_some!(control.simulator()).disconnect();

    assert_eq!(Message::Problem(Problem::StationLost), next(&messages));
    assert_eq!(ConnectionState::Disconnected, control.snapshot().state.connection());
    control.connect();
    let known = locomotive(3);
    control.put_locomotive(known.clone());
    control.perform(Operation::Drive(known.id, half()));
    wait_until("the speed after the new connection", || {
        control.snapshot().state.locomotive(known.id).reported_speed() == half()
    });
}

#[test]
fn it_should_stop_the_trains_before_it_disconnects() {
    let (mut control, messages) = connected();
    let simulator = assert_some!(control.simulator()).clone();
    let address = assert_ok!(LocomotiveAddress::new(3));
    simulator.use_hand_controller(RailwayCommand::Drive {
        address,
        direction: Direction::Forward,
        speed: half(),
    });
    let speed = || {
        simulator
            .railway()
            .locomotives
            .get(&address)
            .map(|decoder| decoder.speed)
    };
    wait_until("the start", || speed() == Some(half()));

    control.disconnect();

    wait_until("the stop", || speed() == Some(Speed::STOPPED));
    control.shutdown();
    assert!(messages.try_recv().is_err(), "a wanted disconnection is not a problem");
}

#[test]
fn it_should_find_everything_again_after_a_restart() {
    let folder = Folder::new();
    let (known, removed, points) = (locomotive(464), locomotive(656), turnout(Some(9)));

    let (mut control, messages) = start(Some(&folder));
    assert_eq!(Message::Loaded(None), next(&messages));
    control.put_locomotive(known.clone());
    control.put_locomotive(removed.clone());
    control.remove_locomotive(removed.id);
    control.save_accessories(Vec::new(), vec![points.clone()]);
    control.save_layout(&layout());
    control.shutdown();

    let (control, messages) = start(Some(&folder));
    assert_eq!(Message::Loaded(Some(Box::new(layout()))), next(&messages));
    let equipment = control.snapshot().equipment;
    assert_eq!([known].as_slice(), equipment.locomotives());
    assert_eq!(Some(&points), equipment.turnout(points.id));
}

#[test]
fn it_should_put_a_damaged_layout_aside() {
    let folder = Folder::new();
    assert_ok!(fs::write(folder.0.join("layout.railway"), b"damaged"));

    let (mut control, messages) = start(Some(&folder));
    assert_eq!(Message::Problem(Problem::LayoutDamaged), next(&messages));
    assert_eq!(Message::Loaded(None), next(&messages));
    control.save_layout(&layout());
    control.shutdown();

    assert_eq!(
        b"damaged".to_vec(),
        assert_ok!(fs::read(folder.0.join("layout-damaged.railway")))
    );
}

#[test]
fn it_should_report_two_locomotives_with_the_same_address() {
    let folder = Folder::new();
    let (control, messages) = start(Some(&folder));
    assert_eq!(Message::Loaded(None), next(&messages));

    control.put_locomotive(locomotive(3));
    control.put_locomotive(locomotive(3));

    assert_eq!(Message::Problem(Problem::AddressInUse), next(&messages));
}

#[test]
fn it_should_export_a_layout_and_import_it() {
    let folder = Folder::new();
    let (control, messages) = start(None);
    assert_eq!(Message::Loaded(None), next(&messages));

    control.export(layout(), ready(Some(folder.0.join("Porrettana"))));
    let path = folder.0.join("Porrettana.railway");
    wait_until("the export", || path.exists());
    control.import(ready(Some(path)));

    assert_eq!(Message::Imported(Box::new(layout())), next(&messages));
}

#[test]
fn it_should_report_files_that_cannot_be_used() {
    let folder = Folder::new();
    let (control, messages) = start(None);
    assert_eq!(Message::Loaded(None), next(&messages));
    let damaged = folder.0.join("damaged.railway");
    assert_ok!(fs::write(&damaged, b"{}"));

    control.import(ready(Some(damaged)));
    assert_eq!(
        Message::Problem(Problem::ImportFailed(ImportFailure::Damaged)),
        next(&messages)
    );
    control.import(ready(Some(folder.0.join("missing.railway"))));
    assert_eq!(
        Message::Problem(Problem::ImportFailed(ImportFailure::Access)),
        next(&messages)
    );
    control.export(layout(), ready(Some(folder.0.join("missing/file.railway"))));
    assert_matches!(next(&messages), Message::Problem(Problem::ExportFailed));
}

#[test]
fn it_should_move_both_motors_of_a_three_way_turnout() {
    let (control, _messages) = connected();
    let (left, right) = (turnout(Some(5)), turnout(Some(6)));
    control.edit_equipment(|equipment| {
        equipment.put_turnout(left.clone());
        equipment.put_turnout(right.clone());
    });

    for position in [ThreeWayPosition::Left, ThreeWayPosition::Right] {
        control.perform(Operation::MoveThreeWay(left.id, right.id, position));

        wait_until("the confirmation", || {
            control.snapshot().state.three_way(left.id, right.id).reported() == Some(position)
        });
    }
}
