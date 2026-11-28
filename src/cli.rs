use crate::inventory::{ColorStock, ColorStockParseError, Stock};
use clap::{Parser, ValueEnum};
use image::imageops::FilterType;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errors returned when validating CLI arguments and output paths.
#[derive(Debug, Error)]
pub enum ArgError {
    /// The specified image output path has a missing or unsupported file extension.
    #[error("unsupported or missing image format for '{}'", .0.display())]
    UnsupportedImageFormat(PathBuf),
}

/// Available image resampling filters for scaling input images to the target mosaic size.
#[derive(Copy, Clone, Debug, ValueEnum)]
pub enum ResizeFilter {
    /// Nearest-neighbor sampling (fast, blocky edges).
    Nearest,
    /// Bilinear / triangle filter.
    Triangle,
    /// Catmull-Rom cubic interpolation.
    CatmullRom,
    /// Gaussian filter.
    Gaussian,
    /// Lanczos filter with a window size of 3 (sharp detail preservation).
    Lanczos3,
}

impl From<ResizeFilter> for FilterType {
    /// Converts a [`ResizeFilter`] into the corresponding `image::imageops::FilterType`.
    fn from(f: ResizeFilter) -> Self {
        match f {
            ResizeFilter::Nearest => FilterType::Nearest,
            ResizeFilter::Triangle => FilterType::Triangle,
            ResizeFilter::CatmullRom => FilterType::CatmullRom,
            ResizeFilter::Gaussian => FilterType::Gaussian,
            ResizeFilter::Lanczos3 => FilterType::Lanczos3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorPreset {
    /// Colors currently in production and readily available for 1x1 plates (3024)
    Available,
    /// Compact 17-color palette for smaller mosaics
    Basic,
    /// 4-color monochrome palette (White, Light/Dark Bluish Gray, Black)
    Grayscale,
    /// Official 5-color palette of LEGO Mosaic Maker / Personalised Mosaic Portrait (40179)
    MosaicMaker,
}

impl ColorPreset {
    /// Resolves this preset into [`ColorStock`] entries.
    pub fn stocks(self) -> Result<Vec<ColorStock>, ColorStockParseError> {
        let items: &[(&str, Stock)] = match self {
            Self::Grayscale => &[
                ("white", Stock::Unlimited),
                ("light-bluish-gray", Stock::Unlimited),
                ("dark-bluish-gray", Stock::Unlimited),
                ("black", Stock::Unlimited),
            ],
            Self::MosaicMaker => &[
                ("white", Stock::Limited(900)),
                ("light-bluish-gray", Stock::Limited(900)),
                ("dark-bluish-gray", Stock::Limited(900)),
                ("black", Stock::Limited(900)),
                ("yellow", Stock::Limited(900)),
            ],
            Self::Basic => &[
                ("white", Stock::Unlimited),
                ("light-bluish-gray", Stock::Unlimited),
                ("dark-bluish-gray", Stock::Unlimited),
                ("black", Stock::Unlimited),
                ("yellow", Stock::Unlimited),
                ("bright-light-orange", Stock::Unlimited),
                ("orange", Stock::Unlimited),
                ("red", Stock::Unlimited),
                ("dark-red", Stock::Unlimited),
                ("tan", Stock::Unlimited),
                ("reddish-brown", Stock::Unlimited),
                ("lime", Stock::Unlimited),
                ("green", Stock::Unlimited),
                ("dark-green", Stock::Unlimited),
                ("medium-azure", Stock::Unlimited),
                ("blue", Stock::Unlimited),
                ("dark-blue", Stock::Unlimited),
            ],
            Self::Available => &[
                ("white", Stock::Unlimited),
                ("light-bluish-gray", Stock::Unlimited),
                ("dark-bluish-gray", Stock::Unlimited),
                ("black", Stock::Unlimited),
                ("bright-light-yellow", Stock::Unlimited),
                ("yellow", Stock::Unlimited),
                ("vibrant-yellow", Stock::Unlimited),
                ("bright-light-orange", Stock::Unlimited),
                ("orange", Stock::Unlimited),
                ("dark-orange", Stock::Unlimited),
                ("reddish-orange", Stock::Unlimited),
                ("coral", Stock::Unlimited),
                ("red", Stock::Unlimited),
                ("dark-red", Stock::Unlimited),
                ("tan", Stock::Unlimited),
                ("dark-tan", Stock::Unlimited),
                ("medium-tan", Stock::Unlimited),
                ("light-nougat", Stock::Unlimited),
                ("nougat", Stock::Unlimited),
                ("medium-nougat", Stock::Unlimited),
                ("sienna", Stock::Unlimited),
                ("umber", Stock::Unlimited),
                ("reddish-brown", Stock::Unlimited),
                ("dark-brown", Stock::Unlimited),
                ("yellowish-green", Stock::Unlimited),
                ("lime", Stock::Unlimited),
                ("bright-green", Stock::Unlimited),
                ("green", Stock::Unlimited),
                ("dark-green", Stock::Unlimited),
                ("olive-green", Stock::Unlimited),
                ("sand-green", Stock::Unlimited),
                ("dark-turquoise", Stock::Unlimited),
                ("bright-light-blue", Stock::Unlimited),
                ("light-aqua", Stock::Unlimited),
                ("medium-azure", Stock::Unlimited),
                ("dark-azure", Stock::Unlimited),
                ("medium-blue", Stock::Unlimited),
                ("blue", Stock::Unlimited),
                ("dark-blue", Stock::Unlimited),
                ("sand-blue", Stock::Unlimited),
                ("bright-pink", Stock::Unlimited),
                ("dark-pink", Stock::Unlimited),
                ("magenta", Stock::Unlimited),
                ("lavender", Stock::Unlimited),
                ("medium-lavender", Stock::Unlimited),
                ("dark-purple", Stock::Unlimited),
                ("blue-violet", Stock::Unlimited),
            ],
        };

        items
            .iter()
            .map(|&(name, stock)| ColorStock::try_from_name(name, stock))
            .collect()
    }
}

/// Command-line arguments for generating a mosaic and LDraw build instructions from an image.
#[derive(Parser, Debug)]
#[command(version, about)]
pub struct Args {
    /// Input image path
    #[arg(short, long)]
    pub input: PathBuf,

    /// Output LDraw (.ldr) file path
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Optional output path to save the rendered mosaic image
    #[arg(long)]
    image_output: Option<PathBuf>,

    /// Target width
    #[arg(short, long, default_value_t = 32, value_parser = clap::value_parser!(u8).range(1..=128))]
    pub width: u8,

    /// Target height
    #[arg(short = 'H', long, default_value_t = 32, value_parser = clap::value_parser!(u8).range(1..=128))]
    pub height: u8,

    /// Image resize filter
    #[arg(short, long, value_enum, default_value_t = ResizeFilter::Lanczos3)]
    pub filter: ResizeFilter,

    /// Allowed colors with optional counts (comma-separated, e.g. "white:10,red=5,blue")
    #[arg(
        short,
        long,
        value_delimiter = ',',
        value_name = "COLOR[:COUNT|=COUNT]",
        long_help = "Allowed colors with optional counts (comma-separated). \
                     Entries can omit the count for unlimited stock or specify a count using ':' or '=' \
                     (e.g. \"white:10,red=5,blue\").",
        conflicts_with = "preset"
    )]
    pub colors: Option<Vec<ColorStock>>,

    /// Use a predefined color palette
    #[arg(short, long, value_enum, conflicts_with = "colors")]
    pub preset: Option<ColorPreset>,

    /// Maximum number of color-swapping passes
    #[arg(short = 'n', long, default_value_t = 10)]
    pub max_passes: u8,

    /// Print detailed diagnostics, inventory, and parts list
    #[arg(short, long, default_value_t = false)]
    pub verbose: bool,
}

impl Args {
    /// Resolves the target `.ldr` output path, defaulting to the input path with an `.ldr` extension.
    pub fn ldr_output_path(&self) -> PathBuf {
        match &self.output {
            None => self.input.with_extension("ldr"),
            Some(path) => ensure_ldr_extension(path),
        }
    }

