# MK8 Combo Builder

Desktop app to build Mario Kart 8 (Wii U) combos for Time Trials.

Built in Rust with [GPUI](https://gpui.rs). Targets Windows, macOS and Linux on x86_64 and ARM64.

## Requirements

Latest stable Rust (`rustup update stable`). GPUI tracks the latest stable and guarantees no MSRV.

### macOS

Full Xcode is required, the standalone Command Line Tools are not enough (GPUI compiles Metal shaders).

```sh
sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer
sudo xcodebuild -license accept
xcodebuild -downloadComponent MetalToolchain
```

### Windows

- MSVC C++ tools ("Desktop development with C++" in Visual Studio, or Build Tools for Visual Studio)
- Windows 10 or 11 SDK
- Rust on the MSVC toolchain (`x86_64-pc-windows-msvc` or `aarch64-pc-windows-msvc`)
- A GPU driver supporting Direct3D 11

### Linux

A graphics driver providing a Vulkan or OpenGL adapter, plus:

```sh
# Debian / Ubuntu
sudo apt install build-essential pkg-config libfontconfig-dev libwayland-dev libxkbcommon-dev libxcb1-dev libxkbcommon-x11-dev libvulkan1

# Fedora
sudo dnf install gcc pkgconf-pkg-config fontconfig-devel wayland-devel libxkbcommon-devel libxcb-devel libxkbcommon-x11-devel vulkan-loader

# Arch
sudo pacman -Syu --needed gcc pkgconf fontconfig wayland libxkbcommon libxcb libxkbcommon-x11 vulkan-icd-loader
```

## Usage

```sh
cargo run            # debug build
cargo build --release
```

Pick a driver, body, tires and glider. Parts boxed together have identical stats. The panel on the right shows the points each part brings and the resulting in-game value for all 13 stats, including the hidden ones. Tab and Shift-Tab move between parts, Enter or Space selects.

## Planned features

- Coin speed curves: for the picked combo, a graph of ground, anti-gravity, underwater and air speed from 0 to 10 coins.
- Coin time calculator: approximate seconds gained or lost by holding X coins instead of Y for Z seconds.

## Game data

The stats are hard-coded in `src/data/performance.rs`, generated from the game's `Performance.bin`. The app does not need that file to build or run.

To regenerate the tables, dump `Performance.bin` from your own copy of the game (it is not part of this repository), place it at the repository root and run:

```sh
cargo run --example extract_performance
```

The file stores no names: part names live in `examples/extract_performance.rs`, in the game's internal part order.

## License

[MIT](LICENSE). Reuse it freely, as long as the copyright notice is kept.

This project is not affiliated with Nintendo. Mario Kart is a trademark of Nintendo.
