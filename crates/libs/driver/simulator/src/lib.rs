//! Simulated command station driver.
//!
//! It behaves like a command station with a railway attached: it remembers what it was told, reports
//! every change, and takes some time to move an accessory. Nothing real moves.

use common::address::{AccessoryAddress, LocomotiveAddress};
use common::command::{AccessoryOutput, DecoderFunction, FunctionState, RailwayCommand};
use common::event::DriverEvent;
use common::speed::{Direction, Speed};
use driver::{CommandStation, DriverError};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::future::pending;
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};

/// The time that an accessory takes to move.
pub const ACCESSORY_DELAY: Duration = Duration::from_millis(400);

/// What a simulated decoder is doing.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SimulatedLocomotive {
    /// The direction of travel.
    pub direction: Direction,
    /// The functions that are on.
    pub functions: BTreeSet<DecoderFunction>,
    /// The speed.
    pub speed: Speed,
}

/// The state of the simulated railway.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SimulatedRailway {
    /// The active output of each accessory that has moved.
    pub accessories: BTreeMap<AccessoryAddress, AccessoryOutput>,
    /// The locomotives that received a command.
    pub locomotives: BTreeMap<LocomotiveAddress, SimulatedLocomotive>,
}

/// Something that happens on the simulated railway, without a command of the application.
#[derive(Debug, Clone, PartialEq)]
enum Happening {
    /// The accessory is broken: it accepts commands, but does not move.
    Break(AccessoryAddress),
    /// The connection to the command station is lost.
    Disconnect,
    /// Someone uses a hand controller.
    HandController(RailwayCommand),
}

/// Causes events on the simulated railway, and looks at its state.
#[derive(Debug, Clone)]
pub struct SimulatorControl {
    happenings: mpsc::UnboundedSender<Happening>,
    railway: watch::Receiver<SimulatedRailway>,
}

impl SimulatorControl {
    /// Makes an accessory ignore every later command, as a broken motor does.
    pub fn break_accessory(&self, address: AccessoryAddress) {
        self.cause(Happening::Break(address));
    }

    /// Cuts the connection. The driver ends with an error.
    pub fn disconnect(&self) {
        self.cause(Happening::Disconnect);
    }

    /// Gives a command as a hand controller does: the application only sees its effects.
    pub fn use_hand_controller(&self, command: RailwayCommand) {
        self.cause(Happening::HandController(command));
    }

    /// Returns the current state of the railway.
    pub fn railway(&self) -> SimulatedRailway {
        self.railway.borrow().clone()
    }

    fn cause(&self, happening: Happening) {
        // Fails only after the driver ended, when there is no railway left to change.
        let _ = self.happenings.send(happening);
    }
}

/// A command station that exists only in memory.
#[derive(Debug)]
pub struct Simulator {
    broken: BTreeSet<AccessoryAddress>,
    happenings: mpsc::UnboundedReceiver<Happening>,
    /// The accessories that are moving, in the order in which they will arrive.
    moving: VecDeque<(Instant, AccessoryAddress, AccessoryOutput)>,
    railway: watch::Sender<SimulatedRailway>,
    /// The events that are ready to be published.
    ready: VecDeque<DriverEvent>,
}

impl Simulator {
    /// Creates a command station where nothing moves, and the control of its railway.
    pub fn new() -> (Self, SimulatorControl) {
        let (happening_sender, happenings) = mpsc::unbounded_channel();
        let (railway, railway_receiver) = watch::channel(SimulatedRailway::default());
        let simulator = Self {
            broken: BTreeSet::new(),
            happenings,
            moving: VecDeque::new(),
            railway,
            ready: VecDeque::new(),
        };
        let control = SimulatorControl {
            happenings: happening_sender,
            railway: railway_receiver,
        };
        (simulator, control)
    }

    fn execute(&mut self, command: &RailwayCommand) {
        match command {
            RailwayCommand::Drive {
                address,
                direction,
                speed,
            } => {
                self.railway.send_modify(|railway| {
                    let locomotive = railway.locomotives.entry(*address).or_default();
                    locomotive.direction = *direction;
                    locomotive.speed = *speed;
                });
                self.ready.push_back(DriverEvent::LocomotiveReported {
                    address: *address,
                    direction: *direction,
                    speed: *speed,
                });
            }
            RailwayCommand::SetAccessory { address, output } => {
                if !self.broken.contains(address) {
                    self.moving
                        .push_back((Instant::now() + ACCESSORY_DELAY, *address, *output));
                }
            }
            RailwayCommand::SetFunction {
                address,
                function,
                state,
            } => self.railway.send_modify(|railway| {
                let functions = &mut railway.locomotives.entry(*address).or_default().functions;
                match state {
                    FunctionState::Off => functions.remove(function),
                    FunctionState::On => functions.insert(*function),
                };
            }),
        }
    }

    fn happen(&mut self, happening: Happening) -> Result<(), DriverError> {
        match happening {
            Happening::Break(address) => {
                self.broken.insert(address);
            }
            Happening::Disconnect => {
                return Err(DriverError::Connection("the simulated connection was cut".into()));
            }
            Happening::HandController(command) => self.execute(&command),
        }
        Ok(())
    }

    /// Ends the movement of the first accessory.
    fn arrive(&mut self) {
        if let Some((_, address, output)) = self.moving.pop_front() {
            self.railway.send_modify(|railway| {
                railway.accessories.insert(address, output);
            });
            self.ready.push_back(DriverEvent::AccessoryReported { address, output });
        }
    }
}

impl CommandStation for Simulator {
    /// Does nothing: there is no connection to keep open.
    async fn keep_alive(&mut self) -> Result<(), DriverError> {
        Ok(())
    }

    /// Cancel safe: nothing changes until one of the two futures below is ready, and there is no
    /// `await` after that.
    async fn next_event(&mut self) -> Result<DriverEvent, DriverError> {
        loop {
            if let Some(event) = self.ready.pop_front() {
                return Ok(event);
            }
            let arrival = self.moving.front().map(|(arrival, ..)| *arrival);
            tokio::select! {
                Some(happening) = self.happenings.recv() => self.happen(happening)?,
                () = wait_until(arrival) => self.arrive(),
            }
        }
    }

    async fn send(&mut self, command: &RailwayCommand) -> Result<(), DriverError> {
        self.execute(command);
        Ok(())
    }

    /// Stops every locomotive and reports it. The accessories keep moving.
    async fn send_stop(&mut self) -> Result<(), DriverError> {
        self.ready.push_back(DriverEvent::EmergencyStopReported);
        let ready = &mut self.ready;
        self.railway.send_modify(|railway| {
            for (address, locomotive) in &mut railway.locomotives {
                if locomotive.speed > Speed::STOPPED {
                    locomotive.speed = Speed::STOPPED;
                    ready.push_back(DriverEvent::LocomotiveReported {
                        address: *address,
                        direction: locomotive.direction,
                        speed: Speed::STOPPED,
                    });
                }
            }
        });
        Ok(())
    }
}

async fn wait_until(arrival: Option<Instant>) {
    match arrival {
        Some(arrival) => sleep_until(arrival).await,
        None => pending().await,
    }
}