    /// Validates and returns the optional rendered image output path.
    ///
    /// Returns [`ArgError::UnsupportedImageFormat`] if the file format cannot be inferred from the path.
    pub fn image_output_path(&self) -> Result<Option<&Path>, ArgError> {
        match &self.image_output {
            None => Ok(None),
            Some(path) => {
                image::ImageFormat::from_path(path)
                    .map_err(|_| ArgError::UnsupportedImageFormat(path.clone()))?;
                Ok(Some(path.as_path()))
            }
        }
    }
}

/// Appends `.ldr` if `path` does not already have an `.ldr` extension (case-insensitive).
fn ensure_ldr_extension(path: &Path) -> PathBuf {
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ldr"))
    {
        return path.to_path_buf();
    }

    let mut out = path.as_os_str().to_os_string();
    out.push(".ldr");
    PathBuf::from(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_defaults_with_input_only() {
        let args = Args::try_parse_from(["blaeddla", "--input", "photo.png"])
            .expect("minimal args should parse");

        assert_eq!(args.input, PathBuf::from("photo.png"));
        assert_eq!(args.output, None);
        assert_eq!(args.image_output, None);
        assert_eq!(args.width, 32);
        assert_eq!(args.height, 32);
        assert!(matches!(args.filter, ResizeFilter::Lanczos3));
        assert_eq!(args.colors, None);
        assert_eq!(args.preset, None);
        assert_eq!(args.max_passes, 10);
    }

    #[test]
    fn parses_custom_dimensions_filter_passes_and_colors() {
        let args = Args::try_parse_from([
            "blaeddla",
            "-i",
            "art.jpg",
            "-o",
            "out/mosaic",
            "--image-output",
            "preview.png",
            "-w",
            "64",
            "-H",
            "48",
            "-f",
            "nearest",
            "-c",
            "white:10,red=5,blue",
            "-n",
            "4",
        ])
        .expect("full args should parse");

        assert_eq!(args.width, 64);
        assert_eq!(args.height, 48);
        assert!(matches!(args.filter, ResizeFilter::Nearest));
        assert_eq!(args.max_passes, 4);
        assert_eq!(args.ldr_output_path(), PathBuf::from("out/mosaic.ldr"));
        assert_eq!(
            args.image_output_path()
                .expect("valid image path should succeed"),
            Some(Path::new("preview.png"))
        );

        let stocks = args.colors.expect("colors should be parsed");
        assert_eq!(stocks.len(), 3);
        assert_eq!(stocks[0].color.name, "White");
        assert_eq!(stocks[1].color.name, "Red");
        assert_eq!(stocks[2].color.name, "Blue");
    }

    #[test]
    fn rejects_dimensions_outside_valid_range() {
        let too_small = Args::try_parse_from(["blaeddla", "-i", "a.png", "-w", "0"]);
        assert!(too_small.is_err());

        let too_large = Args::try_parse_from(["blaeddla", "-i", "a.png", "-H", "129"]);
        assert!(too_large.is_err());
    }

    #[test]
    fn ldr_output_path_handles_missing_and_existing_extensions() {
        let default_out = Args::try_parse_from(["blaeddla", "-i", "dir/sprite.png"]).unwrap();
        assert_eq!(
            default_out.ldr_output_path(),
            PathBuf::from("dir/sprite.ldr")
        );

        let appended = Args::try_parse_from(["blaeddla", "-i", "a.png", "-o", "model"]).unwrap();
        assert_eq!(appended.ldr_output_path(), PathBuf::from("model.ldr"));

        let already_ldr =
            Args::try_parse_from(["blaeddla", "-i", "a.png", "-o", "model.LDR"]).unwrap();
        assert_eq!(already_ldr.ldr_output_path(), PathBuf::from("model.LDR"));
    }

    #[test]
    fn image_output_path_rejects_unsupported_extension() {
        let args =
            Args::try_parse_from(["blaeddla", "-i", "a.png", "--image-output", "out.xyz"]).unwrap();
        let err = args.image_output_path().unwrap_err();

        assert!(matches!(
            err,
            ArgError::UnsupportedImageFormat(path) if path == Path::new("out.xyz")
        ));
    }

    #[test]
    fn resize_filter_converts_to_imageops_filter_type() {
        assert_eq!(FilterType::from(ResizeFilter::Nearest), FilterType::Nearest);
        assert_eq!(
            FilterType::from(ResizeFilter::Triangle),
            FilterType::Triangle
        );
        assert_eq!(
            FilterType::from(ResizeFilter::CatmullRom),
            FilterType::CatmullRom
        );
        assert_eq!(
            FilterType::from(ResizeFilter::Gaussian),
            FilterType::Gaussian
        );
        assert_eq!(
            FilterType::from(ResizeFilter::Lanczos3),
            FilterType::Lanczos3
        );
    }

    #[test]
    fn parses_all_color_presets() {
        let cases = [
            ("available", ColorPreset::Available),
            ("basic", ColorPreset::Basic),
            ("grayscale", ColorPreset::Grayscale),
            ("mosaic-maker", ColorPreset::MosaicMaker),
        ];

        for (flag_value, expected) in cases {
            let short = Args::try_parse_from(["blaeddla", "-i", "a.png", "-p", flag_value])
                .expect("short preset flag should parse");
            assert_eq!(short.preset, Some(expected));
            assert_eq!(short.colors, None);

            let long = Args::try_parse_from(["blaeddla", "-i", "a.png", "--preset", flag_value])
                .expect("long preset flag should parse");
            assert_eq!(long.preset, Some(expected));
            assert_eq!(long.colors, None);
        }
    }

    #[test]
    fn rejects_combining_preset_and_colors() {
        let conflict = Args::try_parse_from([
            "blaeddla",
            "-i",
            "a.png",
            "--preset",
            "grayscale",
            "--colors",
            "white,black",
        ]);
        assert!(conflict.is_err());

        let short_conflict =
            Args::try_parse_from(["blaeddla", "-i", "a.png", "-p", "basic", "-c", "red:5"]);
        assert!(short_conflict.is_err());
    }

    #[test]
    fn rejects_invalid_preset_name() {
        let invalid = Args::try_parse_from(["blaeddla", "-i", "a.png", "--preset", "unknown"]);
        assert!(invalid.is_err());
    }

    #[test]
    fn preset_stocks_resolve_valid_unique_colors_and_limits() {
        use crate::inventory::Stock;
        use std::collections::HashSet;

        let all_presets = [
            ColorPreset::Available,
            ColorPreset::Basic,
            ColorPreset::Grayscale,
            ColorPreset::MosaicMaker,
        ];

        for preset in all_presets {
            let stocks = preset
                .stocks()
                .unwrap_or_else(|err| panic!("preset {preset:?} should resolve cleanly: {err}"));
            assert!(!stocks.is_empty());

            let unique_names: HashSet<&str> = stocks.iter().map(|s| s.color.name).collect();
            assert_eq!(
                unique_names.len(),
                stocks.len(),
                "duplicate color found in preset {preset:?}"
            );
        }

        let gray = ColorPreset::Grayscale.stocks().unwrap();
        assert_eq!(gray.len(), 4);
        assert!(gray.iter().all(|s| s.stock == Stock::Unlimited));

        let mosaic = ColorPreset::MosaicMaker.stocks().unwrap();
        assert_eq!(mosaic.len(), 5);
        assert!(mosaic.iter().all(|s| s.stock == Stock::Limited(940)));

        let basic = ColorPreset::Basic.stocks().unwrap();
        assert_eq!(basic.len(), 17);
        assert!(basic.iter().all(|s| s.stock == Stock::Unlimited));

        let available = ColorPreset::Available.stocks().unwrap();
        assert!(available.iter().all(|s| s.stock == Stock::Unlimited));
    }
}
