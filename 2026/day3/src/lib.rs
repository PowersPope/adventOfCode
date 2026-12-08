use anyhow::Result;
use std::io::{self, BufRead, BufReader};
use std::fs::File;
use std::collections::{HashMap, HashSet};
use clap::Parser;
use ndarray::{Array, Array2, Axis, aview2};

#[derive(Debug, Parser)]
#[command(author="Andrew Powers", version="0.1")]
pub struct Args {
    /// Input Map File
    #[arg(value_name="FILE", default_value="-")]
    pub file: String,
    #[arg(short, long)]
    pub rotate: bool,
}

// Open and reads a file, either arg passed or piped to the program
pub fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename { 
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

// Read in a file and store within the NxN matrix map where trees
// are located. Locations will be stored as such:
// Row-1: Vec[1,3,5],
// Row-2: Vec[4,5,8],
// ...
// Row-N: Vec[4,5,N],
pub fn store_tree_locations(file: String) -> Result<HashMap<u64, Vec<u64>>> {
    let contents = open(&file)?;
    let mut tree_locations: HashMap<u64, Vec<u64>> = HashMap::new();

    for (row, line_res) in contents.lines().enumerate() {
        let line = line_res.expect("Failed to read line");
        let clean_line = line.trim_end_matches('\n');

        for (col, c) in clean_line.chars().enumerate() {
            if c == '#' {
                tree_locations
                    .entry(row as u64)
                    .or_default()
                    .push(col as u64);
            }
        }
    }
    Ok(tree_locations)
}


// iter through the keys of our HashMap and determine if we ever meet the same type of criteria as
// we did before to match a square type formation
pub fn count_squares(tree_locations: &HashMap<u64, Vec<u64>>) -> u64 {
    let mut total: u64 = 0;

    // Precompute a fast lookup set of columns per row
    let row_sets: HashMap<u64, HashSet<u64>> = tree_locations
        .iter()
        .map(|(&row, cols)| (row, cols.iter().copied().collect()))
        .collect();

    for (&row_a, cols) in tree_locations {
        if cols.len() < 2 {
            continue;
        }

        // Only unordered column pairs (idx1 < idx2)
        for idx1 in 0..cols.len() {
            for idx2 in (idx1 + 1)..cols.len() {
                let left = cols[idx1].min(cols[idx2]);
                let right = cols[idx2].max(cols[idx1]);
                let width = right - left;

                for (&row_b, set_b) in &row_sets {
//                     println!("The width {} and the Left {} and Right {}", width, left, right);
                    if row_b > row_a 
                        && (row_b - row_a) == width
                        && set_b.contains(&left) 
                        && set_b.contains(&right) 
                    {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}

pub fn count_rotated_squares(tree_locations: &HashMap<u64, Vec<u64>>) -> u64 {
    let mut points: Vec<(i64, i64)> = Vec::new();
    let mut point_set: HashSet<(i64, i64)> = HashSet::new();

    for (&row, cols) in tree_locations {
        for &col in cols {
            let pt = (row as i64, col as i64);
            points.push(pt);
            point_set.insert(pt);
        }
    }

    let mut total: u64 = 0;

    for i in 0..points.len() {
        let (r1, c1) = points[i];
        for j in 0..points.len() {
            if i == j {
                continue;
            }
            let (r2, c2) = points[j];
            let dr = r2 - r1;
            let dc = c2 - c1;

            if dr > 0 && dc >= 0 {
                let c3 = (r2 - dc, c2 + dr);
                let c4 = (r1 - dc, c1 + dr);

                if point_set.contains(&c3) && point_set.contains(&c4) {
                    total += 1;
                }
            }
        }
    }
    total
}

