use crate::color::Color;
use crate::inventory::{Inventory, InventoryError};
use grid::Grid;
use image::{DynamicImage, Rgb};
use itertools::Itertools;
use palette::color_difference::EuclideanDistance;
use palette::{IntoColor, Oklab, Srgb};
use pluralizer::pluralize;
use std::collections::BTreeMap;
use std::fmt;
use std::fmt::{Display, Formatter};

/// Represents a single mosaic cell storing its target color, assigned palette color, and regret score.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tile {
    /// Target pixel color converted to the perceptual `Oklab` color space.
    pub original_color: Oklab,
    /// Color assigned from the inventory, or `None` if no tile could be placed.
    pub assigned_color: Option<Color>,
    /// Difference in `Oklab` distance between the second-best and best available colors.
    pub regret: f32,
}

impl Tile {
    /// Creates a new unassigned [`Tile`] and computes its initial `regret` score against
    /// `available_colors`.
    pub fn new(original_color: Oklab, available_colors: &[Color]) -> Self {
        Self {
            original_color,
            assigned_color: None,
            regret: regret(&original_color, available_colors),
        }
    }

    /// Returns a copy of this tile with `assigned_color` set.
    pub fn with_assigned_color(&self, assigned_color: Color) -> Self {
        Self {
            assigned_color: Some(assigned_color),
            ..*self
        }
    }

    /// Returns the Euclidean `Oklab` distance between `original_color` and `assigned_color`,
    /// or `f32::INFINITY` if unassigned.
    pub fn color_error(&self) -> f32 {
        match self.assigned_color {
            Some(color) => self.original_color.distance(color.oklab),
            None => f32::INFINITY,
        }
    }

    // Returns true if exchanging assigned colors between `self` and `other` strictly reduces
    // their combined `Oklab` color error.
    fn should_swap_with(&self, other: &Tile) -> bool {
        let (Some(color1), Some(color2)) = (self.assigned_color, other.assigned_color) else {
            return false;
        };

        if color1 == color2 {
            return false;
        }

        let current_error = self.color_error() + other.color_error();
        let swapped_error = self.with_assigned_color(color2).color_error()
            + other.with_assigned_color(color1).color_error();

        swapped_error < current_error
    }
}

/// Two-dimensional grid of [`Tile`] cells representing the mosaic.
#[derive(Debug, Clone)]
pub struct Mosaic {
    /// Underlying row-major tile grid.
    pub grid: Grid<Tile>,
}

impl Mosaic {
    /// Builds a [`Mosaic`] grid from `img` using the currently available colors in `inventory`.
    pub fn new(img: &DynamicImage, inventory: &Inventory) -> Self {
        let available_colors = inventory.available_colors();

        let tiles: Vec<Tile> = img
            .to_rgb8()
            .pixels()
            .map(|&Rgb([r, g, b])| Srgb::new(r, g, b))
            .map(|srgb| srgb.into_format::<f32>())
            .map(IntoColor::into_color)
            .map(|pixel| Tile::new(pixel, &available_colors))
            .collect();

        Self {
            grid: Grid::from_vec(tiles, img.width() as usize),
        }
    }

    /// Assigns colors from `inventory` to all tiles, prioritizing higher `regret` values first.
    ///
    /// Returns [`InventoryError::InsufficientStock`] if finite stock cannot cover all tiles.
    pub fn assign_colors(&mut self, inventory: &mut Inventory) -> Result<(), InventoryError> {
        inventory.ensure_stock(self.grid.iter().len())?;
        let coords = self.highest_regret_coords();

        for (row, col) in coords {
            let original_color = self.grid[(row, col)].original_color;

            if let Some(color) = inventory.find_best_color(&original_color)
                && inventory.consume(color)
            {
                self.grid[(row, col)].assigned_color = Some(color);
            }
        }

        Ok(())
    }

    /// Iteratively refines color assignments by swapping pairs of tiles when it reduces
    /// combined color error, stopping early once a pass performs no swaps.
    ///
    /// Returns the number of passes executed (up to `max_passes`).
    pub fn improve_with_swaps(&mut self, max_passes: u8) -> u8 {
        for pass in 1..=max_passes {
            let swapped = self.swap_pass();
            println!(
                "Swap pass {pass}: swapped {}.",
                pluralize("tile pair", swapped as isize, true)
            );

            if swapped == 0 {
                return pass;
            }
        }

        max_passes
    }

    // Returns grid coordinates sorted in descending order of tile `regret`.
    fn highest_regret_coords(&self) -> Vec<(usize, usize)> {
        let mut entries: Vec<((usize, usize), f32)> = self
            .grid
            .indexed_iter()
            .map(|(coord, tile)| (coord, tile.regret))
            .collect();

        entries.sort_by(|(_, regret1), (_, regret2)| regret2.total_cmp(regret1));
        entries.into_iter().map(|(coord, _)| coord).collect()
    }

