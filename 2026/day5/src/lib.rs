use clap::Parser;
use anyhow::Result;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

/// Read in the microwave instructions for the elves and return a total
#[derive(Parser, Debug)]
pub struct Args {
    /// Inpute file containing the instructions for the microwave
    #[arg(value_name="FILE", default_value="-")]
    file: String,

    /// This is a placeholder to do some sort of switch
    #[arg(short, long)]
    switch: bool,
}

pub fn open(file: &str) -> Result<Box<dyn BufRead>> {
    match file {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(file)?))),
    }
}

pub fn compute_number(line: &str) -> None {
    None
}

pub fn read_in_contents(args: Parser) -> Vec<String> {
    let contents = open(args.file)?;

    let mut out_vec: Vec<String> = Vec::new();

    for line in contents.lines() {
        let line = line?;
        let number: i64  = compute_number(&line.trim());
    }
}
