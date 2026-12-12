# MK8 Combo Builder

Desktop app to build Mario Kart 8 (Wii U) combos for Time Trials.

Built in Rust with [GPUI](https://gpui.rs). Targets Windows, macOS and Linux on x86_64 and ARM64.

## Download

Prebuilt versions are on the [releases page](https://github.com/Simon9991/Mario-Kart-8u---Combo-Builder/releases).

| Platform | File | Notes |
|---|---|---|
| macOS (Apple Silicon and Intel) | `...-macos-universal.zip` | macOS 10.15.7 or newer. Unzip and move the app to Applications. |
| Windows x86_64 | `...-windows-x86_64.zip` | Windows 10 or 11 with a Direct3D 11 GPU driver. |
| Windows ARM64 | `...-windows-aarch64.zip` | Same as above, for ARM devices. |
| Linux x86_64 | `...-linux-x86_64.tar.gz` | glibc 2.35 or newer (Ubuntu 22.04 and later). |
| Linux ARM64 | `...-linux-aarch64.tar.gz` | Same as above, for ARM devices. |

The builds are not code-signed, so the system asks for confirmation on first launch:

- macOS: open the app once, then go to System Settings > Privacy & Security and click "Open Anyway". Alternatively run `xattr -dr com.apple.quarantine "/Applications/MK8 Combo Builder.app"`.
- Windows: on the SmartScreen dialog, click "More info" then "Run anyway".

On Linux the app needs a Vulkan or OpenGL driver and the fontconfig, xkbcommon and Wayland or X11 libraries, which desktop distributions ship by default. The binary runs from anywhere; to get a launcher entry with the icon, install it from the extracted folder:

```sh
install -Dm755 combo_builder_mk8 ~/.local/bin/combo_builder_mk8
install -Dm644 io.github.simon9991.combo-builder-mk8.desktop ~/.local/share/applications/io.github.simon9991.combo-builder-mk8.desktop
install -Dm644 io.github.simon9991.combo-builder-mk8.png ~/.local/share/icons/hicolor/256x256/apps/io.github.simon9991.combo-builder-mk8.png
```

`SHA256SUMS.txt` in each release lists the checksum of every file.

## Requirements

To build from source: latest stable Rust (`rustup update stable`). GPUI tracks the latest stable and guarantees no MSRV.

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

The bar at the top holds up to four combos, named A to D, each with its own color. "Add combo" copies the combo being edited, so a comparison starts from the same parts. Click a combo to edit it: the part picker then shows its parts in its color, and letters mark the parts used by the other combos. With two or more combos, both tabs of the right panel show one value per combo, and the stats that are the same for every combo are dimmed. "Differences from" picks a reference combo: the other combos then show their gap to it (`+0.24`, `-6`, or `=` when equal) in the Bars and Real values tabs.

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

## Releasing

Releases are built by the `Release` GitHub Actions workflow for Linux, Windows and macOS on x86_64 and ARM64.

1. Set the new version in `Cargo.toml`, run `cargo build` to update `Cargo.lock`, and commit.
2. Tag the commit and push the tag:

   ```sh
   git tag v1.0.0
   git push origin v1.0.0
   ```

3. The workflow checks that the tag matches the version in `Cargo.toml`, builds every platform and creates a draft release with the archives and their checksums.
4. Review the draft on the releases page and publish it.

Running the workflow manually from the Actions tab builds every platform without creating a release, which is useful to test a change to the pipeline. The macOS bundle can also be built locally with `./scripts/bundle_macos.sh`.

## App icon

The icon is drawn in `assets/icon.svg`. After changing it, regenerate the macOS, Windows and Linux icon files:

```sh
cargo run --example generate_icons
```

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
