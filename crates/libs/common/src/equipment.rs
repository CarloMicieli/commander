//! The equipment that this computer knows: locomotives, turnouts and signals.

use crate::id::{LocomotiveId, SignalId, TurnoutId};
use crate::locomotive::Locomotive;
use crate::signal::Signal;
use crate::turnout::Turnout;
use std::collections::BTreeMap;

/// The configuration of all the equipment. A layout only refers to it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Equipment {
    locomotives: Vec<Locomotive>,
    signals: BTreeMap<SignalId, Signal>,
    turnouts: BTreeMap<TurnoutId, Turnout>,
}

impl Equipment {
    /// Collects the equipment. The locomotives keep their order.
    pub fn new(
        locomotives: impl IntoIterator<Item = Locomotive>,
        signals: impl IntoIterator<Item = Signal>,
        turnouts: impl IntoIterator<Item = Turnout>,
    ) -> Self {
        Self {
            locomotives: locomotives.into_iter().collect(),
            signals: signals.into_iter().map(|signal| (signal.id, signal)).collect(),
            turnouts: turnouts.into_iter().map(|turnout| (turnout.id, turnout)).collect(),
        }
    }

    /// Returns the locomotives, in the order of the roster.
    pub fn locomotives(&self) -> &[Locomotive] {
        &self.locomotives
    }

    /// Returns one locomotive.
    pub fn locomotive(&self, id: LocomotiveId) -> Option<&Locomotive> {
        self.locomotives.iter().find(|locomotive| locomotive.id == id)
    }

    /// Adds a locomotive at the end, or replaces the one with the same identifier.
    pub fn put_locomotive(&mut self, locomotive: Locomotive) {
        match self.locomotives.iter_mut().find(|known| known.id == locomotive.id) {
            Some(known) => *known = locomotive,
            None => self.locomotives.push(locomotive),
        }
    }

    /// Removes a locomotive, if it is there.
    pub fn remove_locomotive(&mut self, id: LocomotiveId) {
        self.locomotives.retain(|locomotive| locomotive.id != id);
    }

    /// Returns the signals.
    pub fn signals(&self) -> impl Iterator<Item = &Signal> {
        self.signals.values()
    }

    /// Returns one signal.
    pub fn signal(&self, id: SignalId) -> Option<&Signal> {
        self.signals.get(&id)
    }

    /// Adds a signal, or replaces the one with the same identifier.
    pub fn put_signal(&mut self, signal: Signal) {
        self.signals.insert(signal.id, signal);
    }

    /// Returns the turnouts.
    pub fn turnouts(&self) -> impl Iterator<Item = &Turnout> {
        self.turnouts.values()
    }

    /// Returns one turnout.
    pub fn turnout(&self, id: TurnoutId) -> Option<&Turnout> {
        self.turnouts.get(&id)
    }

    /// Adds a turnout, or replaces the one with the same identifier.
    pub fn put_turnout(&mut self, turnout: Turnout) {
        self.turnouts.insert(turnout.id, turnout);
    }
}
