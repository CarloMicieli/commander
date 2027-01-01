//! The guarantees of the command channel, as listed in `docs/command_channel.md`.
//!
//! The clock is paused, so no test waits for real time.

use claims::{assert_err, assert_ok};
use common::address::{AccessoryAddress, LocomotiveAddress};
use common::command::{AccessoryOutput, DecoderFunction, FunctionState, RailwayCommand};
use common::event::DriverEvent;
use common::speed::{Direction, Speed};
use driver::{CommandStation, CommandStationHandle, DriverError, EventReceiver, Ticket, command_station};
use pretty_assertions::assert_eq;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep};

/// The number of commands that `submit` accepts while the driver does not read them.
const QUEUE: u16 = 100;
/// The limit of one transmission.
const TRANSMISSION: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, PartialEq)]
enum Sent {
    Command(RailwayCommand),
    EmergencyStop,
}

type Log = Arc<Mutex<Vec<(Duration, Sent)>>>;

/// What the command station does, or what happens to it.
enum Happening {
    Event(DriverEvent),
    Lost,
    Panic,
}

/// A command station that records what it receives. It never answers a message for `hangs_on`.
struct FakeStation {
    delay: Duration,
    hangs_on: Option<LocomotiveAddress>,
    happenings: mpsc::UnboundedReceiver<Happening>,
    log: Log,
    start: Instant,
}

impl FakeStation {
    async fn record(&self, sent: Sent) -> Result<(), DriverError> {
        // Recorded when the transmission starts.
        assert_ok!(self.log.lock()).push((self.start.elapsed(), sent));
        sleep(self.delay).await;
        Ok(())
    }
}

impl CommandStation for FakeStation {
    async fn keep_alive(&mut self) -> Result<(), DriverError> {
        Ok(())
    }

    async fn next_event(&mut self) -> Result<DriverEvent, DriverError> {
        match self.happenings.recv().await {
            Some(Happening::Event(event)) => Ok(event),
            Some(Happening::Lost) => Err(DriverError::Connection("unplugged".into())),
            Some(Happening::Panic) => panic!("the fake driver panics"),
            None => std::future::pending().await,
        }
    }

    async fn send(&mut self, command: &RailwayCommand) -> Result<(), DriverError> {
        self.record(Sent::Command(command.clone())).await?;
        match command {
            RailwayCommand::Drive { address, .. } if Some(*address) == self.hangs_on => std::future::pending().await,
            _ => Ok(()),
        }
    }

    async fn send_stop(&mut self) -> Result<(), DriverError> {
        self.record(Sent::EmergencyStop).await
    }
}

struct Setup {
    driver: JoinHandle<Result<(), DriverError>>,
    events: EventReceiver,
    handle: CommandStationHandle,
    happenings: mpsc::UnboundedSender<Happening>,
    log: Log,
}

impl Setup {
    /// Starts a driver. It runs only when the test awaits something.
    fn new() -> Self {
        Self::with(Duration::ZERO, None)
    }

    fn with(delay: Duration, hangs_on: Option<LocomotiveAddress>) -> Self {
        let (happenings, receiver) = mpsc::unbounded_channel();
        let log = Log::default();
        let (handle, actor, events) = command_station(FakeStation {
            delay,
            hangs_on,
            happenings: receiver,
            log: Arc::clone(&log),
            start: Instant::now(),
        });
        Self {
            driver: tokio::spawn(actor.run()),
            events,
            handle,
            happenings,
            log,
        }
    }

    fn sent(&self) -> Vec<Sent> {
        assert_ok!(self.log.lock())
            .iter()
            .map(|(_, sent)| sent.clone())
            .collect()
    }

    /// Fills the queue with functions of different locomotives, which never replace each other.
    fn fill_queue(&self) -> Vec<Ticket> {
        (1..=QUEUE)
            .map(|address| assert_ok!(self.handle.submit(lights(address))))
            .collect()
    }
}

