use day4::*;
use clap::Parser;

fn main() {
    let args = Args::parse();
    let _total_combinations: i64 = scan_barcodes(args.file).expect("File was not read!");
    println!("FINISHED!");
}
