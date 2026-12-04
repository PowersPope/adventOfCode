use clap::Parser;
use anyhow::Result;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
mod core;
use crate::core::RobotCode;

#[derive(Debug, Parser)]
#[command(
    author = "Andrew Powers",
    version = "0.0.1",
    about = "A program to figure out how many moves a robot has traversed.",
    )]

struct Args {
    /// Instructions on robot movement
    #[arg(value_name = "FILE", default_value = "-")]
    file: String,

    /// We are rearranging the scipt to optimize distance
    #[arg(short, long)]
    rearrange: bool,
}


fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn extract_path(inpath: &mut dyn BufRead) -> Result<Vec<char>> {
    let contents: String = inpath
        .lines()
        .filter_map(Result::ok)
        .map(|line| line.trim_end_matches('\r').to_string())
        .collect();

    // Convert to Vec<char> for easy checking
    let path: Vec<char> = contents.chars().collect();
    Ok(path)
}

fn char_to_step(step_type: &Vec<char>) -> Vec<i64> {
    step_type
        .iter()
        .filter_map(|&c| RobotCode::from_char(c).map(RobotCode::value))
        .collect()
}

fn calculate_difference(c1: &i64, c2: &i64) -> i64 {
    let diff: i64;
    if c1 == c2 {
        return 6
    } 
    if c1 > c2 {
        diff = c1 - (c2 + 6);
    } else {
        diff = c1 - c2;
    }
    diff.abs()
}

// Grab the farthest distance from our input values compared ot our fixed_val passed
fn farthest_step(values: &mut Vec<i64>, fixed_val: i64) -> Option<(i64, i64)> {
    let (best_idx, max_dist) = values
        .iter()
        .enumerate()
        .map(|(idx, &val)| (idx, calculate_difference(&fixed_val, &val)))
        .max_by_key(|&(_, dist)| dist)?;
    let position: i64 = values[best_idx];
    values.swap_remove(best_idx);
    Some((position, max_dist))
}

fn calculate_actual_steps(calc_steps: Vec<i64>) -> i64 {
    let mut total: i64 = 0;
    let mut prev: i64 = 1;

    for nextstep in calc_steps{
        total += calculate_difference(&prev, &nextstep);
        prev = nextstep;
    }
    total
}

fn calculate_rearrange_and_steps(mut calc_steps: Vec<i64>) -> i64 {
    let mut total: i64 = 0;
    let mut prev: i64 = 1;

    while let Some((removed_val, max_dist)) = farthest_step(&mut calc_steps, prev) {
        total += max_dist;
        prev = removed_val;
    }
    total
}

fn run(args: Args) -> Result<i64> {
    // Kept for testing the script
    let filename = args.file;
    let rearrange = args.rearrange;

    let path = match open(&filename) {
        Err(e) => {
            eprintln!("An error has ocurred: {e} in file: {filename}");
            return Err(e);
        }
        Ok(mut reader) => match extract_path(&mut *reader) {
            Err(e) => {
                eprintln!("Error running extract_movement");
                return Err(e);
            }
            Ok(path) => path,
        },
    };

    let mut int_path: Vec<i64> = char_to_step(&path);
    let out: i64;
    if rearrange {
        out = calculate_rearrange_and_steps(int_path);
    } else {
        out = calculate_actual_steps(int_path);
    }
    Ok(out)
}


fn main() {
    let test: i64 = run(Args::parse()).expect("The run function did not work, analyze it.");
    println!("{test:#?}");
}
