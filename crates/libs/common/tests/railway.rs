//! The rules for operating the railway.

use claims::{assert_ok, assert_some};
use common::address::{AccessoryAddress, LocomotiveAddress};
use common::command::{AccessoryOutput, DecoderFunction, FunctionState, RailwayCommand};
use common::equipment::Equipment;
use common::event::DriverEvent;
use common::id::{LocomotiveId, SignalId, TurnoutId};
use common::locomotive::{Locomotive, SymbolId};
use common::name::{LocomotiveName, SignalName, TurnoutName};
use common::railway::{OperationError, Railway};
use common::signal::{Signal, SignalAspect};
use common::speed::{Direction, Speed, SpeedLimit};
use common::state::{ConnectionState, EmergencyStop};
use common::turnout::{Polarity, Turnout, TurnoutPosition};
use pretty_assertions::assert_eq;
use rstest::{fixture, rstest};

const TURNOUT_ADDRESS: u16 = 12;
const SIGNAL_ADDRESS: u16 = 20;

struct Scene {
    locomotive: LocomotiveId,
    railway: Railway,
    signal: SignalId,
    turnout: TurnoutId,
    without_address: TurnoutId,
}

/// A connected railway with one locomotive, one signal, and a turnout with and one without address.
#[fixture]
fn scene() -> Scene {
    let locomotive = LocomotiveId::random();
    let signal = SignalId::random();
    let turnout = TurnoutId::random();
    let without_address = TurnoutId::random();
    let turnout_with = |id, address| Turnout {
        address,
        id,
        name: assert_ok!(TurnoutName::new("T")),
        polarity: Polarity::Inverted,
    };
    let equipment = Equipment::new(
        [Locomotive {
            address: assert_ok!(LocomotiveAddress::new(3)),
            cars: Vec::new(),
            id: locomotive,
            name: assert_ok!(LocomotiveName::new("E464")),
            symbol: assert_ok!(SymbolId::new("prototypes/fs-e464")),
            top_speed: assert_ok!(SpeedLimit::from_km_per_hour(160)),
        }],
        [Signal {
            address: Some(accessory(SIGNAL_ADDRESS)),
            id: signal,
            name: assert_ok!(SignalName::new("S")),
            polarity: Polarity::Normal,
        }],
        [
            turnout_with(turnout, Some(accessory(TURNOUT_ADDRESS))),
            turnout_with(without_address, None),
        ],
    );
    let mut railway = Railway::new(equipment);
    railway.connected();
    Scene {
        locomotive,
        railway,
        signal,
        turnout,
        without_address,
    }
}

fn accessory(address: u16) -> AccessoryAddress {
    assert_ok!(AccessoryAddress::new(address))
}

fn reported(speed: Speed, direction: Direction) -> DriverEvent {
    DriverEvent::LocomotiveReported {
        address: assert_ok!(LocomotiveAddress::new(3)),
        direction,
        speed,
    }
}

#[rstest]
fn it_should_keep_the_direction_when_the_speed_changes(mut scene: Scene) {
    assert_ok!(scene.railway.change_direction(scene.locomotive, Direction::Reverse));

    let command = assert_ok!(scene.railway.drive(scene.locomotive, Speed::FULL));

    assert_eq!(
        RailwayCommand::Drive {
            address: assert_ok!(LocomotiveAddress::new(3)),
            direction: Direction::Reverse,
            speed: Speed::FULL,
        },
        command
    );
}

#[rstest]
fn it_should_stop_a_locomotive_that_changes_direction(mut scene: Scene) {
    assert_ok!(scene.railway.drive(scene.locomotive, Speed::FULL));

    let command = assert_ok!(scene.railway.change_direction(scene.locomotive, Direction::Reverse));

    assert!(matches!(
        command,
        RailwayCommand::Drive {
            speed: Speed::STOPPED,
            ..
        }
    ));
    assert_eq!(
        Speed::STOPPED,
        scene.railway.state().locomotive(scene.locomotive).requested_speed()
    );
}

#[rstest]
fn it_should_tell_the_requested_speed_from_the_reported_one(mut scene: Scene) {
    assert_ok!(scene.railway.drive(scene.locomotive, Speed::FULL));
    let state = scene.railway.state().locomotive(scene.locomotive);
    assert_eq!(
        (Speed::FULL, Speed::STOPPED),
        (state.requested_speed(), state.reported_speed())
    );
    assert!(!state.is_moving());

    scene.railway.apply(&reported(Speed::FULL, Direction::Forward));

    assert!(scene.railway.state().locomotive(scene.locomotive).is_moving());
}

#[rstest]
fn it_should_follow_a_locomotive_driven_by_something_else(mut scene: Scene) {
    scene.railway.apply(&reported(Speed::FULL, Direction::Reverse));

    let state = scene.railway.state().locomotive(scene.locomotive);
    assert_eq!(
        (Speed::FULL, Direction::Reverse),
        (state.requested_speed(), state.direction())
    );
}

