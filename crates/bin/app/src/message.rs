//! What the background work tells the window.

use common::id::{SignalId, TurnoutId};
use common::layout::Layout;
use common::signal::SignalAspect;
use common::turnout::TurnoutPosition;
use data::railway_file::RailwayFileError;
use std::sync::Arc;
use std::sync::mpsc::Sender;

/// Why a file cannot be imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportFailure {
    /// The file cannot be read.
    Access,
    /// The file is not a layout, or a part of it is missing.
    Damaged,
    /// The content does not follow the schema.
    Invalid,
    /// A newer version of Commander made the file.
    Version,
}

impl From<&RailwayFileError> for ImportFailure {
    fn from(error: &RailwayFileError) -> Self {
        match error {
            RailwayFileError::Io(_) => Self::Access,
            RailwayFileError::Layout(_) | RailwayFileError::Schema { .. } => Self::Invalid,
            RailwayFileError::NotCompressed(_) | RailwayFileError::NotJson(_) | RailwayFileError::TooLarge => {
                Self::Damaged
            }
            RailwayFileError::UnsupportedVersion(_) => Self::Version,
        }
    }
}

/// Something that went wrong, for the user to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// The locomotive was not saved, because another one has its address.
    AddressInUse,
    /// The command station did not get a command.
    CommandNotSent,
    /// The editor cannot do it, because there is no space for the piece.
    EditRefused,
    /// The file was not written.
    ExportFailed,
    /// The file was not read.
    ImportFailed(ImportFailure),
    /// The saved layout cannot be read. The file was put aside, and the layout is empty.
    LayoutDamaged,
    /// The turnout or the signal has no address.
    NoAddress,
    /// There is no command station.
    NotConnected,
    /// The last changes are only in memory.
    NotSaved,
    /// The signal did not reach its aspect in time.
    SignalNotConfirmed(SignalId, SignalAspect),
    /// The connection ended by itself.
    StationLost,
    /// The stop of all trains did not reach the command station.
    StopNotSent,
    /// The turnout did not reach its position in time.
    TurnoutNotConfirmed(TurnoutId, TurnoutPosition),
}

/// A result of the background work.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// The user chose this file to import.
    Imported(Box<Layout>),
    /// The saved layout, at startup. There is none the first time.
    Loaded(Option<Box<Layout>>),
    /// Something went wrong.
    Problem(Problem),
}

/// Sends messages to the window, and wakes it up.
#[derive(Clone)]
pub struct Notifier {
    messages: Sender<Message>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl Notifier {
    /// Creates a notifier. `wake` makes the window draw a new frame.
    pub fn new(messages: Sender<Message>, wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            messages,
            wake: Arc::new(wake),
        }
    }

    pub(crate) fn send(&self, message: Message) {
        // Without a window there is nobody to tell.
        let _ = self.messages.send(message);
        self.wake();
    }

    pub(crate) fn report(&self, problem: Problem) {
        self.send(Message::Problem(problem));
    }

    pub(crate) fn wake(&self) {
        (self.wake)();
    }
}
