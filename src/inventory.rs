use crate::cli::Args;
use crate::color::{COLORS, Color, ColorParseError};
use palette::Oklab;
use palette::color_difference::EuclideanDistance;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::num::ParseIntError;
use std::str::FromStr;
use thiserror::Error;

/// Errors returned when parsing a stock count string fails.
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum StockParseError {
    /// The stock count could not be parsed as a non-negative integer (`usize`).
    #[error("Invalid stock count '{input}': {source}")]
    InvalidCount {
        /// Trimmed input string that failed to parse.
        input: String,
        /// Underlying integer parsing error.
        #[source]
        source: ParseIntError,
    },
}

/// Errors returned when parsing a color-stock specification fails.
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum ColorStockParseError {
    /// Parsing the color name failed.
    #[error(transparent)]
    Color(#[from] ColorParseError),
    /// Parsing the stock count failed.
    #[error(transparent)]
    Stock(#[from] StockParseError),
}

/// Errors related to available tile inventory.
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum InventoryError {
    /// Not enough tiles are available across the inventory to cover the mosaic.
    #[error("Insufficient stock: need {required} tiles, but only {available} available")]
    InsufficientStock {
        /// Total number of tiles needed.
        required: usize,
        /// Total number of tiles currently available across limited stocks.
        available: usize,
    },
}

/// Represents the available quantity of a single tile color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stock {
    /// A fixed number of tiles remaining.
    Limited(usize),
    /// No upper limit on the number of available tiles.
    Unlimited,
}

impl Stock {
    /// Returns `true` if at least one tile of this stock can currently be used.
    pub fn is_available(&self) -> bool {
        match self {
            Stock::Unlimited => true,
            Stock::Limited(count) => *count > 0,
        }
    }

    /// Consumes one tile from this stock if available.
    ///
    /// Returns `true` if a tile was consumed, or `false` if a limited stock was already `0`.
    pub fn consume(&mut self) -> bool {
        match self {
            Stock::Unlimited => true,
            Stock::Limited(0) => false,
            Stock::Limited(count) => {
                *count -= 1;
                true
            }
        }
    }
}

impl FromStr for Stock {
    type Err = StockParseError;

    /// Parses a trimmed string into a [`Stock::Limited`] count.
    ///
    /// Returns [`StockParseError::InvalidCount`] if the string is not a valid `usize`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        let count = trimmed
            .parse::<usize>()
            .map_err(|source| StockParseError::InvalidCount {
                input: trimmed.to_string(),
                source,
            })?;
        Ok(Stock::Limited(count))
    }
}

impl Display for Stock {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Stock::Limited(count) => write!(f, "{count}"),
            Stock::Unlimited => write!(f, "unlimited"),
        }
    }
}

/// Pairs a [`Color`] with its [`Stock`] availability.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorStock {
    /// The tile color.
    pub color: Color,
    /// Available quantity for this color.
    pub stock: Stock,
}

impl ColorStock {
    /// Creates a [`ColorStock`] from a color name and its stock availability.
    pub fn try_from_name(name: &str, stock: Stock) -> Result<Self, ColorStockParseError> {
        let color: Color = name.parse()?;
        Ok(Self { color, stock })
    }
}

impl FromStr for ColorStock {
    type Err = ColorStockParseError;

    /// Parses a color specification with an optional count separated by `:` or `=`
    /// (e.g. `"red:50"`, `"white=100"`, or `"blue"` for [`Stock::Unlimited`]).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_once(':').or_else(|| s.split_once('=')) {
            Some((color_part, stock_part)) => Ok(ColorStock {
                color: color_part.trim().parse()?,
                stock: stock_part.parse()?,
            }),
            None => Ok(ColorStock {
                color: s.trim().parse()?,
                stock: Stock::Unlimited,
            }),
        }
    }
}

impl Display for ColorStock {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.color.name, self.stock)
    }
}

/// Collection of [`ColorStock`] entries tracking available colors and remaining counts.
#[derive(Debug, Clone, PartialEq)]
pub struct Inventory {
    stocks: Vec<ColorStock>,
}

impl Inventory {
    /// Returns all colors that currently have available stock.
    pub fn available_colors(&self) -> Vec<Color> {
        self.stocks
            .iter()
            .filter(|entry| entry.stock.is_available())
            .map(|entry| entry.color)
            .collect()
    }

    /// Consumes one tile of `color` if present and available.
    ///
    /// Returns `true` if a tile was consumed.
    pub fn consume(&mut self, color: Color) -> bool {
        self.stocks
            .iter_mut()
            .find(|entry| entry.color == color)
            .is_some_and(|entry| entry.stock.consume())
    }

    /// Finds the available color closest to `target` in `Oklab` space using Euclidean distance.
    ///
    /// Returns `None` if no colors are currently available.
    pub fn find_best_color(&self, target: &Oklab) -> Option<Color> {
        self.available_colors()
            .into_iter()
            .min_by(|&color1, &color2| {
                let distance1 = target.distance(color1.oklab);
                let distance2 = target.distance(color2.oklab);
                distance1.total_cmp(&distance2)
            })
    }