fn locomotive(address: u16) -> LocomotiveAddress {
    assert_ok!(LocomotiveAddress::new(address))
}

fn drive(address: u16, speed: f32) -> RailwayCommand {
    RailwayCommand::Drive {
        address: locomotive(address),
        direction: Direction::Forward,
        speed: assert_ok!(Speed::new(speed)),
    }
}

fn lights(address: u16) -> RailwayCommand {
    RailwayCommand::SetFunction {
        address: locomotive(address),
        function: DecoderFunction::F0,
        state: FunctionState::On,
    }
}

fn accessory_event(address: u16) -> DriverEvent {
    DriverEvent::AccessoryReported {
        address: assert_ok!(AccessoryAddress::new(address)),
        output: AccessoryOutput::First,
    }
}

#[tokio::test(start_paused = true)]
async fn it_should_send_an_emergency_stop_before_everything_queued() {
    let setup = Setup::with(TRANSMISSION / 2, None);
    let _tickets = setup.fill_queue();
    // The first transmission starts.
    sleep(TRANSMISSION / 10).await;
    assert_eq!(1, setup.sent().len());
    let _stop = assert_ok!(setup.handle.submit(drive(1, 0.0)));
    let requested = Instant::now();

    assert_ok!(assert_ok!(setup.handle.emergency_stop()).outcome().await);

    assert_eq!(Sent::EmergencyStop, setup.sent()[1]);
    // The transmission in progress, and the one of the stop itself.
    assert!(requested.elapsed() <= TRANSMISSION);
}

#[tokio::test(start_paused = true)]
async fn it_should_send_the_stop_of_a_locomotive_before_the_queued_commands() {
    let setup = Setup::new();
    let _tickets = setup.fill_queue();

    assert_ok!(assert_ok!(setup.handle.submit(drive(3, 0.0))).outcome().await);

    assert_eq!(Sent::Command(drive(3, 0.0)), setup.sent()[0]);
}

#[tokio::test(start_paused = true)]
async fn it_should_reject_the_older_speeds_of_a_stopped_locomotive() {
    let setup = Setup::new();
    let older = assert_ok!(setup.handle.submit(drive(3, 0.5)));
    let function = assert_ok!(setup.handle.submit(lights(3)));
    let other = assert_ok!(setup.handle.submit(drive(4, 0.5)));
    let stop = assert_ok!(setup.handle.submit(drive(3, 0.0)));

    assert!(matches!(older.outcome().await, Err(DriverError::Superseded)));
    for ticket in [function, other, stop] {
        assert_ok!(ticket.outcome().await);
    }
    assert_ok!(assert_ok!(setup.handle.submit(drive(3, 0.7))).outcome().await);

    let expected = [drive(3, 0.0), lights(3), drive(4, 0.5), drive(3, 0.7)];
    assert_eq!(expected.map(Sent::Command).to_vec(), setup.sent());
}

#[tokio::test(start_paused = true)]
async fn it_should_reject_the_commands_submitted_before_an_emergency_stop() {
    let setup = Setup::new();
    let older = [drive(3, 0.5), lights(4)].map(|command| assert_ok!(setup.handle.submit(command)));
    let stop = assert_ok!(setup.handle.emergency_stop());
    let newer = assert_ok!(setup.handle.submit(lights(5)));

    for ticket in older {
        assert!(matches!(ticket.outcome().await, Err(DriverError::Superseded)));
    }
    assert_ok!(stop.outcome().await);
    assert_ok!(newer.outcome().await);

    assert_eq!(vec![Sent::EmergencyStop, Sent::Command(lights(5))], setup.sent());
}

#[tokio::test(start_paused = true)]
async fn it_should_time_out_a_transmission_that_hangs() {
    let setup = Setup::with(Duration::ZERO, Some(locomotive(3)));
    let hanging = assert_ok!(setup.handle.submit(drive(3, 0.5)));
    let next = assert_ok!(setup.handle.submit(lights(4)));
    let start = Instant::now();

    assert!(matches!(hanging.outcome().await, Err(DriverError::Timeout)));

    assert!(start.elapsed() < TRANSMISSION * 2);
    assert_ok!(next.outcome().await);
}

