use day5::*;
use clap::Parser;

fn main() {
    let args = Args::parse();
    let out: i64 = read_in_contents(&args.file).expect("Problem with reading and calculating functions");
    println!("{out}");
}