    /// Returns the total number of available tiles across all stocks, or `None`
    /// if any color has [`Stock::Unlimited`].
    pub fn total_available(&self) -> Option<usize> {
        self.stocks
            .iter()
            .try_fold(0usize, |acc, entry| match entry.stock {
                Stock::Unlimited => None,
                Stock::Limited(count) => Some(acc.saturating_add(count)),
            })
    }

    /// Verifies that at least `required` tiles are available when all stocks are finite.
    ///
    /// Returns [`InventoryError::InsufficientStock`] if total limited stock is below `required`.
    pub fn ensure_stock(&self, required: usize) -> Result<(), InventoryError> {
        if let Some(available) = self.total_available()
            && available < required
        {
            return Err(InventoryError::InsufficientStock {
                required,
                available,
            });
        }

        Ok(())
    }
}

impl From<&Args> for Inventory {
    /// Builds an [`Inventory`] from CLI [`Args`].
    ///
    /// - If `value.colors` is `Some`, matching entries are taken (last entry wins if repeated)
    ///   and explicit `0` counts are excluded.
    /// - Else if `value.preset` is `Some`, entries from that [`crate::cli::ColorPreset`] are used.
    /// - Otherwise, all known [`COLORS`] are included with [`Stock::Unlimited`].
    fn from(value: &Args) -> Self {
        let preset_stocks: Option<Vec<ColorStock>> =
            value.preset.and_then(|preset| preset.stocks().ok());
        let active_stocks = value.colors.as_deref().or(preset_stocks.as_deref());

        Self {
            stocks: COLORS
                .iter()
                .copied()
                .filter_map(|color| {
                    let stock = match active_stocks {
                        Some(entries) => entries
                            .iter()
                            .rfind(|entry| entry.color == color)
                            .map(|entry| entry.stock)
                            .filter(|&stock| stock != Stock::Limited(0))?,
                        None => Stock::Unlimited,
                    };
                    Some(ColorStock { color, stock })
                })
                .collect(),
        }
    }
}

impl Display for Inventory {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.stocks.is_empty() {
            return write!(f, "Inventory (0 colors): <empty>");
        }

        let summary = match self.total_available() {
            Some(total) => format!("{total} tiles"),
            None => "unlimited tiles".to_string(),
        };

