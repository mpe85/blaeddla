use crate::mosaic::Tile;
use grid::Grid;
use image::{DynamicImage, Rgb, RgbImage};
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errors returned when loading input images or writing rendered mosaic images.
#[derive(Debug, Error)]
pub enum ImageIoError {
    /// Failed to read or decode the input image from disk.
    #[error("failed to open input image '{}': {source}", path.display())]
    OpenInput {
        /// Path to the input image that could not be opened.
        path: PathBuf,
        /// Underlying error reported by the `image` crate.
        #[source]
        source: image::ImageError,
    },

    /// Grid dimensions exceed the maximum `u32` image dimensions supported by `RgbImage`.
    #[error("mosaic dimensions exceed maximum image dimensions ({cols}x{rows})")]
    DimensionsOverflow {
        /// Number of columns (width) in the mosaic grid.
        cols: usize,
        /// Number of rows (height) in the mosaic grid.
        rows: usize,
    },

    /// Failed to encode or write the rendered mosaic image to disk.
    #[error("failed to save mosaic image '{}': {source}", path.display())]
    SaveOutput {
        /// Destination path where saving failed.
        path: PathBuf,
        /// Underlying error reported by the `image` crate.
        #[source]
        source: image::ImageError,
    },
}

/// Loads an image from `path` into a [`DynamicImage`].
///
/// Returns [`ImageIoError::OpenInput`] if opening or decoding fails.
pub fn open_image(path: &Path) -> Result<DynamicImage, ImageIoError> {
    image::open(path).map_err(|source| ImageIoError::OpenInput {
        path: path.to_path_buf(),
        source,
    })
}

/// Renders `grid` as an RGB image and saves it to `path`.
///
/// Tiles without an assigned color are rendered in bright magenta (`[255, 0, 255]`)
/// so unassigned cells stand out visually. Returns [`ImageIoError::DimensionsOverflow`]
/// if grid dimensions do not fit into `u32`, or [`ImageIoError::SaveOutput`] if saving fails.
pub fn save_mosaic_image(grid: &Grid<Tile>, path: &Path) -> Result<(), ImageIoError> {
    let cols = grid.cols();
    let rows = grid.rows();

    let width = u32::try_from(cols).map_err(|_| ImageIoError::DimensionsOverflow { cols, rows })?;
    let height =
        u32::try_from(rows).map_err(|_| ImageIoError::DimensionsOverflow { cols, rows })?;

    let out = RgbImage::from_fn(width, height, |x, y| {
        let tile = &grid[(y as usize, x as usize)];
        match tile.assigned_color {
            Some(color) => Rgb(color.rgb),
            None => Rgb([255, 0, 255]),
        }
    });

    out.save(path).map_err(|source| ImageIoError::SaveOutput {
        path: path.to_path_buf(),
        source,
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use palette::{IntoColor, Oklab, Srgb};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_path(file_name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX_EPOCH")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "blaeddla_test_{}_{}_{}",
            std::process::id(),
            nanos,
            file_name
        ))
    }

    #[test]
    fn open_image_loads_valid_png_and_returns_error_on_missing_file() {
        let valid_path = unique_temp_path("valid.png");
        let img = DynamicImage::ImageRgb8(RgbImage::from_pixel(2, 3, Rgb([10, 20, 30])));
        img.save(&valid_path).expect("test image should save");

        let loaded = open_image(&valid_path).expect("valid image should open");
        assert_eq!(loaded.width(), 2);
        assert_eq!(loaded.height(), 3);
        let _ = fs::remove_file(&valid_path);

        let missing_path = unique_temp_path("does_not_exist.png");
        let err = open_image(&missing_path).unwrap_err();
        assert!(matches!(
            err,
            ImageIoError::OpenInput { path, .. } if path == missing_path
        ));
    }

    #[test]
    fn save_mosaic_image_writes_assigned_colors_and_magenta_for_unassigned() {
        let color_a = Color::new("Test Red", &[], [201, 26, 9], 4);
        let color_b = Color::new("Test Blue", &[], [0, 85, 191], 1);
        let dummy_oklab: Oklab = Srgb::new(128u8, 128, 128).into_format::<f32>().into_color();

        let tiles = vec![
            Tile {
                original_color: dummy_oklab,
                assigned_color: Some(color_a),
                regret: 0.0,
            },
            Tile {
                original_color: dummy_oklab,
                assigned_color: None,
                regret: 0.0,
            },
            Tile {
                original_color: dummy_oklab,
                assigned_color: Some(color_b),
                regret: 0.0,
            },
        ];
        let grid = Grid::from_vec(tiles, 3);

        let out_path = unique_temp_path("mosaic_out.png");
        save_mosaic_image(&grid, &out_path).expect("mosaic image should save");

        let saved = image::open(&out_path)
            .expect("saved image should reopen")
            .to_rgb8();
        assert_eq!(saved.dimensions(), (3, 1));
        assert_eq!(saved.get_pixel(0, 0), &Rgb([201, 26, 9]));
        assert_eq!(saved.get_pixel(1, 0), &Rgb([255, 0, 255]));
        assert_eq!(saved.get_pixel(2, 0), &Rgb([0, 85, 191]));

        let _ = fs::remove_file(&out_path);
    }

    #[test]
    fn save_mosaic_image_returns_error_on_invalid_output_path() {
        let dummy_oklab: Oklab = Srgb::new(128u8, 128, 128).into_format::<f32>().into_color();
        let grid = Grid::from_vec(
            vec![Tile {
                original_color: dummy_oklab,
                assigned_color: None,
                regret: 0.0,
            }],
            1,
        );
        let invalid_path = unique_temp_path("no_extension_format");

        let err = save_mosaic_image(&grid, &invalid_path).unwrap_err();
        assert!(matches!(
            err,
            ImageIoError::SaveOutput { path, .. } if path == invalid_path
        ));
    }
}
