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

## Colors and Presets

With `--colors` / `-c`, you can pass comma-separated color names or aliases with optional stock counts using `:` or `=`
(or omit the count for unlimited stock):

```bash
blaeddla -i input.png -c "white:100,bright-light-blue=40,medium-lilac"
```

Color names and aliases are matched case-insensitively and normalized to kebab-case (for example `Bright Light Blue`,
`bright-light-blue`, `bright_light_blue`, or `medium_stone_grey`), supporting both primary names and alternative
names/aliases.

### Built-in Presets (`--preset` / `-p`)

- **`grayscale`**: 4 monochrome colors (`white`, `light-bluish-gray`, `dark-bluish-gray`, `black`), unlimited stock.
- **`basic`**: Compact 17-color palette for smaller mosaics, unlimited stock.
- **`available`**: Broader palette of colors currently in production for 1x1 plates (LDraw part `3024`), unlimited
  stock.
- **`mosaic-maker`**: 5 colors (`white`, `light-bluish-gray`, `dark-bluish-gray`, `black`, `yellow`),
  limited to `900` pieces each (modeled after LEGO set `40179` Mosaic Maker).

<details>
<summary>Supported Colors & Presets Matrix (62 colors)</summary>

| Colors (`--colors` / `-c`) | Presets (`--preset` / `-p`)                       | Aliases                                      | LDraw Code |
|----------------------------|---------------------------------------------------|----------------------------------------------|------------|
| `white`                    | `grayscale`, `basic`, `available`, `mosaic-maker` | —                                            | `15`       |
| `light-yellow`             | not in presets                                    | —                                            | `33`       |
| `bright-light-yellow`      | `available`                                       | `Cool Yellow`                                | `226`      |
| `yellowish-green`          | `available`                                       | `Spring Yellowish Green`                     | `326`      |
| `very-light-bluish-gray`   | not in presets                                    | `Light Stone Grey`, `Very Light Bluish Grey` | `493`      |
| `very-light-gray`          | not in presets                                    | `Very Light Grey`                            | `503`      |
| `light-nougat`             | `available`                                       | `Light Flesh`                                | `78`       |
| `lavender`                 | `available`                                       | —                                            | `31`       |
| `vibrant-yellow`           | `available`                                       | `Neon Yellow`                                | `368`      |
| `lime`                     | `basic`, `available`                              | `Bright Yellowish Green`                     | `27`       |
| `tan`                      | `basic`, `available`                              | `Brick Yellow`                               | `19`       |
| `yellow`                   | `basic`, `available`, `mosaic-maker`              | `Bright Yellow`                              | `14`       |
| `rose-pink`                | not in presets                                    | —                                            | `478`      |
| `warm-pink`                | not in presets                                    | `Flamingo Pink`                              | `295`      |
| `light-orange`             | not in presets                                    | —                                            | `125`      |
| `bright-light-orange`      | `basic`, `available`                              | `Flame Yellowish Orange`                     | `191`      |
| `light-aqua`               | `available`                                       | —                                            | `323`      |
| `bright-light-blue`        | `available`                                       | `Light Royal Blue`                           | `212`      |
| `bright-pink`              | `available`                                       | `Light Purple`                               | `29`       |
| `medium-tan`               | `available`                                       | —                                            | `371`      |
| `sand-green`               | `available`                                       | —                                            | `378`      |
| `pink`                     | not in presets                                    | —                                            | `13`       |
| `light-bluish-gray`        | `grayscale`, `basic`, `available`, `mosaic-maker` | `Medium Stone Grey`, `Light Bluish Grey`     | `71`       |
| `orange`                   | `basic`, `available`                              | `Bright Orange`                              | `25`       |
| `nougat`                   | `available`                                       | `Flesh`                                      | `92`       |
| `light-gray`               | not in presets                                    | `Light Grey`                                 | `7`        |
| `medium-orange`            | not in presets                                    | —                                            | `462`      |
| `coral`                    | `available`                                       | `Vibrant Coral`                              | `353`      |
| `olive-green`              | `available`                                       | —                                            | `330`      |
| `sand-red`                 | not in presets                                    | —                                            | `335`      |
| `medium-azure`             | `basic`, `available`                              | `Medium Azur`                                | `322`      |
| `bright-green`             | `available`                                       | —                                            | `10`       |
| `dark-tan`                 | `available`                                       | `Sand Yellow`                                | `28`       |
| `medium-lavender`          | `available`                                       | —                                            | `30`       |
| `medium-blue`              | `available`                                       | —                                            | `73`       |
| `maersk-blue`              | not in presets                                    | `Pastel Blue`                                | `313`      |
| `dark-pink`                | `available`                                       | `Bright Purple`                              | `5`        |
| `medium-nougat`            | `available`                                       | `Medium Dark Flesh`                          | `84`       |
| `sienna`                   | `available`                                       | `Sienna Brown`                               | `422`      |
| `reddish-orange`           | `available`                                       | —                                            | `402`      |
| `sand-blue`                | `available`                                       | —                                            | `379`      |
| `dark-azure`               | `available`                                       | `Dark Azur`                                  | `321`      |
| `dark-turquoise`           | `available`                                       | `Bright Bluish Green`                        | `3`        |
| `dark-bluish-gray`         | `grayscale`, `basic`, `available`, `mosaic-maker` | `Dark Stone Grey`, `Dark Bluish Grey`        | `72`       |
| `medium-brown`             | not in presets                                    | —                                            | `370`      |
| `blue-violet`              | `available`                                       | `Medium Bluish Violet`                       | `23`       |
| `dark-orange`              | `available`                                       | —                                            | `484`      |
| `green`                    | `basic`, `available`                              | —                                            | `2`        |
| `dark-gray`                | not in presets                                    | `Dark Grey`                                  | `8`        |
| `magenta`                  | `available`                                       | `Bright Reddish Violet`                      | `26`       |
| `blue`                     | `basic`, `available`                              | `Bright Blue`                                | `1`        |
| `red`                      | `basic`, `available`                              | `Bright Red`                                 | `4`        |
| `umber`                    | `available`                                       | `Umber Brown`                                | `423`      |
| `brown`                    | not in presets                                    | —                                            | `6`        |
| `dark-purple`              | `available`                                       | `Medium Lilac`                               | `85`       |
| `purple`                   | not in presets                                    | `Bright Violet`                              | `24`       |
| `dark-green`               | `basic`, `available`                              | `Earth Green`                                | `288`      |
| `reddish-brown`            | `basic`, `available`                              | —                                            | `70`       |
| `dark-blue`                | `basic`, `available`                              | `Earth Blue`                                 | `272`      |
| `dark-red`                 | `basic`, `available`                              | `New Dark Red`                               | `320`      |
| `dark-brown`               | `available`                                       | —                                            | `308`      |
| `black`                    | `grayscale`, `basic`, `available`, `mosaic-maker` | —                                            | `0`        |

</details>

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.