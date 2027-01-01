# Implementation plan: first usable version

The goal is an application that can draw an Italian layout, save it to a file, and run trains on a simulated command station. The screens follow the "Commander screens" design.

## Steps

Each step is one pull request, based on the one before.

| Step | Crate | Content |
|---:|---|---|
| 1 | docs | This plan, and the [decision on the `.railway` file](adr/0002-railway-file-format.md) |
| 2 | `common` | Addresses, speeds, commands, driver events, equipment and runtime state |
| 3 | `driver` | The [command channel](command_channel.md) and its actor |
| 4 | `simulator` | The first driver, and the tests of the dependency rules |
| 5 | `common` | The layout model: pieces, connections, edits that are allowed, and what is left to finish |
| 6 | `data` | `.railway` files and their JSON Schema |
| 7 | `data` | SQLite: locomotives, turnouts and signals |
| 8 | `layout` | The panel: drawing, zoom, live state and station name signs |
| 9 | `layout-editor` | Editing commands, undo and redo, and snapping |
| 10 | `layout-editor` | The toolbox with drag and drop, and the settings of the selected piece |
| 11 | `layout` | The rolling stock symbols |
| 12 | `app` | The core without a window: the simulator, the events and saving in the background |
| 13 | `app` | The Drive and Build modes, Stop all, import and export |
| 14 | `app` | The train controller: train strip, throttle and functions |

## Choices

- **Track symbols are computed, not loaded from SVG files.** A piece is a list of connections between the eight directions of a tile. The same list draws the piece, finds the open ends and turns the piece to meet its neighbours, so the three cannot disagree.
- **Rolling stock symbols are turned into images at the size in use.** egui fills only convex shapes, and these drawings are not convex.
- **Station name signs use Jost**, an open typeface in the style of Futura. Futura is commercial and cannot be distributed with Commander.
- **Signals have two aspects for now**, because a turnout address has two outputs. The other Italian aspects need the DCCext command.

## Left for later

- Three-way turnouts, which need two addresses, and uncouplers.
- Detectors, occupied blocks, and placing a train on a block. Blocks can be drawn and named.
- Drawing track freehand, and selecting several pieces.
- Signal aspects beyond stop and clear, routes, shuttles and coupled locomotives.
- The Program mode, and the Z21 driver.
- Changing the size of the grid, which is 48 by 27 tiles for a new layout.
- Removing turnouts and signals from the database. They stay there after their piece is deleted, so that an undo finds them.