    // Evaluates candidate tile pairs in a single pass and returns how many swaps occurred.
    fn swap_pass(&mut self) -> usize {
        let mut swaps = 0;

        for [(coord1, color1), (coord2, color2)] in self
            .colored_coordinates()
            .into_iter()
            .array_combinations::<2>()
        {
            if color1.is_none() || color2.is_none() || color1 == color2 {
                continue;
            }

            if self.try_swap_pair(coord1, coord2) {
                swaps += 1;
            }
        }

        swaps
    }

    // Collects all grid coordinates paired with their snapshot `assigned_color` in row-major order.
    fn colored_coordinates(&self) -> Vec<((usize, usize), Option<Color>)> {
        (0..self.grid.rows())
            .cartesian_product(0..self.grid.cols())
            .map(|coord| (coord, self.grid[coord].assigned_color))
            .collect()
    }

    // Swaps `assigned_color` between `coord1` and `coord2` if doing so lowers total error.
    fn try_swap_pair(&mut self, coord1: (usize, usize), coord2: (usize, usize)) -> bool {
        if !self.grid[coord1].should_swap_with(&self.grid[coord2]) {
            return false;
        }

        let color1 = self.grid[coord1].assigned_color;
        let color2 = self.grid[coord2].assigned_color;
        self.grid[coord1].assigned_color = color2;
        self.grid[coord2].assigned_color = color1;
        true
    }
}

// Computes the gap between the second-closest and closest color distance in `Oklab` space:
// `0.0` for empty palettes, `INFINITY` for a single color, and `second - best` otherwise.
fn regret(original_color: &Oklab, available_colors: &[Color]) -> f32 {
    let mut distances: Vec<f32> = available_colors
        .iter()
        .map(|color| original_color.distance(color.oklab))
        .collect();

    distances.sort_by(f32::total_cmp);

    match distances.as_slice() {
        [] => f32::default(),
        [_] => f32::INFINITY,
        [best, second, ..] => second - best,
    }
}

/// Aggregated part counts per color for the generated mosaic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartsList {
    /// Counts keyed by color name (or a sortable key/ID if `Color` implements `Ord`).
    entries: BTreeMap<String, usize>,
    total: usize,
}

impl From<&Mosaic> for PartsList {
    fn from(mosaic: &Mosaic) -> Self {
        let mut entries = BTreeMap::new();
        let mut total = 0;

        for color in mosaic.grid.iter().filter_map(|tile| tile.assigned_color) {
            *entries.entry(color.name.to_string()).or_insert(0) += 1;
            total += 1;
        }

        Self { entries, total }
    }
}

impl Display for PartsList {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.entries.is_empty() {
            return write!(f, "Parts list (0 tiles): <none>");
        }

