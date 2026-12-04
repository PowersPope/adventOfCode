use clap::Parser;
use anyhow::Result;
use std::io::{self, BufRead, BufReader};
use std::fs::File;
use std::collections::HashMap;

#[derive(Debug, Parser)]
#[command(author="Andrew Powers", version="0.1")]
struct Args {
    /// Input Map File
    #[arg(value_name="FILE", default_value="-")]
    file: String,
}

// Open and reads a file, either arg passed or piped to the program
fn _open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename { 
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

// Read file into HashMap
fn read_map_to_hashmap(file: &dyn BufRead) -> Result<HashMap<(i64, i64), char>> {
    let read_in_map: HashMap<(i64, i64), char> = HashMap::new();
    
    Ok(read_in_map)
}


// Main Function to search and count the number of 
// tree squares within our map
fn main() {
    let args = Args::parse();
    println!("{args:#?}");
}