#[rstest]
fn it_should_not_replace_a_new_request_with_an_old_report(mut scene: Scene) {
    assert_ok!(scene.railway.drive(scene.locomotive, Speed::FULL));

    scene
        .railway
        .apply(&reported(Speed::saturating(0.2), Direction::Forward));

    assert_eq!(
        Speed::FULL,
        scene.railway.state().locomotive(scene.locomotive).requested_speed()
    );
}

#[rstest]
fn it_should_refuse_to_drive_until_the_emergency_stop_is_released(mut scene: Scene) {
    assert_ok!(scene.railway.drive(scene.locomotive, Speed::FULL));

    scene.railway.emergency_stop();

    let id = scene.locomotive;
    assert_eq!(Speed::STOPPED, scene.railway.state().locomotive(id).requested_speed());
    assert_eq!(
        Err(OperationError::EmergencyStopActive),
        scene.railway.drive(id, Speed::FULL)
    );
    assert_ok!(scene.railway.drive(id, Speed::STOPPED));

    scene.railway.release();

    assert_eq!(Speed::STOPPED, scene.railway.state().locomotive(id).requested_speed());
    assert_ok!(scene.railway.drive(id, Speed::FULL));
}

#[rstest]
fn it_should_activate_the_emergency_stop_that_the_command_station_reports(mut scene: Scene) {
    scene.railway.apply(&DriverEvent::EmergencyStopReported);

    assert_eq!(EmergencyStop::Active, scene.railway.state().emergency_stop());
}

#[rstest]
fn it_should_refuse_everything_but_a_stop_without_a_connection(mut scene: Scene) {
    scene.railway.disconnected();

    let railway = &mut scene.railway;
    assert_eq!(ConnectionState::Disconnected, railway.state().connection());
    assert_eq!(
        [Err(OperationError::Disconnected); 4],
        [
            railway.drive(scene.locomotive, Speed::FULL).map(drop),
            railway.move_turnout(scene.turnout, TurnoutPosition::Thrown).map(drop),
            railway.set_signal(scene.signal, SignalAspect::Clear).map(drop),
            railway
                .set_function(scene.locomotive, DecoderFunction::F0, FunctionState::On)
                .map(drop),
        ]
    );
    assert_ok!(railway.drive(scene.locomotive, Speed::STOPPED));
    assert_eq!(None, railway.state().turnout(scene.turnout).commanded());
}

#[rstest]
fn it_should_remember_the_functions_that_are_on(mut scene: Scene) {
    let id = scene.locomotive;

    assert_ok!(scene.railway.set_function(id, DecoderFunction::F0, FunctionState::On));
    assert_eq!(
        FunctionState::On,
        scene.railway.state().locomotive(id).function(DecoderFunction::F0)
    );

    assert_ok!(scene.railway.set_function(id, DecoderFunction::F0, FunctionState::Off));
    assert_eq!(
        FunctionState::Off,
        scene.railway.state().locomotive(id).function(DecoderFunction::F0)
    );
}

#[rstest]
fn it_should_wait_until_the_command_station_confirms_a_turnout(mut scene: Scene) {
    let command = assert_ok!(scene.railway.move_turnout(scene.turnout, TurnoutPosition::Thrown));
    // The wiring of this turnout is inverted.
    let output = AccessoryOutput::Second;
    let address = accessory(TURNOUT_ADDRESS);
    assert_eq!(RailwayCommand::SetAccessory { address, output }, command);
    assert!(scene.railway.state().turnout(scene.turnout).is_waiting());

    scene.railway.apply(&DriverEvent::AccessoryReported { address, output });

    let state = scene.railway.state().turnout(scene.turnout);
    assert!(!state.is_waiting());
    assert_eq!(TurnoutPosition::Thrown, assert_some!(state.reported()));
}

#[rstest]
fn it_should_wait_until_the_command_station_confirms_a_signal(mut scene: Scene) {
    let command = assert_ok!(scene.railway.set_signal(scene.signal, SignalAspect::Clear));
    let RailwayCommand::SetAccessory { address, output } = command else {
        panic!("{command:?} does not move an accessory");
    };
    assert!(scene.railway.state().signal(scene.signal).is_waiting());

    scene.railway.apply(&DriverEvent::AccessoryReported { address, output });

    let state = scene.railway.state().signal(scene.signal);
    assert!(!state.is_waiting());
    assert_eq!(SignalAspect::Clear, assert_some!(state.confirmed()));
}

#[rstest]
fn it_should_refuse_equipment_that_is_not_ready(mut scene: Scene) {
    let position = TurnoutPosition::Closed;

    assert_eq!(
        Err(OperationError::NoAddress),
        scene.railway.move_turnout(scene.without_address, position)
    );
    assert_eq!(
        Err(OperationError::Unknown),
        scene.railway.move_turnout(TurnoutId::random(), position)
    );
}

#[rstest]
fn it_should_ignore_the_addresses_that_nothing_uses(mut scene: Scene) {
    let before = scene.railway.state().clone();

    scene.railway.apply(&DriverEvent::AccessoryReported {
        address: accessory(AccessoryAddress::MAX),
        output: AccessoryOutput::First,
    });

    assert_eq!(&before, scene.railway.state());
}