        write!(f, "Parts list ({} tiles total):", self.total)?;
        for (color_name, count) in &self.entries {
            write!(f, "\n  - {color_name}: {count}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Args;
    use crate::color::COLORS;
    use clap::Parser;

    fn sample_colors() -> (Color, Color) {
        let red = "Red".parse().expect("Red should parse from COLORS");
        let blue = "Blue".parse().expect("Blue should parse from COLORS");
        (red, blue)
    }

    #[test]
    fn regret_handles_empty_single_and_multiple_palettes() {
        let target: Oklab = Srgb::new(120u8, 80, 90).into_format::<f32>().into_color();
        assert_eq!(regret(&target, &[]), 0.0);

        let (red, blue) = sample_colors();
        assert_eq!(regret(&target, &[red]), f32::INFINITY);

        let r_gap = regret(&target, &[red, blue]);
        assert!(r_gap > 0.0);
        assert!(r_gap.is_finite());
    }

    #[test]
    fn assign_colors_respects_regret_order_and_checks_stock() {
        let (red, blue) = sample_colors();
        let target_red: Oklab = Srgb::new(200u8, 25, 10).into_format::<f32>().into_color();
        let target_blue: Oklab = Srgb::new(5u8, 80, 190).into_format::<f32>().into_color();

        let grid = Grid::from_vec(
            vec![
                Tile {
                    original_color: target_red,
                    assigned_color: None,
                    regret: 0.9,
                },
                Tile {
                    original_color: target_blue,
                    assigned_color: None,
                    regret: 0.1,
                },
            ],
            2,
        );
        let mut mosaic = Mosaic { grid };

        let args =
            Args::try_parse_from(["blaeddla", "-i", "in.png", "-c", "red:1,blue:1"]).unwrap();
        let mut inv = Inventory::from(&args);

        mosaic
            .assign_colors(&mut inv)
            .expect("stock should suffice");
        assert_eq!(mosaic.grid[(0, 0)].assigned_color, Some(red));
        assert_eq!(mosaic.grid[(0, 1)].assigned_color, Some(blue));

        let too_small_args =
            Args::try_parse_from(["blaeddla", "-i", "in.png", "-c", "red:1"]).unwrap();
        let mut too_small_inv = Inventory::from(&too_small_args);
        let mut fresh_mosaic = Mosaic {
            grid: Grid::from_vec(
                vec![
                    Tile {
                        original_color: target_red,
                        assigned_color: None,
                        regret: 0.5,
                    },
                    Tile {
                        original_color: target_blue,
                        assigned_color: None,
                        regret: 0.5,
                    },
                ],
                2,
            ),
        };

        assert_eq!(
            fresh_mosaic.assign_colors(&mut too_small_inv).unwrap_err(),
            InventoryError::InsufficientStock {
                required: 2,
                available: 1,
            }
        );
    }

    #[test]
    fn improve_with_swaps_swaps_mismatched_pair_and_exits_early() {
        let (red, blue) = sample_colors();
        let near_red: Oklab = Srgb::new(198u8, 28, 12).into_format::<f32>().into_color();
        let near_blue: Oklab = Srgb::new(8u8, 82, 188).into_format::<f32>().into_color();

        // Intentionally swapped assignments: tile 0 wants red (currently blue), tile 1 wants blue (currently red).
        let grid = Grid::from_vec(
            vec![
                Tile {
                    original_color: near_red,
                    assigned_color: Some(blue),
                    regret: 0.0,
                },
                Tile {
                    original_color: near_blue,
                    assigned_color: Some(red),
                    regret: 0.0,
                },
            ],
            2,
        );
        let mut mosaic = Mosaic { grid };

        // Pass 1 performs 1 swap; Pass 2 performs 0 swaps and exits early -> returns 2.
        let passes = mosaic.improve_with_swaps(10);
        assert_eq!(passes, 2);
        assert_eq!(mosaic.grid[(0, 0)].assigned_color, Some(red));
        assert_eq!(mosaic.grid[(0, 1)].assigned_color, Some(blue));
    }

    #[test]
    fn improve_with_swaps_returns_immediately_when_already_optimal() {
        let (red, blue) = sample_colors();
        let near_red: Oklab = Srgb::new(198u8, 28, 12).into_format::<f32>().into_color();
        let near_blue: Oklab = Srgb::new(8u8, 82, 188).into_format::<f32>().into_color();

        let grid = Grid::from_vec(
            vec![
                Tile {
                    original_color: near_red,
                    assigned_color: Some(red),
                    regret: 0.0,
                },
                Tile {
                    original_color: near_blue,
                    assigned_color: Some(blue),
                    regret: 0.0,
                },
            ],
            2,
        );
        let mut mosaic = Mosaic { grid };

        assert_eq!(mosaic.improve_with_swaps(5), 1);
        assert_eq!(mosaic.grid[(0, 0)].assigned_color, Some(red));
        assert_eq!(mosaic.grid[(0, 1)].assigned_color, Some(blue));
    }

    #[test]
    fn improve_with_swaps_respects_max_passes_cap() {
        let (red, blue) = sample_colors();
        let near_red: Oklab = Srgb::new(198u8, 28, 12).into_format::<f32>().into_color();
        let near_blue: Oklab = Srgb::new(8u8, 82, 188).into_format::<f32>().into_color();

        let grid = Grid::from_vec(
            vec![
                Tile {
                    original_color: near_red,
                    assigned_color: Some(blue),
                    regret: 0.0,
                },
                Tile {
                    original_color: near_blue,
                    assigned_color: Some(red),
                    regret: 0.0,
                },
            ],
            2,
        );
        let mut mosaic = Mosaic { grid };

        assert_eq!(mosaic.improve_with_swaps(0), 0);
        assert_eq!(mosaic.grid[(0, 0)].assigned_color, Some(blue));
        assert_eq!(mosaic.grid[(0, 1)].assigned_color, Some(red));
    }

    #[test]
    fn parts_list_counts_and_formats_sorted_by_color() {
        let first = COLORS[0];
        let second = COLORS[1];
        let dummy_oklab = Srgb::new(0u8, 0, 0).into_format::<f32>().into_color();

        let grid = Grid::from_vec(
            vec![
                Tile {
                    original_color: dummy_oklab,
                    assigned_color: Some(first),
                    regret: 0.0,
                },
                Tile {
                    original_color: dummy_oklab,
                    assigned_color: Some(second),
                    regret: 0.0,
                },
                Tile {
                    original_color: dummy_oklab,
                    assigned_color: Some(first),
                    regret: 0.0,
                },
            ],
            3,
        );
        let mosaic = Mosaic { grid };

        let parts = PartsList::from(&mosaic);
        let rendered = parts.to_string();

        assert!(rendered.starts_with("Parts list (3 tiles total):\n"));
        assert!(rendered.contains(&format!("  - {}: 1\n", second.name)));
        assert!(rendered.contains(&format!("  - {}: 2", first.name)));
    }
}
