//! CLI entry point for generating mosaic color assignments, optional preview images,
//! and LDraw build instructions from a source image.

mod cli;
mod color;
mod image;
mod inventory;
mod ldr;
mod mosaic;

use crate::image::{open_image, save_mosaic_image};
use crate::inventory::Inventory;
use crate::ldr::write_ldr_model;
use crate::mosaic::{Mosaic, PartsList};
use anyhow::{Context, Result};
use clap::Parser;
use cli::Args;
use pluralizer::pluralize;

fn main() -> Result<()> {
    // Parse and validate CLI arguments and output paths
    let args = Args::parse();
    let ldr_output_path = args.ldr_output_path();
    let image_output_path = args.image_output_path()?;

    // Build tile stock from CLI color specifications (or default to all colors)
    let mut inventory = Inventory::from(&args);

    if args.verbose {
        eprintln!("{inventory}");
    }

    // Load and resize the input image to the target mosaic grid dimensions
    let original_image = open_image(&args.input)?;
    println!("Loaded input image '{}'.", args.input.display());

    let resized_image =
        original_image.resize_exact(args.width as u32, args.height as u32, args.filter.into());
    println!("Resized image to {}x{}.", args.width, args.height);

    // Assign initial colors by regret priority and refine via pairwise swaps
    let mut mosaic = Mosaic::new(&resized_image, &inventory);

    mosaic.assign_colors(&mut inventory)?;
    println!("Assigned initial colors using regret ordering.");

    let passes = mosaic.improve_with_swaps(args.max_passes);
    println!(
        "Swap optimization converged after {}.",
        pluralize("pass", passes as isize, true)
    );

    if args.verbose {
        eprintln!("{}", PartsList::from(&mosaic));
    }

    // Export the LDraw model and optional rendered mosaic preview image
    write_ldr_model(&ldr_output_path, &mosaic)?;
    println!("Wrote LDraw model to '{}'.", ldr_output_path.display());

    if let Some(path) = image_output_path {
        save_mosaic_image(&mosaic.grid, path)
            .with_context(|| format!("failed to save mosaic image '{}'", path.display()))?;
        println!("Wrote mosaic image to '{}'.", path.display());
    }

    Ok(())
}
