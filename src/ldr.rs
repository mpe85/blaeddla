use crate::mosaic::Mosaic;
use convert_case::{Case, Casing};
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;

// Standard LDraw stud spacing in LDraw Units (LDU)
const STUD_SPACING_LDU: f32 = 20.0;
// LDraw part filename for a 1x1 plate
const PLATE_1X1_PART: &str = "3024.dat";

/// Errors returned when creating, writing, or validating an LDraw model file.
#[derive(Debug, Error)]
pub enum LdrError {
    /// Failed to create the output `.ldr` file on disk.
    #[error("failed to create LDraw file '{}': {source}", path.display())]
    CreateFile {
        /// Destination file path that could not be created.
        path: PathBuf,
        /// Underlying filesystem I/O error.
        #[source]
        source: io::Error,
    },

    /// Failed to write or flush content to the LDraw file.
    #[error("failed to write LDraw file '{}': {source}", path.display())]
    WriteFile {
        /// Destination file path being written to.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// A mosaic cell had no assigned color when generating LDraw parts.
    #[error("tile at ({row}, {col}) has no assigned color")]
    UnassignedTile {
        /// Zero-based row index of the unassigned tile.
        row: usize,
        /// Zero-based column index of the unassigned tile.
        col: usize,
    },
}

// Internal error wrapper combining I/O failures and unassigned tile errors during streaming writes.
#[derive(Debug, Error)]
enum WriteError {
    #[error(transparent)]
    Io(#[from] io::Error),

    #[error(transparent)]
    Unassigned(#[from] LdrError),
}

/// Writes `mosaic` as an LDraw model with LPub3D page, scale, rotation, and BOM directives to `path`.
///
/// Returns [`LdrError::CreateFile`] if creating the file fails, [`LdrError::UnassignedTile`]
/// if any grid cell has `assigned_color == None`, or [`LdrError::WriteFile`] on write/flush errors.
pub fn write_ldr_model(path: &Path, mosaic: &Mosaic) -> Result<(), LdrError> {
    let width = mosaic.grid.cols();
    let height = mosaic.grid.rows();

    let title = path
        .file_stem()
        .and_then(OsStr::to_str)
        .map(|s| s.to_case(Case::Kebab))
        .unwrap_or_else(|| "mosaic".to_string());

    let file = File::create(path).map_err(|source| LdrError::CreateFile {
        path: path.to_path_buf(),
        source,
    })?;
    let mut writer = BufWriter::new(file);

    let res: Result<(), WriteError> = (|| {
        write_header(&mut writer, &title, width, height)?;
        write_mosaic_steps(&mut writer, mosaic, width, height)?;
        write_bom_page(&mut writer)?;
        writer.flush()?;
        Ok(())
    })();

    match res {
        Ok(()) => Ok(()),
        Err(WriteError::Io(source)) => Err(LdrError::WriteFile {
            path: path.to_path_buf(),
            source,
        }),
        Err(WriteError::Unassigned(err)) => Err(err),
    }
}

// Writes LDraw header metadata and LPub3D layout/rotation directives scaled to the mosaic dimensions.
fn write_header(
    writer: &mut impl Write,
    title: &str,
    width: usize,
    height: usize,
) -> io::Result<()> {
    let pkg_name = env!("CARGO_PKG_NAME");
    let scale = recommended_model_scale(width, height);

    writeln!(writer, "0 Name: {title}")?;
    writeln!(writer, "0 Author: {pkg_name}")?;
    writeln!(writer, "0 !LPUB PAGE ORIENTATION LANDSCAPE")?;
    writeln!(writer, "0 !LPUB ASSEM MODEL_SCALE GLOBAL {scale:.4}")?;
    writeln!(writer, "0 ROTSTEP 90 0 0 ABS")
}

// Computes a clamped assembly scale factor so large mosaics stay readable on LPub3D pages.
fn recommended_model_scale(width: usize, height: usize) -> f32 {
    const TARGET_STUDS: f32 = 30.0;
    const MIN_SCALE: f32 = 0.15;
    let max_dim = width.max(height).max(1) as f32;
    let raw = TARGET_STUDS / max_dim;
    raw.clamp(MIN_SCALE, 1.0)
}

// Emits 1x1 plate placement lines row by row, separated by LDraw STEP commands.
fn write_mosaic_steps(
    writer: &mut impl Write,
    mosaic: &Mosaic,
    width: usize,
    height: usize,
) -> Result<(), WriteError> {
    // Center the mosaic in the X/Z plane (1 stud = 20 LDU)
    for row in 0..height {
        let ldraw_row = height - 1 - row;
        let ldu_z = centered_coord(ldraw_row, height);

        for col in 0..width {
            let ldu_x = centered_coord(col, width);
            let color = mosaic.grid[(row, col)]
                .assigned_color
                .ok_or(LdrError::UnassignedTile { row, col })?;

            // Type 1: 1 <colour> <x> <y> <z> <a> <b> <c> <d> <e> <f> <g> <h> <i> <part>
            writeln!(
                writer,
                "1 {} {:.1} 0.0 {:.1} 1 0 0 0 1 0 0 0 1 {PLATE_1X1_PART}",
                color.ldraw_code, ldu_x, ldu_z
            )?;
        }

        writeln!(writer, "0 STEP")?;
    }

    Ok(())
}

// Maps a zero-based index along an axis of length `count` to centered LDU coordinates.
fn centered_coord(index: usize, count: usize) -> f32 {
    (index as f32 - (count as f32 - 1.0) / 2.0) * STUD_SPACING_LDU
}

// Appends a dedicated page containing the Bill of Materials (BOM).
fn write_bom_page(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "0 !LPUB BOM CONSTRAIN LOCAL SQUARE")?;
    writeln!(writer, "0 !LPUB INSERT PAGE")?;
    writeln!(writer, "0 !LPUB INSERT BOM")?;
    writeln!(writer, "0 STEP")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use crate::mosaic::Tile;
    use grid::Grid;
    use palette::{IntoColor, Oklab, Srgb};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_path(file_name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX_EPOCH")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "blaeddla_ldr_test_{}_{}_{}",
            std::process::id(),
            nanos,
            file_name
        ))
    }

