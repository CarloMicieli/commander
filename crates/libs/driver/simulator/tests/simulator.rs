//! The simulator behind the real command channel, with a paused clock.

use claims::{assert_ok, assert_some};
use common::address::{AccessoryAddress, LocomotiveAddress};
use common::command::{AccessoryOutput, DecoderFunction, FunctionState, RailwayCommand};
use common::event::DriverEvent;
use common::speed::{Direction, Speed};
use driver::{CommandStation as _, CommandStationHandle, DriverError, EventReceiver, command_station};
use pretty_assertions::assert_eq;
use simulator::{ACCESSORY_DELAY, Simulator, SimulatorControl};
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout};

struct Setup {
    control: SimulatorControl,
    driver: JoinHandle<Result<(), DriverError>>,
    events: EventReceiver,
    handle: CommandStationHandle,
}

fn start() -> Setup {
    let (simulator, control) = Simulator::new();
    let (handle, actor, events) = command_station(simulator);
    Setup {
        control,
        driver: tokio::spawn(actor.run()),
        events,
        handle,
    }
}

impl Setup {
    async fn submit(&self, command: RailwayCommand) {
        assert_ok!(assert_ok!(self.handle.submit(command)).outcome().await);
    }

    async fn event(&mut self) -> DriverEvent {
        assert_some!(self.events.recv().await)
    }

    async fn stays_silent(&mut self) -> bool {
        timeout(ACCESSORY_DELAY * 10, self.events.recv()).await.is_err()
    }
}

fn locomotive() -> LocomotiveAddress {
    assert_ok!(LocomotiveAddress::new(3))
}

fn accessory(address: u16) -> AccessoryAddress {
    assert_ok!(AccessoryAddress::new(address))
}

fn drive(speed: Speed) -> RailwayCommand {
    RailwayCommand::Drive {
        address: locomotive(),
        direction: Direction::Reverse,
        speed,
    }
}

fn reported(speed: Speed) -> DriverEvent {
    DriverEvent::LocomotiveReported {
        address: locomotive(),
        direction: Direction::Reverse,
        speed,
    }
}

fn set(address: u16, output: AccessoryOutput) -> RailwayCommand {
    RailwayCommand::SetAccessory {
        address: accessory(address),
        output,
    }
}

fn moved(address: u16, output: AccessoryOutput) -> DriverEvent {
    DriverEvent::AccessoryReported {
        address: accessory(address),
        output,
    }
}

#[tokio::test(start_paused = true)]
async fn it_should_report_the_speed_of_a_locomotive() {
    let mut setup = start();

    setup.submit(drive(Speed::FULL)).await;

    assert_eq!(reported(Speed::FULL), setup.event().await);
    let railway = setup.control.railway();
    assert_eq!(Speed::FULL, assert_some!(railway.locomotives.get(&locomotive())).speed);
}

#[tokio::test(start_paused = true)]
async fn it_should_report_an_accessory_only_after_it_moved() {
    let mut setup = start();
    let start = Instant::now();

    setup.submit(set(1, AccessoryOutput::First)).await;
    setup.submit(set(2, AccessoryOutput::Second)).await;
    assert!(setup.control.railway().accessories.is_empty());

    assert_eq!(moved(1, AccessoryOutput::First), setup.event().await);
    assert!(start.elapsed() >= ACCESSORY_DELAY);
    assert_eq!(moved(2, AccessoryOutput::Second), setup.event().await);
    assert_eq!(2, setup.control.railway().accessories.len());
}

#[tokio::test(start_paused = true)]
async fn it_should_not_report_a_broken_accessory() {
    let mut setup = start();
    setup.control.break_accessory(accessory(1));
    // The next event proves that the driver knows that the accessory is broken.
    setup.control.use_hand_controller(drive(Speed::FULL));
    assert_eq!(reported(Speed::FULL), setup.event().await);

    setup.submit(set(1, AccessoryOutput::First)).await;

    assert!(setup.stays_silent().await);
}

#[tokio::test(start_paused = true)]
async fn it_should_switch_the_functions_of_a_decoder() {
    let setup = start();
    let switch = |state| RailwayCommand::SetFunction {
        address: locomotive(),
        function: DecoderFunction::F0,
        state,
    };
    let is_on = || {
        let railway = setup.control.railway();
        assert_some!(railway.locomotives.get(&locomotive()))
            .functions
            .contains(&DecoderFunction::F0)
    };

    setup.submit(switch(FunctionState::On)).await;
    assert!(is_on());

    setup.submit(switch(FunctionState::Off)).await;
    assert!(!is_on());
}

#[tokio::test(start_paused = true)]
async fn it_should_stop_every_train_in_an_emergency() {
    let mut setup = start();
    setup.submit(drive(Speed::FULL)).await;
    assert_eq!(reported(Speed::FULL), setup.event().await);

    assert_ok!(assert_ok!(setup.handle.emergency_stop()).outcome().await);

    assert_eq!(DriverEvent::EmergencyStopReported, setup.event().await);
    assert_eq!(reported(Speed::STOPPED), setup.event().await);
}

#[tokio::test(start_paused = true)]
async fn it_should_report_what_a_hand_controller_does() {
    let mut setup = start();

    setup.control.use_hand_controller(set(5, AccessoryOutput::Second));

    assert_eq!(moved(5, AccessoryOutput::Second), setup.event().await);
}

#[tokio::test(start_paused = true)]
async fn it_should_end_when_the_connection_is_cut() {
    let mut setup = start();

    setup.control.disconnect();

    assert_eq!(None, setup.events.recv().await);
    assert!(matches!(
        assert_ok!(setup.driver.await),
        Err(DriverError::Connection(_))
    ));
}

#[tokio::test(start_paused = true)]
async fn it_should_not_lose_an_event_when_the_wait_is_cancelled() {
    let (mut simulator, _control) = Simulator::new();
    assert_ok!(simulator.send(&set(1, AccessoryOutput::First)).await);

    // Each wait is dropped before the accessory arrives.
    for _ in 0..3 {
        assert!(timeout(ACCESSORY_DELAY / 4, simulator.next_event()).await.is_err());
    }

    assert_eq!(
        moved(1, AccessoryOutput::First),
        assert_ok!(simulator.next_event().await)
    );
}
