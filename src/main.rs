use aoc2026::Cli;
use clap::Parser;
use color_eyre::eyre::{Report, Result};
use env_logger::Builder;
use std::io::Write;

fn main() -> Result<(), Report> {
    // ------------------------------------------------------------------------
    // CLI Setup

    // Parse CLI Parameters
    let args = Cli::parse();

    // initialize color_eyre crate for colorized logs
    color_eyre::install()?;

    // Set logging/verbosity level
    Builder::new()
        .format(|buf, record| writeln!(buf, "{}: {}", record.level(), record.args()))
        .filter(None, args.verbosity.to_level_filter())
        .init();

    aoc2026::run(&args)?;

    Ok(())
}
