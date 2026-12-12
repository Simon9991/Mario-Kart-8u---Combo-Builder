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

Pick a driver, body, tires and glider. Parts boxed together have identical stats. The panel on the right has two tabs. Bars shows the points each part brings and the resulting in-game value for all 13 stats, including the hidden ones. Real values shows the numbers the game really uses. Tab and Shift-Tab move between parts, Enter or Space selects.

### Comparing combos

The bar at the top holds up to four combos, named A to D, each with its own color. "Add combo" copies the combo being edited, so a comparison starts from the same parts. Click a combo to edit it: the part picker then shows its parts in its color, and letters mark the parts used by the other combos. With two or more combos, both tabs of the right panel show one value per combo, and the stats that are the same for every combo are dimmed.

### Real values

The Real values tab lists the values the game really uses for each stat. The point total of a stat is its level, from 1 to 20, and each level maps to one row of the game's tables.

| Stat | Values | Game parameter |
|---|---|---|
| Ground, water, anti-gravity speed | Top speed with 0 and with 10 coins, in distance units per frame at 150cc | `SpdMaxFwd_L`, `SpdMaxFwd_H` |
| Air speed | Gliding speed | `Wing_SpdMaxFwd_N` |
| Ground, water, anti-gravity handling | Steer, Drift, Auto-drift charge | `DirRotH`, `Drift_DirRotH`, `AutoDrift_ChargeRt` |
| Air handling | Roll, Move | `Wing_StickLR_Roll`, `Wing_StickLR_Move` |
| Acceleration | Factor (how fast the vehicle accelerates), Cap per frame (maximum speed gain per frame) | `Drive_SpdKfFwd`, `Drive_AccLmtFwd` |
| Mini-turbo | Boost length in frames, for the Mini-Turbo and the Super Mini-Turbo | `Dash_FrmMiniT_Lv1`, `Dash_FrmMiniT_Lv2` |
| Weight | Mass L, Mass H, Mass D, used when vehicles bump each other | `KartBound_MassL`, `MassH`, `MassD` |
| On-road traction | Slip, 0.75 at every level | `SlipRt` |
| Traction | Speed (relative top speed) and Slip on dirt, sand and ice, each with three variants L, M and H | `BrakeRt_*`, `SlipRt_*` |

The meaning of each value comes from the [Mario Kart 8 in-game statistics](https://www.mariowiki.com/Mario_Kart_8_in-game_statistics) page of the Super Mario Wiki, whose tables match `Performance.bin`.

### Coins tab

The Coins tab charts the top speed of each combo from 0 to 10 coins on ground, in water and in anti-gravity, and holds a calculator: pick two coin counts and a duration to see the time lost or gained, for example 8 coins instead of 10 for 15 seconds.

- The game data only stores the speed with 0 and with 10 coins. The values in between assume that each coin adds the same amount, which is not confirmed by an external source.
- The time difference is `seconds * (speed with the reference coins / speed with the other coins - 1)`: the extra time needed to cover the distance driven in that duration at top speed with the reference coins. It ignores acceleration, drifting and boosts, and it is the same in every engine class.
- Gliding speed has a single value in the game data, so it has no curve.

## Planned features

- View menu: show or hide columns, graphs and other panels.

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
