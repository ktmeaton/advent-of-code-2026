use clap::{Parser, ValueEnum};
use color_eyre::eyre::{Report, Result, WrapErr, eyre};
use itertools::Itertools;
use log::{LevelFilter, info};
use std::default::Default;
use std::path::PathBuf;
use std::str::FromStr;

pub mod day;

use crate::day::*;

// ----------------------------------------------------------------------------
// Puzzle dispatcher
// ----------------------------------------------------------------------------

/// Run puzzle day and part.
pub fn run(args: &Cli) -> Result<(), Report> {
    let part = <Part as FromStr>::from_str(&args.part)?;
    info!("Day {} Part {}", args.day, args.part);
    match args.day.as_ref() {
        "1" => day1::run(&part)?,
        // "2" => day2::run(&part)?,
        // "3" => day3::run(&part)?,
        // "4" => day4::run(&part)?,
        // "5" => day5::run(&part)?,
        // "6" => day6::run(&part)?,
        // "7" => day7::run(&part)?,
        // "8" => day8::run(&part)?,
        // "9" => day9::run(&part)?,
        // "10" => day10::run(&part)?,
        // "11" => day11::run(&part)?,
        // "12" => day12::run(&part)?,
        _ => return Err(eyre!("Day {} is not implemented yet.", args.day)),
    };

    Ok(())
}

// ----------------------------------------------------------------------------
// CLI Entry Point
// ----------------------------------------------------------------------------

// Text Art Generator: https://fsymbols.com/generators/carty/
// Advent of Code 2025
#[derive(Clone, Parser, Debug)]
#[clap(name = "aoc2026", trailing_var_arg = true)]
#[clap(author, version)]
#[clap(verbatim_doc_comment)]
#[clap(arg_required_else_help = true)]
pub struct Cli {
    /// Output verbosity level.
    #[clap(short = 'v', long)]
    #[clap(value_enum, default_value_t = Verbosity::default())]
    #[clap(hide_possible_values = false)]
    pub verbosity: Verbosity,

    /// Puzzle day number.
    #[clap(short = 'd', long, required = true)]
    pub day: String,

    /// Puzzle part.
    #[clap(short = 'p', long, required = true)]
    pub part: String,
}

// -----------------------------------------------------------------------------
// Verbosity
// -----------------------------------------------------------------------------

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum Verbosity {
    #[default]
    Info,
    Warn,
    Debug,
    Error,
}

impl Verbosity {
    pub fn to_level_filter(&self) -> LevelFilter {
        match self {
            Verbosity::Info => LevelFilter::Info,
            _ => LevelFilter::Info,
        }
    }
}

impl std::fmt::Display for Verbosity {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        // Convert to lowercase for RUST_LOG env var compatibility
        let lowercase = format!("{:?}", self).to_lowercase();
        write!(f, "{lowercase}")
    }
}

// -----------------------------------------------------------------------------
// Part 1 or 2
// -----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, ValueEnum)]
pub enum Part {
    One,
    Two,
}

impl FromStr for Part {
    type Err = Report;

    fn from_str(part: &str) -> Result<Self, Report> {
        let part = match part {
            "1" => Part::One,
            "2" => Part::Two,
            _ => return Err(eyre!("Unknown part {part:?}")),
        };

        Ok(part)
    }
}

// -----------------------------------------------------------------------------
// Utilities
// -----------------------------------------------------------------------------

pub fn read_to_string(path: &str) -> Result<String, Report> {
    let path = PathBuf::from(path);
    let mut input = std::fs::read_to_string(&path)
        .wrap_err(format!("Failed to read file: {}", path.display()))?;

    if input.ends_with('\n') || input.ends_with('\r') {
        input.pop();
    }

    Ok(input)
}

pub fn read_to_vec(path: &str) -> Result<Vec<String>, Report> {
    let content = read_to_string(path)?;
    let lines =
        content.split('\n').map(String::from).filter(|l| !l.is_empty()).collect_vec();
    Ok(lines)
}

pub fn read_to_matrix(path: &str) -> Result<Vec<Vec<char>>, Report> {
    let content = read_to_string(path)?;
    let matrix = content.split('\n').map(|line| line.chars().collect_vec()).collect_vec();
    Ok(matrix)
}

pub fn is_even(n: usize) -> bool {
    n.is_multiple_of(2)
}

pub fn is_odd(n: usize) -> bool {
    !n.is_multiple_of(2)
}
