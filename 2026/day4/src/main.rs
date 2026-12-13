use day4::*;
use clap::Parser;

fn main() {
    let args = Args::parse();
    let total_combinations: i64 = scan_barcodes(args.file).expect("File was not read!");
    println!("{}", total_combinations);
}
