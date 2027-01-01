//! egui views for editing the model railway layout.
//!
//! The views return an [`command::EditCommand`], and [`history::History`] runs it. So every change
//! can be undone, and the rules are tested without a window.

pub mod command;
pub mod editor;
mod grid_form;
pub mod history;
pub mod placement;
mod properties;
pub mod template;
mod toolbox;