    fn dummy_oklab() -> Oklab {
        Srgb::new(128u8, 128, 128).into_format::<f32>().into_color()
    }

    #[test]
    fn centered_coord_and_recommended_model_scale_compute_expected_values() {
        assert_eq!(centered_coord(0, 1), 0.0);
        assert_eq!(centered_coord(0, 2), -10.0);
        assert_eq!(centered_coord(1, 2), 10.0);

        assert_eq!(recommended_model_scale(10, 10), 1.0);
        assert!((recommended_model_scale(60, 30) - 0.5).abs() < f32::EPSILON);
        assert_eq!(recommended_model_scale(500, 500), 0.15);
    }

    #[test]
    fn write_ldr_model_generates_header_steps_and_bom() {
        let red = Color::new("Red", &[], [201, 26, 9], 4);
        let blue = Color::new("Blue", &[], [0, 85, 191], 1);
        let oklab = dummy_oklab();

        let grid = Grid::from_vec(
            vec![
                Tile {
                    original_color: oklab,
                    assigned_color: Some(red),
                    regret: 0.0,
                },
                Tile {
                    original_color: oklab,
                    assigned_color: Some(blue),
                    regret: 0.0,
                },
            ],
            2,
        );
        let mosaic = Mosaic { grid };

        let out_path = unique_temp_path("My_Test_Mosaic.ldr");
        write_ldr_model(&out_path, &mosaic).expect("valid mosaic should write .ldr file");

        let content = fs::read_to_string(&out_path).expect("generated .ldr should be readable");
        let _ = fs::remove_file(&out_path);

        assert!(content.contains("0 !LPUB PAGE ORIENTATION LANDSCAPE"));
        assert!(content.contains("0 !LPUB ASSEM MODEL_SCALE GLOBAL 1.0000"));
        assert!(content.contains("0 ROTSTEP 90 0 0 ABS"));
        assert!(content.contains("1 4 -10.0 0.0 0.0 1 0 0 0 1 0 0 0 1 3024.dat"));
        assert!(content.contains("1 1 10.0 0.0 0.0 1 0 0 0 1 0 0 0 1 3024.dat"));
        assert!(content.contains("0 STEP"));
        assert!(content.contains("0 !LPUB INSERT PAGE"));
        assert!(content.contains("0 !LPUB INSERT BOM"));
    }

    #[test]
    fn write_ldr_model_returns_unassigned_tile_error() {
        let grid = Grid::from_vec(
            vec![Tile {
                original_color: dummy_oklab(),
                assigned_color: None,
                regret: 0.0,
            }],
            1,
        );
        let mosaic = Mosaic { grid };

        let out_path = unique_temp_path("unassigned.ldr");
        let err = write_ldr_model(&out_path, &mosaic).unwrap_err();
        let _ = fs::remove_file(&out_path);

        assert!(matches!(err, LdrError::UnassignedTile { row: 0, col: 0 }));
    }

    #[test]
    fn write_ldr_model_returns_create_file_error_for_missing_parent_dir() {
        let grid = Grid::from_vec(
            vec![Tile {
                original_color: dummy_oklab(),
                assigned_color: Some(Color::new("Black", &[], [5, 19, 29], 0)),
                regret: 0.0,
            }],
            1,
        );
        let mosaic = Mosaic { grid };

        let impossible_path = unique_temp_path("nonexistent_dir").join("out.ldr");
        let err = write_ldr_model(&impossible_path, &mosaic).unwrap_err();

        assert!(matches!(
            err,
            LdrError::CreateFile { path, .. } if path == impossible_path
        ));
    }
}
