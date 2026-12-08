use clap::Parser;
use anyhow::Result;
use std::io::{self, BufRead, BufReader};
use std::fs::{File};
use std::collections::HashSet;


#[derive(Parser, Debug)]
/// A helpful script for Elfs to determine the set of barcodes that are present in their list
pub struct Args {
    /// Barcode input file
    #[arg(value_name="FILE", default_value="-")]
    pub file: String,
}


// Read in a pass or piped file contents
// return Box becuase we dont know what the total memeber will be of BufRead
pub fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

// iterate through the file and determine the smallest possible sequence needed to complete that
// order
pub fn scan_barcodes(file: String) -> Result<i64> {
    let mut total: i64 = 0;
    let file_contents = open(&file)?;

    for line_result in file_contents.lines() {
        let line = line_result?;
        let line_trim = line.trim_end_matches(&['\n', '\r']);
        println!("{line_trim}");
    }

    Ok(total)
}

// Determine the set of unique chars within the string
pub fn unique_chars(barcode: &str) -> Result<HashSet<char>> {
    let unique_characters: HashSet<char> = barcode.chars().collect();
    Ok(unique_characters)
}

// Repeat the character N number of times as string length
pub fn determine_valid_combination(barcode: &str, seq: &str) -> Result<bool> {
    Ok(true)
}