#[tokio::test(start_paused = true)]
async fn it_should_refuse_a_command_when_the_queue_is_full() {
    let setup = Setup::new();
    let _tickets = setup.fill_queue();

    assert!(matches!(setup.handle.submit(lights(1)), Err(DriverError::Busy)));

    assert_ok!(assert_ok!(setup.handle.submit(drive(3, 0.0))).outcome().await);
    assert_ok!(assert_ok!(setup.handle.emergency_stop()).outcome().await);
}

#[tokio::test(start_paused = true)]
async fn it_should_send_only_the_latest_speed_of_a_locomotive() {
    let setup = Setup::new();
    let older = [0.1, 0.2].map(|speed| assert_ok!(setup.handle.submit(drive(3, speed))));
    let others = [drive(4, 0.1), lights(3)].map(|command| assert_ok!(setup.handle.submit(command)));
    let latest = assert_ok!(setup.handle.submit(drive(3, 0.3)));

    for ticket in older {
        assert!(matches!(ticket.outcome().await, Err(DriverError::Superseded)));
    }
    assert_ok!(latest.outcome().await);
    for ticket in others {
        assert_ok!(ticket.outcome().await);
    }

    let expected = [drive(3, 0.3), drive(4, 0.1), lights(3)];
    assert_eq!(expected.map(Sent::Command).to_vec(), setup.sent());
}

#[tokio::test(start_paused = true)]
async fn it_should_deliver_events_while_commands_are_pending() {
    let mut setup = Setup::with(TRANSMISSION / 2, None);
    let _tickets = setup.fill_queue();
    // Two commands are sent, and the second transmission is in progress.
    sleep(TRANSMISSION * 3 / 4).await;
    assert_ok!(setup.happenings.send(Happening::Event(accessory_event(7))));
    let observed = Instant::now();

    assert_eq!(Some(accessory_event(7)), setup.events.recv().await);

    assert!(observed.elapsed() <= TRANSMISSION / 2);
}

#[tokio::test(start_paused = true)]
async fn it_should_report_that_the_driver_panicked() {
    let mut setup = Setup::with(TRANSMISSION / 2, None);
    let mut tickets = setup.fill_queue();
    assert_ok!(setup.happenings.send(Happening::Panic));

    assert_eq!(None, setup.events.recv().await);

    assert!(assert_err!((&mut setup.driver).await).is_panic());
    let pending = tickets.remove(usize::from(QUEUE) - 1);
    assert!(matches!(pending.outcome().await, Err(DriverError::Unavailable)));
    assert!(matches!(setup.handle.submit(lights(1)), Err(DriverError::Unavailable)));
    assert!(matches!(setup.handle.emergency_stop(), Err(DriverError::Unavailable)));
}

#[tokio::test(start_paused = true)]
async fn it_should_report_that_the_connection_is_lost() {
    let mut setup = Setup::new();
    assert_ok!(setup.happenings.send(Happening::Lost));

    assert_eq!(None, setup.events.recv().await);

    let result = assert_ok!((&mut setup.driver).await);
    assert!(matches!(result, Err(DriverError::Connection(_))));
}

#[tokio::test(start_paused = true)]
async fn it_should_send_only_a_stop_when_closing() {
    let setup = Setup::new();
    let tickets = setup.fill_queue();
    let Setup {
        driver, handle, log, ..
    } = setup;

    drop(handle);

    assert_ok!(assert_ok!(driver.await));
    let sent: Vec<_> = assert_ok!(log.lock()).iter().map(|(_, sent)| sent.clone()).collect();
    assert_eq!(vec![Sent::EmergencyStop], sent);
    for ticket in tickets {
        assert!(matches!(ticket.outcome().await, Err(DriverError::Unavailable)));
    }
}
