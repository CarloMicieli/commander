# 🚂 Commander

**A modern application for controlling model railways using Digital Command Control (DCC).**

[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](LICENSE)
![GitHub last commit](https://img.shields.io/github/last-commit/CarloMicieli/commander)
[![CI](https://github.com/CarloMicieli/commander/actions/workflows/ci.yml/badge.svg)](https://github.com/CarloMicieli/commander/actions/workflows/ci.yml)

---

<table>
  <tr>
    <td width="40%">
      <img src="docs/images/commander.jpg" width="100%" alt="Commander application">
    </td>
    <td width="60%">
      <h2>Take control of your railway.</h2>
      <p>
        Commander is an application designed to bring your model
        railway to life through Digital Command Control (DCC).
      </p>
      <p>
        Control locomotives, manage accessories and interact
        with your railway through a modern and intuitive interface.
      </p>
    </td>
  </tr>
</table>

## ✨ Features

- 🚂 **Locomotive Control** – Control locomotive speed and direction.
- 🎛️  **DCC Integration** – Communicate with your DCC command station.
- 💡 **Accessory Control** – Operate turnouts, signals and other accessories.
- 🎨 **Modern Interface** – An intuitive interface for managing your railway.
- ⚡ **Real-time Control** – Interact with your model railway as things happen.

## 📸 Screenshots

Driving a train on the simulated command station:

![The Drive mode, with the track panel, the throttle and the trains](docs/images/drive.png)

Drawing the layout:

![The Editor mode, with the toolbox, the toolbar, the track panel and the settings of a turnout](docs/images/editor.png)

## 🛠️ Getting Started

### Prerequisites

The DEB and RPM packages install the libraries they need. To use the AppImage or run from source on Linux, you need the OpenGL, X11, Wayland and xkbcommon libraries. Most desktop systems already have them; if not, install them:

```bash
# Debian, Ubuntu
sudo apt install libegl1 libgl1 libwayland-client0 libwayland-egl1 libx11-6 libx11-xcb1 libxcursor1 libxi6 libxkbcommon0 libxkbcommon-x11-0

# Fedora
sudo dnf install libglvnd-egl libglvnd-glx libwayland-client libwayland-egl libX11 libX11-xcb libXcursor libXi libxkbcommon libxkbcommon-x11
```

### Installation

Download a Linux package (x86_64, glibc 2.43 or newer) from the [releases page](https://github.com/CarloMicieli/commander/releases), then install it:

```bash
# Debian, Ubuntu
sudo apt install ./commander_*_amd64.deb

# Fedora
sudo dnf install ./commander-*.x86_64.rpm

# Any distribution, without installing
chmod +x commander-*-x86_64.AppImage
./commander-*-x86_64.AppImage
```

### How to run

To run Commander from source, install [Rust](https://rustup.rs), Git and a C linker (`sudo apt install build-essential` on Debian and Ubuntu, `sudo dnf install gcc` on Fedora). Then clone the repository and start the application:

```bash
git clone https://github.com/CarloMicieli/commander.git
cd commander
cargo run -p app
```

`rustup` downloads the Rust version that the project needs on the first build.

## 🎮 How to use

Commander starts connected to a simulated command station, so it needs no hardware.

- **Editor**: choose the size of the grid, then drag pieces from the list on the left to the panel, or click a piece and then the panel. The toolbar turns, mirrors, copies and deletes the selected piece. Give an address to each turnout and signal. The list on the right shows what is left to finish. To change the size of the grid later, select no piece and open **Grid** on the right.
- **Drive**: add a train, then use the throttle. The speed is a percentage of the full speed of the decoder. Click a turnout to move it, and a signal to change it.
- **Menu**: export the layout to a `.railway` file, or import one. Commander also saves the layout and the trains by itself.

| Key | Mode | Action |
|---|---|---|
| `Esc` | every mode | Stop all trains |
| `Space` | Drive | Stop all trains |
| `1` to `9` | Drive | Choose a train |
| `↑` `↓` | Drive | Change the speed |
| `←` `→` | Drive | Reverse, forward |
| `L`, `F1` to `F12` | Drive | Lights and functions |
| `R` | Editor | Turn a piece by 45° |
| `M` | Editor | Mirror a piece |
| `Ctrl+D`, `Del` | Editor | Copy or delete a piece |
| `Ctrl+Z`, `Ctrl+Shift+Z` | Editor | Undo, redo |
| `Space` and drag | Editor | Move the panel |

Zoom with the mouse wheel. The middle button moves the panel in both modes.

## 🗺️ Roadmap

- [x] Locomotive management
- [x] Speed and direction control
- [x] Accessory management
- [ ] DCC command station integration (only the simulator, for now)
- [x] Layout management

## 🤝 Contributing

Contributions, ideas and bug reports are welcome!

## 📄 License

This project is licensed under the Apache License 2.0. See the [LICENSE](LICENSE) file for details.

The rolling stock drawings are under the [Creative Commons Attribution-ShareAlike 3.0](assets/rolling-stock/LICENSE.md) licence. They come from [Stagniweb](https://www.stagniweb.it/mm_jlist.htm), by Giorgio Stagni and contributors, and from Rusty Shed.
