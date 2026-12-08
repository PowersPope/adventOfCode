use day3::{Args, store_tree_locations, count_squares, count_rotated_squares};
use clap::Parser;

// Main Function to search and count the number of 
// tree squares within our map
fn main() {
    let total: u64;
    let args = Args::parse();
    let map = store_tree_locations(args.file).expect("Failed to read file into a map");
    if args.rotate {
        total = count_rotated_squares(&map);
    } else {
        total = count_squares(&map);
    }
    println!("{total:#?}");
}
