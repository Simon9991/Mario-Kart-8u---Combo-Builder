# MK8 Combo Builder

Desktop app to build Mario Kart 8 (Wii U) combos for Time Trials.

Built in Rust with [GPUI](https://gpui.rs). Targets Windows, macOS and Linux on x86_64 and ARM64.

## Requirements

Rust is pinned in `rust-toolchain.toml` (GPUI tracks the latest stable and guarantees no MSRV). With `rustup`, the right toolchain is selected automatically; install it with `rustup toolchain install` from the repository root if needed.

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

## Game data

The stats come from the game's `Performance.bin`. That file is not part of this repository: dump it from your own copy of the game and place it at the repository root.
