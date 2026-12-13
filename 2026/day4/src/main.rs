use day4::*;
use clap::Parser;

fn main() {
    let args = Args::parse();
//     let total_combinations: i64 = scan_barcodes(args.file).expect("File was not read!");
    let contents: String = read_barcode_oneline(args.file).expect("File couldn't be read into one line.");
    let total_combinations: i64 = determine_repeating_elements(&contents).expect("Error trying to determine the smallest k");
    println!("{}", total_combinations);
}
