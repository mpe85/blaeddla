# blaeddla

[![CI](https://github.com/mpe85/blaeddla/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mpe85/blaeddla/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/blaeddla.svg)](https://crates.io/crates/blaeddla)
[![License: Apache-2.0 OR MIT](https://img.shields.io/crates/l/blaeddla.svg)](#license)

CLI tool in Rust to generate tile mosaics from images and export LDraw (`.ldr`) building instructions.

## Features

- **Oklab Color Matching:** Maps image pixels to palette colors in the perceptual `Oklab` color space.
- **Regret Ordering & Pairwise Swaps:** Prioritizes high-regret tiles and refines assignments with pairwise swap
  optimization.
- **Inventory & Color Constraints:** Supports limited or unlimited per-color quantities and color filtering.
- **Preview & LDraw Export:** Writes a rendered mosaic preview image alongside a centered LDraw (`.ldr`) model with
  build steps and BOM markers.
- **Built-in Color Presets:** Includes ready-to-use palettes and stock limits (e.g., for standard mosaic sets) alongside
  custom color definitions.

## Installation

From [crates.io](https://crates.io):

```bash
cargo install blaeddla
```

Or build from source:

```bash
cargo build --release
```

## Usage

```bash
# Basic mosaic and LDraw export
blaeddla -i input.png

# Custom dimensions and color stock limits (-H for height, -h is --help)
blaeddla -i input.png -w 48 -H 48 -c "white:10,red=5,blue"

# Use a built-in color and inventory preset
blaeddla -i input.png --preset mosaic-maker

# Also save a preview image
blaeddla -i input.png --image-output preview.png
```

Run `blaeddla --help` to see all available options and flags.

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.