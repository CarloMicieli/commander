//! egui views for editing the model railway layout.
//!
//! The views return an [`command::EditCommand`], and [`history::History`] runs it. So every change
//! can be undone, and the rules are tested without a window.

pub mod command;
pub mod history;
pub mod placement;
pub mod template;
