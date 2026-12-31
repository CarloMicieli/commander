---
name: egui
description: How to build Commander's desktop interface with egui and eframe - immediate-mode rules, view state, background work and desktop UX. Use when adding, changing or reviewing views, widgets, dialogs, shortcuts or user workflows.
---

# egui interface

The `egui` and `eframe` APIs change between releases. Check docs.rs for the version in `Cargo.lock` before using an API from memory or from an example.

## Immediate mode

- The UI code runs on every frame, possibly many times a second. Keep it cheap: no I/O, no heavy computation, no large clones.
- Compute sorted or filtered data when its inputs change, not in every frame.
- Draw only the visible rows of a long list, with `ScrollArea::show_rows` or a virtual table.
- Give widgets in loops a stable id made from the entity, such as `ui.push_id(locomotive_id, ...)`. An index moves focus and state to another row when the list changes.

## State

- Keep view state (selection, open dialogs, text being edited) in `crates/libs/layout/` and `crates/libs/layout-editor/`, separate from domain types.
- Edit a draft with plain `String` fields, and convert it to domain types on submit. Show validation errors next to the field.
- Prefer views that return actions to views that perform them:

  ```rust
  enum ThrottleAction {
      SetSpeed(Speed),
      Stop,
  }

  fn throttle(ui: &mut egui::Ui, state: &mut ThrottleState) -> Option<ThrottleAction>
  ```

  The caller performs the action. Views stay easy to test.

## Background work

1. The view sends a request through a channel to a background task.
2. The task calls the use case and sends the result back through another channel.
3. The task calls `request_repaint()` on its clone of `egui::Context`. Without it, the result appears only at the next input event.
4. The next frame drains the channel with `try_recv`.

Never use `block_on` or a blocking `recv` in UI code. Ignore a result that arrives after a newer request for the same data.

Dragging a slider changes its value on almost every frame. Send only the latest speed at a limited rate, and always send the final value. Stop and emergency stop skip this limit.

## Desktop UX

- **Emergency stop** is always visible, including behind dialogs, has a keyboard shortcut, and never asks for confirmation.
- **State of the railway**: distinguish what was requested from what the command station confirmed. Show clearly when the connection is lost.
- **Keyboard**: every function is reachable by keyboard, with a logical tab order and visible focus. Escape closes a dialog. A shortcut does not trigger while the user is typing, except emergency stop.
- **Shortcuts**: use `Modifiers::COMMAND` so that they follow the platform, and show them in tooltips.
- **Feedback**: cover the loading, empty, error and success states. Show success only after the operation succeeded. An error says what the user can do next.
- **Destructive actions** look different from ordinary ones and ask for confirmation.
- **Colour** is never the only signal: add a label or an icon. Take colours and spacing from the shared style, not from literals in a view.
- **Text**: Italian is often longer than English. Check layouts in both languages and at the minimum window size.