        write!(f, "Inventory ({} colors, {summary}):", self.stocks.len())?;
        for entry in &self.stocks {
            write!(f, "\n  - {entry}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use palette::{IntoColor, Srgb};

    fn color_by_name(name: &str) -> Color {
        COLORS
            .iter()
            .copied()
            .find(|c| c.name == name)
            .unwrap_or_else(|| panic!("expected color '{name}' in COLORS"))
    }

    #[test]
    fn stock_and_color_stock_parse_formats_and_errors() {
        assert_eq!("42".parse::<Stock>().unwrap(), Stock::Limited(42));
        assert_eq!(" 7 ".parse::<Stock>().unwrap(), Stock::Limited(7));
        assert!(matches!(
            "abc".parse::<Stock>().unwrap_err(),
            StockParseError::InvalidCount { .. }
        ));

        let colon: ColorStock = "red:15".parse().unwrap();
        assert_eq!(colon.color, color_by_name("Red"));
        assert_eq!(colon.stock, Stock::Limited(15));

        let equals: ColorStock = "bright-light-blue=3".parse().unwrap();
        assert_eq!(equals.color, color_by_name("Bright Light Blue"));
        assert_eq!(equals.stock, Stock::Limited(3));

        let unlimited: ColorStock = "white".parse().unwrap();
        assert_eq!(unlimited.color, color_by_name("White"));
        assert_eq!(unlimited.stock, Stock::Unlimited);

        assert!(matches!(
            "unknown-color:5".parse::<ColorStock>().unwrap_err(),
            ColorStockParseError::Color(ColorParseError::UnknownColor { .. })
        ));
        assert!(matches!(
            "red:not_a_number".parse::<ColorStock>().unwrap_err(),
            ColorStockParseError::Stock(StockParseError::InvalidCount { .. })
        ));
    }

    #[test]
    fn consume_updates_availability_and_available_colors() {
        let red = color_by_name("Red");
        let white = color_by_name("White");

        let mut inv = Inventory {
            stocks: vec![
                ColorStock {
                    color: red,
                    stock: Stock::Limited(1),
                },
                ColorStock {
                    color: white,
                    stock: Stock::Unlimited,
                },
            ],
        };

        assert_eq!(inv.available_colors(), vec![red, white]);
        assert!(inv.consume(red));
        assert!(!inv.consume(red));
        assert_eq!(inv.available_colors(), vec![white]);

        assert!(inv.consume(white));
        assert!(inv.available_colors().contains(&white));
    }

    #[test]
    fn find_best_color_picks_closest_oklab_match_or_none_when_empty() {
        let red = color_by_name("Red");
        let blue = color_by_name("Blue");

        let inv = Inventory {
            stocks: vec![
                ColorStock {
                    color: red,
                    stock: Stock::Limited(2),
                },
                ColorStock {
                    color: blue,
                    stock: Stock::Limited(2),
                },
            ],
        };

        let near_red: Oklab = Srgb::new(200u8, 25, 10).into_format::<f32>().into_color();
        assert_eq!(inv.find_best_color(&near_red), Some(red));

        let empty = Inventory { stocks: vec![] };
        assert_eq!(empty.find_best_color(&near_red), None);
    }

    #[test]
    fn total_available_and_ensure_stock_handle_limited_and_unlimited() {
        let red = color_by_name("Red");
        let blue = color_by_name("Blue");

        let limited_inv = Inventory {
            stocks: vec![
                ColorStock {
                    color: red,
                    stock: Stock::Limited(3),
                },
                ColorStock {
                    color: blue,
                    stock: Stock::Limited(2),
                },
            ],
        };

        assert_eq!(limited_inv.total_available(), Some(5));
        assert!(limited_inv.ensure_stock(5).is_ok());
        assert_eq!(
            limited_inv.ensure_stock(6).unwrap_err(),
            InventoryError::InsufficientStock {
                required: 6,
                available: 5,
            }
        );

        let unlimited_inv = Inventory {
            stocks: vec![
                ColorStock {
                    color: red,
                    stock: Stock::Limited(1),
                },
                ColorStock {
                    color: blue,
                    stock: Stock::Unlimited,
                },
            ],
        };

        assert_eq!(unlimited_inv.total_available(), None);
        assert!(unlimited_inv.ensure_stock(10_000).is_ok());
    }

    #[test]
    fn inventory_from_args_defaults_and_applies_explicit_overrides() {
        let default_args = Args::try_parse_from(["blaeddla", "-i", "in.png"]).unwrap();
        let default_inv = Inventory::from(&default_args);
        assert_eq!(default_inv.available_colors().len(), COLORS.len());
        assert_eq!(default_inv.total_available(), None);

        let custom_args = Args::try_parse_from([
            "blaeddla",
            "-i",
            "in.png",
            "-c",
            "red:2,blue:5,red:4,black:0",
        ])
        .unwrap();
        let custom_inv = Inventory::from(&custom_args);

        assert_eq!(custom_inv.total_available(), Some(9));
        let available = custom_inv.available_colors();
        assert!(available.contains(&color_by_name("Red")));
        assert!(available.contains(&color_by_name("Blue")));
        assert!(!available.contains(&color_by_name("Black")));
        assert!(!available.contains(&color_by_name("White")));
    }

    #[test]
    fn display_formats_limited_unlimited_and_empty_inventory() {
        let red = color_by_name("Red");
        let white = color_by_name("White");

        let inv = Inventory {
            stocks: vec![
                ColorStock {
                    color: red,
                    stock: Stock::Limited(4),
                },
                ColorStock {
                    color: white,
                    stock: Stock::Unlimited,
                },
            ],
        };

        let output = inv.to_string();
        assert!(output.starts_with("Inventory (2 colors, unlimited tiles):"));
        assert!(output.contains("  - Red: 4\n"));
        assert!(output.contains("  - White: unlimited"));

        let empty = Inventory { stocks: vec![] };
        assert_eq!(empty.to_string(), "Inventory (0 colors): <empty>");
    }

    #[test]
    fn color_stock_try_from_name_handles_limits_unlimited_and_errors() {
        let limited = ColorStock::try_from_name("red", Stock::Limited(25)).unwrap();
        assert_eq!(limited.color, color_by_name("Red"));
        assert_eq!(limited.stock, Stock::Limited(25));

        let unlimited = ColorStock::try_from_name("white", Stock::Unlimited).unwrap();
        assert_eq!(unlimited.color, color_by_name("White"));
        assert_eq!(unlimited.stock, Stock::Unlimited);

        assert!(matches!(
            ColorStock::try_from_name("no-such-color", Stock::Unlimited).unwrap_err(),
            ColorStockParseError::Color(ColorParseError::UnknownColor { .. })
        ));
    }

    #[test]
    fn inventory_from_args_applies_presets_including_limits() {
        let mosaic_args =
            Args::try_parse_from(["blaeddla", "-i", "in.png", "--preset", "mosaic-maker"]).unwrap();
        let mosaic_inv = Inventory::from(&mosaic_args);

        assert_eq!(mosaic_inv.available_colors().len(), 5);
        assert_eq!(mosaic_inv.total_available(), Some(5 * 900));

        let gray_args =
            Args::try_parse_from(["blaeddla", "-i", "in.png", "-p", "grayscale"]).unwrap();
        let gray_inv = Inventory::from(&gray_args);

        assert_eq!(gray_inv.available_colors().len(), 4);
        assert_eq!(gray_inv.total_available(), None);
    }
}
