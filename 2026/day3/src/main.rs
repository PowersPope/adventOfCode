use day3::{Args, store_tree_locations, count_squares};
use clap::Parser;

// Main Function to search and count the number of 
// tree squares within our map
fn main() {
    let args = Args::parse();
    let map = store_tree_locations(args.file).expect("Failed to read file into a map");
//     println!("{map:#?}");
    let total = count_squares(&map);
    println!("{total:#?}");
}
