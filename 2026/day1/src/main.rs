use clap::Parser;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use anyhow::Result;
use std::collections::HashMap;

/// Day1 Rust Solver for AoC 2026
#[derive(Parser, Debug)]
#[command(
    author = "Andrew Powers",
    version = "0.1", 
    about = "A Rust Application for Counting the Top Three IDs in a list.",
    long_about = None,
    )]
struct Args {
    /// Input File of IDs
    #[arg(value_name = "FILE", default_value = "-")]
    file: String,
}

/// Function to take and open either the piped stdin file or
/// the passed FILE param
fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

/// Read the lines of our BufRead object and count the occurences of its values
fn count_occurences(buf_file: &mut dyn BufRead) -> Result<HashMap<u64, usize>> {
    let mut counts = HashMap::new(); 

    for line_result in buf_file.lines() {
        let line = line_result?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let id: u64 = trimmed.parse()?;
        *counts.entry(id).or_insert(0) += 1;
    }
    
    Ok(counts)
}

/// Determine top 3 IDs
/// PARAM: HashMap that contains (IDs, counts of ID)
/// Returns: the top 3 IDs multiplied together
fn pick_top_three(counts: HashMap<u64, usize>) -> u64 {
    let mut pairs: Vec<(u64, usize)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)));
    let top_three: Vec<(u64, usize)> = pairs.into_iter().take(3).collect();
    top_three.iter().map(|&(val, _)| val).product()
}

fn run(args: Args) -> Result<u64> {
    let filename: String = args.file;
    let counts = match open(&filename) {
        Err(err) => {
            eprintln!("Failed to open {filename}: {err}");
            return Err(err);
        }
        Ok(mut reader) => match count_occurences(&mut *reader) {
            Err(err) => {
                eprintln!("Error in count_occurences: {err}");
                return Err(err);
            }
            Ok(counts) => counts,
        },
    };
    Ok(pick_top_three(counts))
}

fn main() {
    let total: u64 = run(Args::parse()).expect("RUN cause a problem, probably count occurences");
    println!("{total:#?}");
}
